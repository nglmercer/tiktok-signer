use serde::{Deserialize, Serialize};

use crate::user::EventUser;

/// Upper bound on the emotes carried by a single event. A chat comment can only
/// hold so many; the cap stops a hostile or corrupt payload from turning one
/// event into an unbounded allocation.
pub const MAX_EMOTES_PER_EVENT: usize = 64;

/// Upper bound on an emote identifier. Real ids are short; anything longer is
/// malformed and is dropped rather than truncated into a colliding id.
pub const MAX_EMOTE_ID_LENGTH: usize = 128;

/// Upper bound on an emote artwork URL. Anything longer is discarded (the emote
/// itself is kept) so a single field cannot balloon an event.
pub const MAX_EMOTE_URL_LENGTH: usize = 2048;

/// Upper bound on the sub-goals carried by a single goal update. The wire list
/// is capped the same way emotes are, so a hostile payload cannot turn one
/// event into an unbounded allocation.
pub const MAX_GOAL_SUB_GOALS_PER_EVENT: usize = 64;

/// Upper bound on the linked users carried by a single link-microphone event.
pub const MAX_LINKED_USERS_PER_EVENT: usize = 32;

/// Upper bound on pieces read from one `Text` block when extracting its string
/// form. Pieces past the cap are ignored; the text is never truncated into a
/// misleading shorter value silently — see the normaliser's docs.
pub const MAX_TEXT_PIECES_PER_TEXT: usize = 64;

/// A graphical emote carried by a LIVE message, normalised from the generated
/// `EmoteModel`/`EmoteWithIndex` types.
///
/// Every field except [`id`](Self::id) is optional because proto3 cannot
/// distinguish an absent scalar from an explicit zero/empty value. A missing
/// field is therefore *omitted* rather than reported as a confirmed default.
///
/// This is the wire-independent contract: it never exposes the generated Prost
/// layout, and the public JSON uses camelCase (`imageUrl`, `emoteType`,
/// `packageId`) so downstream renderers have one shape to read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEmote {
    /// The original emote identifier exactly as it arrived.
    pub id: String,

    /// The textual shortcode (`[laughcry]`), when one is *reliably* known.
    ///
    /// The v3 schema carries no field that is verified to be the shortcode, so
    /// this stays `None` today. A numeric or opaque id is deliberately not
    /// reinterpreted as a display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcode: Option<String>,

    /// Artwork URL taken verbatim from the emote's `ImageModel`, validated as an
    /// absolute `http(s)` URL. Absent when the message carried no usable image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,

    /// The raw `EmoteWithIndex.index`.
    ///
    /// Preserved without conversion: its unit (UTF-8 bytes, code points, UTF-16
    /// units, ...) is **not** confirmed against real traffic, so text is never
    /// sliced with it and the original comment is never rewritten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,

    /// The raw `EmoteModel.emote_type` enum value.
    ///
    /// `0` (`EMOTE_TYPE_NORMAL`) is indistinguishable from an absent field, so a
    /// zero is omitted rather than asserted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emote_type: Option<i32>,

    /// The original `EmoteModel.package_id` when non-empty (creator-specific or
    /// custom emote packages).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_id: Option<String>,
}

/// A live comment.
///
/// `emotes` was added after the initial release; it defaults to an empty list
/// and is omitted from the serialized form when empty, so text-only chat JSON is
/// byte-for-byte unchanged. Rust source compatibility is affected only for code
/// that builds `ChatEvent` with a struct literal, which must now add
/// `..Default::default()` (or the `emotes` field).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatEvent {
    pub user: EventUser,
    pub comment: String,
    /// Emotes embedded in the comment (`WebcastChatMessage.emotes`), in wire
    /// order. Empty for a plain text comment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<LiveEmote>,
}

/// A standalone emote message (`WebcastEmoteChatMessage`): one or more emotes
/// with no accompanying text comment.
///
/// It is kept distinct from [`ChatEvent`] on purpose — inventing a `comment`
/// from the emotes would corrupt the meaning of a text comment downstream.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmoteChatEvent {
    pub user: EventUser,
    /// The `emote_list` block, in wire order. Standalone emotes carry no index.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<LiveEmote>,
}

/// A gift send. TikTok streams repeated gifts as a burst of messages sharing a
/// `group_id`; `repeat_end` marks the final one, which carries the true total.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftEvent {
    pub user: EventUser,
    pub gift_id: u64,
    pub gift_name: String,
    pub diamond_count: u64,
    pub repeat_count: u64,
    pub combo_count: u64,
    pub group_id: u64,
    pub repeat_end: bool,
    /// Best available gift artwork URL from the detail block (`image`, then
    /// `icon`, then `preview_image`). Absent on repeat messages whose detail
    /// block TikTok omits.
    pub gift_image_url: Option<String>,
}

/// A like burst. `count` is this batch, `total` the room-wide running total.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LikeEvent {
    pub user: EventUser,
    pub count: u64,
    pub total: u64,
}

/// A room membership change (join, follow, subscribe, moderator action, ...).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberEvent {
    pub user: EventUser,
    pub member_count: u64,
    /// Raw `MemberMessageAction`. Left numeric on purpose: TikTok adds actions
    /// without notice, and an unknown value must not become a decode failure.
    pub action: i32,
}

/// A follow or share.
///
/// `action` is the discriminator and the only field that decides between a
/// follow and a share; see [`crate::social`] for the classification. The
/// remaining fields are retained verbatim so nothing observed is thrown away:
/// they are evidence for diagnosis and for future classification rules, but
/// none of them changes the kind today.
///
/// These are proto3 scalars, so an absent field and an explicit `0`/empty value
/// are indistinguishable on the wire. A zero here means "absent or zero", never
/// "confirmed zero".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialEvent {
    pub user: EventUser,
    pub action: i64,
    pub follow_count: u64,
    pub share_count: u64,
    /// `WebcastSocialMessage.share_type` (field 3). Meaning unconfirmed.
    pub share_type: i64,
    /// `WebcastSocialMessage.share_target` (field 5), e.g. a share URL.
    pub share_target: String,
    /// `WebcastSocialMessage.share_display_style` (field 7). Meaning unconfirmed.
    pub share_display_style: i64,
    /// `WebcastSocialMessage.follow_type` (field 13). Meaning unconfirmed.
    pub follow_type: i32,
    /// `WebcastSocialMessage.scene` (field 15). Free-form tag; not interpreted.
    pub scene: String,
    /// `WebcastSocialMessage.target_user_id` (field 14), the follow target when
    /// TikTok sends one. `0` when absent; negative wire sentinels remain unchanged.
    pub target_user_id: i64,
}

/// Periodic viewer-count update.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomUserEvent {
    pub total: u64,
    pub popularity: u64,
    pub total_user: u64,
    pub anonymous: u64,
    pub top_viewers: Vec<TopViewer>,
    pub ranked_viewers: Vec<TopViewer>,
}

/// A contributor in the room's viewer ranking.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopViewer {
    pub rank: u64,
    pub score: u64,
    pub delta: u64,
    pub user: EventUser,
}

/// A subscription notification (`WebcastSubNotifyMessage`): a viewer buying,
/// renewing or otherwise notifying about a subscription to the anchor.
///
/// All enum-shaped fields stay raw integers. The v3 schema names some values
/// (`subscribe_type`: 0 once, 1 auto, 100 default; `old_subscribe_status`:
/// 0 first, 1 resub, 2/3 grace-period; `subscribing_status`: 1 once, 2 circle,
/// 3 circle-cancel, 4 refund, 5/6 grace-period), but no classification rule is
/// confirmed against captured traffic yet, so nothing is folded into a kind.
/// These are proto3 scalars: a zero is "absent or zero", never a confirmed
/// default (notably `message_type == 0`, the schema's `SubSuccess`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscribeEvent {
    pub user: EventUser,
    /// `WebcastSubNotifyMessage.sub_month` (field 4), clamped to unsigned.
    pub sub_month: u64,
    /// Raw `subscribe_type` enum value.
    pub subscribe_type: i32,
    /// Raw `old_subscribe_status` enum value.
    pub old_subscribe_status: i32,
    /// Raw `subscribing_status` enum value.
    pub subscribing_status: i32,
    /// Raw `exhibition_type` enum value.
    pub exhibition_type: i32,
    /// Raw `message_type` enum value (`im.MessageType`).
    pub message_type: i32,
    /// Raw `gift_source` enum value.
    pub gift_source: i32,
    /// Raw `message_display_style` enum value.
    pub message_display_style: i32,
    pub is_send: bool,
    pub is_custom: bool,
    /// `package_id` (field 14) when TikTok sends one.
    pub package_id: String,
}

/// A red-envelope (treasure) send (`WebcastEnvelopeMessage`).
///
/// The detail block (`MessageRedEnvelopInfo`) is frequently omitted, so every
/// field falls back to empty rather than failing the event. There is no nested
/// `User` message here: the sender is carried as the `send_user_*` strings, so
/// no [`EventUser`] is fabricated and [`LiveEvent::user`] is `None`. Enum codes
/// stay raw; `unpack_at` keeps its schema name and its unit is unconfirmed, so
/// it is preserved verbatim instead of being reinterpreted as a timestamp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeEvent {
    pub envelope_id: String,
    /// `envelope_idc` (field 3), kept distinct from `envelope_id`.
    pub envelope_idc: String,
    /// Raw `business_type` enum value (`data.EnvelopeBusinessType`).
    pub business_type: i32,
    /// Raw top-level `display` enum value (`data.EnvelopeDisplay`).
    pub display: i32,
    pub diamond_count: u64,
    /// Number of people who can unpack the envelope.
    pub people_count: u64,
    /// Raw `unpack_at`; unit unconfirmed.
    pub unpack_at: i32,
    pub send_user_name: String,
    /// Sender id as the wire string (field 8); not parsed into a number.
    pub send_user_id: String,
    /// Best available sender avatar URL from `send_user_avatar`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_user_avatar_url: Option<String>,
    pub create_at: String,
    pub room_id: String,
    /// Raw `follow_show_status` enum value.
    pub follow_show_status: i32,
    pub skin_id: i32,
    pub vote_count: u64,
    pub super_fan_count: u64,
}

/// A stream-lifecycle control message (`WebcastControlMessage`).
///
/// `action` is the discriminator; see [`crate::control`] for the confirmed
/// mapping. The raw code is always retained alongside the classification. The
/// `extra`, `perception_dialog` and `punish_info` detail blocks are not
/// modelled: their text is still reachable through the retained raw envelope,
/// and folding unrendered dialog copy into `tips` would invent meaning.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlEvent {
    /// Raw `ControlAction` enum value.
    pub action: i32,
    pub tips: String,
    /// Best-effort string form of `float_text`; see the normaliser for the
    /// rendering limits. Empty when the block is absent.
    pub float_text: String,
    /// Raw `float_style`.
    pub float_style: i32,
    /// Best-effort string form of `perception_audience_text`.
    pub perception_audience_text: String,
}

/// A viewer question (`WebcastQuestionNewMessage`), carried in its `data`
/// block. When the block is absent every field falls back to empty/zero rather
/// than failing: proto3 cannot distinguish that case from an explicit empty
/// question, so the event is kept and the emptiness stays observable. The
/// numeric codes (`answer_status`, `create_from`, `answer_from`) have no
/// confirmed mapping and stay raw.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionEvent {
    pub user: EventUser,
    /// Raw `question_id`; kept signed so a negative wire sentinel survives.
    pub question_id: i64,
    pub content: String,
    /// Raw `answer_status`; meaning unconfirmed.
    pub answer_status: i32,
    /// Raw `create_time` in server-defined units.
    pub create_time: i64,
    /// Raw `create_from`; meaning unconfirmed.
    pub create_from: i32,
    /// Raw `answer_from`; meaning unconfirmed.
    pub answer_from: i32,
}

/// A pin/unpin of an earlier message (`WebcastRoomPinMessage`).
///
/// The pinned payload is normalised with the same normaliser it would have
/// used standalone and boxed to keep the variant small. TikTok sets at most
/// one of the nested `*_message` blocks in practice; if several are present,
/// the first in wire-field order (chat, social, gift, member, like) wins and
/// the rest are ignored here (they remain in the retained raw envelope).
/// `pinned_method` is the proto `method` string field (30), preserved
/// verbatim because it is the sender's own label for the pinned message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomPinEvent {
    /// The user who performed the pin/unpin (`operator`).
    pub operator: EventUser,
    /// Raw `PinMessage_actionType` (schema: 0 unknown, 1 pin, 2 pin-cancel).
    pub action: i32,
    /// Proto `method` string field (30), verbatim. Empty when absent.
    pub pinned_method: String,
    /// Raw `pin_time` in server-defined units.
    pub pin_time: i64,
    /// Raw `display_duration`; unit unconfirmed.
    pub display_duration: i64,
    /// Raw `pin_msg_id` of the pinned message.
    pub pin_msg_id: i64,
    pub ec_streamer_key: String,
    /// The pinned message, normalised. `None` when no nested block arrived.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<Box<LiveEvent>>,
}

/// A system room notice (`WebcastRoomMessage`).
///
/// `support_landscape` maps the schema's misspelled `supprot_landscape` field
/// (sic) onto the correctly spelled stable name. `schema` is the wire link
/// schema string, preserved verbatim and never fetched or validated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomEvent {
    pub content: String,
    /// Raw `source`; meaning unconfirmed.
    pub source: i32,
    pub scene: String,
    pub sub_scene: String,
    pub is_welcome: bool,
    /// Wire `supprot_landscape` (sic), correctly spelled here.
    pub support_landscape: bool,
    /// Raw `show_duration_ms`.
    pub show_duration_ms: i64,
    /// Wire link schema string, verbatim.
    pub schema: String,
    pub signature: String,
    pub signature_version: String,
    /// First usable URL from the notice `icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

/// An in-room banner (`WebcastInRoomBannerMessage`).
///
/// The pinned v3 schema carries *only* `CommonMessageData` for this method:
/// there is no dedicated banner text or URL field to model. This event
/// therefore captures the two text-bearing common fields that exist
/// (`display_text`, rendered best-effort, and `describe`) and invents nothing.
/// Both are empty when `common` is absent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BannerEvent {
    /// Best-effort string form of `common.display_text`.
    pub display_text: String,
    /// `common.describe`, verbatim.
    pub describe: String,
}

/// One sub-goal inside a [`GoalUpdateEvent`], normalised from
/// `LiveStreamSubGoal`. The nested gift detail is frequently omitted, so its
/// name/count fall back to empty rather than failing the sub-goal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalSubGoal {
    /// Raw sub-goal `type`.
    pub subgoal_type: i32,
    pub id: i64,
    pub id_str: String,
    pub progress: u64,
    pub target: u64,
    /// Gift name from the nested gift detail, empty when omitted.
    pub gift_name: String,
    pub gift_diamond_count: u64,
    pub recommended_text: String,
    pub recommended_header: String,
}

/// Pin state carried by a goal update (`goal.GoalPinInfo`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalPinInfo {
    pub pin: bool,
    pub unpin: bool,
    /// Raw `pin_end_time` in server-defined units.
    pub pin_end_time: i64,
    pub sub_goal_id: i64,
    pub sub_goal_id_str: String,
}

/// Gift-goal progress (`WebcastGoalUpdateMessage`).
///
/// Counts are clamped to unsigned via the shared `count()` rule; ids stay raw
/// signed so a negative wire sentinel survives. `update_source` is the raw
/// `GoalMessageSource` enum (schema: 0 unknown, 1 commit, 2 progress-update,
/// 3 pin, 4 unpin, 5 review-callback, 6 suspend, 7 challenge-prompt) with no
/// classification folded in. `sub_goals` is capped at
/// [`MAX_GOAL_SUB_GOALS_PER_EVENT`]; the per-contributor list on the goal is
/// intentionally not carried — the top-level `contributor_*` fields are the
/// contribution this update is about, and the list remains in the raw bytes.
/// The stats totals are flattened from `goal.stats` (0 when absent).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalUpdateEvent {
    /// Raw `contributor_id`.
    pub contributor_id: i64,
    pub contributor_id_str: String,
    pub contributor_display_id: String,
    /// First usable URL from `contributor_avatar`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contributor_avatar_url: Option<String>,
    pub contribute_count: u64,
    pub contribute_score: u64,
    pub gift_repeat_count: u64,
    /// Raw `update_source` enum value.
    pub update_source: i32,
    pub goal_extra: String,
    /// `goal.id`, raw; 0 when the goal block is absent.
    pub goal_id: i64,
    /// `goal.id_str`, verbatim.
    pub goal_id_str: String,
    /// Raw `goal.type`.
    pub goal_type: i32,
    /// Raw `goal.status`.
    pub goal_status: i32,
    /// `goal.description`, verbatim.
    pub goal_description: String,
    /// `indicator.key`, e.g. the key whose value changed.
    pub indicator_key: String,
    /// Raw `indicator.op`.
    pub indicator_op: i32,
    /// The sub-goal this contribution counts toward, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribute_subgoal: Option<GoalSubGoal>,
    /// `goal.sub_goals`, capped at [`MAX_GOAL_SUB_GOALS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_goals: Vec<GoalSubGoal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin_info: Option<GoalPinInfo>,
    /// `goal.stats.total_coins`, clamped; 0 when stats are absent.
    pub stats_total_coins: u64,
    /// `goal.stats.total_contributor`, clamped; 0 when stats are absent.
    pub stats_total_contributor: u64,
}

/// A link-microphone / battle / guest method (`WebcastLinkMicMethod`).
///
/// This is deliberately a flat bag of the key scalar fields, kept raw:
/// `message_type`, `match_type`, `invite_type`, `confluence_type` and the
/// other codes have no confirmed mapping against captured traffic, and
/// inventing a battle state machine from names alone would mislabel events.
/// Amounts (`fan_ticket`, totals) are clamped to unsigned; ids stay raw
/// signed. `linked_users` is capped at [`MAX_LINKED_USERS_PER_EVENT`]. The
/// opaque and credential-bearing fields (`access_key`, `app_sign`,
/// `rtc_*`, `invitor_info`, and the repeated `user_scores` blobs) are
/// intentionally not carried; they remain in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicEvent {
    pub message_type: i32,
    pub anchor_linkmic_id: i32,
    pub anchor_linkmic_id_str: String,
    /// Raw `user_id`.
    pub user_id: i64,
    pub fan_ticket: u64,
    pub total_linkmic_fan_ticket: u64,
    pub channel_id: i64,
    pub layout: i32,
    pub vendor: i32,
    pub dimension: i32,
    pub theme: String,
    pub invite_uid: i64,
    pub answer: i32,
    /// Raw `start_time` in server-defined units.
    pub start_time: i64,
    /// Raw `start_time_ms` in server-defined units.
    pub start_time_ms: i64,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i32,
    pub match_type: i32,
    pub win: bool,
    pub show_popup: bool,
    pub prompts: String,
    pub to_user_id: i64,
    pub linkmic_layout: i64,
    pub from_user_id: i64,
    pub tips: String,
    pub confluence_type: i32,
    pub from_room_id: i64,
    pub invite_type: i32,
    pub sub_type: i64,
    pub rival_anchor_id: i64,
    pub rival_linkmic_id: i32,
    pub rival_linkmic_id_str: String,
    pub sec_invite_uid: i64,
    pub scene: i64,
    pub sec_apply_uid: i64,
    pub sec_from_user_id: String,
    pub sec_to_user_id: String,
    /// Raw `reply_type` (`data.LinkmicReplyType`: 0 unknown, 1 agree, 2 reject).
    pub reply_type: i32,
    pub reply_prompts: String,
    pub fan_ticket_icon_type: i32,
    /// `linked_users`, capped at [`MAX_LINKED_USERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_users: Vec<EventUser>,
}

/// The stable, listener-facing event API.
///
/// This type never exposes generated Prost structs, so the schema version can
/// change without breaking consumers. Anything we do not model yet arrives as
/// [`LiveEvent::Unknown`] with its bytes intact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LiveEvent {
    Chat(ChatEvent),
    /// A standalone `WebcastEmoteChatMessage`. Serialises as `type: "emote_chat"`.
    EmoteChat(EmoteChatEvent),
    Gift(GiftEvent),
    Like(LikeEvent),
    Member(MemberEvent),
    Social(SocialEvent),
    RoomUser(RoomUserEvent),
    /// A subscription notification (`WebcastSubNotifyMessage`).
    Subscribe(SubscribeEvent),
    /// A red-envelope send (`WebcastEnvelopeMessage`).
    Envelope(EnvelopeEvent),
    /// A stream-lifecycle control (`WebcastControlMessage`).
    Control(ControlEvent),
    /// A viewer question (`WebcastQuestionNewMessage`).
    Question(QuestionEvent),
    /// A pinned message change (`WebcastRoomPinMessage`).
    RoomPin(RoomPinEvent),
    /// A system room notice (`WebcastRoomMessage`).
    Room(RoomEvent),
    /// An in-room banner (`WebcastInRoomBannerMessage`).
    Banner(BannerEvent),
    /// Gift-goal progress (`WebcastGoalUpdateMessage`).
    GoalUpdate(GoalUpdateEvent),
    /// A link-microphone/guest/battle method (`WebcastLinkMicMethod`).
    LinkMic(LinkMicEvent),
    /// An event we have no normaliser for. The payload is preserved verbatim so
    /// callers can decode it themselves and so nothing is ever silently lost.
    Unknown {
        method: String,
        payload: Vec<u8>,
    },
}

impl LiveEvent {
    /// The schema method name this event came from.
    pub fn method(&self) -> &str {
        match self {
            Self::Chat(_) => crate::method::CHAT,
            Self::EmoteChat(_) => crate::method::EMOTE_CHAT,
            Self::Gift(_) => crate::method::GIFT,
            Self::Like(_) => crate::method::LIKE,
            Self::Member(_) => crate::method::MEMBER,
            Self::Social(_) => crate::method::SOCIAL,
            Self::RoomUser(_) => crate::method::ROOM_USER,
            Self::Subscribe(_) => crate::method::SUBSCRIBE,
            Self::Envelope(_) => crate::method::ENVELOPE,
            Self::Control(_) => crate::method::CONTROL,
            Self::Question(_) => crate::method::QUESTION,
            Self::RoomPin(_) => crate::method::ROOM_PIN,
            Self::Room(_) => crate::method::ROOM,
            Self::Banner(_) => crate::method::IN_ROOM_BANNER,
            Self::GoalUpdate(_) => crate::method::GOAL_UPDATE,
            Self::LinkMic(_) => crate::method::LINK_MIC,
            Self::Unknown { method, .. } => method,
        }
    }

    /// The user behind the event, when it has one.
    pub fn user(&self) -> Option<&EventUser> {
        match self {
            Self::Chat(event) => Some(&event.user),
            Self::EmoteChat(event) => Some(&event.user),
            Self::Gift(event) => Some(&event.user),
            Self::Like(event) => Some(&event.user),
            Self::Member(event) => Some(&event.user),
            Self::Social(event) => Some(&event.user),
            Self::Subscribe(event) => Some(&event.user),
            Self::Question(event) => Some(&event.user),
            Self::RoomPin(event) => Some(&event.operator),
            Self::RoomUser(_)
            | Self::Envelope(_)
            | Self::Control(_)
            | Self::Room(_)
            | Self::Banner(_)
            | Self::GoalUpdate(_)
            | Self::LinkMic(_)
            | Self::Unknown { .. } => None,
        }
    }

    /// Whether this event was preserved rather than normalised.
    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown { .. })
    }
}

/// The undecoded envelope of a single event, always retained alongside the
/// normalised form so no capture is lossy.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawEvent {
    pub method: String,
    pub msg_id: u64,
    pub payload: Vec<u8>,
    pub is_history: bool,
}

/// One event: its raw envelope plus the normalised interpretation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DecodedEvent {
    pub raw: RawEvent,
    pub event: LiveEvent,
    #[serde(skip)]
    pub schema: crate::SchemaMessage,
    #[serde(skip)]
    pub normalization_status: crate::NormalizationStatus,
    /// Extracted independently of diagnostic presentation budgets.
    #[serde(skip)]
    pub timestamp: Option<u64>,
}

/// A decoded `ProtoMessageFetchResult` batch.
///
/// The three transport-relevant fields (`cursor`, `internal_ext`, `need_ack`)
/// are surfaced because the WebSocket ACK path needs them; the transport itself
/// still reads them via its own decoder during the migration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventBatch {
    pub events: Vec<DecodedEvent>,
    pub cursor: String,
    pub internal_ext: String,
    pub need_ack: bool,
    pub heartbeat_duration: i64,
    pub push_server: String,
}

impl EventBatch {
    /// Conservative queue weight for owned payloads, schema nodes and metadata; not measured RSS.
    pub fn estimated_retained_bytes(&self) -> usize {
        fn fields_count(fields: &[crate::SchemaField]) -> usize {
            fields.len()
                + fields
                    .iter()
                    .map(|field| match &field.value {
                        crate::SchemaValue::Message(object) => fields_count(&object.fields),
                        _ => 0,
                    })
                    .sum::<usize>()
        }
        let metadata = self
            .cursor
            .capacity()
            .saturating_add(self.internal_ext.capacity())
            .saturating_add(self.push_server.capacity())
            .saturating_add(
                self.events
                    .capacity()
                    .saturating_mul(std::mem::size_of::<DecodedEvent>()),
            );
        self.events
            .iter()
            .fold(metadata.saturating_add(1024), |cost, event| {
                cost.saturating_add(
                    event
                        .raw
                        .payload
                        .len()
                        .saturating_mul(8)
                        .saturating_add(event.raw.method.len().saturating_mul(4))
                        .saturating_add(fields_count(&event.schema.fields).saturating_mul(512))
                        .saturating_add(512),
                )
            })
    }

    /// Iterates the normalised events, skipping the raw envelopes.
    pub fn events(&self) -> impl Iterator<Item = &LiveEvent> {
        self.events.iter().map(|decoded| &decoded.event)
    }

    /// Method names in this batch that have no normaliser yet. Useful for
    /// deciding which event to implement next from real traffic.
    pub fn unknown_methods(&self) -> Vec<&str> {
        let mut methods: Vec<&str> = self
            .events
            .iter()
            .filter(|decoded| decoded.event.is_unknown())
            .map(|decoded| decoded.raw.method.as_str())
            .collect();
        methods.sort_unstable();
        methods.dedup();
        methods
    }
}

/// The complete envelope; `event` remains the legacy compact convenience model.
pub type EventEnvelope = DecodedEvent;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSupport {
    Normalized = 1,
    Schema = 2,
    Raw = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonMode {
    Normalized,
    Schema,
    Full,
    Compact,
    Raw,
}

impl DecodedEvent {
    pub fn method(&self) -> &str {
        &self.raw.method
    }
    pub fn message_id(&self) -> u64 {
        self.raw.msg_id
    }
    pub fn normalized(&self) -> Option<&LiveEvent> {
        (!self.event.is_unknown()).then_some(&self.event)
    }
    pub fn schema(&self) -> &crate::SchemaMessage {
        &self.schema
    }
    pub fn raw_payload(&self) -> &[u8] {
        &self.raw.payload
    }
    pub fn support(&self) -> EventSupport {
        if self.normalized().is_some() {
            EventSupport::Normalized
        } else if self.schema.is_known() {
            EventSupport::Schema
        } else {
            EventSupport::Raw
        }
    }
    /// FNV-1a over UTF-8 method bytes. Collisions are possible; method is canonical.
    pub fn method_id(&self) -> u32 {
        method_id(self.method())
    }
    pub fn flags(&self) -> u32 {
        fn unknown(fields: &[crate::SchemaField]) -> bool {
            fields.iter().any(|f| {
                f.descriptor.is_none()
                    || matches!(&f.value, crate::SchemaValue::Message(o) if unknown(&o.fields))
            })
        }
        u32::from(self.schema.truncated)
            | (u32::from(!self.schema.is_known()) << 1)
            | (u32::from(unknown(&self.schema.fields)) << 2)
            | (u32::from(self.schema.warning) << 3)
    }
    /// Timestamp from common.create_time, when present, in server-defined units.
    pub fn timestamp(&self) -> Option<u64> {
        self.timestamp
    }
    pub fn to_json(&self, mode: JsonMode) -> Option<String> {
        use serde_json::json;
        let normalized = || self.normalized().map(normalized_json);
        let schema = || {
            json!({"method": self.method(), "schema": self.schema.schema.map(|s| s.name),
            "fields": object_json(&self.schema.fields), "wireFields": wire_json(&self.schema.fields),
            "truncated": self.schema.truncated, "warning": self.schema.warning})
        };
        let v = match mode {
            JsonMode::Normalized => normalized()?,
            JsonMode::Schema => schema(),
            JsonMode::Full => {
                json!({"version":1, "method":self.method(), "methodId":self.method_id(),
                "messageId": self.message_id().to_string(), "history":self.raw.is_history,
                "support": match self.support() { EventSupport::Normalized => "normalized", EventSupport::Schema => "schema", EventSupport::Raw => "raw" },
                "schema": {"known":self.schema.is_known(), "name":self.schema.schema.map(|s| s.name)},
                "normalized":normalized(), "data":object_json(&self.schema.fields),
                "wireFields":wire_json(&self.schema.fields), "flags":self.flags(),
                "diagnostics": self.diagnostics(),
                "raw":{"size":self.raw.payload.len()}, "timestamp":self.timestamp().map(|v| v.to_string())})
            }
            JsonMode::Raw => {
                json!({"method": self.method(), "messageId":self.message_id().to_string(),
                "history":self.raw.is_history, "fields":wire_json(&self.schema.fields), "payload":bytes_json(&self.raw.payload)})
            }
            JsonMode::Compact => {
                if self.event.is_unknown() {
                    json!({"type":"unknown", "method":self.method(), "bytes":self.raw.payload.len()})
                } else {
                    normalized()?
                }
            }
        };
        Some(v.to_string())
    }
}
pub fn method_id(method: &str) -> u32 {
    method.bytes().fold(2_166_136_261, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}
fn normalized_json(event: &LiveEvent) -> serde_json::Value {
    fn safe(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Number(n) => *v = serde_json::Value::String(n.to_string()),
            serde_json::Value::Object(o) => {
                for v in o.values_mut() {
                    safe(v);
                }
            }
            serde_json::Value::Array(a) => {
                for v in a {
                    safe(v);
                }
            }
            _ => (),
        }
    }
    let mut v = serde_json::to_value(event).expect("normalized model serializes");
    safe(&mut v);
    if let LiveEvent::Member(e) = event {
        v["action"] = serde_json::json!(e.action);
    }
    v
}
fn bytes_json(bytes: &[u8]) -> serde_json::Value {
    use base64::Engine;
    serde_json::json!({"$bytes":base64::engine::general_purpose::STANDARD.encode(bytes)})
}
fn value_json(v: &crate::SchemaValue) -> serde_json::Value {
    use crate::SchemaValue as V;
    use serde_json::json;
    match v {
        V::Varint(v) | V::Uint64(v) | V::Fixed64(v) => json!(v.to_string()),
        V::Int64(v) | V::Sint64(v) | V::Sfixed64(v) => json!(v.to_string()),
        V::Uint32(v) | V::Fixed32(v) => json!(v),
        V::Int32(v) | V::Sint32(v) | V::Sfixed32(v) => json!(v),
        V::Bool(v) => json!(v),
        V::Text(v) => json!(v),
        V::Double(v) => float_json(*v),
        V::Float(v) => float_json(*v as f64),
        V::Enum { number, .. } => json!(number),
        V::Bytes(b) | V::Truncated(b) => bytes_json(b),
        V::Message(o) => object_json(&o.fields),
    }
}
fn float_json(v: f64) -> serde_json::Value {
    if v.is_finite() {
        serde_json::json!(v)
    } else {
        serde_json::json!(if v.is_nan() {
            "NaN"
        } else if v > 0. {
            "Infinity"
        } else {
            "-Infinity"
        })
    }
}
/// Named protobuf JSON; repeated fields and unexpected duplicate occurrences are arrays.
fn object_json(fields: &[crate::SchemaField]) -> serde_json::Value {
    use ttl_live_proto::FieldCardinality;
    let mut o = serde_json::Map::new();
    for f in fields {
        let key = f
            .descriptor
            .map(|d| d.json_name.to_owned())
            .unwrap_or_else(|| format!("#{}", f.number));
        if f.descriptor.is_some_and(|d| d.is_map) {
            if let crate::SchemaValue::Message(entry) = &f.value {
                let k = entry
                    .fields
                    .iter()
                    .rev()
                    .find(|f| f.number == 1)
                    .map(|f| value_json(&f.value))
                    .unwrap_or_else(|| default_json(entry.schema.and_then(|s| s.field(1))));
                let v = entry
                    .fields
                    .iter()
                    .rev()
                    .find(|f| f.number == 2)
                    .map(|f| value_json(&f.value))
                    .unwrap_or_else(|| default_json(entry.schema.and_then(|s| s.field(2))));
                let map = o.entry(key).or_insert_with(|| serde_json::json!({}));
                if let Some(map) = map.as_object_mut() {
                    map.insert(k.as_str().map_or_else(|| k.to_string(), str::to_owned), v);
                }
                continue;
            }
        }
        let v = value_json(&f.value);
        let repeated = f
            .descriptor
            .is_some_and(|d| d.cardinality == FieldCardinality::Repeated);
        match o.entry(key) {
            serde_json::map::Entry::Vacant(e) => {
                e.insert(if repeated {
                    serde_json::Value::Array(vec![v])
                } else {
                    v
                });
            }
            serde_json::map::Entry::Occupied(mut e) => {
                if let serde_json::Value::Array(a) = e.get_mut() {
                    a.push(v);
                } else {
                    let old = e.get().clone();
                    e.insert(serde_json::Value::Array(vec![old, v]));
                }
            }
        }
    }
    serde_json::Value::Object(o)
}
fn wire_json(fields: &[crate::SchemaField]) -> serde_json::Value {
    serde_json::Value::Array(fields.iter().map(|f| serde_json::json!({
        "number":f.number,"name":f.name,"jsonName":f.descriptor.map(|d| d.json_name),
        "known":f.descriptor.is_some(),"wireType":f.wire_type,
        "protoType": f.descriptor.map(|d| proto_type_name(d.value_kind)),
        "enumType": f.descriptor.and_then(|d| match d.value_kind { ttl_live_proto::FieldValueKind::Enum(n) => Some(n),_ => None }),
        "enumName": match &f.value { crate::SchemaValue::Enum { name,.. } => *name,_ => None },
        "messageType": f.descriptor.and_then(|d| match d.value_kind { ttl_live_proto::FieldValueKind::Message(n) => Some(n),_ => None }),
        "repeated":f.descriptor.is_some_and(|d| d.cardinality == ttl_live_proto::FieldCardinality::Repeated),
        "map":f.descriptor.is_some_and(|d| d.is_map), "oneof":f.descriptor.and_then(|d| d.oneof_name),
        "value":value_json(&f.value), "warning": f.warning,
        "fields": match &f.value { crate::SchemaValue::Message(o) => wire_json(&o.fields), _ => serde_json::Value::Null }
    })).collect())
}

// Preserve legacy serialized envelopes while rebuilding the complete schema
// on deserialization; descriptors themselves are never serialized as pointers.
impl<'de> Deserialize<'de> for DecodedEvent {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Compatibility {
            raw: RawEvent,
            event: LiveEvent,
        }
        let old = Compatibility::deserialize(d)?;
        let mut decoded = crate::decode_event_envelope(
            &old.raw.method,
            old.raw.msg_id,
            old.raw.is_history,
            &old.raw.payload,
        );
        if !decoded.schema.truncated {
            decoded.event = old.event;
        }
        Ok(decoded)
    }
}

fn default_json(d: Option<&ttl_live_proto::FieldSchema>) -> serde_json::Value {
    use ttl_live_proto::FieldValueKind as K;
    match d.map(|d| d.value_kind) {
        Some(K::String) => serde_json::json!(""),
        Some(K::Bool) => serde_json::json!(false),
        Some(K::Int64 | K::Uint64 | K::Sint64 | K::Fixed64 | K::Sfixed64) => serde_json::json!("0"),
        Some(K::Bytes) => bytes_json(&[]),
        Some(K::Message(_)) | None => serde_json::Value::Null,
        _ => serde_json::json!(0),
    }
}

fn proto_type_name(k: ttl_live_proto::FieldValueKind) -> &'static str {
    use ttl_live_proto::FieldValueKind as K;
    match k {
        K::Double => "double",
        K::Float => "float",
        K::Int64 => "int64",
        K::Uint64 => "uint64",
        K::Sint64 => "sint64",
        K::Fixed64 => "fixed64",
        K::Sfixed64 => "sfixed64",
        K::Int32 => "int32",
        K::Uint32 => "uint32",
        K::Sint32 => "sint32",
        K::Fixed32 => "fixed32",
        K::Sfixed32 => "sfixed32",
        K::Bool => "bool",
        K::String => "string",
        K::Bytes => "bytes",
        K::Enum(_) => "enum",
        K::Message(_) => "message",
    }
}
