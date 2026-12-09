//! Canonical classification of `WebcastControlMessage.action`.
//!
//! The v3 schema names four lifecycle values (`ControlAction`: 1 stream
//! paused, 2 stream unpaused, 3 stream ended, 4 stream suspended) and a `0`
//! fallback. Those names come from the schema itself, not from captured
//! traffic, so they are treated as the confirmed mapping: a new TikTok code
//! stays [`ControlKind::Other`] with its raw value intact instead of being
//! folded into a lifecycle state the stream never announced.
//!
//! Classification is driven by `action` alone. `tips`, `float_text`,
//! `float_style` and `perception_audience_text` are attached as *evidence*
//! only; none of them changes the kind. A paused stream whose `tips` still
//! says "live" is paused, because `action` is the field TikTok switches.

use serde::{Deserialize, Serialize};

use crate::event::ControlEvent;

/// Schema-confirmed `WebcastControlMessage.action` values (`im.ControlAction`).
pub mod action {
    /// Stream paused (`action == 1`).
    pub const STREAM_PAUSED: i32 = 1;
    /// Stream resumed/unpaused (`action == 2`).
    pub const STREAM_UNPAUSED: i32 = 2;
    /// Stream ended (`action == 3`).
    pub const STREAM_ENDED: i32 = 3;
    /// Stream suspended (`action == 4`).
    pub const STREAM_SUSPENDED: i32 = 4;
}

/// What a control message semantically is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
    StreamPaused,
    StreamUnpaused,
    StreamEnded,
    StreamSuspended,
    /// A control message with an `action` code outside the confirmed table.
    /// Never folded into a lifecycle state.
    Other,
    /// A control message with no usable `action` code. With proto3 scalars an
    /// explicit `0` and an absent field are indistinguishable, and the schema
    /// itself names `0` the fallback/unknown value, so it is reported as
    /// unknown rather than guessed.
    Unknown,
}

/// How much we trust a [`ControlKind`]. Evidence provenance, not a probability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlConfidence {
    /// Mapped from a value named by the v3 schema's `ControlAction` enum.
    Confirmed,
    /// No confirmed mapping matches; the raw code is preserved for diagnosis.
    Unknown,
}

/// One observed field that accompanies a classification.
/// Serialised as `{"field": "...", "value": ...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", content = "value", rename_all = "snake_case")]
pub enum ControlEvidence {
    /// The `action` field, always present (even when `0`).
    Action(i32),
    /// `tips`, when non-empty.
    Tips(String),
    /// The rendered `float_text`, when non-empty.
    FloatText(String),
    /// `float_style`, when non-zero.
    FloatStyle(i32),
    /// The rendered `perception_audience_text`, when non-empty.
    PerceptionAudienceText(String),
}

/// The result of classifying one control message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlClassification {
    pub kind: ControlKind,
    pub confidence: ControlConfidence,
    /// The raw `action` value exactly as it arrived.
    pub raw_action: i32,
    /// All observed fields, in a stable order.
    pub evidence: Vec<ControlEvidence>,
}

/// Classify a raw `action` code. This is the single mapping table every
/// language binding must agree with.
pub fn classify_action(raw_action: i32) -> ControlClassification {
    let (kind, confidence) = match raw_action {
        action::STREAM_PAUSED => (ControlKind::StreamPaused, ControlConfidence::Confirmed),
        action::STREAM_UNPAUSED => (ControlKind::StreamUnpaused, ControlConfidence::Confirmed),
        action::STREAM_ENDED => (ControlKind::StreamEnded, ControlConfidence::Confirmed),
        action::STREAM_SUSPENDED => (ControlKind::StreamSuspended, ControlConfidence::Confirmed),
        0 => (ControlKind::Unknown, ControlConfidence::Unknown),
        _ => (ControlKind::Other, ControlConfidence::Unknown),
    };
    ControlClassification {
        kind,
        confidence,
        raw_action,
        evidence: vec![ControlEvidence::Action(raw_action)],
    }
}

impl ControlEvent {
    /// Classify this message from its `action`, attaching every other observed
    /// control field as evidence.
    pub fn classify(&self) -> ControlClassification {
        let mut classification = classify_action(self.action);
        if !self.tips.is_empty() {
            classification
                .evidence
                .push(ControlEvidence::Tips(self.tips.clone()));
        }
        if !self.float_text.is_empty() {
            classification
                .evidence
                .push(ControlEvidence::FloatText(self.float_text.clone()));
        }
        if self.float_style != 0 {
            classification
                .evidence
                .push(ControlEvidence::FloatStyle(self.float_style));
        }
        if !self.perception_audience_text.is_empty() {
            classification
                .evidence
                .push(ControlEvidence::PerceptionAudienceText(
                    self.perception_audience_text.clone(),
                ));
        }
        classification
    }

    /// Convenience: the classified kind on its own.
    pub fn kind(&self) -> ControlKind {
        self.classify().kind
    }

    /// Convenience: whether this message carries no confirmed lifecycle state.
    pub fn is_unclassified(&self) -> bool {
        !matches!(
            self.kind(),
            ControlKind::StreamPaused
                | ControlKind::StreamUnpaused
                | ControlKind::StreamEnded
                | ControlKind::StreamSuspended
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(action: i32) -> ControlEvent {
        ControlEvent {
            action,
            ..ControlEvent::default()
        }
    }

    #[test]
    fn schema_actions_map_to_lifecycle_kinds() {
        for (code, kind) in [
            (1, ControlKind::StreamPaused),
            (2, ControlKind::StreamUnpaused),
            (3, ControlKind::StreamEnded),
            (4, ControlKind::StreamSuspended),
        ] {
            let classification = classify_action(code);
            assert_eq!(classification.kind, kind, "action {code}");
            assert_eq!(classification.confidence, ControlConfidence::Confirmed);
            assert_eq!(classification.raw_action, code);
        }
    }

    #[test]
    fn zero_action_is_unknown_not_a_state() {
        let zero = classify_action(0);
        assert_eq!(zero.kind, ControlKind::Unknown);
        assert_eq!(zero.confidence, ControlConfidence::Unknown);
    }

    #[test]
    fn unobserved_actions_stay_other_with_the_raw_code() {
        for code in [5, 97, -1, i32::MAX] {
            let classification = classify_action(code);
            assert_eq!(classification.kind, ControlKind::Other, "action {code}");
            assert_eq!(classification.raw_action, code);
            assert!(classification
                .evidence
                .contains(&ControlEvidence::Action(code)));
        }
    }

    #[test]
    fn tips_never_change_the_kind() {
        let paused = ControlEvent {
            action: 1,
            tips: "stream is live".to_owned(),
            ..ControlEvent::default()
        };
        assert_eq!(paused.kind(), ControlKind::StreamPaused);
    }

    #[test]
    fn auxiliary_fields_are_attached_as_evidence() {
        let message = ControlEvent {
            action: 3,
            tips: "ended".to_owned(),
            float_text: "bye".to_owned(),
            float_style: 2,
            perception_audience_text: "thanks".to_owned(),
        };
        assert_eq!(
            message.classify().evidence,
            vec![
                ControlEvidence::Action(3),
                ControlEvidence::Tips("ended".to_owned()),
                ControlEvidence::FloatText("bye".to_owned()),
                ControlEvidence::FloatStyle(2),
                ControlEvidence::PerceptionAudienceText("thanks".to_owned()),
            ]
        );
        assert_eq!(
            event(1).classify().evidence,
            vec![ControlEvidence::Action(1)]
        );
    }
}
