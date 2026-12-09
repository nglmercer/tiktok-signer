//! Stable TikTok LIVE event API.
//!
//! This crate sits between the generated v3 schema (`ttl-live-proto`) and the
//! application. It owns two responsibilities and nothing else:
//!
//! 1. split a decompressed batch into individual events;
//! 2. normalise the events we understand into version-independent structs.
//!
//! Transport concerns — WebSocket, gzip, ACK, heartbeat — stay in `ttl-live-ws`,
//! and the generated Prost types are never part of this crate's public API.
//!
//! ```no_run
//! use ttl_live_events::{decode_batch, LiveEvent};
//!
//! # fn main() -> Result<(), ttl_live_events::EventError> {
//! # let payload: &[u8] = &[];
//! for event in decode_batch(payload)?.events() {
//!     match event {
//!         LiveEvent::Chat(chat) => println!("{}: {}", chat.user.label(), chat.comment),
//!         LiveEvent::Unknown { method, .. } => println!("unhandled {method}"),
//!         other => println!("{}", other.method()),
//!     }
//! }
//! # Ok(())
//! # }
//! ```

pub mod control;
mod diagnostics;
pub mod dynamic;
pub use diagnostics::{
    AuditReport, EventDiagnostics, MethodAudit, NormalizationStatus, UnknownEnum, UnknownField,
};
mod event;
mod normalize;
pub mod social;
mod user;
pub mod wire;
pub use wire::{
    WireField, WireFieldValue, MAX_WIRE_DEPTH, MAX_WIRE_FIELDS_PER_EVENT,
    MAX_WIRE_NESTED_MESSAGES_PER_EVENT, MAX_WIRE_OPAQUE_PREFIX_LENGTH,
    MAX_WIRE_RETAINED_BYTES_PER_EVENT, MAX_WIRE_TEXT_LENGTH,
};

pub use control::{ControlClassification, ControlConfidence, ControlEvidence, ControlKind};
pub use dynamic::{decode_webcast_message, SchemaField, SchemaMessage, SchemaObject, SchemaValue};
pub use event::{
    AccessControlEvent, AccessRecallEvent, BannerEvent, BarrageEvent, BarrageEventParam,
    BattleAnchorSummary, BattleArmyEntry, BattleArmyUser, BattleComboSummary,
    BattleInviteePermissionSummary, BattleResultSummary, BattleSettingSummary,
    BattleSupportedAction, BattleTeamArmySummary, BattleTeamMemberSummary, BattleTeamResultSummary,
    BattleTeamUserSummary, BoostCardEvent, BoostCardSummary, BottomEvent, CapsuleEvent,
    CaptionContentSummary, CaptionEvent, ChatEvent, ControlEvent, DecodedEvent, EmoteChatEvent,
    EnvelopeEvent, EventBatch, EventEnvelope, EventSupport, GameRankNotifyEvent,
    GiftBroadcastEvent, GiftDynamicRestrictionEvent, GiftEvent, GiftPanelGalleryProgressEntry,
    GiftPanelGoalProgressEntry, GiftPanelRoomBasedGiftEntry, GiftPanelUpdateEvent, GiftPromptEvent,
    GiftReceiverRestriction, GiftSceneRestriction, GoalPinInfo, GoalSubGoal, GoalUpdateEvent,
    GuideEvent, HourlyRankRewardEvent, HourlyRankWinner, ImDeleteEvent, JsonMode, LikeEvent,
    LinkLayerContentSummary, LinkLayerEvent, LinkMessageContentSummary, LinkMessageEvent,
    LinkMicArmiesEvent, LinkMicBattleEvent, LinkMicBattleItemCardEvent,
    LinkMicBattlePunishFinishEvent, LinkMicBattleTaskEvent, LinkMicEvent, LinkMicFanTicketEvent,
    LinkMicFanTicketUser, LinkMicLayoutSpot, LinkMicLayoutStateEvent, LinkStateEvent,
    LinkStateLayoutSummary, LinkStatePosIdentity, LinkStateSpot, LinkStateUserState, LiveEmote,
    LiveEvent, LiveGameIntroEvent, LiveIntroBadge, LiveIntroEvent, MarqueeAnnouncementEntity,
    MarqueeAnnouncementEvent, MemberEvent, MsgDetectEvent, NoticeEvent, OecAtmosphereTagSummary,
    OecBillboardDisplayResultSummary, OecBillboardSummary, OecCampaignBannerDisplaySummary,
    OecDispersionSummary, OecElementActionsSummary, OecFlashSaleAtmosphereSummary,
    OecHotTagSummary, OecLivePermissionSummary, OecLiveShoppingEvent, OecLiveShoppingV2Summary,
    OecPopProductSummary, OecProductAtmosphereTagSummary, OecProductSnapshotSummary,
    OecPromotionSummary, OecVoucherSummary, PartnershipDropsUpdateEvent,
    PartnershipGameOfflineEvent, PartnershipOfflineGameSummary, PartnershipPunishEvent,
    PerceptionDialogSummary, PerceptionEvent, PerceptionFeedbackOptionSummary, PollEvent,
    PollOption, PollVoter, PunishSummary, QuestionEvent, RankAnimationSummary, RankListTabSummary,
    RankTabSummary, RankTextEvent, RankUnionAnimationSummary, RankUpdateEvent, RankUpdateSummary,
    RawEvent, RoomEvent, RoomNotifyEvent, RoomNotifySummary, RoomPinEvent, RoomUserEvent,
    RoomVerifyEvent, SocialEvent, SpeakerEvent, SubGoalPinCardSummary, SubPinCardSummary,
    SubPinEvent, SubscribeEvent, ToastEvent, TopViewer, UnauthorizedMemberEvent, ValidRanksSummary,
    ViewerGiftPick, ViewerPicksUpdateEvent, MAX_BARRAGE_EVENT_PARAMS_PER_EVENT,
    MAX_BATTLE_ENTRIES_PER_EVENT, MAX_BATTLE_USERS_PER_EVENT, MAX_BOOST_CARDS_PER_EVENT,
    MAX_CAPTION_CONTENTS_PER_EVENT, MAX_EMOTES_PER_EVENT, MAX_EMOTE_ID_LENGTH,
    MAX_EMOTE_URL_LENGTH, MAX_FAN_TICKET_USERS_PER_EVENT, MAX_GIFT_PANEL_ENTRIES_PER_EVENT,
    MAX_GIFT_RESTRICTION_GIDS_PER_EVENT, MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT,
    MAX_GOAL_SUB_GOALS_PER_EVENT, MAX_HOURLY_RANK_WINNERS_PER_EVENT, MAX_IM_DELETE_IDS_PER_EVENT,
    MAX_LINKED_USERS_PER_EVENT, MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT,
    MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT, MAX_LINK_STATE_SPOTS_PER_EVENT,
    MAX_LINK_STATE_UI_POSITIONS_PER_EVENT, MAX_LINK_STATE_USER_STATES_PER_EVENT,
    MAX_LIVE_INTRO_BADGES_PER_EVENT, MAX_MARQUEE_ENTITIES_PER_EVENT,
    MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT, MAX_OEC_BILLBOARD_IDS_PER_EVENT,
    MAX_OEC_DISPERSION_INFOS_PER_EVENT, MAX_OEC_FLASH_SALE_INFOS_PER_EVENT,
    MAX_OEC_HOT_TAGS_PER_EVENT, MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT,
    MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT, MAX_OEC_V2_ACTIONS_PER_EVENT,
    MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT, MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT,
    MAX_POLL_OPTIONS_PER_EVENT, MAX_POLL_VOTERS_PER_OPTION, MAX_RANK_TABS_PER_EVENT,
    MAX_RANK_TAB_GROUPS_PER_EVENT, MAX_RANK_TYPE_IDS_PER_EVENT,
    MAX_RANK_UNION_ANIMATIONS_PER_EVENT, MAX_RANK_UPDATES_PER_EVENT,
    MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT, MAX_TEXT_PIECES_PER_TEXT, MAX_VIEWER_PICKS_PER_EVENT,
};
pub use social::{SocialClassification, SocialConfidence, SocialEvidence, SocialKind};
pub use ttl_live_proto::UPSTREAM_COMMIT as SCHEMA_UPSTREAM_COMMIT;
pub use user::EventUser;

use event::RawEvent as Raw;
use ttl_live_proto::BaseProtoMessage;

/// Schema method names for the events this crate normalises.
pub mod method {
    pub const CHAT: &str = "WebcastChatMessage";
    pub const EMOTE_CHAT: &str = "WebcastEmoteChatMessage";
    pub const GIFT: &str = "WebcastGiftMessage";
    pub const LIKE: &str = "WebcastLikeMessage";
    pub const MEMBER: &str = "WebcastMemberMessage";
    pub const SOCIAL: &str = "WebcastSocialMessage";
    pub const ROOM_USER: &str = "WebcastRoomUserSeqMessage";
    pub const SUBSCRIBE: &str = "WebcastSubNotifyMessage";
    pub const ENVELOPE: &str = "WebcastEnvelopeMessage";
    pub const CONTROL: &str = "WebcastControlMessage";
    pub const QUESTION: &str = "WebcastQuestionNewMessage";
    pub const ROOM_PIN: &str = "WebcastRoomPinMessage";
    pub const ROOM: &str = "WebcastRoomMessage";
    pub const IN_ROOM_BANNER: &str = "WebcastInRoomBannerMessage";
    pub const GOAL_UPDATE: &str = "WebcastGoalUpdateMessage";
    pub const LINK_MIC: &str = "WebcastLinkMicMethod";
    pub const LIVE_INTRO: &str = "WebcastLiveIntroMessage";
    pub const BARRAGE: &str = "WebcastBarrageMessage";
    pub const IM_DELETE: &str = "WebcastImDeleteMessage";
    pub const UNAUTHORIZED_MEMBER: &str = "WebcastUnauthorizedMemberMessage";
    pub const ACCESS_RECALL: &str = "WebcastAccessRecallMessage";
    pub const RANK_TEXT: &str = "WebcastRankTextMessage";
    pub const POLL: &str = "WebcastPollMessage";
    pub const ROOM_VERIFY: &str = "WebcastRoomVerifyMessage";
    pub const VIEWER_PICKS_UPDATE: &str = "WebcastViewerPicksUpdateMessage";
    pub const LINK_MIC_FAN_TICKET: &str = "WebcastLinkMicFanTicketMethod";
    pub const GIFT_PANEL_UPDATE: &str = "WebcastGiftPanelUpdateMessage";
    pub const GIFT_DYNAMIC_RESTRICTION: &str = "WebcastGiftDynamicRestrictionMessage";
    pub const LINK_LAYER: &str = "WebcastLinkLayerMessage";
    pub const LINK_MESSAGE: &str = "WebcastLinkMessage";
    pub const LINK_MIC_LAYOUT_STATE: &str = "WebcastLinkMicLayoutStateMessage";
    pub const LINK_MIC_ARMIES: &str = "WebcastLinkMicArmies";
    pub const LINK_MIC_BATTLE: &str = "WebcastLinkMicBattle";
    pub const LINK_MIC_BATTLE_ITEM_CARD: &str = "WebcastLinkMicBattleItemCard";
    pub const LINK_MIC_BATTLE_PUNISH_FINISH: &str = "WebcastLinkMicBattlePunishFinish";
    // Note the wire method's lowercase `mic`.
    pub const LINKMIC_BATTLE_TASK: &str = "WebcastLinkmicBattleTaskMessage";
    pub const LINK_STATE: &str = "WebcastLinkStateMessage";
    pub const ACCESS_CONTROL: &str = "WebcastAccessControlMessage";
    pub const BOOST_CARD: &str = "WebcastBoostCardMessage";
    pub const BOTTOM: &str = "WebcastBottomMessage";
    pub const CAPSULE: &str = "WebcastCapsuleMessage";
    pub const CAPTION: &str = "WebcastCaptionMessage";
    pub const GAME_RANK_NOTIFY: &str = "WebcastGameRankNotifyMessage";
    pub const GIFT_BROADCAST: &str = "WebcastGiftBroadcastMessage";
    pub const GIFT_PROMPT: &str = "WebcastGiftPromptMessage";
    pub const GUIDE: &str = "WebcastGuideMessage";
    pub const HOURLY_RANK_REWARD: &str = "WebcastHourlyRankRewardMessage";
    pub const LIVE_GAME_INTRO: &str = "WebcastLiveGameIntroMessage";
    pub const MARQUEE_ANNOUNCEMENT: &str = "WebcastMarqueeAnnouncementMessage";
    pub const MSG_DETECT: &str = "WebcastMsgDetectMessage";
    pub const NOTICE: &str = "WebcastNoticeMessage";
    pub const PARTNERSHIP_DROPS_UPDATE: &str = "WebcastPartnershipDropsUpdateMessage";
    pub const PARTNERSHIP_GAME_OFFLINE: &str = "WebcastPartnershipGameOfflineMessage";
    pub const PARTNERSHIP_PUNISH: &str = "WebcastPartnershipPunishMessage";
    pub const PERCEPTION: &str = "WebcastPerceptionMessage";
    pub const RANK_UPDATE: &str = "WebcastRankUpdateMessage";
    pub const ROOM_NOTIFY: &str = "WebcastRoomNotifyMessage";
    pub const SPEAKER: &str = "WebcastSpeakerMessage";
    pub const SUB_PIN_EVENT: &str = "WebcastSubPinEventMessage";
    pub const TOAST: &str = "WebcastToastMessage";
    pub const OEC_LIVE_SHOPPING: &str = "WebcastOecLiveShoppingMessage";
    // Observed live methods with no descriptor in the pinned schema. They
    // have no semantic normaliser; syntactically valid payloads for them
    // (like any other descriptor-less method) normalise to the bounded
    // structural `LiveEvent::Wire` representation, and malformed payloads
    // still degrade to `LiveEvent::Unknown`. These constants only name the
    // observed methods — the wire fallback is not a whitelist.
    pub const COMMENT_TRAY: &str = "WebcastCommentTrayMessage";
    pub const GAME_SERVER_FEATURE: &str = "WebcastGameServerFeatureMessage";
    pub const UPDATE_SHARE_REVENUE_NOTICE: &str = "WebcastUpdateShareRevenueNoticeMessage";
    pub const PRIVILEGE_ADVANCE: &str = "WebcastPrivilegeAdvanceMessage";
    pub const AI_SUMMARY: &str = "WebcastAISummaryMessage";
    pub const HOST_BOARD: &str = "WebcastHostBoardMessage";
    pub const HOT_ROOM: &str = "WebcastHotRoomMessage";
    pub const STREAM_STATUS: &str = "WebcastStreamStatusMessage";
    pub const GIFT_GALLERY: &str = "WebcastGiftGalleryMessage";
    pub const FANS_EVENT: &str = "WebcastFansEventMessage";
    pub const ANCHOR_TOOL_MODIFICATION: &str = "WebcastAnchorToolModificationMessage";
}

/// Errors from decoding a batch.
///
/// Note that a *single* malformed event never produces an error: it degrades to
/// [`LiveEvent::Unknown`] so the rest of the batch still reaches the consumer.
/// Only a corrupt outer envelope fails. A syntactically valid payload for a
/// method with no pinned-schema descriptor degrades to nothing at all: it
/// normalises to the bounded structural [`LiveEvent::Wire`] representation.
#[derive(Debug, thiserror::Error)]
pub enum EventError {
    #[error("batch exceeds 16 MiB or 8192-message limit")]
    TooLarge,
    #[error("failed to decode the event batch envelope: {0}")]
    Batch(#[from] prost::DecodeError),
}

/// Decodes one decompressed WebSocket payload into normalised events.
fn check_batch(payload: &[u8]) -> Result<(), EventError> {
    if payload.len() > 16 * 1024 * 1024 {
        return Err(EventError::TooLarge);
    }
    // Preflight with borrowed wire views before Prost allocates repeated messages.
    let mut reader = ttl_sign_core::proto::Reader::new(payload);
    let mut count = 0;
    while let Some(field) = reader.next_field() {
        match field {
            Ok((1, _)) => {
                count += 1;
                if count > 8192 {
                    return Err(EventError::TooLarge);
                }
            }
            Ok(_) => (),
            Err(_) => break, // Prost reports the precise envelope error.
        }
    }
    Ok(())
}

/// Decodes a batch with the legacy full representation and serialization contract.
pub fn decode_batch(payload: &[u8]) -> Result<EventBatch, EventError> {
    check_batch(payload)?;
    let result = ttl_live_proto::decode_event_batch(payload)?;
    let mut schema_budget = 65_536;
    let mut wire_budget = 65_536;
    Ok(EventBatch {
        events: result
            .messages
            .iter()
            .map(|message| decode_message(message, &mut schema_budget, &mut wire_budget))
            .collect(),
        cursor: result.cursor,
        internal_ext: result.internal_ext,
        need_ack: result.need_ack,
        heartbeat_duration: result.heartbeat_duration,
        push_server: result.push_server,
    })
}

/// Representations requested by an optimized consumer. Legacy APIs retain Full behavior.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DecodeMode {
    Normalized,
    Schema,
    #[default]
    Full,
    Raw,
}

/// Selective decoding preserves envelope metadata independently of representations.
#[derive(Debug)]
pub struct SelectedEvent {
    /// Server-defined common.create_time units, matching EventEnvelope::timestamp.
    pub timestamp: Option<u64>,
    pub method: String,
    pub msg_id: u64,
    pub is_history: bool,
    pub payload: Option<Vec<u8>>,
    pub event: Option<LiveEvent>,
    pub schema: Option<SchemaMessage>,
    /// Any requested representation is incomplete. In Full mode the schema
    /// view can be truncated while the canonical event remains valid.
    pub truncated: bool,
    pub normalization_status: NormalizationStatus,
}

/// Batch metadata has the same meaning as in the legacy EventBatch.
#[derive(Debug)]
pub struct SelectedBatch {
    pub events: Vec<SelectedEvent>,
    pub cursor: String,
    pub internal_ext: String,
    pub need_ack: bool,
    pub heartbeat_duration: i64,
    pub push_server: String,
}

/// Decode only requested representations. Limits and ordered malformed-event isolation
/// are preserved. Unknown normalized events own their bytes exactly once.
pub fn decode_batch_with_mode(
    payload: &[u8],
    mode: DecodeMode,
) -> Result<SelectedBatch, EventError> {
    check_batch(payload)?;
    let result = ttl_live_proto::decode_event_batch(payload)?;
    let mut schema_budget = 65_536;
    let mut wire_budget = 65_536;
    let events = result
        .messages
        .into_iter()
        .map(|mut message| {
            let oversized = message.payload.len() > dynamic::MAX_EVENT_BYTES;
            message.payload.truncate(dynamic::MAX_EVENT_BYTES);
            let schema = if matches!(mode, DecodeMode::Full | DecodeMode::Schema) {
                let mut schema = dynamic::decode_webcast_message_budget(
                    &message.method,
                    &message.payload,
                    &mut schema_budget,
                )
                .expect("partial decoder is infallible");
                schema.truncated |= oversized;
                Some(schema)
            } else {
                None
            };
            // Validate canonical input independently from the bounded debug
            // view. Reaching its depth/field budget does not corrupt protobuf.
            let (wire_issue, timestamp) =
                dynamic::preflight_event(&message.method, &message.payload, &mut wire_budget);
            let issue = if oversized {
                Some(NormalizationStatus::PayloadLimit)
            } else {
                wire_issue
            };
            let mut truncated = issue.is_some() || schema.as_ref().is_some_and(|s| s.truncated);
            let (mut event, normalization_status) =
                if matches!(mode, DecodeMode::Full | DecodeMode::Normalized) {
                    normalize_checked(&message.method, &message.payload, issue)
                } else {
                    (None, issue.unwrap_or(NormalizationStatus::NotRequested))
                };
            // A wire event truncated by its own retention caps is an
            // incomplete requested representation even when preflight and
            // the diagnostic schema view are both complete.
            if matches!(
                event,
                Some(LiveEvent::Wire {
                    truncated: true,
                    ..
                })
            ) {
                truncated = true;
            }
            let retain_payload = matches!(mode, DecodeMode::Full | DecodeMode::Raw);
            let payload = if retain_payload {
                Some(message.payload)
            } else {
                if mode == DecodeMode::Normalized && event.is_none() {
                    event = Some(LiveEvent::Unknown {
                        method: message.method.clone(),
                        payload: message.payload,
                    });
                }
                None
            };
            if mode == DecodeMode::Full && event.is_none() {
                event = Some(LiveEvent::Unknown {
                    method: message.method.clone(),
                    payload: payload.as_ref().unwrap().clone(),
                });
            }
            SelectedEvent {
                timestamp,
                method: message.method,
                msg_id: message.msg_id as u64,
                is_history: message.is_history,
                payload,
                event,
                schema,
                truncated,
                normalization_status,
            }
        })
        .collect();
    Ok(SelectedBatch {
        events,
        cursor: result.cursor,
        internal_ext: result.internal_ext,
        need_ack: result.need_ack,
        heartbeat_duration: result.heartbeat_duration,
        push_server: result.push_server,
    })
}

fn normalize_checked(
    method: &str,
    payload: &[u8],
    issue: Option<NormalizationStatus>,
) -> (Option<LiveEvent>, NormalizationStatus) {
    if let Some(issue) = issue {
        return (None, issue);
    }
    match normalize_payload(method, payload) {
        Ok(Some(event)) => (Some(event), NormalizationStatus::Normalized),
        Ok(None) => (None, NormalizationStatus::UnsupportedMethod),
        Err(_) => (None, NormalizationStatus::DecodeError),
    }
}

fn normalize_payload(
    method: &str,
    payload: &[u8],
) -> Result<Option<LiveEvent>, prost::DecodeError> {
    match method {
        method::CHAT => normalize::chat(payload).map(Some),
        method::EMOTE_CHAT => normalize::emote_chat(payload).map(Some),
        method::GIFT => normalize::gift(payload).map(Some),
        method::LIKE => normalize::like(payload).map(Some),
        method::MEMBER => normalize::member(payload).map(Some),
        method::SOCIAL => normalize::social(payload).map(Some),
        method::ROOM_USER => normalize::room_user(payload).map(Some),
        method::SUBSCRIBE => normalize::subscribe(payload).map(Some),
        method::ENVELOPE => normalize::envelope(payload).map(Some),
        method::CONTROL => normalize::control(payload).map(Some),
        method::QUESTION => normalize::question(payload).map(Some),
        method::ROOM_PIN => normalize::room_pin(payload).map(Some),
        method::ROOM => normalize::room(payload).map(Some),
        method::IN_ROOM_BANNER => normalize::banner(payload).map(Some),
        method::GOAL_UPDATE => normalize::goal_update(payload).map(Some),
        method::LINK_MIC => normalize::link_mic(payload).map(Some),
        method::LIVE_INTRO => normalize::live_intro(payload).map(Some),
        method::BARRAGE => normalize::barrage(payload).map(Some),
        method::IM_DELETE => normalize::im_delete(payload).map(Some),
        method::UNAUTHORIZED_MEMBER => normalize::unauthorized_member(payload).map(Some),
        method::ACCESS_RECALL => normalize::access_recall(payload).map(Some),
        method::RANK_TEXT => normalize::rank_text(payload).map(Some),
        method::POLL => normalize::poll(payload).map(Some),
        method::ROOM_VERIFY => normalize::room_verify(payload).map(Some),
        method::VIEWER_PICKS_UPDATE => normalize::viewer_picks_update(payload).map(Some),
        method::LINK_MIC_FAN_TICKET => normalize::link_mic_fan_ticket(payload).map(Some),
        method::GIFT_PANEL_UPDATE => normalize::gift_panel_update(payload).map(Some),
        method::GIFT_DYNAMIC_RESTRICTION => normalize::gift_dynamic_restriction(payload).map(Some),
        method::LINK_LAYER => normalize::link_layer(payload).map(Some),
        method::LINK_MESSAGE => normalize::link_message(payload).map(Some),
        method::LINK_MIC_LAYOUT_STATE => normalize::link_mic_layout_state(payload).map(Some),
        method::LINK_MIC_ARMIES => normalize::link_mic_armies(payload).map(Some),
        method::LINK_MIC_BATTLE => normalize::link_mic_battle(payload).map(Some),
        method::LINK_MIC_BATTLE_ITEM_CARD => {
            normalize::link_mic_battle_item_card(payload).map(Some)
        }
        method::LINK_MIC_BATTLE_PUNISH_FINISH => {
            normalize::link_mic_battle_punish_finish(payload).map(Some)
        }
        method::LINKMIC_BATTLE_TASK => normalize::link_mic_battle_task(payload).map(Some),
        method::LINK_STATE => normalize::link_state(payload).map(Some),
        method::ACCESS_CONTROL => normalize::access_control(payload).map(Some),
        method::BOOST_CARD => normalize::boost_card(payload).map(Some),
        method::BOTTOM => normalize::bottom(payload).map(Some),
        method::CAPSULE => normalize::capsule(payload).map(Some),
        method::CAPTION => normalize::caption(payload).map(Some),
        method::GAME_RANK_NOTIFY => normalize::game_rank_notify(payload).map(Some),
        method::GIFT_BROADCAST => normalize::gift_broadcast(payload).map(Some),
        method::GIFT_PROMPT => normalize::gift_prompt(payload).map(Some),
        method::GUIDE => normalize::guide(payload).map(Some),
        method::HOURLY_RANK_REWARD => normalize::hourly_rank_reward(payload).map(Some),
        method::LIVE_GAME_INTRO => normalize::live_game_intro(payload).map(Some),
        method::MARQUEE_ANNOUNCEMENT => normalize::marquee_announcement(payload).map(Some),
        method::MSG_DETECT => normalize::msg_detect(payload).map(Some),
        method::NOTICE => normalize::notice(payload).map(Some),
        method::PARTNERSHIP_DROPS_UPDATE => normalize::partnership_drops_update(payload).map(Some),
        method::PARTNERSHIP_GAME_OFFLINE => normalize::partnership_game_offline(payload).map(Some),
        method::PARTNERSHIP_PUNISH => normalize::partnership_punish(payload).map(Some),
        method::PERCEPTION => normalize::perception(payload).map(Some),
        method::RANK_UPDATE => normalize::rank_update(payload).map(Some),
        method::ROOM_NOTIFY => normalize::room_notify(payload).map(Some),
        method::SPEAKER => normalize::speaker(payload).map(Some),
        method::SUB_PIN_EVENT => normalize::sub_pin_event(payload).map(Some),
        method::TOAST => normalize::toast(payload).map(Some),
        method::OEC_LIVE_SHOPPING => normalize::oec_live_shopping(payload).map(Some),
        // No explicit semantic normaliser matched above. Only a method with
        // no descriptor in the pinned schema gets the structural wire
        // representation; a schema-backed method without a normaliser stays
        // `Ok(None)` (-> `UnsupportedMethod`/`Unknown`) until it is modelled,
        // because its schema view is the honest representation for it.
        // Malformed wire never reaches this arm (preflight rejects it
        // first), and the wire decoder itself still returns `None` for
        // malformed top-level wire, which also lands on `Unknown`.
        _ if ttl_live_proto::schema_for_method(method).is_none() => {
            Ok(wire::decode_wire_event(method, payload))
        }
        _ => Ok(None),
    }
}

/// Normalises a single event payload, given the method that carried it.
///
/// The entry point for callers that already split a batch themselves, such as a
/// relay that receives one message at a time. Never fails: an unmodelled
/// schema-backed method or an unreadable payload becomes
/// [`LiveEvent::Unknown`] with its bytes kept, while a syntactically valid
/// payload for a method with no pinned-schema descriptor becomes the bounded
/// structural [`LiveEvent::Wire`] representation.
pub fn decode_event(method: &str, payload: &[u8]) -> LiveEvent {
    decode_event_envelope(method, 0, false, payload).event
}

/// Normalises one `BaseProtoMessage`, keeping its raw envelope alongside.
///
/// Internal: `BaseProtoMessage` is a generated type, and this crate's public API
/// deliberately does not expose those. Use [`decode_batch`] or [`decode_event`].
fn decode_message(
    message: &BaseProtoMessage,
    schema_budget: &mut usize,
    wire_budget: &mut usize,
) -> DecodedEvent {
    decode_envelope_budget(
        &message.method,
        message.msg_id as u64,
        message.is_history,
        &message.payload,
        schema_budget,
        wire_budget,
    )
}

/// Transport-independent, complete event decoding. Oversized events retain a
/// 4 MiB prefix and are flagged truncated; typed normalization is skipped.
/// An incomplete diagnostic schema alone does not suppress a canonical event;
/// normalization has independent wire depth and field-budget validation.
pub fn decode_event_envelope(
    method: &str,
    msg_id: u64,
    is_history: bool,
    payload: &[u8],
) -> EventEnvelope {
    decode_envelope_budget(method, msg_id, is_history, payload, &mut 4096, &mut 4096)
}

fn decode_envelope_budget(
    method: &str,
    msg_id: u64,
    is_history: bool,
    payload: &[u8],
    schema_budget: &mut usize,
    wire_budget: &mut usize,
) -> EventEnvelope {
    let oversized = payload.len() > dynamic::MAX_EVENT_BYTES;
    let payload = &payload[..payload.len().min(dynamic::MAX_EVENT_BYTES)];
    let raw = Raw {
        method: method.to_owned(),
        msg_id,
        payload: payload.to_vec(),
        is_history,
    };
    let mut schema = dynamic::decode_webcast_message_budget(method, payload, schema_budget)
        .expect("partial decoder is infallible");
    schema.truncated |= oversized;
    let (wire_issue, timestamp) = dynamic::preflight_event(method, payload, wire_budget);
    let issue = if oversized {
        Some(NormalizationStatus::PayloadLimit)
    } else {
        wire_issue
    };
    let (event, normalization_status) = normalize_checked(method, payload, issue);
    let event = event.unwrap_or_else(|| unknown(&raw));
    DecodedEvent {
        raw,
        event,
        schema,
        normalization_status,
        timestamp,
    }
}

fn unknown(raw: &Raw) -> LiveEvent {
    LiveEvent::Unknown {
        method: raw.method.clone(),
        payload: raw.payload.clone(),
    }
}

pub use event::method_id as event_method_id;
