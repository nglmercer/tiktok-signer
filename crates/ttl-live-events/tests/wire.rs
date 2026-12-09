//! Wire-level canonical representation for descriptor-less methods.
//!
//! These tests pin the contract from `crate::wire`: syntactically valid
//! payloads for methods with no pinned-schema descriptor normalise to
//! `LiveEvent::Wire` with bounded structural values and no invented field
//! names, malformed wire still degrades to `Unknown`, explicit normalisers
//! still win, and schema-backed-but-unmodelled methods deliberately stay
//! `Unknown`.

use ttl_live_events::{
    decode_event, decode_event_envelope, method, EventSupport, JsonMode, LiveEvent,
    NormalizationStatus, WireField, WireFieldValue, MAX_WIRE_DEPTH, MAX_WIRE_FIELDS_PER_EVENT,
    MAX_WIRE_NESTED_MESSAGES_PER_EVENT, MAX_WIRE_OPAQUE_PREFIX_LENGTH,
    MAX_WIRE_RETAINED_BYTES_PER_EVENT, MAX_WIRE_TEXT_LENGTH,
};
use ttl_sign_core::proto::Writer;

/// Methods observed live with no descriptor in the pinned schema.
const SCHEMA_MISSING: [&str; 11] = [
    "WebcastCommentTrayMessage",
    "WebcastGameServerFeatureMessage",
    "WebcastUpdateShareRevenueNoticeMessage",
    "WebcastPrivilegeAdvanceMessage",
    "WebcastAISummaryMessage",
    "WebcastHostBoardMessage",
    "WebcastHotRoomMessage",
    "WebcastStreamStatusMessage",
    "WebcastGiftGalleryMessage",
    "WebcastFansEventMessage",
    "WebcastAnchorToolModificationMessage",
];

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// One field of every wire shape, in field-number order:
/// 1 varint, 2 fixed64, 3 fixed32, 4 text, 5 nested message, 6 opaque.
fn all_shapes_payload() -> Vec<u8> {
    let nested = Writer::new()
        .u64_field(1, 42)
        .str_field(2, "inner")
        .clone()
        .finish();
    let opaque = [0xff, 0x00, 0xfe, 0x07];
    let mut payload = Writer::new().u64_field(1, 150).clone().finish();
    // Field 2, wire type 1 (fixed64).
    payload.push((2 << 3) | 1);
    payload.extend_from_slice(&0x0102_0304_0506_0708u64.to_le_bytes());
    // Field 3, wire type 5 (fixed32).
    payload.push((3 << 3) | 5);
    payload.extend_from_slice(&0xaabb_ccddu32.to_le_bytes());
    let mut rest = Writer::new();
    rest.str_field(4, "hello")
        .bytes_field(5, &nested)
        .bytes_field(6, &opaque);
    payload.extend(rest.finish());
    payload
}

fn wire_parts(event: &LiveEvent) -> (&str, &[WireField], bool) {
    match event {
        LiveEvent::Wire {
            method,
            fields,
            truncated,
        } => (method, fields, *truncated),
        other => panic!("expected LiveEvent::Wire, got {other:?}"),
    }
}

fn retained_bytes(fields: &[WireField]) -> usize {
    fields
        .iter()
        .map(|field| match &field.value {
            WireFieldValue::Text(text) => text.len(),
            WireFieldValue::Bytes { prefix, .. } => prefix.len(),
            WireFieldValue::Message(nested) => retained_bytes(nested),
            WireFieldValue::Varint(_) | WireFieldValue::Fixed32(_) | WireFieldValue::Fixed64(_) => {
                0
            }
        })
        .sum()
}

#[test]
fn synthetic_wire_event_covers_every_value_shape() {
    let event = decode_event("WebcastCommentTrayMessage", &all_shapes_payload());
    let (method, fields, truncated) = wire_parts(&event);
    assert_eq!(method, "WebcastCommentTrayMessage");
    assert!(!truncated);
    assert!(!event.is_unknown() && event.is_wire());
    assert_eq!(event.method(), "WebcastCommentTrayMessage");
    assert_eq!(event.user(), None);

    assert_eq!(
        fields.iter().map(|f| f.number).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6],
        "top-level fields keep wire order"
    );
    assert_eq!(
        fields.iter().map(|f| f.wire_type).collect::<Vec<_>>(),
        [0, 1, 5, 2, 2, 2]
    );
    assert!(fields.iter().all(|f| !f.truncated));
    assert_eq!(fields[0].value, WireFieldValue::Varint(150));
    assert_eq!(
        fields[1].value,
        WireFieldValue::Fixed64(0x0102_0304_0506_0708)
    );
    assert_eq!(fields[2].value, WireFieldValue::Fixed32(0xaabb_ccdd));
    assert_eq!(fields[3].value, WireFieldValue::Text("hello".to_owned()));

    let WireFieldValue::Message(nested) = &fields[4].value else {
        panic!(
            "field 5 should be a nested message, got {:?}",
            fields[4].value
        );
    };
    assert_eq!(nested.len(), 2);
    assert_eq!(nested[0].number, 1);
    assert_eq!(nested[0].value, WireFieldValue::Varint(42));
    assert_eq!(nested[1].number, 2);
    assert_eq!(nested[1].value, WireFieldValue::Text("inner".to_owned()));

    let opaque = [0xff, 0x00, 0xfe, 0x07];
    assert_eq!(
        fields[5].value,
        WireFieldValue::Bytes {
            len: 4,
            prefix: opaque.to_vec(),
            hash: fnv1a64(&opaque),
        },
        "small opaque values keep their full bytes as the bounded prefix"
    );
}

#[test]
fn observed_schema_missing_methods_produce_wire_not_unknown() {
    // Verify the premise first: none of these may secretly have a descriptor.
    for name in SCHEMA_MISSING {
        assert!(
            ttl_live_proto::schema_for_method(name).is_none(),
            "{name} unexpectedly resolved in the pinned schema"
        );
    }
    let payload = Writer::new()
        .u64_field(1, 7)
        .str_field(2, "hi")
        .clone()
        .finish();
    for name in SCHEMA_MISSING {
        let event = decode_event(name, &payload);
        let (method, fields, truncated) = wire_parts(&event);
        assert_eq!(method, name);
        assert!(!truncated, "{name}");
        assert_eq!(fields.len(), 2, "{name}");
        assert_eq!(fields[0].value, WireFieldValue::Varint(7), "{name}");
        assert_eq!(
            fields[1].value,
            WireFieldValue::Text("hi".to_owned()),
            "{name}"
        );
        // The envelope status agrees that this was normalised, structurally.
        let envelope = decode_event_envelope(name, 1, false, &payload);
        assert_eq!(
            envelope.normalization_status,
            NormalizationStatus::Normalized
        );
        assert_eq!(envelope.support(), EventSupport::Normalized);
    }

    // The named constants in `method` agree with the observed strings.
    assert_eq!(method::COMMENT_TRAY, "WebcastCommentTrayMessage");
    assert_eq!(
        method::UPDATE_SHARE_REVENUE_NOTICE,
        "WebcastUpdateShareRevenueNoticeMessage"
    );
    assert_eq!(method::HOST_BOARD, "WebcastHostBoardMessage");
}

#[test]
fn field_cap_truncates_instead_of_dropping_the_event() {
    let payload = [8, 1].repeat(MAX_WIRE_FIELDS_PER_EVENT + 16);
    let event = decode_event("WebcastFutureMessage", &payload);
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated);
    assert_eq!(fields.len(), MAX_WIRE_FIELDS_PER_EVENT);
    assert!(fields.iter().all(|f| f.value == WireFieldValue::Varint(1)));
}

#[test]
fn nested_message_cap_demotes_extra_messages_to_bounded_opaque() {
    let inner = Writer::new().u64_field(1, 42).clone().finish();
    let mut writer = Writer::new();
    for _ in 0..=MAX_WIRE_NESTED_MESSAGES_PER_EVENT {
        writer.bytes_field(1, &inner);
    }
    let event = decode_event("WebcastFutureMessage", &writer.finish());
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated, "the extra nested message was demoted by the cap");
    assert_eq!(fields.len(), MAX_WIRE_NESTED_MESSAGES_PER_EVENT + 1);
    assert!(fields[..MAX_WIRE_NESTED_MESSAGES_PER_EVENT]
        .iter()
        .all(|f| matches!(f.value, WireFieldValue::Message(_))));
    assert_eq!(
        fields[MAX_WIRE_NESTED_MESSAGES_PER_EVENT].value,
        WireFieldValue::Bytes {
            len: inner.len() as u64,
            prefix: inner.clone(),
            hash: fnv1a64(&inner),
        }
    );
    assert!(fields[MAX_WIRE_NESTED_MESSAGES_PER_EVENT].truncated);
}

fn nested_message_depth(fields: &[WireField]) -> usize {
    match fields.first().map(|f| &f.value) {
        Some(WireFieldValue::Message(nested)) => 1 + nested_message_depth(nested),
        _ => 0,
    }
}

#[test]
fn depth_cap_retains_eight_levels_then_demotes_to_opaque() {
    let mut payload = Writer::new().u64_field(1, 42).clone().finish();
    for _ in 0..(MAX_WIRE_DEPTH + 2) {
        payload = Writer::new().bytes_field(1, &payload).clone().finish();
    }
    let event = decode_event("WebcastFutureMessage", &payload);
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated, "structure past the depth cap is not retained");
    assert_eq!(nested_message_depth(fields), MAX_WIRE_DEPTH);
}

#[test]
fn text_and_retention_caps_bound_the_retained_bytes() {
    // One over-long text field: retained as a truncated text prefix.
    let long = "b".repeat(MAX_WIRE_TEXT_LENGTH + 100);
    let payload = Writer::new().str_field(1, &long).clone().finish();
    let event = decode_event("WebcastFutureMessage", &payload);
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated && fields[0].truncated);
    assert_eq!(
        fields[0].value,
        WireFieldValue::Text("b".repeat(MAX_WIRE_TEXT_LENGTH))
    );

    // Many cap-sized text fields: the first eight fill the per-event
    // retention budget exactly, the next retains nothing.
    let chunk = "a".repeat(MAX_WIRE_TEXT_LENGTH);
    let mut writer = Writer::new();
    for _ in 0..(MAX_WIRE_RETAINED_BYTES_PER_EVENT / MAX_WIRE_TEXT_LENGTH + 1) {
        writer.str_field(1, &chunk);
    }
    let event = decode_event("WebcastFutureMessage", &writer.finish());
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated);
    assert_eq!(retained_bytes(fields), MAX_WIRE_RETAINED_BYTES_PER_EVENT);
    let last = fields.last().expect("wire fields");
    assert_eq!(last.value, WireFieldValue::Text(String::new()));
    assert!(last.truncated);

    // One large opaque value: length + bounded prefix + hash, never the
    // full bytes.
    let opaque = vec![0xff; 100];
    let payload = Writer::new().bytes_field(1, &opaque).clone().finish();
    let event = decode_event("WebcastFutureMessage", &payload);
    let (_, fields, truncated) = wire_parts(&event);
    assert!(truncated && fields[0].truncated);
    assert_eq!(
        fields[0].value,
        WireFieldValue::Bytes {
            len: 100,
            prefix: vec![0xff; MAX_WIRE_OPAQUE_PREFIX_LENGTH],
            hash: fnv1a64(&opaque),
        }
    );
    assert!(retained_bytes(fields) <= MAX_WIRE_RETAINED_BYTES_PER_EVENT);
}

#[test]
fn malformed_wire_still_degrades_to_unknown_with_bytes_kept() {
    for payload in [
        vec![0xff],                         // truncated tag varint
        vec![0x08],                         // truncated varint value
        vec![0x0a, 0x05, b'a'],             // truncated length-delimited value
        vec![0x0b, 1],                      // wire type 3 (unsupported group)
        vec![0x00, 1],                      // field number 0
        vec![0x80, 0x80, 0x80, 0x80, 0x10], // field number above the maximum
    ] {
        let event = decode_event("WebcastHotRoomMessage", &payload);
        assert!(event.is_unknown(), "{payload:?}: {event:?}");
        assert_eq!(event.method(), "WebcastHotRoomMessage");

        let envelope = decode_event_envelope("WebcastHotRoomMessage", 1, false, &payload);
        assert_eq!(
            envelope.normalization_status,
            NormalizationStatus::MalformedWire,
            "{payload:?}"
        );
        assert_eq!(envelope.raw_payload(), payload.as_slice());
        assert!(envelope.normalized().is_none());
    }
}

#[test]
fn explicit_normalizers_still_produce_their_typed_events() {
    let chat = Writer::new().str_field(3, "hello").clone().finish();
    let event = decode_event(method::CHAT, &chat);
    let LiveEvent::Chat(chat) = event else {
        panic!("expected typed chat, got {event:?}");
    };
    assert_eq!(chat.comment, "hello");

    // Bare payloads for explicit methods stay typed defaults, never wire.
    assert!(matches!(
        decode_event(method::LINK_MIC, &[]),
        LiveEvent::LinkMic(_)
    ));
    assert!(matches!(
        decode_event(method::GIFT, &[]),
        LiveEvent::Gift(_)
    ));
}

#[test]
fn schema_backed_unmodelled_methods_stay_unknown_by_design() {
    // `WebcastLinkStateMessage` has a pinned descriptor but no semantic
    // normaliser yet. The wire representation is for descriptor-less
    // methods only, so this must remain Unknown (with its schema view)
    // rather than a structural guess.
    assert!(ttl_live_proto::schema_for_method("WebcastLinkStateMessage").is_some());
    let payload = Writer::new().u64_field(1, 42).clone().finish();
    let envelope = decode_event_envelope("WebcastLinkStateMessage", 1, false, &payload);
    assert_eq!(
        envelope.event,
        LiveEvent::Unknown {
            method: "WebcastLinkStateMessage".to_owned(),
            payload: payload.clone(),
        }
    );
    assert_eq!(
        envelope.normalization_status,
        NormalizationStatus::UnsupportedMethod
    );
    assert_eq!(envelope.support(), EventSupport::Schema);
}

#[test]
fn json_serde_roundtrips_and_never_exposes_uncapped_payloads() {
    let event = decode_event("WebcastCommentTrayMessage", &all_shapes_payload());

    // Direct serde: tagged shape, exact scalar numbers, roundtrip equality.
    let value = serde_json::to_value(&event).unwrap();
    assert_eq!(value["type"], "wire");
    assert_eq!(value["method"], "WebcastCommentTrayMessage");
    assert_eq!(value["truncated"], false);
    assert_eq!(value["fields"].as_array().unwrap().len(), 6);
    assert_eq!(value["fields"][0]["number"], 1);
    assert_eq!(value["fields"][0]["wire_type"], 0);
    assert_eq!(
        value["fields"][0]["value"],
        serde_json::json!({ "varint": 150 })
    );
    assert_eq!(
        value["fields"][3]["value"],
        serde_json::json!({ "text": "hello" })
    );
    assert_eq!(
        value["fields"][4]["value"]["message"][0]["value"],
        serde_json::json!({ "varint": 42 })
    );
    let roundtrip: LiveEvent = serde_json::from_value(value).unwrap();
    assert_eq!(roundtrip, event);

    // Envelope Normalized JSON: available now, numbers as strings per the
    // existing precision-safe normalized contract.
    let envelope =
        decode_event_envelope("WebcastCommentTrayMessage", 1, false, &all_shapes_payload());
    let json: serde_json::Value =
        serde_json::from_str(&envelope.to_json(JsonMode::Normalized).unwrap()).unwrap();
    assert_eq!(json["type"], "wire");
    assert_eq!(json["fields"][0]["value"]["varint"], "150");
    assert_eq!(json["fields"][3]["value"]["text"], "hello");

    // Over-cap payloads: JSON stays bounded by the wire caps.
    let long_text = "b".repeat(MAX_WIRE_TEXT_LENGTH + 100);
    let opaque = vec![0xff; 100];
    let mut writer = Writer::new();
    writer.str_field(1, &long_text).bytes_field(2, &opaque);
    let event = decode_event("WebcastFutureMessage", &writer.finish());
    let json_text = serde_json::to_string(&event).unwrap();
    assert!(
        !json_text.contains(&long_text),
        "full text leaked into JSON"
    );
    let value: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    let fields = value["fields"].as_array().unwrap();
    assert_eq!(
        fields[0]["value"]["text"].as_str().unwrap().len(),
        MAX_WIRE_TEXT_LENGTH
    );
    let prefix = fields[1]["value"]["bytes"]["prefix"].as_array().unwrap();
    assert_eq!(prefix.len(), MAX_WIRE_OPAQUE_PREFIX_LENGTH);
    assert_eq!(fields[1]["value"]["bytes"]["len"], 100);
}

#[test]
fn wire_events_flow_through_batch_modes_without_duplicating_payloads() {
    use ttl_live_events::{decode_batch, decode_batch_with_mode, DecodeMode};
    use ttl_live_proto::{BaseProtoMessage, ProtoMessageFetchResult};

    let payload = all_shapes_payload();
    let batch = ProtoMessageFetchResult {
        messages: vec![BaseProtoMessage {
            method: "WebcastGiftGalleryMessage".to_owned(),
            payload: payload.clone(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let encoded = {
        use prost::Message;
        batch.encode_to_vec()
    };

    // Legacy/full envelope: the raw envelope retains the payload, the wire
    // event does not need it again, and its method is no longer "unknown".
    let legacy = decode_batch(&encoded).unwrap();
    assert!(matches!(legacy.events[0].event, LiveEvent::Wire { .. }));
    assert_eq!(legacy.events[0].raw_payload(), payload.as_slice());
    assert!(!legacy
        .unknown_methods()
        .contains(&"WebcastGiftGalleryMessage"));

    // Normalized mode: wire event only, no retained payload copy.
    let normalized = decode_batch_with_mode(&encoded, DecodeMode::Normalized).unwrap();
    assert!(normalized.events[0].payload.is_none());
    assert_eq!(
        normalized.events[0].event.as_ref(),
        Some(&legacy.events[0].event)
    );
    assert!(!normalized.events[0].truncated);

    // Full/Raw modes still retain the payload exactly once, as before.
    for mode in [DecodeMode::Full, DecodeMode::Raw] {
        let selected = decode_batch_with_mode(&encoded, mode).unwrap();
        assert_eq!(
            selected.events[0].payload.as_deref(),
            Some(payload.as_slice()),
            "{mode:?}"
        );
    }
    let full = decode_batch_with_mode(&encoded, DecodeMode::Full).unwrap();
    assert_eq!(full.events[0].event.as_ref(), Some(&legacy.events[0].event));
}
