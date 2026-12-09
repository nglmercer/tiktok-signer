//! Bounded, wire-level canonical representation for schema-less methods.
//!
//! Some live methods have no descriptor in the pinned schema at all (for
//! example `WebcastCommentTrayMessage` or `WebcastHostBoardMessage`). There is
//! no generated type and no field metadata for them, so this crate cannot
//! invent semantic field names or meanings. What it *can* do, when the payload
//! is syntactically valid protobuf, is preserve its structure: field numbers
//! in wire order with bounded structural values.
//!
//! [`LiveEvent::Wire`] is deliberately lossy. It does
//! not duplicate the full original payload: the legacy/full envelope retains
//! the raw bytes, and [`DecodeMode::Full`](crate::DecodeMode::Full) /
//! [`DecodeMode::Raw`](crate::DecodeMode::Raw) selected decoding retains the
//! payload as before. The wire event itself retains only bounded text,
//! bounded opaque-byte prefixes (with the full length and a hash), and
//! bounded nested structure, subject to the `MAX_WIRE_*` caps below (which
//! are stricter than, and therefore never conflict with, the diagnostic
//! schema decoder's per-event budgets in [`crate::dynamic`]).
//!
//! # Structural heuristics, not schema knowledge
//!
//! Without a descriptor, classifying a length-delimited field is a guess.
//! The parser applies these rules in order and the result must be read as
//! structure only, never as meaning:
//!
//! 1. Bytes that are valid UTF-8 with no control characters other than
//!    `\n`, `\r` and `\t` are represented as text (truncated to the caps
//!    when they do not fit).
//! 2. Otherwise, bytes that parse *completely* as plausible nested protobuf
//!    (at least one field, every field number in range, exact consumption)
//!    are represented as nested wire fields, subject to the depth and
//!    nested-message caps. Past those caps they fall back to opaque bytes.
//! 3. Everything else is opaque bytes: the full length, a bounded prefix
//!    and an FNV-1a 64-bit hash of the full bytes. The hash is an identity
//!    aid for dedup/comparison only — it is not cryptographic, and
//!    collisions are possible.
//!
//! Consequences of the heuristic are unavoidable without a descriptor: a
//! packed repeated field, a `bytes` field whose contents happen to parse as
//! a message, or printable text that happens to parse as a message can be
//! classified structurally rather than semantically. Empty length-delimited
//! data is ambiguous (empty text, empty message and empty bytes look alike)
//! and is represented as empty text. Field numbers, wire types and
//! varint/fixed values, by contrast, are exact: they are read with the same
//! [`Reader`] the rest of the crate preflights
//! with, so malformed top-level wire is rejected here exactly where the
//! caller already rejects it (and degrades to `LiveEvent::Unknown`).
//!
//! # Scope
//!
//! This representation is used only for methods with no descriptor in the
//! pinned schema and no explicit semantic normaliser. Schema-backed methods
//! that are not yet modelled deliberately remain
//! [`LiveEvent::Unknown`] until they get an
//! explicit normaliser: for those, field names and types are known, and a
//! structural guess would be strictly worse than the retained schema view.

use serde::{Deserialize, Serialize};
use ttl_sign_core::proto::{Reader, WireValue};

use crate::LiveEvent;

/// Maximum wire fields retained for one event, counting fields at every
/// nesting level. Well below the diagnostic schema decoder's per-event
/// field budget ([`crate::dynamic`] still governs preflight/malformed
/// handling); hitting this cap sets the wire event's `truncated` flag.
pub const MAX_WIRE_FIELDS_PER_EVENT: usize = 256;

/// Maximum nested `Message` values retained for one event, across all
/// levels. Additional plausible nested messages fall back to bounded opaque
/// bytes and set the event's `truncated` flag.
pub const MAX_WIRE_NESTED_MESSAGES_PER_EVENT: usize = 64;

/// Maximum nested-message depth retained. This reuses the schema decoder's
/// depth budget (`MAX_SCHEMA_DEPTH` in `crate::dynamic`) rather than inventing
/// a conflicting limit: the top-level message is depth 0, so up to eight
/// levels of nested wire fields are retained and deeper structures fall
/// back to bounded opaque bytes.
pub const MAX_WIRE_DEPTH: usize = crate::dynamic::MAX_SCHEMA_DEPTH;

/// Maximum bytes of one text value retained. Longer printable text is
/// retained as a prefix truncated on a char boundary and marked truncated.
pub const MAX_WIRE_TEXT_LENGTH: usize = 1024;

/// Maximum prefix bytes retained for one opaque length-delimited value.
/// The full length and a hash of the full bytes are always retained.
pub const MAX_WIRE_OPAQUE_PREFIX_LENGTH: usize = 32;

/// Maximum total retained bytes for one wire event: retained text bytes
/// plus retained opaque prefix bytes, across all nesting levels. Scalar
/// varint/fixed values and structural overhead are bounded separately by
/// the field and nested-message caps.
pub const MAX_WIRE_RETAINED_BYTES_PER_EVENT: usize = 8192;

/// Largest legal protobuf field number.
const MAX_FIELD_NUMBER: u32 = 0x1fff_ffff;

/// One field of a [`LiveEvent::Wire`] event, in wire order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireField {
    /// Protobuf field number (no name is invented for it).
    pub number: u32,
    /// Protobuf wire type: 0 varint, 1 fixed64, 2 length-delimited,
    /// 5 fixed32.
    pub wire_type: u8,
    /// Bounded structural value; see [`WireFieldValue`].
    pub value: WireFieldValue,
    /// Whether this field's retained value is incomplete (truncated text,
    /// a prefix shorter than the full opaque bytes, a nested message that
    /// hit a cap, or a value demoted to opaque by a cap).
    pub truncated: bool,
}

/// Bounded structural value of a [`WireField`].
///
/// `Text` and `Message` are heuristic classifications of length-delimited
/// data (see the module docs); `Varint`, `Fixed32` and `Fixed64` are exact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireFieldValue {
    /// Wire type 0, exact.
    Varint(u64),
    /// Wire type 1 (fixed64 bits), exact.
    Fixed64(u64),
    /// Wire type 5 (fixed32 bits), exact.
    Fixed32(u32),
    /// Length-delimited data classified as text. May be a truncated prefix
    /// when the field/event is marked truncated.
    Text(String),
    /// Length-delimited data that parsed completely as plausible nested
    /// protobuf, retained recursively (depth- and cap-bounded).
    Message(Vec<WireField>),
    /// Length-delimited data that matched neither heuristic above (or was
    /// demoted by a cap): the full length, a bounded prefix of the bytes
    /// (`prefix.len() == len` when the whole value fit) and an FNV-1a
    /// 64-bit hash of the full bytes.
    Bytes {
        len: u64,
        prefix: Vec<u8>,
        hash: u64,
    },
}

/// FNV-1a 64-bit hash, matching the family used by
/// [`crate::method_id`]. Identity aid only; not cryptographic.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Mutable budgets for one wire event. `truncated` records that any cap was
/// hit anywhere in the event, so nested callers can propagate it.
#[derive(Debug, Clone, Copy)]
struct WireState {
    total_fields: usize,
    nested_messages: usize,
    retained_bytes: usize,
    truncated: bool,
}

impl WireState {
    fn new() -> Self {
        Self {
            total_fields: 0,
            nested_messages: 0,
            retained_bytes: 0,
            truncated: false,
        }
    }

    fn remaining_retained(&self) -> usize {
        MAX_WIRE_RETAINED_BYTES_PER_EVENT.saturating_sub(self.retained_bytes)
    }
}

/// Decodes `payload` as a bounded wire event for the schema-less `method`.
///
/// Returns `None` only when the top-level payload is not syntactically
/// valid protobuf (malformed/truncated wire, unsupported wire type, or an
/// out-of-range field number); callers degrade that case to
/// `LiveEvent::Unknown`. Structurally valid payloads always produce a
/// `Wire` event, with `truncated` set when a `MAX_WIRE_*` cap cut the
/// retained representation short.
pub(crate) fn decode_wire_event(method: &str, payload: &[u8]) -> Option<LiveEvent> {
    let mut state = WireState::new();
    let (fields, truncated) = parse_level(payload, 0, &mut state)?;
    state.truncated |= truncated;
    debug_assert!(state.retained_bytes <= MAX_WIRE_RETAINED_BYTES_PER_EVENT);
    Some(LiveEvent::Wire {
        method: method.to_owned(),
        fields,
        truncated: state.truncated,
    })
}

/// Parses one message level. `depth` is this message's nesting depth (the
/// event payload itself is depth 0). Returns `None` on malformed wire.
fn parse_level(
    payload: &[u8],
    depth: usize,
    state: &mut WireState,
) -> Option<(Vec<WireField>, bool)> {
    let mut reader = Reader::new(payload);
    let mut fields = Vec::new();
    let mut truncated = false;
    while reader.has_remaining() {
        if state.total_fields >= MAX_WIRE_FIELDS_PER_EVENT {
            state.truncated = true;
            truncated = true;
            break;
        }
        let (number, wire_value) = reader.next_field()?.ok()?;
        if number == 0 || number > MAX_FIELD_NUMBER {
            return None;
        }
        state.total_fields += 1;
        let (wire_type, value, field_truncated) = match wire_value {
            WireValue::Varint(value) => (0, WireFieldValue::Varint(value), false),
            WireValue::Fixed64(value) => (1, WireFieldValue::Fixed64(value), false),
            WireValue::Fixed32(value) => (5, WireFieldValue::Fixed32(value), false),
            WireValue::Bytes(bytes) => {
                let (value, field_truncated) = classify_bytes(bytes, depth, state);
                (2, value, field_truncated)
            }
        };
        truncated |= field_truncated;
        fields.push(WireField {
            number,
            wire_type,
            value,
            truncated: field_truncated,
        });
    }
    Some((fields, truncated))
}

/// Classifies length-delimited bytes as text, nested wire fields or opaque
/// bytes, applying the caps in `state`. See the module docs for the rules.
fn classify_bytes(bytes: &[u8], depth: usize, state: &mut WireState) -> (WireFieldValue, bool) {
    // 1. Printable text wins over the nested guess: it is the more common
    //    real shape for schema-less methods, and checking it first keeps
    //    long-text truncation deterministic.
    if let Some(text) = printable_text(bytes) {
        if bytes.len() <= MAX_WIRE_TEXT_LENGTH && bytes.len() <= state.remaining_retained() {
            state.retained_bytes += bytes.len();
            return (WireFieldValue::Text(text.to_owned()), false);
        }
        let budget = MAX_WIRE_TEXT_LENGTH.min(state.remaining_retained());
        let take = floor_char_boundary(text, budget);
        state.retained_bytes += take;
        let truncated = take < bytes.len();
        if truncated {
            state.truncated = true;
        }
        return (WireFieldValue::Text(text[..take].to_owned()), truncated);
    }

    // 2. Plausible nested protobuf, speculatively parsed against a copy of
    //    the budgets so a rejection cannot pollute the real counters.
    if is_plausible_nested(bytes) {
        if depth < MAX_WIRE_DEPTH && state.nested_messages < MAX_WIRE_NESTED_MESSAGES_PER_EVENT {
            let mut trial = *state;
            trial.nested_messages += 1;
            if let Some((fields, truncated)) = parse_level(bytes, depth + 1, &mut trial) {
                *state = trial;
                return (WireFieldValue::Message(fields), truncated);
            }
        } else {
            state.truncated = true;
            return opaque_value(bytes, state, true);
        }
    }

    // 3. Opaque bytes.
    opaque_value(bytes, state, false)
}

/// Builds the bounded opaque representation: full length, bounded prefix
/// (further bounded by the remaining retention budget) and a hash of the
/// full bytes. `force_truncated` marks values demoted by a cap even when
/// their whole contents fit in the prefix.
fn opaque_value(
    bytes: &[u8],
    state: &mut WireState,
    force_truncated: bool,
) -> (WireFieldValue, bool) {
    let prefix_len = bytes
        .len()
        .min(MAX_WIRE_OPAQUE_PREFIX_LENGTH)
        .min(state.remaining_retained());
    state.retained_bytes += prefix_len;
    let truncated = force_truncated || prefix_len < bytes.len();
    if truncated {
        state.truncated = true;
    }
    (
        WireFieldValue::Bytes {
            len: bytes.len() as u64,
            prefix: bytes[..prefix_len].to_vec(),
            hash: fnv1a64(bytes),
        },
        truncated,
    )
}

/// Valid UTF-8 with no control characters other than tab/newline/carriage
/// return. Empty input qualifies (and is classified as empty text).
fn printable_text(bytes: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(bytes).ok()?;
    text.chars()
        .all(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r'))
        .then_some(text)
}

/// Whether `bytes` parses completely as plausible nested protobuf: at
/// least one field, every field number in range, exact consumption. This
/// is the same strictness [`parse_level`] applies, using the shared
/// [`Reader`] so the two never disagree about syntax.
fn is_plausible_nested(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let mut reader = Reader::new(bytes);
    let mut fields = 0usize;
    while let Some(field) = reader.next_field() {
        let Ok((number, _)) = field else {
            return false;
        };
        if number == 0 || number > MAX_FIELD_NUMBER {
            return false;
        }
        fields += 1;
    }
    fields > 0 && !reader.has_remaining()
}

/// Largest prefix of `text` within `max` bytes that ends on a char boundary.
fn floor_char_boundary(text: &str, max: usize) -> usize {
    if max >= text.len() {
        return text.len();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printable_text_rejects_controls_but_allows_whitespace() {
        assert_eq!(printable_text(b"hello"), Some("hello"));
        assert_eq!(printable_text(b""), Some(""));
        assert_eq!(printable_text(b"a\nb\tc\rd"), Some("a\nb\tc\rd"));
        assert_eq!(printable_text(&[8, 42]), None);
        assert_eq!(printable_text(&[0xff, 0xfe]), None);
    }

    #[test]
    fn plausible_nested_requires_complete_consumption() {
        assert!(is_plausible_nested(&[8, 42]));
        assert!(!is_plausible_nested(&[]));
        assert!(!is_plausible_nested(&[8]));
        assert!(!is_plausible_nested(&[8, 42, 0xff]));
        assert!(!is_plausible_nested(&[0, 1]));
        assert!(!is_plausible_nested(b"hello"));
    }

    #[test]
    fn malformed_top_level_wire_is_rejected() {
        for payload in [&[0xff][..], &[0x08][..], &[0x0b, 1][..], &[0x00, 1][..]] {
            assert!(
                decode_wire_event("WebcastFutureMessage", payload).is_none(),
                "{payload:?}"
            );
        }
        // The shared reader reports the same failures the preflight sees.
        assert!(matches!(
            Reader::new(&[0x0b]).next_field(),
            Some(Err(ttl_sign_core::proto::ProtoError::UnsupportedWireType(
                3
            )))
        ));
    }
}
