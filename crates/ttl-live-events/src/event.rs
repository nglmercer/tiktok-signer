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

/// Upper bound on the badges carried by a single live-intro event.
pub const MAX_LIVE_INTRO_BADGES_PER_EVENT: usize = 32;

/// Upper bound on the event params carried by a single barrage event.
pub const MAX_BARRAGE_EVENT_PARAMS_PER_EVENT: usize = 32;

/// Upper bound on each id list carried by a single IM-delete event.
pub const MAX_IM_DELETE_IDS_PER_EVENT: usize = 64;

/// Upper bound on the options carried by a single poll event.
pub const MAX_POLL_OPTIONS_PER_EVENT: usize = 32;

/// Upper bound on the voters carried per poll option.
pub const MAX_POLL_VOTERS_PER_OPTION: usize = 32;

/// Upper bound on the per-user fan-ticket rows carried by one event.
pub const MAX_FAN_TICKET_USERS_PER_EVENT: usize = 32;

/// Upper bound on the gift picks carried by a single viewer-picks update.
pub const MAX_VIEWER_PICKS_PER_EVENT: usize = 32;

/// Upper bound on each map-derived list in a gift panel update (gallery
/// progress, goal progress and the flattened room-based gifts).
pub const MAX_GIFT_PANEL_ENTRIES_PER_EVENT: usize = 32;

/// Upper bound on the receiver restrictions carried by one event.
pub const MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT: usize = 32;

/// Upper bound on each hidden-gid list in a gift dynamic restriction.
pub const MAX_GIFT_RESTRICTION_GIDS_PER_EVENT: usize = 64;

/// Upper bound on the biz spots carried by a single link-mic layout state.
pub const MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT: usize = 32;

/// Upper bound on each top-level battle list (army entries, team armies,
/// results, combos, anchors, supported actions, team members, permissions)
/// in a link-mic armies/battle event. Map-derived lists are sorted by key
/// before capping, so truncated lists keep the smallest keys.
pub const MAX_BATTLE_ENTRIES_PER_EVENT: usize = 32;

/// Upper bound on each nested per-user list inside a battle summary (army
/// users, team users, team member ids).
pub const MAX_BATTLE_USERS_PER_EVENT: usize = 32;

/// Upper bound on the user states carried by a single link-state event.
pub const MAX_LINK_STATE_USER_STATES_PER_EVENT: usize = 32;

/// Upper bound on the UI positions carried by a single link-state event.
pub const MAX_LINK_STATE_UI_POSITIONS_PER_EVENT: usize = 32;

/// Upper bound on the spots carried by a single link-state event.
pub const MAX_LINK_STATE_SPOTS_PER_EVENT: usize = 32;

/// Upper bound on the audio-muted remote channels carried by one link-state
/// event.
pub const MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT: usize = 64;

/// Upper bound on the cards carried by a single boost-card event.
pub const MAX_BOOST_CARDS_PER_EVENT: usize = 32;

/// Upper bound on the caption content entries carried by one caption event.
pub const MAX_CAPTION_CONTENTS_PER_EVENT: usize = 32;

/// Upper bound on the winners carried by one hourly-rank reward event.
pub const MAX_HOURLY_RANK_WINNERS_PER_EVENT: usize = 32;

/// Upper bound on the entities carried by one marquee announcement.
pub const MAX_MARQUEE_ENTITIES_PER_EVENT: usize = 32;

/// Upper bound on the `flex_setting` values carried by one room-notify
/// summary.
pub const MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT: usize = 32;

/// Upper bound on the offline games carried by one partnership
/// game-offline event.
pub const MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT: usize = 32;

/// Upper bound on the feedback options carried by one perception dialog.
pub const MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT: usize = 32;

/// Upper bound on the rank updates carried by one rank-update event.
pub const MAX_RANK_UPDATES_PER_EVENT: usize = 32;

/// Upper bound on the rank tabs carried by one rank-update event (the
/// top-level `tabs` list and each tab group's nested list alike).
pub const MAX_RANK_TABS_PER_EVENT: usize = 32;

/// Upper bound on the tab groups carried by one rank-update event.
pub const MAX_RANK_TAB_GROUPS_PER_EVENT: usize = 32;

/// Upper bound on the union animations carried by one rank-update event.
pub const MAX_RANK_UNION_ANIMATIONS_PER_EVENT: usize = 32;

/// Upper bound on each rank-type id list in a rank-update event (union
/// animation rank types and valid-rank types alike).
pub const MAX_RANK_TYPE_IDS_PER_EVENT: usize = 64;

/// Upper bound on the hot tags carried by one OEC live-shopping event.
pub const MAX_OEC_HOT_TAGS_PER_EVENT: usize = 32;

/// Upper bound on each atmosphere-tag list carried by one OEC
/// live-shopping event.
pub const MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT: usize = 32;

/// Upper bound on the flash-sale entries carried by one OEC live-shopping
/// event.
pub const MAX_OEC_FLASH_SALE_INFOS_PER_EVENT: usize = 32;

/// Upper bound on the billboard ids carried by one OEC billboard summary.
pub const MAX_OEC_BILLBOARD_IDS_PER_EVENT: usize = 32;

/// Upper bound on the dispersion entries carried by one OEC live-shopping
/// event.
pub const MAX_OEC_DISPERSION_INFOS_PER_EVENT: usize = 32;

/// Upper bound on the promotion product ids carried by one OEC promotion
/// summary.
pub const MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT: usize = 64;

/// Upper bound on the refresh-live-bag types carried by one OEC
/// live-shopping event.
pub const MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT: usize = 32;

/// Upper bound on the v2 element-action entries carried by one OEC
/// live-shopping summary.
pub const MAX_OEC_V2_ACTIONS_PER_EVENT: usize = 32;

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

/// One badge on a [`LiveIntroEvent`], normalised from `base.user.BadgeStruct`.
///
/// Only the raw scalar codes and the simple text/string/image badge blocks are
/// carried. The large `combine` and `privilege_log_extra` detail blocks are
/// not modelled and remain available in the retained raw envelope. Empty or
/// zero here means the block was absent or the proto3 scalar was absent-or-zero.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveIntroBadge {
    /// Raw `display_type` enum value.
    pub display_type: i32,
    /// Raw `priority_type` enum value.
    pub priority_type: i32,
    /// Raw `scene_type` enum value.
    pub scene_type: i32,
    /// Raw `position` enum value.
    pub position: i32,
    /// Raw `display_status` enum value.
    pub display_status: i32,
    /// Raw `greyed_by_client`; meaning unconfirmed.
    pub greyed_by_client: i64,
    /// Raw `exhibition_type` enum value.
    pub exhibition_type: i32,
    pub display: bool,
    pub is_customized: bool,
    /// `text.default_pattern` verbatim when a text badge is present. This is
    /// the badge block's own field, not a rendered `common.Text`.
    pub text_default_pattern: String,
    /// `str.str` verbatim when a string badge is present.
    pub str_value: String,
    /// First usable URL from the image badge's `ImageModel`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

/// A live intro (`WebcastLiveIntroMessage`).
///
/// `id` stays raw signed so a negative wire sentinel survives. `badge_count`
/// is the total number of badges on the wire before capping; `badges` is
/// capped at [`MAX_LIVE_INTRO_BADGES_PER_EVENT`] in wire order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveIntroEvent {
    /// Raw `id`; kept signed.
    pub id: i64,
    /// Raw `audit_status`; meaning unconfirmed.
    pub audit_status: i32,
    pub content: String,
    pub user: EventUser,
    /// Raw `intro_mode`; meaning unconfirmed.
    pub intro_mode: i32,
    pub content_language: String,
    /// Total badges on the wire, before the cap is applied to `badges`.
    pub badge_count: u64,
    /// `badges`, capped at [`MAX_LIVE_INTRO_BADGES_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<LiveIntroBadge>,
}

/// One key/value param of a [`BarrageEvent`]'s `event` block.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarrageEventParam {
    pub key: String,
    pub value: String,
}

/// A barrage/banner message (`WebcastBarrageMessage`).
///
/// All enum-shaped codes (`msg_type`, `show_type`, `render_type`,
/// `left_icon_display_type`, `display_config`) stay raw numbers. The two text
/// blocks are rendered only through the shared best-effort `Text` helper (see
/// the normaliser). `event_params` is sorted by key for determinism and capped
/// at [`MAX_BARRAGE_EVENT_PARAMS_PER_EVENT`]; when truncated the smallest keys
/// are retained. The following detail blocks are not modelled and remain in
/// the retained raw envelope: `control`, `badge`, `animation_data`,
/// `user_grade_param`, `fans_level_param`, `subscribe_gift_param`,
/// `privilege_log_extra` (which carries order identifiers),
/// `gift_gallery_params`, `public_area_message_common` and `ecom_live_param`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarrageEvent {
    pub user: EventUser,
    /// `event.event_name`, empty when the event block is absent.
    pub event_name: String,
    /// `event.params`, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_params: Vec<BarrageEventParam>,
    /// Raw `msg_type` enum value.
    pub msg_type: i32,
    /// Best-effort string form of `content`.
    pub content: String,
    /// Best-effort string form of `common_barrage_content`.
    pub common_barrage_content: String,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    pub scene: String,
    pub sub_type: String,
    /// Raw `display_config`; meaning unconfirmed.
    pub display_config: i32,
    /// Raw `show_type` enum value.
    pub show_type: i32,
    /// Raw `render_type` enum value.
    pub render_type: i32,
    /// Raw `left_icon_display_type` enum value.
    pub left_icon_display_type: i32,
    /// Raw `gallery_gift_id`; kept signed.
    pub gallery_gift_id: i64,
    pub use_marquee: bool,
    /// Wire link schema string, verbatim; never fetched or validated.
    pub schema: String,
    /// `hybrid_url`, verbatim.
    pub hybrid_url: String,
    /// `right_label.background_color`, verbatim; empty when absent.
    pub right_label_background_color: String,
    /// Best-effort string form of `right_label.content`.
    pub right_label_content: String,
    /// Raw `right_label.height`; 0 when absent.
    pub right_label_height: i64,
    /// First usable URL from `icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// First usable URL from `background`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_url: Option<String>,
    /// First usable URL from `right_icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_icon_url: Option<String>,
    /// First usable URL from `ribbon_animation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ribbon_animation_url: Option<String>,
}

/// Deletion of earlier IM messages (`WebcastImDeleteMessage`).
///
/// Both id lists keep their raw signed values and wire order, each capped at
/// [`MAX_IM_DELETE_IDS_PER_EVENT`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImDeleteEvent {
    /// `delete_msg_ids`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delete_msg_ids: Vec<i64>,
    /// `delete_user_ids`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delete_user_ids: Vec<i64>,
}

/// An unauthorised member entering (`WebcastUnauthorizedMemberMessage`).
///
/// There is no nested `User` message: `nick_name` is the wire string and no
/// [`EventUser`] is fabricated, so [`LiveEvent::user`] is `None`. `action`
/// stays a raw number and both text blocks are rendered only through the
/// shared best-effort `Text` helper. `public_area_common` is not modelled and
/// remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnauthorizedMemberEvent {
    /// Raw `action`; meaning unconfirmed.
    pub action: i32,
    pub nick_name: String,
    /// Best-effort string form of `nick_name_prefix`.
    pub nick_name_prefix: String,
    /// Best-effort string form of `enter_text`.
    pub enter_text: String,
}

/// An access recall (`WebcastAccessRecallMessage`).
///
/// `status` stays raw. Both text blocks are rendered only through the shared
/// best-effort `Text` helper. The `punish_info` detail block is not modelled
/// and remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessRecallEvent {
    /// Raw `status`; meaning unconfirmed.
    pub status: i32,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    /// Raw `end_time` in server-defined units.
    pub end_time: i64,
    pub scene: String,
    /// Best-effort string form of `notice`.
    pub notice: String,
    /// Best-effort string form of `content`.
    pub content: String,
}

/// A rank text announcement (`WebcastRankTextMessage`).
///
/// `scene` and `rank_type` stay raw enum numbers and the owner indexes stay
/// raw signed values. There is no nested `User` message (`cur_user_id` is a
/// bare scalar), so no [`EventUser`] is fabricated and [`LiveEvent::user`] is
/// `None`. The text blocks are rendered only through the shared best-effort
/// `Text` helper. `user_enigma_info` is flattened to `is_enigma_mask_on`
/// (false when absent-or-false); `public_area_msg_common` is not modelled and
/// remains in the raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankTextEvent {
    /// Raw `scene` enum value.
    pub scene: i32,
    /// Raw `owner_idx_before_update`; kept signed.
    pub owner_idx_before_update: i64,
    /// Raw `owner_idx_after_update`; kept signed.
    pub owner_idx_after_update: i64,
    /// Best-effort string form of `self_get_badge_msg`.
    pub self_get_badge_msg: String,
    /// Best-effort string form of `other_get_badge_msg`.
    pub other_get_badge_msg: String,
    /// Raw `cur_user_id`; kept signed.
    pub cur_user_id: i64,
    /// Raw `rank_type` enum value.
    pub rank_type: i32,
    /// Best-effort string form of `content`.
    pub content: String,
    /// `user_enigma_info.is_enigma_mask_on`; false when absent.
    pub is_enigma_mask_on: bool,
    /// First usable URL from `left_icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_icon_url: Option<String>,
}

/// One voter on a [`PollOption`], normalised from `VoteUser`.
///
/// There is no nested `User` message here: the voter is carried as the scalar
/// `user_id`/`nick_name` fields plus an avatar image.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollVoter {
    /// Raw `user_id`; kept signed.
    pub user_id: i64,
    pub nick_name: String,
    /// First usable URL from `avatar_thumb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// `vote_count`, clamped to unsigned.
    pub vote_count: u64,
}

/// One option of a [`PollEvent`], normalised from `PollOptionInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollOption {
    /// `votes`, clamped to unsigned.
    pub votes: u64,
    pub display_content: String,
    /// Raw `option_idx`; meaning unconfirmed beyond its wire value.
    pub option_idx: i32,
    /// `vote_user_list`, capped at [`MAX_POLL_VOTERS_PER_OPTION`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voters: Vec<PollVoter>,
}

/// A poll (`WebcastPollMessage`).
///
/// The option list and operator come from the first content block present in
/// wire-field order (`start_content`, then `end_content`, then
/// `update_votes_content`) — the same first-wins rule as pinned messages — and
/// any other blocks remain in the raw envelope. `options` is capped at
/// [`MAX_POLL_OPTIONS_PER_EVENT`]. `title` is `poll_basic_info.title` when
/// present and non-empty, falling back to `start_content.title`. `template_id`
/// is `poll_basic_info.template_id` when that block is present, falling back
/// to `template_content.template_id`. The optional nested gift in
/// `poll_basic_info` is flattened to `gift_name`/`gift_diamond_count`
/// (empty/0 when absent).
///
/// `operator` is carried as evidence but is *not* wired into
/// [`LiveEvent::user`]: its role (starter, ender or vote updater) depends on
/// which content block arrived and is not confirmed, so it is not presented
/// as the event actor. All enum-shaped codes stay raw numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollEvent {
    /// Raw `message_type`; kept signed.
    pub message_type: i64,
    /// Raw `poll_id`; kept signed.
    pub poll_id: i64,
    /// Raw top-level `poll_kind` enum value.
    pub poll_kind: i32,
    /// `poll_basic_info.poll_id_str`; empty when absent.
    pub poll_id_str: String,
    /// `poll_basic_info.title`, falling back to `start_content.title`.
    pub title: String,
    /// `poll_basic_info.poll_sponsor`; empty when absent.
    pub poll_sponsor: String,
    /// `poll_basic_info.gift_id`, raw; 0 when absent.
    pub gift_id: i64,
    /// Nested gift name from `poll_basic_info.gift`; empty when absent.
    pub gift_name: String,
    /// Nested gift diamond count, clamped; 0 when absent.
    pub gift_diamond_count: u64,
    /// `poll_basic_info.is_suggested_question`; false when absent.
    pub is_suggested_question: bool,
    /// `poll_basic_info.user_cnt`, clamped to unsigned.
    pub user_cnt: u64,
    /// `poll_basic_info.suggested_question_key`; empty when absent.
    pub suggested_question_key: String,
    /// Raw `poll_basic_info.poll_duration`; unit unconfirmed.
    pub poll_duration: i64,
    /// Raw `poll_basic_info.time_remain`; unit unconfirmed.
    pub time_remain: i64,
    /// Raw `poll_basic_info.poll_index`; kept signed.
    pub poll_index: i64,
    /// `poll_basic_info.template_id`, falling back to
    /// `template_content.template_id`; raw.
    pub template_id: i64,
    /// `template_content.template_id_str`; empty when absent.
    pub template_id_str: String,
    /// Raw `template_content.status` enum value.
    pub template_status: i32,
    /// Raw `template_content.poll_kind` enum value.
    pub template_poll_kind: i32,
    /// Raw `template_content.appeal_status` enum value.
    pub template_appeal_status: i32,
    /// `template_content.violation_id_str`; empty when absent.
    pub violation_id_str: String,
    /// `start_content.start_time` in server-defined units; 0 when absent.
    pub start_time: i64,
    /// `start_content.end_time` in server-defined units; 0 when absent.
    pub end_time: i64,
    /// Raw `end_content.end_type` enum value; 0 when absent.
    pub end_type: i32,
    /// Operator of the selected content block, when one was sent. Evidence
    /// only — see the struct docs for why this is not `LiveEvent::user()`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator: Option<EventUser>,
    /// The selected block's `option_list`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<PollOption>,
}

/// A room verification notice (`WebcastRoomVerifyMessage`).
///
/// `action` and `notice_type` stay raw numbers. There is no nested `User`
/// message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomVerifyEvent {
    /// Raw `action`; meaning unconfirmed.
    pub action: i32,
    pub content: String,
    /// Raw `notice_type`; kept signed.
    pub notice_type: i64,
    pub close_room: bool,
}

/// One gift pick in a [`ViewerPicksUpdateEvent`], normalised from
/// `GiftPickWithScore`. The nested `GiftPick.extra` block (game-tricks /
/// game-interaction detail) is not modelled and remains in the raw envelope;
/// when the pick block itself is absent its fields fall back to empty/0 while
/// `score` is still carried.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewerGiftPick {
    /// `gift_pick.gift_id`, raw; 0 when the pick block is absent.
    pub gift_id: i64,
    /// `gift_pick.customized_desc`; empty when absent.
    pub customized_desc: String,
    /// First usable URL from `gift_pick.gift_icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_icon_url: Option<String>,
    /// `gift_pick.gift_price`, clamped to unsigned.
    pub gift_price: u64,
    /// `gift_pick.gift_pick_id`, raw; 0 when absent.
    pub gift_pick_id: i64,
    /// `gift_pick.gift_pick_id_str`; empty when absent.
    pub gift_pick_id_str: String,
    pub is_priority_request: bool,
    /// Raw `gift_pick.desc_source`; meaning unconfirmed.
    pub desc_source: i32,
    /// `score`, clamped to unsigned.
    pub score: u64,
}

/// A viewer-picks update (`WebcastViewerPicksUpdateMessage`).
///
/// The scalar fields of `info` are flattened (0/false/empty when the block is
/// absent); `update_type`, `status`, `display_mode` and `scene` stay raw
/// numbers. `gift_picks` is capped at [`MAX_VIEWER_PICKS_PER_EVENT`]. The
/// `anchor_param` and `extra` (profile/game detail) blocks are not modelled
/// and remain in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewerPicksUpdateEvent {
    /// Raw `update_type`; meaning unconfirmed.
    pub update_type: i32,
    /// `info.viewer_picks_id`, raw; 0 when absent.
    pub viewer_picks_id: i64,
    /// `info.viewer_picks_id_str`; empty when absent.
    pub viewer_picks_id_str: String,
    /// Raw `info.status`; meaning unconfirmed.
    pub status: i32,
    /// Raw `info.round_duration_sec`; unit is as named on the wire.
    pub round_duration_sec: i64,
    /// Raw `info.start_time_ms` in server-defined units.
    pub start_time_ms: i64,
    /// Raw `info.end_time_ms` in server-defined units.
    pub end_time_ms: i64,
    pub has_duration: bool,
    pub has_score: bool,
    pub enable_auto_restart: bool,
    pub started_from_auto_restart: bool,
    pub started_from_auto_start: bool,
    /// Raw `info.display_mode`; meaning unconfirmed.
    pub display_mode: i32,
    /// Raw `info.scene`; meaning unconfirmed.
    pub scene: i32,
    /// First usable URL from `info.header_image.image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_image_url: Option<String>,
    /// `info.header_image.schema_url`, verbatim; empty when absent.
    pub header_schema_url: String,
    /// `info.gift_pick_list`, capped at [`MAX_VIEWER_PICKS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gift_picks: Vec<ViewerGiftPick>,
}

/// One per-user fan-ticket row of a [`LinkMicFanTicketEvent`], normalised
/// from `UserFanTicket` with its `countdown_info` and `play_info` blocks
/// flattened (0 when a block is absent). There is no nested `User` message:
/// `user_id` is a bare scalar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicFanTicketUser {
    /// Raw `user_id`; kept signed.
    pub user_id: i64,
    /// `fan_ticket`, clamped to unsigned.
    pub fan_ticket: u64,
    /// `match_total_score`, clamped to unsigned.
    pub match_total_score: u64,
    /// Raw `match_rank`; kept as the wire value.
    pub match_rank: i32,
    /// `countdown_info.countdown_id`, raw; 0 when absent.
    pub countdown_id: i64,
    /// `countdown_info.score`, clamped to unsigned.
    pub countdown_score: u64,
    /// `countdown_info.target_score`, clamped to unsigned.
    pub countdown_target_score: u64,
    /// Raw `countdown_info.completion_progress_percent`; 0 when absent.
    pub countdown_completion_progress_percent: i32,
    /// `play_info.play_id`, raw; 0 when absent.
    pub play_id: i64,
    /// Raw `play_info.play_scene` enum value.
    pub play_scene: i32,
    /// `play_info.score`, clamped to unsigned.
    pub play_score: u64,
    /// Raw `play_info.rank`; kept as the wire value.
    pub play_rank: i32,
    /// `play_info.target_score`, clamped to unsigned.
    pub play_target_score: u64,
    /// Raw `play_info.user_tag` enum value.
    pub play_user_tag: i32,
    pub icon_name: String,
    pub animation_name: String,
    pub ticket_ui_style: String,
    /// Raw `completion_progress_percent`; meaning unconfirmed beyond its
    /// wire value.
    pub completion_progress_percent: i32,
    /// Raw `top_guest_rank`; kept as the wire value.
    pub top_guest_rank: i32,
    pub ticket_ui_style_v2: String,
}

/// A link-microphone fan-ticket room notice (`WebcastLinkMicFanTicketMethod`).
///
/// The scalars of `fan_ticket_room_notice` are flattened (0/empty when the
/// block is absent) and `play_scene`/`score_type` stay raw numbers.
/// `user_fan_tickets` is capped at [`MAX_FAN_TICKET_USERS_PER_EVENT`]. There
/// is no nested `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicFanTicketEvent {
    /// `total_linkmic_fan_ticket`, clamped to unsigned.
    pub total_linkmic_fan_ticket: u64,
    /// Raw `match_id`; kept signed.
    pub match_id: i64,
    /// Raw `event_time` in server-defined units.
    pub event_time: i64,
    /// Wire `fan_ticket_icon_url` string, verbatim; empty when absent.
    pub fan_ticket_icon_url: String,
    /// Raw `play_id`; kept signed.
    pub play_id: i64,
    /// Raw `play_scene` enum value.
    pub play_scene: i32,
    /// Raw `version`; kept signed.
    pub version: i64,
    /// Raw `score_type` enum value.
    pub score_type: i32,
    /// `user_fan_ticket` rows, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_fan_tickets: Vec<LinkMicFanTicketUser>,
}

/// One gallery-progress entry of a [`GiftPanelUpdateEvent`]: a single key of
/// `gallery_data.progress` (`TitleData`), flattened.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPanelGalleryProgressEntry {
    /// Map key; kept signed.
    pub key: i64,
    /// `goal_count`, clamped to unsigned.
    pub goal_count: u64,
    /// `current_sponsor_id`, raw; kept signed.
    pub current_sponsor_id: i64,
}

/// One goal-progress entry of a [`GiftPanelUpdateEvent`]: a single key of
/// `goal_data.goal_progress` (`Progress`), flattened.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPanelGoalProgressEntry {
    /// Map key; kept signed.
    pub key: i64,
    /// `current_progress`, clamped to unsigned.
    pub current_progress: u64,
    /// `target`, clamped to unsigned.
    pub target: u64,
    /// Raw `expired_timestamp_in_ms` in server-defined units.
    pub expired_timestamp_in_ms: i64,
}

/// One flattened room-based gift of a [`GiftPanelUpdateEvent`]: one `GiftInfo`
/// from one room's entry in `room_based_gifts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPanelRoomBasedGiftEntry {
    /// Map key (room id); kept signed.
    pub room_id: i64,
    /// `GiftInfo.id`, raw; kept signed.
    pub gift_id: i64,
    /// `GiftInfo.price`, clamped to unsigned.
    pub price: u64,
}

/// A gift panel update (`WebcastGiftPanelUpdateMessage`).
///
/// This is a bounded summary, not a lossless model of the nested maps: each
/// map-derived list is sorted by its key for determinism and capped at
/// [`MAX_GIFT_PANEL_ENTRIES_PER_EVENT`] (the room-based gifts are flattened
/// to one row per gift, ordered by room key then wire order, under the same
/// total cap; when truncated the smallest room keys are retained). Anything
/// beyond the flattened scalars documented on the entry structs remains in
/// the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPanelUpdateEvent {
    /// Raw `room_id`; kept signed.
    pub room_id: i64,
    /// Raw wire `timestamp` in server-defined units.
    pub timestamp: i64,
    /// `strategy_context`, verbatim.
    pub strategy_context: String,
    /// `gallery_data.period`, raw; 0 when absent.
    pub gallery_period: i64,
    /// `gallery_data.end_time_in_ms`, raw; 0 when absent.
    pub gallery_end_time_in_ms: i64,
    /// `gallery_data.progress` entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gallery_progress: Vec<GiftPanelGalleryProgressEntry>,
    /// Raw `goal_data.status`; 0 when absent.
    pub goal_status: i32,
    /// `goal_data.goal_progress` entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goal_progress: Vec<GiftPanelGoalProgressEntry>,
    /// Flattened `room_based_gift_data` gifts, capped in total.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub room_based_gifts: Vec<GiftPanelRoomBasedGiftEntry>,
}

/// Scene-level hidden gift ids of a [`GiftDynamicRestrictionEvent`], from
/// `SceneRestriction`. Each list keeps its raw signed gift ids in wire order
/// and is capped at [`MAX_GIFT_RESTRICTION_GIDS_PER_EVENT`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftSceneRestriction {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normal_hidden_gids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub match_hidden_gids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cohost_hidden_gids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub multiguest_hidden_gids: Vec<i64>,
}

/// One receiver restriction of a [`GiftDynamicRestrictionEvent`], from
/// `ReceiverRestriction`. `hidden_gids` keeps its raw signed gift ids in wire
/// order and is capped at [`MAX_GIFT_RESTRICTION_GIDS_PER_EVENT`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftReceiverRestriction {
    /// Raw `user_id`; kept signed.
    pub user_id: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_gids: Vec<i64>,
}

/// A dynamic gift restriction (`WebcastGiftDynamicRestrictionMessage`).
///
/// When `dynamic_restriction` is absent both fields fall back to `None`/empty
/// rather than failing the event (proto3 cannot distinguish that case from an
/// explicitly empty restriction). `receivers` is capped at
/// [`MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT`]; each hidden-gid list is
/// capped at [`MAX_GIFT_RESTRICTION_GIDS_PER_EVENT`]. `user_id` is a bare
/// scalar with no nested `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftDynamicRestrictionEvent {
    /// `dynamic_restriction.scenes`; `None` when the block is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_restriction: Option<GiftSceneRestriction>,
    /// `dynamic_restriction.receivers`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub receivers: Vec<GiftReceiverRestriction>,
}

/// Bounded scalar summary of the one content block present on a
/// [`LinkLayerEvent`], when any is.
///
/// `block` is the snake_case wire field name (e.g. `"invite_content"`). At
/// most one block is summarised: when several are present the first in
/// wire-field order wins (the same first-wins rule as pinned messages and
/// polls) and the rest remain in the retained raw envelope. The
/// `primary_*` fields are the block's subject player (owner, applier,
/// invitor, permiter, operator, leaver, offliner, joiner or sender, as
/// applicable to the block); `secondary_*` is the other named player
/// (invitee, applier, operator, first leaver or receiver) when the block
/// names two. Fields a block does not carry stay 0/empty/false. RTC extra
/// info, RTC tokens and engine configs are credential-bearing and are
/// never carried here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkLayerContentSummary {
    /// Snake-case wire field name of the summarised block.
    pub block: String,
    /// Subject player `user_id`; 0 when the block names no single player.
    pub primary_user_id: i64,
    /// Subject player `room_id`; 0 when absent.
    pub primary_room_id: i64,
    /// Other named player `user_id`; 0 when the block names only one.
    pub secondary_user_id: i64,
    /// Other named player `room_id`; 0 when absent.
    pub secondary_room_id: i64,
    pub link_mic_id: String,
    pub secondary_link_mic_id: String,
    pub linker_session_id: String,
    /// Raw reason code for the block (`finish_reason`, `leave_reason` or
    /// `kickout_reason`, widened); meaning depends on `block`.
    pub reason: i64,
    /// Raw agree/reply status (`reply_status` or `agree_status`); meaning
    /// depends on `block`.
    pub reply_status: i32,
    /// Raw block type (`LinkListChangeContent.type`, join-group `type`, or
    /// the link-envelope payload `message_type`); meaning depends on `block`.
    pub content_type: i32,
    /// Raw `permit_group_type`; only meaningful for `permit_group_content`.
    pub permit_group_type: i32,
    /// `InviteContent.is_owner`; false for every other block.
    pub is_owner: bool,
    /// `CancelInviteContent.invite_seq_id`; only meaningful for that block.
    pub invite_seq_id: i64,
    /// Group channel id from the block's group user / group player.
    pub group_channel_id: i64,
    /// `LeaveJoinGroupContent.leave_source`, verbatim.
    pub leave_source: String,
    /// `BusinessContent.over_length`; only meaningful for `business_content`.
    pub over_length: i64,
    /// Whether `business_content.multi_live_content` was present.
    pub has_multi_live_content: bool,
    /// Whether `business_content.cohost_content` was present.
    pub has_cohost_content: bool,
    /// Number of spots in the block's `spot_list`; 0 when it carries none.
    pub spot_count: u64,
    /// Number of entries in the block's `content_pos`; 0 when absent.
    pub content_pos_count: u64,
    /// Total users across an `AllListUser` block's four lists
    /// (linked + applied + invited + ready); 0 when absent.
    pub list_user_count: u64,
    /// Number of channel users in a `GroupChannelAllUser` block; 0 when absent.
    pub group_user_count: u64,
}

/// A link-layer message (`WebcastLinkLayerMessage`).
///
/// This is a bounded summary, not a lossless model of the many large
/// nested content blocks: the top-level scalars are flattened, `content`
/// identifies the one block summarised (see [`LinkLayerContentSummary`]),
/// and omitted detail remains in the retained raw envelope. All
/// enum-shaped codes stay raw numbers; ids stay signed. There is no single
/// primary `User` across these blocks, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkLayerEvent {
    /// Raw `message_type` enum value (`im.LinkLayerMessageType`).
    pub message_type: i32,
    /// Raw `channel_id`; kept signed.
    pub channel_id: i64,
    /// Raw `scene` enum value (`linkmic.common.Scene`).
    pub scene: i32,
    pub source: String,
    /// Wire `centerized_idc` (sic), verbatim.
    pub centerized_idc: String,
    /// Raw `rtc_room_id`; kept signed. An identifier, never a credential.
    pub rtc_room_id: i64,
    /// Raw `version`; kept signed.
    pub version: i64,
    /// Raw `linker_mode` enum value (`linkmic.common.LinkerMode`).
    pub linker_mode: i32,
    pub wait_cross_data: bool,
    /// Summary of the first content block present, when any arrived.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<LinkLayerContentSummary>,
}

/// Bounded scalar summary of the one content block present on a
/// [`LinkMessageEvent`], when any is.
///
/// `block` is the snake_case wire field name (e.g. `"invite_content"`).
/// When several blocks are present the first in wire-field order wins and
/// the rest remain in the raw envelope. Only safe scalar fields are
/// summarised: RTC ext info (and its map), linkmic access blobs, nested
/// `User` messages and the free-form `update_info` map are never carried.
/// Fields a block does not carry stay 0/empty/false; their meaning depends
/// on `block` as documented per field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMessageContentSummary {
    /// Snake-case wire field name of the summarised block.
    pub block: String,
    pub from_user_id: i64,
    pub from_room_id: i64,
    pub to_user_id: i64,
    /// Block subject user id (owner, leaver, muted user, toast target,
    /// mic-index user, media-change anchor or random-match user).
    pub user_id: i64,
    /// Block subject room id (owner room, toast room or media-change room).
    pub room_id: i64,
    /// Raw `link_type`; meaning depends on `block`.
    pub link_type: i64,
    /// Raw `action_id` (invite/reply/cancel blocks).
    pub action_id: i64,
    /// Raw `reply_status` (reply block).
    pub reply_status: i32,
    /// Raw `cancel_type` (cancel block).
    pub cancel_type: i32,
    /// Raw `kickout_reason` (kick-out block).
    pub kickout_reason: i32,
    /// Raw `leave_reason` (leave block).
    pub leave_reason: i64,
    /// Raw `mute_status` (mute block).
    pub mute_status: i32,
    /// Raw `op` (media-change and mic-index-update blocks).
    pub op: i32,
    /// Raw `change_scene` (media-change block).
    pub change_scene: i32,
    /// Raw `mic_idx` (mic-index-update block).
    pub mic_idx: i64,
    /// Raw `linkmic_id_str` (leave and system-kick-out blocks).
    pub link_mic_id_str: String,
    /// Raw `match_id` (random-match block), verbatim.
    pub match_id: String,
    /// Raw `invite_type` (random-match block).
    pub invite_type: i64,
    /// Raw `source_type` (random-match and reply blocks).
    pub source_type: i64,
    /// Raw `group_channel_id` (random-match block).
    pub group_channel_id: i64,
    /// Raw `inner_channel_id` (random-match block).
    pub inner_channel_id: i64,
    /// Raw `play_type` (random-match block).
    pub play_type: i32,
    /// Raw `reset_point_after_leave` (update-user-setting block).
    pub reset_point_after_leave: i32,
    /// Total linked/applied/connecting or cohost users named by a
    /// list-change-shaped block; 0 for blocks that carry no list.
    pub linked_user_count: u64,
    /// Best-effort string form of the user-toast `display_text`.
    pub display_text: String,
    /// `LinkmicUserToastContent.leaved_user_id`; 0 for other blocks.
    pub leaved_user_id: i64,
    /// `LinkerInviteContent.sec_from_user_id`, verbatim.
    pub sec_from_user_id: String,
    /// Raw `vendor` (invite block).
    pub vendor: i32,
    /// Raw `required_mic_idx` (invite block).
    pub required_mic_idx: i64,
    /// Raw `anchor_multi_live_enum` (invite/reply/enter blocks).
    pub anchor_multi_live_enum: i32,
}

/// A linker message (`WebcastLinkMessage`).
///
/// Bounded summary only: see [`LinkMessageContentSummary`] for the content
/// block identification and what is deliberately not carried. All
/// enum-shaped codes stay raw numbers and ids stay signed. Even blocks
/// naming a `User` are summarised as scalars here, so [`LiveEvent::user`]
/// is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMessageEvent {
    /// Raw `message_type`; meaning unconfirmed beyond its wire value.
    pub message_type: i32,
    /// Raw `linker_id`; kept signed.
    pub linker_id: i64,
    /// Raw `scene`; meaning unconfirmed beyond its wire value.
    pub scene: i32,
    /// `extra` (field 200), verbatim.
    pub extra: String,
    /// Raw `expire_timestamp` in server-defined units.
    pub expire_timestamp: i64,
    /// `transfer_extra` (field 202), verbatim.
    pub transfer_extra: String,
    /// Raw `version`; kept signed.
    pub version: i64,
    /// Summary of the first content block present, when any arrived.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<LinkMessageContentSummary>,
}

/// One biz spot of a [`LinkMicLayoutStateEvent`], normalised from
/// `BizSpotInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicLayoutSpot {
    /// Raw `spot_id`.
    pub spot_id: i32,
    /// `pos_identity.type` enum value; 0 when absent.
    pub pos_identity_type: i32,
    /// `pos_identity.value`, verbatim; empty when absent. An identifier
    /// (RTC/live user or stream id), never a credential.
    pub pos_identity_value: String,
    /// Whether a multi-guest biz spot extra block was present.
    pub has_multi_guest_biz_spot_extra: bool,
    /// Whether a co-host biz spot extra block was present.
    pub has_co_host_biz_spot_extra: bool,
    /// Whether the multi-guest sound-ware effect extra was present.
    pub has_sound_ware_effect_extra: bool,
    /// `sound_ware_effect_extra.static_image_name`; empty when absent.
    pub sound_ware_static_image_name: String,
    /// `sound_ware_effect_extra.dynamic_image_name`; empty when absent.
    pub sound_ware_dynamic_image_name: String,
    /// `sound_ware_effect_extra.user_right_id`; 0 when absent.
    pub sound_ware_user_right_id: i64,
    /// `sound_ware_effect_extra.right_id`; 0 when absent.
    pub sound_ware_right_id: i64,
    /// Whether the (empty) just-dance spot extra block was present.
    pub has_just_dance_extra: bool,
}

/// A link-microphone layout state (`WebcastLinkMicLayoutStateMessage`).
///
/// `scene` stays raw. `spot_count` is the total spots on the wire before
/// capping; `spots` is capped at [`MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT`]
/// in wire order. There is no primary `User`, so [`LiveEvent::user`] is
/// `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicLayoutStateEvent {
    /// Raw `channel_id`; kept signed.
    pub channel_id: i64,
    /// Raw `scene`; meaning unconfirmed beyond its wire value.
    pub scene: i32,
    /// Raw `version`; kept signed.
    pub version: i64,
    /// Whether `biz_layout_state.multi_guest_biz_layout_extra` was present.
    pub has_multi_guest_biz_layout_extra: bool,
    /// Whether `biz_layout_state.co_host_biz_layout_extra` was present.
    pub has_co_host_biz_layout_extra: bool,
    /// `just_dance_layout_extra.just_dance_song_title`; empty when absent.
    pub just_dance_song_title: String,
    /// Total biz spots on the wire, before the cap is applied to `spots`.
    pub spot_count: u64,
    /// `biz_spot_list`, capped at [`MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<LinkMicLayoutSpot>,
}

/// Flattened battle settings (`battle.BattleSetting`), shared by the
/// armies, battle and punish-finish events. The nested gift-mode detail
/// is flattened to its ids/labels; the rest of the setting block remains
/// in the retained raw envelope. All codes stay raw numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleSettingSummary {
    pub battle_id: i64,
    pub channel_id: i64,
    /// Raw `start_time_ms` in server-defined units.
    pub start_time_ms: i64,
    /// Raw `end_time_ms` in server-defined units.
    pub end_time_ms: i64,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i32,
    /// Raw `extra_duration_second`; unit is as named on the wire.
    pub extra_duration_second: i64,
    /// Raw `status` enum value.
    pub status: i32,
    /// Raw `invite_type` enum value.
    pub invite_type: i32,
    /// Raw `battle_type` enum value.
    pub battle_type: i32,
    /// Raw `scene` enum value.
    pub scene: i32,
    /// Raw `source_type`; kept signed.
    pub source_type: i64,
    /// Raw `ice_showdown_setting` enum value.
    pub ice_showdown_setting: i32,
    /// Raw `gameplay_option` enum value.
    pub gameplay_option: i32,
    /// `gift_mode_meta.gift_id`; 0 when absent.
    pub gift_mode_gift_id: i64,
    /// `gift_mode_meta.gift_name_key`; empty when absent.
    pub gift_mode_gift_name_key: String,
    /// First usable URL from `gift_mode_meta.gift_icon_image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_mode_gift_icon_url: Option<String>,
}

/// One contributor row inside a [`BattleArmyEntry`], normalised from
/// `BattleUserArmy`. Counts are clamped to unsigned via the shared
/// `count()` rule; ids stay raw signed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleArmyUser {
    pub user_id: i64,
    pub user_id_str: String,
    pub nickname: String,
    /// `score`, clamped to unsigned.
    pub score: u64,
    /// `diamond_score`, clamped to unsigned.
    pub diamond_score: u64,
    /// `enigma_score`, clamped to unsigned.
    pub enigma_score: u64,
    pub is_enigma: bool,
    /// First usable URL from `avatar_thumb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

/// One anchor's army (`battle.BattleUserArmies`): either a value of the
/// armies map or a `UserArmiesWrapper` value, keyed by `key` either way.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleArmyEntry {
    /// Map key / wrapper key (anchor id); kept signed.
    pub key: i64,
    /// `hostscore`, clamped to unsigned.
    pub hostscore: u64,
    pub anchor_id_str: String,
    /// `host_enigma_score`, clamped to unsigned.
    pub host_enigma_score: u64,
    /// `host_enigma_uv`, clamped to unsigned.
    pub host_enigma_uv: u64,
    /// Total army users on the wire, before the cap is applied to `users`.
    pub user_count: u64,
    /// `user_armies`, capped at [`MAX_BATTLE_USERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<BattleArmyUser>,
}

/// One team member row of a battle team summary, normalised from
/// `live.match.BattleTeamUser`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleTeamUserSummary {
    pub user_id: i64,
    pub user_id_str: String,
    /// `score`, clamped to unsigned.
    pub score: u64,
    /// `enigma_score`, clamped to unsigned.
    pub enigma_score: u64,
}

/// One team's armies (`live.match.BattleTeamUserArmies`), bounded: the
/// per-team visible-rank map is not carried and remains in the raw
/// envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleTeamArmySummary {
    pub team_id: i64,
    /// `team_total_score`, clamped to unsigned.
    pub team_total_score: u64,
    /// Raw `host_rank`; kept signed.
    pub host_rank: i64,
    /// `team_total_enigma_score`, clamped to unsigned.
    pub team_total_enigma_score: u64,
    /// `team_total_enigma_uv`, clamped to unsigned.
    pub team_total_enigma_uv: u64,
    /// Total team users on the wire, before capping `team_users`.
    pub team_user_count: u64,
    /// `team_user`, capped at [`MAX_BATTLE_USERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_users: Vec<BattleTeamUserSummary>,
    /// `user_armies.hostscore`, clamped; 0 when the block is absent.
    pub army_hostscore: u64,
    /// `user_armies.anchor_id_str`; empty when absent.
    pub army_anchor_id_str: String,
    /// `user_armies.host_enigma_score`, clamped; 0 when absent.
    pub army_host_enigma_score: u64,
    /// `user_armies.host_enigma_uv`, clamped; 0 when absent.
    pub army_host_enigma_uv: u64,
    /// Total nested army users on the wire, before capping `army_users`.
    pub army_user_count: u64,
    /// `user_armies.user_armies`, capped at [`MAX_BATTLE_USERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub army_users: Vec<BattleArmyUser>,
}

/// Link-microphone battle armies (`WebcastLinkMicArmies`): a score/army
/// update for a battle, with the trigger that caused it.
///
/// Bounded summary only: `armies` (sorted by key) and `team_armies` are
/// capped at [`MAX_BATTLE_ENTRIES_PER_EVENT`], each nested user list at
/// [`MAX_BATTLE_USERS_PER_EVENT`]. The fuzzy-display, effect-info and
/// enigma detail blocks are not modelled and remain in the raw envelope.
/// No primary `User` is presented, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicArmiesEvent {
    pub battle_id: i64,
    /// Raw `channel_id`; kept signed.
    pub channel_id: i64,
    /// Raw `send_gift_success_time` in server-defined units.
    pub send_gift_success_time: i64,
    /// Raw `update_battle_score_time` in server-defined units.
    pub update_battle_score_time: i64,
    /// Raw `trigger_reason` enum value.
    pub trigger_reason: i32,
    /// Raw `from_user_id`; kept signed.
    pub from_user_id: i64,
    /// Raw `gift_id`; kept signed.
    pub gift_id: i64,
    /// `gift_count`, clamped to unsigned.
    pub gift_count: u64,
    /// `total_diamond_count`, clamped to unsigned.
    pub total_diamond_count: u64,
    /// `repeat_count`, clamped to unsigned.
    pub repeat_count: u64,
    pub trigger_critical_strike: bool,
    pub has_team_match_mvp_sfx: bool,
    pub log_id: String,
    /// First usable URL from `gift_icon_image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_icon_image_url: Option<String>,
    /// `battle_settings`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_settings: Option<BattleSettingSummary>,
    /// `armies` map entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub armies: Vec<BattleArmyEntry>,
    /// `team_armies`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_armies: Vec<BattleTeamArmySummary>,
}

/// One side's result in a [`LinkMicBattleEvent`], from the `battle_result`
/// map (`battle.BattleResult`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleResultSummary {
    /// Map key; kept signed.
    pub key: i64,
    pub user_id: i64,
    /// Raw `result` enum value.
    pub result: i32,
    /// `score`, clamped to unsigned.
    pub score: u64,
    /// `diamond_score`, clamped to unsigned.
    pub diamond_score: u64,
    /// `enigma_score`, clamped to unsigned.
    pub enigma_score: u64,
    /// `enigma_uv`, clamped to unsigned.
    pub enigma_uv: u64,
}

/// One anchor info row of a [`LinkMicBattleEvent`], from
/// `battle.BattleUserInfoWrapper`. The rival tags are not modelled; only
/// their count is carried.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleAnchorSummary {
    /// Wrapper key; kept signed.
    pub key: i64,
    /// `value.user.user_id`; 0 when the user block is absent.
    pub user_id: i64,
    /// `value.user.nick_name`; empty when absent.
    pub nick_name: String,
    /// `value.user.display_id`; empty when absent.
    pub display_id: String,
    /// `value.user.room_id`; 0 when absent.
    pub room_id: i64,
    /// Raw `value.user.invitation_role`; 0 when absent.
    pub invitation_role: i32,
    /// First usable URL from `value.user.avatar_thumb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// Number of rival tags on the wire (the tags themselves are omitted).
    pub tag_count: u64,
}

/// One supported-action row of a [`LinkMicBattleEvent`], from
/// `battle.SupportedActionsWrapper`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleSupportedAction {
    /// Wrapper key; kept signed.
    pub key: i64,
    /// Wire `value`, renamed to its meaning.
    pub supported: bool,
}

/// One combo row of a [`LinkMicBattleEvent`], from the `battle_combo_v2`
/// map (`live.match.BattleComboInfo`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleComboSummary {
    /// Map key; kept signed.
    pub key: i64,
    pub user_id: i64,
    pub user_id_str: String,
    /// Raw `combo_status`; kept signed.
    pub combo_status: i64,
    /// `combo_count`, clamped to unsigned.
    pub combo_count: u64,
    pub combo_count_str: String,
    /// Raw `combo_type` enum value.
    pub combo_type: i32,
    /// `combo_icon_url`, verbatim.
    pub combo_icon_url: String,
}

/// One team's members in a [`LinkMicBattleEvent`], from `TeamUsersInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleTeamMemberSummary {
    pub team_id: i64,
    /// Total member ids on the wire, before capping `user_ids`.
    pub user_count: u64,
    /// `user_id` list, capped at [`MAX_BATTLE_USERS_PER_EVENT`]; raw signed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_ids: Vec<i64>,
}

/// One invitee gift-permission row of a [`LinkMicBattleEvent`], from
/// `BattleInviteeGiftPermission`. Note the wire permission type is a plain
/// `int32` here, unlike the top-level enum on the battle event.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleInviteePermissionSummary {
    pub user_id: i64,
    /// Raw `gift_permission_type`; kept as the wire value.
    pub gift_permission_type: i32,
}

/// One team's result in a [`LinkMicBattleEvent`], from
/// `live.match.BattleTeamResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleTeamResultSummary {
    pub team_id: i64,
    /// Raw `result`; kept as the wire value.
    pub result: i32,
    /// `total_score`, clamped to unsigned.
    pub total_score: u64,
    /// `total_enigma_score`, clamped to unsigned.
    pub total_enigma_score: u64,
    /// `total_enigma_uv`, clamped to unsigned.
    pub total_enigma_uv: u64,
    /// Total team users on the wire, before capping `team_users`.
    pub user_count: u64,
    /// `team_user`, capped at [`MAX_BATTLE_USERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_users: Vec<BattleTeamUserSummary>,
}

/// A link-microphone battle (`WebcastLinkMicBattle`): battle lifecycle
/// actions (invite/open/finish/...) with army and result summaries.
///
/// Bounded summary only — the battle schema is large, so the league maps,
/// AB-test settings, punish/theme/layout detail, gift-permission detail
/// beyond the flattened rows, and the `tracking_extra` map are not
/// modelled and remain in the raw envelope. Every top-level list is
/// capped at [`MAX_BATTLE_ENTRIES_PER_EVENT`] (map-derived lists sorted
/// by key first); nested user lists at [`MAX_BATTLE_USERS_PER_EVENT`].
/// `action` stays a raw number: no battle state machine is invented.
/// [`LiveEvent::user`] is `None` — a battle concerns several users.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicBattleEvent {
    pub battle_id: i64,
    /// Raw `action` enum value (`im.LinkMicBattle_BattleAction`).
    pub action: i32,
    /// Raw top-level `invitee_gift_permission_type` enum value.
    pub invitee_gift_permission_type: i32,
    pub bubble_text: String,
    /// Raw `action_by_user_id`; kept signed.
    pub action_by_user_id: i64,
    /// `battle_settings`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_settings: Option<BattleSettingSummary>,
    /// `battle_result` entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub battle_results: Vec<BattleResultSummary>,
    /// `armies` wrappers, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub armies: Vec<BattleArmyEntry>,
    /// `anchors_info` wrappers, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors_info: Vec<BattleAnchorSummary>,
    /// `supported_actions` wrappers, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_actions: Vec<BattleSupportedAction>,
    /// `battle_combo_v2` entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub battle_combos: Vec<BattleComboSummary>,
    /// `team_member` rows, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_members: Vec<BattleTeamMemberSummary>,
    /// `invitees_gift_permission_type` rows, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub invitee_permissions: Vec<BattleInviteePermissionSummary>,
    /// `team_battle_result` rows, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_results: Vec<BattleTeamResultSummary>,
    /// `team_armies` summaries, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_armies: Vec<BattleTeamArmySummary>,
}

/// A link-microphone battle item card (`WebcastLinkMicBattleItemCard`):
/// battle-card uses and notices (critical strike, smoke, potion, extra
/// time, ...).
///
/// `content_block` identifies the one card block summarised (snake-case
/// wire field name; first present in wire-field order wins, the rest
/// remain in the raw envelope). The card's own `*_card_info` detail is
/// flattened to its scalar identifiers so the many near-identical card
/// types share one bounded shape; fields a block does not carry stay
/// 0/empty/false. `msg_type` and `award_reason` stay raw numbers, and
/// [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicBattleItemCardEvent {
    pub battle_id: i64,
    /// Raw `msg_type` enum value (`im.BattleCardMsgType`).
    pub msg_type: i32,
    /// Raw `award_reason`; meaning unconfirmed beyond its wire value.
    pub award_reason: i32,
    /// Snake-case wire field name of the summarised card block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_block: Option<String>,
    /// Block `anchor_id` (use-card blocks) or `to_anchor_id`
    /// (special-effect notice); 0 when the block carries neither.
    pub card_anchor_id: i64,
    /// `card_info.to_anchor_id`; 0 when absent.
    pub card_to_anchor_id: i64,
    /// `card_info.send_user.user.user_id`; 0 when absent.
    pub card_send_user_id: i64,
    /// `card_info.send_user.user.nick_name`; empty when absent.
    pub card_send_user_nick_name: String,
    /// `card_info.card_name_key`; empty when absent.
    pub card_name_key: String,
    /// First usable URL from `card_info.card_image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_image_url: Option<String>,
    /// Raw `card_info.send_time_sec` in server-defined units.
    pub card_send_time_sec: i64,
    /// Raw `card_info.effect_last_duration`; unit unconfirmed.
    pub card_effect_last_duration: i64,
    /// Raw `card_info.effect_time_sec` in server-defined units.
    pub card_effect_time_sec: i64,
    /// Best-effort string form of the block's `display_content`.
    pub card_display_content: String,
    /// `CardObtainGuide.not_in_use`; only meaningful for `card_obtain_guide`.
    pub card_obtain_guide_not_in_use: i32,
    /// Number of `AwardCardNotice.awarded_users`; the users themselves
    /// are not carried.
    pub awarded_user_count: u64,
    /// `SpecialEffectNotice.from_user_id`; 0 for other blocks.
    pub special_from_user_id: i64,
    /// `SpecialEffectNotice.score`, clamped to unsigned.
    pub special_score: u64,
    /// Raw `effect_type` (special-effect blocks); 0 elsewhere.
    pub effect_type: i32,
    /// Number of `affected_anchor_pairs` (special-effect blocks).
    pub affected_anchor_pair_count: u64,
    /// `critical_strike_rate_low`; critical-strike/vault-glove blocks.
    pub critical_strike_rate_low: i64,
    /// `critical_strike_rate_high`; critical-strike/vault-glove blocks.
    pub critical_strike_rate_high: i64,
    /// `multiple`; critical-strike/vault-glove blocks, raw.
    pub card_multiple: i64,
    /// `multiple_other`; vault-glove block only, raw.
    pub card_multiple_other: i64,
    /// `extra_duration_sec`; extra-time block only, raw.
    pub extra_duration_sec: i64,
}

/// A link-microphone battle punish finish
/// (`WebcastLinkMicBattlePunishFinish`).
///
/// `reason` stays raw. The match-punish extra detail block is not modelled
/// and remains in the raw envelope. `op_uid` is a bare scalar with no
/// nested `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicBattlePunishFinishEvent {
    /// Raw `channel_id`; kept signed.
    pub channel_id: i64,
    /// Raw `op_uid`; kept signed.
    pub op_uid: i64,
    /// Raw `reason` enum value; 0 is the schema's `TIME_UP`.
    pub reason: i32,
    pub battle_id: i64,
    /// `battle_settings`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_settings: Option<BattleSettingSummary>,
}

/// A link-microphone battle task update
/// (`WebcastLinkmicBattleTaskMessage`, note the wire method's lowercase
/// `mic`).
///
/// `content_block` identifies the one task block summarised (snake-case
/// wire field name: `start`, `task_update`, `task_settle` or `reward`;
/// first present in wire-field order wins). The start block's nested
/// period configs are summarised by counts only; everything else beyond
/// the flattened scalars remains in the raw envelope. `task_message_type`
/// and the settle result/status stay raw numbers, and
/// [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicBattleTaskEvent {
    pub battle_id: i64,
    /// Raw `task_message_type` enum value.
    pub task_message_type: i32,
    /// Snake-case wire field name of the summarised task block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_block: Option<String>,
    /// `start.config.preview_start_time` in server-defined units.
    pub preview_start_time: i64,
    /// `start.config.preview_start_timestamp` in server-defined units.
    pub preview_start_timestamp: i64,
    /// Number of `start.config.preview_config` periods on the wire.
    pub preview_config_count: u64,
    /// Number of `start.config.gift_amount_guide` entries on the wire.
    pub gift_amount_guide_count: u64,
    /// `task_update.progress`, clamped to unsigned.
    pub progress: u64,
    /// Raw `task_update.from_user_id`; kept signed.
    pub from_user_id: i64,
    /// `task_update.prompt_key`, falling back to the reward prompt's
    /// `prompt_key`; empty when neither block was sent.
    pub prompt_key: String,
    /// `task_update.log_id`; empty when absent.
    pub log_id: String,
    /// Raw `task_settle.result` enum value; 0 elsewhere.
    pub result: i32,
    /// Raw `task_settle.reward_start_time` in server-defined units.
    pub reward_start_time: i64,
    /// Raw `task_settle.reward_start_timestamp` in server-defined units.
    pub reward_start_timestamp: i64,
    /// Raw `reward.status` enum value; 0 elsewhere.
    pub reward_status: i32,
}

/// Bounded scalar summary of a layout block on a [`LinkStateEvent`]
/// (`linkmic.common.LayoutState`). The social-game layout detail blocks are
/// not modelled and remain in the retained raw envelope. Fields a block does
/// not carry stay 0/empty/false; the `has_*` flags record block presence.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStateLayoutSummary {
    pub layout_id: String,
    pub layout_key: String,
    /// Whether `multi_guest_layout_extra` was present.
    pub has_multi_guest_layout_extra: bool,
    /// Raw `multi_guest_layout_extra.origin_layout_style` enum value.
    pub multi_guest_origin_layout_style: i32,
    /// Raw `multi_guest_layout_extra.current_layout_style` enum value.
    pub multi_guest_current_layout_style: i32,
    /// Raw `multi_guest_layout_extra.origin_max_position`.
    pub multi_guest_origin_max_position: i32,
    /// Raw `multi_guest_layout_extra.current_max_position`.
    pub multi_guest_current_max_position: i32,
    /// Raw `multi_guest_layout_extra.enlarge_status` enum value.
    pub multi_guest_enlarge_status: i32,
    /// Raw `multi_guest_layout_extra.current_panel_layout_type`.
    pub multi_guest_current_panel_layout_type: i32,
    /// Whether `cohost_layout_extra` was present.
    pub has_cohost_layout_extra: bool,
    /// Raw `cohost_layout_extra.is_zoom_layout`.
    pub cohost_is_zoom_layout: i32,
    /// Raw `cohost_layout_extra.offset_y`.
    pub cohost_offset_y: i32,
    /// Raw `cohost_layout_extra.scene`.
    pub cohost_scene: i32,
    /// `cohost_layout_extra.local_layout_only`; false when absent.
    pub cohost_local_layout_only: bool,
    /// Raw `cohost_layout_extra.is_enlarge_mode`.
    pub cohost_is_enlarge_mode: i32,
    /// `cohost_layout_extra.disable_match_component`; false when absent.
    pub cohost_disable_match_component: bool,
    /// Raw `cohost_layout_extra.rematch_spot_id`.
    pub cohost_rematch_spot_id: i32,
}

/// One user state of a [`LinkStateEvent`], normalised from
/// `linkmic.common.LinkUserState`. The subject is a bare `Player` (user/room
/// ids), not a `User` message, so no [`EventUser`] is fabricated. All
/// enum-shaped codes stay raw numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStateUserState {
    /// `user.user_id` from the nested player; 0 when absent.
    pub user_id: i64,
    /// `user.room_id` from the nested player; 0 when absent.
    pub room_id: i64,
    /// Wire `linkmic_id`, verbatim.
    pub link_mic_id: String,
    /// `pos.type`; 0 when the position block is absent.
    pub pos_type: i32,
    /// `pos.link.position`; 0 when absent.
    pub pos_position: i32,
    /// `pos.link.opt`; 0 when absent.
    pub pos_opt: i32,
    /// Raw `linked_time_nano` in server-defined units.
    pub linked_time_nano: i64,
    /// Raw `online_user_state` enum value.
    pub online_user_state: i32,
    /// Raw `audio_muted` (`MediaState`) enum value.
    pub audio_muted: i32,
    /// Raw `video_muted` (`MediaState`) enum value.
    pub video_muted: i32,
    /// Raw `rtc_connection` enum value.
    pub rtc_connection: i32,
    /// Raw `network_state` enum value.
    pub network_state: i32,
    /// `avatar.avatar_id`; 0 when the avatar block is absent.
    pub avatar_id: i64,
    pub linker_session_id: String,
}

/// A position identity (`linkmic.common.PosIdentity`), as carried in a
/// [`LinkStateEvent`]'s `ui_pos` list. `value` is an identifier, never a
/// credential.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStatePosIdentity {
    /// Raw `type` (`PosIdentityType`) enum value.
    pub identity_type: i32,
    pub value: String,
}

/// One spot of a [`LinkStateEvent`], normalised from
/// `linkmic.common.SpotInfo`. The spot-extra detail beyond the flattened
/// scalars remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStateSpot {
    pub spot_id: i32,
    /// `pos_identity.type` enum value; 0 when absent.
    pub pos_identity_type: i32,
    /// `pos_identity.value`, verbatim; empty when absent.
    pub pos_identity_value: String,
    /// Whether `multi_guest_spot_extra` was present.
    pub has_multi_guest_spot_extra: bool,
    /// `multi_guest_spot_extra.is_enlarged`; false when absent.
    pub multi_guest_is_enlarged: bool,
    /// Raw `multi_guest_spot_extra.spot_rank`; 0 when absent.
    pub multi_guest_spot_rank: i32,
    /// Raw `multi_guest_spot_extra.content_position_type`; 0 when absent.
    pub multi_guest_content_position_type: i32,
    /// Whether `cohost_spot_extra` was present.
    pub has_cohost_spot_extra: bool,
    /// `cohost_spot_extra.is_enlarged`; false when absent.
    pub cohost_is_enlarged: bool,
    /// Raw `cohost_spot_extra.content_type`; 0 when absent.
    pub cohost_content_type: i32,
    /// Raw `cohost_spot_extra.pre_enlarge_spot_id`; 0 when absent.
    pub cohost_pre_enlarge_spot_id: i32,
}

/// A link-state update (`WebcastLinkStateMessage`): channel layout, user
/// states, UI positions, spots and audio-mute channels for a linked room.
///
/// Bounded summary only: `user_states`, `ui_positions` and `spots` are each
/// capped (at [`MAX_LINK_STATE_USER_STATES_PER_EVENT`],
/// [`MAX_LINK_STATE_UI_POSITIONS_PER_EVENT`] and
/// [`MAX_LINK_STATE_SPOTS_PER_EVENT`], with wire-total counts beside them)
/// and `audio_muted_remote_channels` at
/// [`MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT`]. All enum-shaped codes
/// (`scene`, `state_type`, `linker_mode`, plus the per-user codes) stay raw
/// numbers; no link state machine is invented. There is no single primary
/// `User` — the per-user rows carry bare player ids — so
/// [`LiveEvent::user`] is `None`. RTC connection detail beyond the raw enum
/// codes is never a credential and is not carried.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStateEvent {
    /// Raw `channel_id`; kept signed.
    pub channel_id: i64,
    /// Raw `scene` enum value (`linkmic.common.Scene`).
    pub scene: i32,
    /// Raw `version`; kept signed.
    pub version: i64,
    /// Raw `need_ack`; kept as the wire value.
    pub need_ack: i32,
    /// Raw `client_send_time` in server-defined units.
    pub client_send_time: i64,
    /// Raw `state_type` enum value (`linkmic.common.StateType`).
    pub state_type: i32,
    /// Raw `linker_mode` enum value (`linkmic.common.LinkerMode`).
    pub linker_mode: i32,
    /// `wallpaper_url`, verbatim; never fetched or validated.
    pub wallpaper_url: String,
    /// `background.sticker_id`; empty when the background block is absent.
    pub background_sticker_id: String,
    /// Whether a `background` block was present.
    pub has_background: bool,
    /// `layout`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<LinkStateLayoutSummary>,
    /// Total user states on the wire, before capping `user_states`.
    pub user_state_count: u64,
    /// `user_states`, capped at [`MAX_LINK_STATE_USER_STATES_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_states: Vec<LinkStateUserState>,
    /// `ui_pos`, capped at [`MAX_LINK_STATE_UI_POSITIONS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ui_positions: Vec<LinkStatePosIdentity>,
    /// Total spots on the wire, before capping `spots`.
    pub spot_count: u64,
    /// `spot_list`, capped at [`MAX_LINK_STATE_SPOTS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<LinkStateSpot>,
    /// `audio_muted_remote_channels`, capped at
    /// [`MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT`]; raw signed values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_muted_remote_channels: Vec<i64>,
}

/// An access-control (captcha) challenge (`WebcastAccessControlMessage`).
///
/// Only the presence of the challenge and its safe scalar metadata are
/// carried. `captcha_record_id` is deliberately omitted: it is a verification
/// identifier, and nothing here solves or exposes the verification material
/// itself, which remains in the retained raw envelope. There is no nested
/// `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessControlEvent {
    /// Whether a `captcha` block was present.
    pub has_captcha: bool,
    /// `captcha.room_id`; 0 when absent.
    pub captcha_room_id: i64,
    /// `captcha.verify_duration_in_sec`; 0 when absent.
    pub verify_duration_in_sec: i64,
}

/// One card of a [`BoostCardEvent`], normalised from `BoostCard`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoostCardSummary {
    /// Wire `m_card_id`, renamed to its meaning; kept signed.
    pub card_id: i64,
    /// Raw `task_source`; meaning unconfirmed beyond its wire value.
    pub task_source: i32,
    /// Raw `task_id`; kept signed.
    pub task_id: i64,
}

/// A boost-card update (`WebcastBoostCardMessage`).
///
/// `cards` is capped at [`MAX_BOOST_CARDS_PER_EVENT`]; `card_count` is the
/// wire total before capping. There is no primary `User`, so
/// [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoostCardEvent {
    /// Total cards on the wire, before capping `cards`.
    pub card_count: u64,
    /// `cards`, capped at [`MAX_BOOST_CARDS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<BoostCardSummary>,
}

/// A bottom-display notice (`WebcastBottomMessage`).
///
/// `content` is a plain wire string (not a `common.Text` block). All
/// enum-shaped codes stay raw numbers. `violation_user_id` is a bare scalar
/// with no nested `User` message, so [`LiveEvent::user`] is `None`. The
/// `punish_info` detail block is not modelled (same rule as control events)
/// and remains in the retained raw envelope; only its presence is carried.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BottomEvent {
    pub content: String,
    /// Raw `show_type` enum value.
    pub show_type: i32,
    /// Raw `text_type` enum value.
    pub text_type: i32,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    /// Raw `biz_type` enum value.
    pub biz_type: i32,
    /// Raw `violation_user_id`; kept signed.
    pub violation_user_id: i64,
    /// Raw `style`; meaning unconfirmed beyond its wire value.
    pub style: i32,
    /// `detail_url`, verbatim; never fetched or validated.
    pub detail_url: String,
    /// Raw `float_style`.
    pub float_style: i32,
    /// Raw `float_icon_type` enum value.
    pub float_icon_type: i32,
    /// Whether a `punish_info` block was present.
    pub has_punish_info: bool,
}

/// A capsule notice (`WebcastCapsuleMessage`).
///
/// Both text blocks are rendered only through the shared best-effort `Text`
/// helper. The `biz_params` and `public_area_message_common` detail blocks
/// are large and multi-shaped, so they are not modelled here — only the
/// presence of `biz_params` is carried — and remain in the retained raw
/// envelope. There is no primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapsuleEvent {
    /// Best-effort string form of `desc`.
    pub description: String,
    /// Best-effort string form of `button_text`.
    pub button_text: String,
    /// `schema`, verbatim; never fetched or validated.
    pub schema: String,
    /// Raw wire `type`; renamed to avoid the Rust keyword.
    pub capsule_type: i32,
    pub scene: String,
    pub sub_scene: String,
    /// Raw `style`; meaning unconfirmed beyond its wire value.
    pub style: i32,
    pub skip_fc: bool,
    pub report_action: bool,
    /// First usable URL from `icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Whether a `biz_params` block was present.
    pub has_biz_params: bool,
}

/// One caption content entry of a [`CaptionEvent`], normalised from
/// `CaptionContent` (language tag plus plain content string).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionContentSummary {
    pub lang: String,
    pub content: String,
}

/// A live caption (`WebcastCaptionMessage`).
///
/// `contents` is capped at [`MAX_CAPTION_CONTENTS_PER_EVENT`];
/// `content_count` is the wire total before capping. Timing and sequence
/// scalars stay raw. There is no primary `User`, so [`LiveEvent::user`] is
/// `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionEvent {
    /// Raw `timestamp_ms` in server-defined units.
    pub timestamp_ms: i64,
    /// Raw `duration_ms`; unit is as named on the wire.
    pub duration_ms: i64,
    /// Raw `sentence_id`; kept signed.
    pub sentence_id: i64,
    /// Raw `sequence_id`; kept signed.
    pub sequence_id: i64,
    pub definite: bool,
    /// Total caption contents on the wire, before capping `contents`.
    pub content_count: u64,
    /// `content`, capped at [`MAX_CAPTION_CONTENTS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contents: Vec<CaptionContentSummary>,
}

/// A game-rank notification (`WebcastGameRankNotifyMessage`).
///
/// `msg_type` stays a raw number and `notify_text` is rendered only through
/// the shared best-effort `Text` helper. There is no primary `User`, so
/// [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRankNotifyEvent {
    /// Raw `msg_type` enum value.
    pub msg_type: i32,
    /// Best-effort string form of `notify_text`.
    pub notify_text: String,
}

/// Bounded summary of a nested room-notify block
/// (`WebcastRoomNotifyMessage`), shared by the gift-broadcast,
/// hourly-rank-reward and marquee-announcement events that embed one.
///
/// `flex_setting` is capped at [`MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT`].
/// The user is carried as evidence inside the summary but is not presented
/// as the enclosing event's primary user (see each event's docs). The
/// `privilege_log_extra` block (which carries order identifiers) and the
/// `event_tracking` block (gift-sub sender/receiver ids and order times) are
/// deliberately not modelled, and the `extra` background/highlight detail
/// beyond its duration is omitted; all of it remains in the retained raw
/// envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomNotifySummary {
    /// Raw `notify_type`; kept signed.
    pub notify_type: i64,
    pub content: String,
    /// `schema`, verbatim; never fetched or validated.
    pub schema: String,
    /// Raw `notify_class`; meaning unconfirmed beyond its wire value.
    pub notify_class: i32,
    pub source: String,
    /// Raw `from_user_id`; kept signed.
    pub from_user_id: i64,
    /// Raw `to_anchor_id`; kept signed.
    pub to_anchor_id: i64,
    /// `extra.duration`; 0 when the extra block is absent.
    pub extra_duration: i64,
    /// Whether an `extra` block was present.
    pub has_extra: bool,
    /// `flex_setting`, capped at [`MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT`];
    /// raw signed values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flex_setting: Vec<i64>,
    /// The notify subject, when one was sent. Evidence only — not wired
    /// into [`LiveEvent::user`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<EventUser>,
}

/// A gift broadcast (`WebcastGiftBroadcastMessage`): a room-wide gift
/// announcement wrapping a room-notify block.
///
/// `from_user_id` is a bare scalar, so no [`EventUser`] is fabricated for it
/// and [`LiveEvent::user`] is `None` (the notify's user is carried only
/// inside the summary, as evidence).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftBroadcastEvent {
    /// Raw `from_user_id`; kept signed.
    pub from_user_id: i64,
    /// First usable URL from `left_icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_icon_url: Option<String>,
    /// `notify`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<RoomNotifySummary>,
}

/// A gift prompt (`WebcastGiftPromptMessage`): a gifting-block/warning
/// prompt shown to a viewer.
///
/// `order_id` is deliberately omitted: it is a payment-sensitive order
/// identifier, and the stable struct must never carry order or payment
/// secrets. It remains in the retained raw envelope. `block_num_days` stays
/// raw. There is no primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftPromptEvent {
    pub title: String,
    pub body: String,
    /// Raw `block_num_days`; kept as the wire value.
    pub block_num_days: i32,
    /// Raw `order_timestamp` in server-defined units (the order id itself
    /// is omitted — see the struct docs).
    pub order_timestamp: i64,
    pub in_user_gifting_addiction_expr: bool,
    /// `pop_up_schema`, verbatim; never fetched or validated.
    pub pop_up_schema: String,
}

/// A guide prompt (`WebcastGuideMessage`).
///
/// All scalars stay raw numbers/strings exactly as sent. The optional
/// `frequency_rule` block is flattened (0 when absent, with
/// `has_frequency_rule` recording its presence). There is no primary
/// `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideEvent {
    /// Raw `guide_type`; kept signed.
    pub guide_type: i64,
    /// Raw `gift_id`; kept signed.
    pub gift_id: i64,
    pub description: String,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    /// Raw `display_style`; kept signed.
    pub display_style: i64,
    pub scene: String,
    /// Whether a `frequency_rule` block was present.
    pub has_frequency_rule: bool,
    /// `frequency_rule.room_show_count`; 0 when absent.
    pub frequency_room_show_count: i64,
    /// `frequency_rule.day_show_count`; 0 when absent.
    pub frequency_day_show_count: i64,
}

/// One winner of an [`HourlyRankRewardEvent`], normalised from
/// `HourlyRankRewardInfo`. The avatar-border detail beyond its level, source
/// and icon is not modelled — in particular its `privilege_log_extra` blocks
/// (order identifiers) — and remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HourlyRankWinner {
    /// Raw `user_id`; kept signed.
    pub user_id: i64,
    /// Raw `asset_id`; kept signed.
    pub asset_id: i64,
    /// `notify`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<RoomNotifySummary>,
    /// `avatar_border.level`; 0 when absent.
    pub avatar_border_level: i64,
    /// `avatar_border.source`; empty when absent.
    pub avatar_border_source: String,
    /// First usable URL from `avatar_border.icon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_border_icon_url: Option<String>,
}

/// An hourly-rank reward (`WebcastHourlyRankRewardMessage`).
///
/// `winners` is capped at [`MAX_HOURLY_RANK_WINNERS_PER_EVENT`];
/// `winner_count` is the wire total before capping. Winners are bare ids
/// (plus nested notify evidence), so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HourlyRankRewardEvent {
    /// Total winners on the wire, before capping `winners`.
    pub winner_count: u64,
    /// `winners`, capped at [`MAX_HOURLY_RANK_WINNERS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub winners: Vec<HourlyRankWinner>,
}

/// A live-game intro (`WebcastLiveGameIntroMessage`).
///
/// Distinct from the host's [`LiveIntroEvent`]: this carries only a rendered
/// `content` text and whether rank info accompanies it. There is no primary
/// `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveGameIntroEvent {
    /// Best-effort string form of `content`.
    pub content: String,
    pub has_rank_info: bool,
}

/// One entity of a [`MarqueeAnnouncementEvent`], normalised from
/// `MessageEntity`: a wrapper whose only modelled payload is its notify
/// summary (kept as a wrapper so an entity sent without one still occupies
/// its wire position).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarqueeAnnouncementEntity {
    /// `notify`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<RoomNotifySummary>,
}

/// A marquee announcement (`WebcastMarqueeAnnouncementMessage`).
///
/// `entities` is capped at [`MAX_MARQUEE_ENTITIES_PER_EVENT`];
/// `entity_count` is the wire total before capping. There is no primary
/// `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarqueeAnnouncementEvent {
    pub message_scene: String,
    /// Total entities on the wire, before capping `entities`.
    pub entity_count: u64,
    /// `message_entity`, capped at [`MAX_MARQUEE_ENTITIES_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<MarqueeAnnouncementEntity>,
}

/// A message-detection report (`WebcastMsgDetectMessage`): the client
/// reporting which detection/trigger conditions fired, with timing scalars.
///
/// All codes stay raw numbers and the nested condition/time blocks are
/// flattened (0/false when absent, with `has_*` flags recording presence).
/// There is no primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MsgDetectEvent {
    /// Raw `d_type`; meaning unconfirmed beyond its wire value.
    pub d_type: i32,
    /// Raw `trigger_by`; meaning unconfirmed beyond its wire value.
    pub trigger_by: i32,
    /// `from_region`, verbatim.
    pub from_region: String,
    /// Whether a `t_condition` block was present.
    pub has_trigger_condition: bool,
    /// `t_condition.uplink_detect_http`; false when absent.
    pub uplink_detect_http: bool,
    /// `t_condition.uplink_detect_websocket`; false when absent.
    pub uplink_detect_websocket: bool,
    /// `t_condition.detect_p2p_msg`; false when absent.
    pub detect_p2p_msg: bool,
    /// `t_condition.detect_room_msg`; false when absent.
    pub detect_room_msg: bool,
    /// `t_condition.http_optimize`; false when absent.
    pub http_optimize: bool,
    /// Whether a `t_info` block was present.
    pub has_time_info: bool,
    /// `t_info.client_start_ms` in server-defined units; 0 when absent.
    pub client_start_ms: i64,
    /// `t_info.api_recv_time_ms` in server-defined units; 0 when absent.
    pub api_recv_time_ms: i64,
    /// `t_info.api_send_to_goim_ms` in server-defined units; 0 when absent.
    pub api_send_to_goim_ms: i64,
}

/// A system notice (`WebcastNoticeMessage`).
///
/// `notice_type` stays a raw number and every text block is rendered only
/// through the shared best-effort `Text` helper. `tips_url` is carried
/// verbatim and never fetched or validated. There is no nested `User`
/// message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeEvent {
    pub content: String,
    /// Raw `notice_type`; meaning unconfirmed beyond its wire value.
    pub notice_type: i32,
    pub style: String,
    pub scene: String,
    /// Best-effort string form of `title`.
    pub title: String,
    /// Best-effort string form of `violation_reason`.
    pub violation_reason: String,
    /// Best-effort string form of `display_text`.
    pub display_text: String,
    /// Best-effort string form of `tips_title`.
    pub tips_title: String,
    /// `tips_url`, verbatim; never fetched or validated.
    pub tips_url: String,
    /// Best-effort string form of `notice_title`.
    pub notice_title: String,
    /// Best-effort string form of `notice_content`.
    pub notice_content: String,
}

/// A partnership drops update (`WebcastPartnershipDropsUpdateMessage`).
///
/// `change_mode` stays a raw enum number. `anchor_uid` is a bare scalar
/// with no nested `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipDropsUpdateEvent {
    /// Raw `change_mode` enum value.
    pub change_mode: i32,
    pub drops_id: String,
    pub task_id: String,
    pub event_id: String,
    /// Raw `anchor_uid`; kept signed.
    pub anchor_uid: i64,
}

/// One offline game of a [`PartnershipGameOfflineEvent`], normalised from
/// `OfflineGameInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipOfflineGameSummary {
    pub task_id: String,
    /// `toast_title`, verbatim.
    pub toast_title: String,
    /// `toast_text`, verbatim.
    pub toast_text: String,
    /// Raw `task_list_len`; kept as the wire value.
    pub task_list_len: i32,
    /// Raw `offline_type` enum value.
    pub offline_type: i32,
    pub game_id: String,
    /// Raw `task_type` enum value.
    pub task_type: i32,
}

/// A partnership game-offline notice
/// (`WebcastPartnershipGameOfflineMessage`).
///
/// `games` is capped at [`MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT`] in wire
/// order; `game_count` is the wire total before capping. There is no
/// primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipGameOfflineEvent {
    /// Total offline games on the wire, before capping `games`.
    pub game_count: u64,
    /// `offline_game_list`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<PartnershipOfflineGameSummary>,
}

/// Bounded summary of a punish block (`PunishEventInfo`), shared by the
/// partnership-punish and perception events.
///
/// The `punish_id` and `punish_perception_code` internal identifiers are
/// deliberately not carried; they remain in the retained raw envelope.
/// All codes stay raw numbers and ids stay signed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PunishSummary {
    /// `punish_type`, verbatim.
    pub punish_type: String,
    /// `punish_reason`, verbatim.
    pub punish_reason: String,
    /// `show_reason`, verbatim.
    pub show_reason: String,
    /// Raw `violation_uid`; kept signed.
    pub violation_uid: i64,
    /// `violation_uid_str`, verbatim.
    pub violation_uid_str: String,
    /// Raw `punish_type_id` enum value.
    pub punish_type_id: i32,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    /// Raw `end_time` in server-defined units.
    pub end_time: i64,
}

/// A partnership punish notice (`WebcastPartnershipPunishMessage`).
///
/// This is a bounded summary only (see [`PunishSummary`]); `punish_info`
/// is `None` when the block is absent. The violation subject is a bare
/// scalar, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipPunishEvent {
    /// `punish_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub punish_info: Option<PunishSummary>,
}

/// One feedback option of a [`PerceptionDialogSummary`], normalised from
/// `PerceptionFeedbackOption`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerceptionFeedbackOptionSummary {
    /// Raw `id`; kept signed.
    pub id: i64,
    /// `content_key`, verbatim.
    pub content_key: String,
}

/// Bounded summary of a perception dialog block
/// (`PerceptionDialogInfo`).
///
/// Every text block is rendered only through the shared best-effort
/// `Text` helper. `violation_detail_url` is carried verbatim and never
/// fetched or validated. `feedback_options` is capped at
/// [`MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT`] in wire order;
/// `feedback_option_count` is the wire total before capping. The target
/// is carried as bare id scalars, not a nested `User` message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerceptionDialogSummary {
    /// Raw `icon_type` enum value.
    pub icon_type: i32,
    /// Best-effort string form of `title`.
    pub title: String,
    /// Best-effort string form of `sub_title`.
    pub sub_title: String,
    /// Best-effort string form of `advice_action_text`.
    pub advice_action_text: String,
    /// Best-effort string form of `default_action_text`.
    pub default_action_text: String,
    /// Best-effort string form of `close_action_text`.
    pub close_action_text: String,
    /// `violation_detail_url`, verbatim; never fetched or validated.
    pub violation_detail_url: String,
    /// Raw `scene`; meaning unconfirmed beyond its wire value.
    pub scene: i32,
    /// Raw `target_user_id`; kept signed.
    pub target_user_id: i64,
    /// Raw `target_room_id`; kept signed.
    pub target_room_id: i64,
    /// Raw `count_down_time`; unit is as named on the wire.
    pub count_down_time: i64,
    pub show_feedback: bool,
    /// Raw `policy_tip`; kept signed.
    pub policy_tip: i64,
    /// Raw `appeal_popup`; meaning unconfirmed beyond its wire value.
    pub appeal_popup: i32,
    /// Total feedback options on the wire, before capping.
    pub feedback_option_count: u64,
    /// `feedback_options`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feedback_options: Vec<PerceptionFeedbackOptionSummary>,
}

/// A perception message (`WebcastPerceptionMessage`): a dialog/punish
/// perception with toast and float display scalars.
///
/// Bounded summary only: `dialog` and `punish_info` are summarised (see
/// [`PerceptionDialogSummary`] and [`PunishSummary`]), all text blocks are
/// rendered only through the shared best-effort `Text` helper, and the
/// large `sheet` detail block is not modelled beyond its presence
/// (`has_sheet`) — it remains in the retained raw envelope, as does every
/// other omitted nested detail. All codes stay raw numbers. There is no
/// nested `User` message (the dialog target is a bare id scalar), so
/// [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerceptionEvent {
    /// `dialog`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<PerceptionDialogSummary>,
    /// `punish_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub punish_info: Option<PunishSummary>,
    /// Raw `end_time` in server-defined units.
    pub end_time: i32,
    pub show_violation_warning: bool,
    /// Best-effort string form of `toast`.
    pub toast: String,
    /// Raw `float_style`.
    pub float_style: i32,
    /// Best-effort string form of `float_text`.
    pub float_text: String,
    /// Raw `float_icon_type` enum value.
    pub float_icon_type: i32,
    /// Whether a `sheet` block was present. Its detail is not modelled.
    pub has_sheet: bool,
}

/// Bounded summary of a rank-entry animation block (`RankAnimationInfo`).
/// The tile texts themselves are not carried, only their count; they
/// remain in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankAnimationSummary {
    /// Raw animation `type`; renamed to avoid the Rust keyword.
    pub animation_type: i32,
    /// `background_color_string`, verbatim.
    pub background_color_string: String,
    /// Best-effort string form of `content_text`.
    pub content_text: String,
    /// Raw `duration`; unit unconfirmed.
    pub duration: i64,
    /// Number of `tile_content` texts on the wire.
    pub tile_content_count: u64,
}

/// One rank entry of a [`RankUpdateEvent`], normalised from `RankUpdate`.
///
/// This is a bounded summary: the opaque `prompt` bytes and the
/// `affiliated_info` detail are not carried (their presence is recorded
/// instead) and remain in the retained raw envelope. The class block is
/// flattened (0 when absent, with `has_class_info` recording presence).
/// All codes stay raw numbers and ids/scores stay signed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankUpdateSummary {
    /// Raw `rank_type` enum value.
    pub rank_type: i32,
    /// Raw `own_rank`; kept signed.
    pub own_rank: i64,
    /// Best-effort string form of `default_content`.
    pub default_content: String,
    pub show_entrance_animation: bool,
    /// Raw `countdown`; unit unconfirmed.
    pub countdown: i64,
    /// Raw `belong_type`; meaning unconfirmed beyond its wire value.
    pub belong_type: i32,
    /// Raw `request_first_show_type` enum value.
    pub request_first_show_type: i32,
    /// Raw `supported_version`; kept signed.
    pub supported_version: i64,
    /// Wire `owneronrank`, correctly spelled here.
    pub owner_on_rank: bool,
    /// Raw `current_score`; kept signed.
    pub current_score: i64,
    /// `list_schema`, verbatim; never fetched or validated.
    pub list_schema: String,
    /// First usable URL from `entranceicon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrance_icon_url: Option<String>,
    /// `animation_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<RankAnimationSummary>,
    /// Whether a `class_info` block was present.
    pub has_class_info: bool,
    /// `class_info.class_type` enum value; 0 when absent.
    pub class_type: i32,
    /// `class_info.star_count`; 0 when absent.
    pub class_star_count: i64,
    /// Whether an `affiliated_info` block was present. Its detail is not
    /// modelled.
    pub has_affiliated_info: bool,
    /// Whether the opaque `prompt` bytes were present. Their content is
    /// not carried.
    pub has_prompt: bool,
}

/// One rank tab, normalised from `rank.RankTabInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankTabSummary {
    /// Raw `rank_type` enum value.
    pub rank_type: i32,
    /// `title`, verbatim.
    pub title: String,
    /// Best-effort string form of `title_text`.
    pub title_text: String,
    /// Raw `list_lynx_type`; kept signed.
    pub list_lynx_type: i64,
}

/// One tab group of a [`RankUpdateEvent`], normalised from
/// `RankListTabInfo` (wire `tab_info`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankListTabSummary {
    /// Raw `supported_version`; kept signed.
    pub supported_version: i64,
    /// Total tabs on the wire, before capping `tabs`.
    pub tab_count: u64,
    /// `tabs`, capped at [`MAX_RANK_TABS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<RankTabSummary>,
}

/// One union-animation entry of a [`RankUpdateEvent`], normalised from
/// `UnionAnimationInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankUnionAnimationSummary {
    /// Raw `union_type` enum value.
    pub union_type: i32,
    /// Raw `supported_version`; kept signed.
    pub supported_version: i64,
    /// Total rank-type ids on the wire, before capping `rank_types`.
    pub rank_type_count: u64,
    /// Wire `rank_type_array`, capped at [`MAX_RANK_TYPE_IDS_PER_EVENT`];
    /// raw enum numbers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rank_types: Vec<i32>,
}

/// The valid-ranks block of a [`RankUpdateEvent`] (`ValidRanks`), when
/// sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidRanksSummary {
    pub is_effect: bool,
    /// Total rank-type ids on the wire, before capping `rank_types`.
    pub rank_type_count: u64,
    /// `rank_types`, capped at [`MAX_RANK_TYPE_IDS_PER_EVENT`]; raw enum
    /// numbers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rank_types: Vec<i32>,
}

/// A rank update (`WebcastRankUpdateMessage`).
///
/// Bounded summary only: `updates` is capped at
/// [`MAX_RANK_UPDATES_PER_EVENT`], `tabs` at [`MAX_RANK_TABS_PER_EVENT`],
/// `union_animations` at [`MAX_RANK_UNION_ANIMATIONS_PER_EVENT`] and
/// `tab_groups` at [`MAX_RANK_TAB_GROUPS_PER_EVENT`] (each with its wire
/// total beside it); large nested rank detail beyond the documented
/// summaries remains in the retained raw envelope. All enum-shaped codes
/// (`group_type`, `op_type`, plus the per-entry codes) stay raw numbers.
/// There is no primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankUpdateEvent {
    /// Raw `group_type` enum value (`data.EntranceGroupType`).
    pub group_type: i32,
    /// Raw `op_type` enum value (`im.OpType`).
    pub op_type: i32,
    /// Raw `rank_priority`; kept signed.
    pub rank_priority: i64,
    pub is_animation_loop_play: bool,
    pub animation_loop_for_off: bool,
    /// Total updates on the wire, before capping `updates`.
    pub update_count: u64,
    /// `updates`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub updates: Vec<RankUpdateSummary>,
    /// Total tabs on the wire, before capping `tabs`.
    pub tab_count: u64,
    /// `tabs`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<RankTabSummary>,
    /// Total union animations on the wire, before capping.
    pub union_animation_count: u64,
    /// `union_animation`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub union_animations: Vec<RankUnionAnimationSummary>,
    /// Total tab groups on the wire, before capping `tab_groups`.
    pub tab_group_count: u64,
    /// `tab_info`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tab_groups: Vec<RankListTabSummary>,
    /// `valid_ranks`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_ranks: Option<ValidRanksSummary>,
}

/// A room notification (`WebcastRoomNotifyMessage`) as a standalone event.
///
/// The fields mirror [`RoomNotifySummary`] (the same shape carried nested
/// by the gift-broadcast, hourly-rank-reward and marquee events), plus the
/// presence of the `event_tracking` block and its anchor id. The
/// `privilege_log_extra` block (which carries order identifiers) and the
/// rest of `event_tracking` (gift-sub sender/receiver ids and order
/// times) are deliberately not modelled, and the `extra`
/// background/highlight detail beyond its duration is omitted; all of it
/// remains in the retained raw envelope. `flex_setting` is capped at
/// [`MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT`].
///
/// The direct top-level `user` block is the notify subject and is wired
/// into [`LiveEvent::user`] when present (`None` in the nested summary
/// uses above, where enclosing events present no single primary user).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomNotifyEvent {
    /// Raw `notify_type`; kept signed.
    pub notify_type: i64,
    pub content: String,
    /// `schema`, verbatim; never fetched or validated.
    pub schema: String,
    /// Raw `notify_class`; meaning unconfirmed beyond its wire value.
    pub notify_class: i32,
    pub source: String,
    /// Raw `from_user_id`; kept signed.
    pub from_user_id: i64,
    /// Raw `to_anchor_id`; kept signed.
    pub to_anchor_id: i64,
    /// `extra.duration`; 0 when the extra block is absent.
    pub extra_duration: i64,
    /// Whether an `extra` block was present.
    pub has_extra: bool,
    /// `flex_setting`, capped; raw signed values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flex_setting: Vec<i64>,
    /// Whether an `event_tracking` block was present. Its sender,
    /// receiver and order-time detail is not modelled.
    pub has_event_tracking: bool,
    /// `event_tracking.anchor_id`; 0 when the block is absent.
    pub event_tracking_anchor_id: i64,
    /// The direct notify user, when one was sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<EventUser>,
}

/// A speaker marker (`WebcastSpeakerMessage`).
///
/// The schema carries only `common` for this method and no speaker field,
/// so this is deliberately a marker with no extra fields: nothing is
/// invented from the common block. [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeakerEvent {}

/// The goal pin card nested in a [`SubPinCardSummary`]
/// (`chatroom.api.SubGoalPinCard`), flattened. Its `desc` is that schema's
/// own text block (`SubPinCardText`), so its `content` string is carried
/// verbatim together with its raw `type` code — it is not a `common.Text`
/// and is never rendered through the `Text` helper. Counts are clamped
/// to unsigned via the shared `count()` rule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubGoalPinCardSummary {
    /// Raw `goal_id`; kept signed.
    pub goal_id: i64,
    /// Raw nested `time_to_live`; unit unconfirmed.
    pub time_to_live: i64,
    /// `desc.content`, verbatim; empty when absent.
    pub description: String,
    /// `desc.type` enum value; 0 when the desc block is absent.
    pub description_type: i32,
    /// `target`, clamped to unsigned.
    pub target: u64,
    /// `progress`, clamped to unsigned.
    pub progress: u64,
}

/// Bounded safe summary of a subscription pin card
/// (`chatroom.api.SubPinCard`).
///
/// `title`/`description` come from that schema's own `Text` blocks (not
/// `common.Text`), so their `content` strings are carried verbatim
/// together with their raw `type` codes. The `icons` list is summarised
/// by count only and the `extra_info` detail beyond its presence is not
/// modelled; both remain in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubPinCardSummary {
    /// Raw `time_to_live`; unit unconfirmed.
    pub time_to_live: i64,
    /// `title.content`, verbatim; empty when absent.
    pub title: String,
    /// `title.type` enum value; 0 when the title block is absent.
    pub title_type: i32,
    /// `desc.content`, verbatim; empty when absent.
    pub description: String,
    /// `desc.type` enum value; 0 when the desc block is absent.
    pub description_type: i32,
    /// First usable URL from `image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Raw card `type` enum value (`data.PinCardType`).
    pub card_type: i32,
    /// Raw card `id`; kept signed.
    pub card_id: i64,
    /// Raw `template_id`; kept signed.
    pub template_id: i64,
    /// `action_schema`, verbatim; never fetched or validated.
    pub action_schema: String,
    /// Raw `last_pin_timestamp` in server-defined units.
    pub last_pin_timestamp: i64,
    /// Raw `highlight_text_num`; kept signed.
    pub highlight_text_num: i64,
    /// Raw `pin_source`; meaning unconfirmed beyond its wire value.
    pub pin_source: i32,
    /// Number of `icons` on the wire; the icons themselves are not carried.
    pub icon_count: u64,
    /// Whether an `extra_info` block was present. Its detail is not
    /// modelled.
    pub has_extra_info: bool,
    /// `goal_pin_card`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_pin_card: Option<SubGoalPinCardSummary>,
}

/// A subscription pin event (`WebcastSubPinEventMessage`).
///
/// `action_type` stays a raw enum number. `operator_user_id` is a bare
/// scalar with no nested `User` message, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubPinEvent {
    /// Raw `action_type` enum value.
    pub action_type: i32,
    /// Raw `operator_user_id`; kept signed.
    pub operator_user_id: i64,
    /// `card`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<SubPinCardSummary>,
}

/// A toast display (`WebcastToastMessage`).
///
/// Durations keep their wire names and stay raw; their units are as
/// named. There is no primary `User`, so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastEvent {
    /// Raw `display_duration_millisecond`.
    pub display_duration_millisecond: i64,
    /// Raw `delay_display_duration_millisecond`.
    pub delay_display_duration_millisecond: i64,
    pub scene: String,
}

/// Bounded safe summary of a popped product (`ext.PopProduct`). The
/// `open_url` and `schema` link fields are not carried — they remain in
/// the retained raw envelope — so no tracking-bearing product link is
/// promoted into the stable struct. `image_url` is a plain wire string,
/// carried verbatim and never fetched or validated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecPopProductSummary {
    pub title: String,
    /// `price`, verbatim (a wire string, not parsed).
    pub price: String,
    /// `image_url`, verbatim; never fetched or validated.
    pub image_url: String,
    /// `product_type`, verbatim.
    pub product_type: String,
    /// Raw `product_id`; kept signed.
    pub product_id: i64,
    pub source: String,
    /// Raw `source_from`; meaning unconfirmed beyond its wire value.
    pub source_from: i32,
    /// Raw `platform`; meaning unconfirmed beyond its wire value.
    pub platform: i32,
    /// Raw `product_status`; meaning unconfirmed beyond its wire value.
    pub product_status: i32,
}

/// One hot tag of an [`OecLiveShoppingEvent`] (`ext.HotTag`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecHotTagSummary {
    pub product_id: String,
    /// `hot_count`, clamped to unsigned.
    pub hot_count: u64,
}

/// One product atmosphere tag (`ProductAtmosphereTag`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecProductAtmosphereTagSummary {
    pub product_id: String,
    pub tag_desc: String,
    /// `count`, clamped to unsigned.
    pub count: u64,
}

/// The atmosphere-tag block of an [`OecLiveShoppingEvent`]
/// (`AtmosphereTagInfo`). Each tag list is capped at
/// [`MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT`] with its wire total beside it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecAtmosphereTagSummary {
    /// Raw `tag_type`; meaning unconfirmed beyond its wire value.
    pub tag_type: i32,
    /// Total `atmosphere_tags` on the wire, before capping.
    pub atmosphere_tag_count: u64,
    /// `atmosphere_tags`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub atmosphere_tags: Vec<OecProductAtmosphereTagSummary>,
    /// Total `pin_atmosphere_tags` on the wire, before capping.
    pub pin_atmosphere_tag_count: u64,
    /// `pin_atmosphere_tags`, capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pin_atmosphere_tags: Vec<OecProductAtmosphereTagSummary>,
}

/// The live-permission block of an [`OecLiveShoppingEvent`]
/// (`LivePermissionInfo`), when sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecLivePermissionSummary {
    /// Raw `end_time` in server-defined units.
    pub end_time: i64,
    pub reason: String,
}

/// Bounded safe summary of a product snapshot (`ProductSnapShot`). The
/// add-to-cart button detail beyond its status is not modelled and
/// remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecProductSnapshotSummary {
    pub product_id: String,
    pub title: String,
    /// `cover.url`, verbatim; empty when the cover block is absent. Never
    /// fetched or validated.
    pub cover_url: String,
    /// `cover.key`, verbatim; empty when absent.
    pub cover_key: String,
    /// `cover.width`; 0 when absent.
    pub cover_width: i32,
    /// `cover.height`; 0 when absent.
    pub cover_height: i32,
    /// Raw `stock_type`; meaning unconfirmed beyond its wire value.
    pub stock_type: i32,
    /// Raw `timestamp` in server-defined units.
    pub timestamp: i64,
    /// Whether an `add_to_cart_button` block was present.
    pub has_add_to_cart_button: bool,
    /// `add_to_cart_button.status`; 0 when absent.
    pub add_to_cart_status: i32,
}

/// One flash-sale entry of an [`OecLiveShoppingEvent`]
/// (`FlashSaleAtmosphereInfo`), flattened.
///
/// The `enhancement_info` block is deliberately not modelled: it carries
/// buyer/customer detail, and it remains in the retained raw envelope.
/// The atmosphere and stock scalars stay raw wire values.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecFlashSaleAtmosphereSummary {
    pub product_id: String,
    /// Raw `activity_id`; kept signed.
    pub activity_id: i64,
    pub pinned_product: bool,
    pub live_only_channel: bool,
    /// Raw `creator_limit_type`; meaning unconfirmed beyond its wire value.
    pub creator_limit_type: i32,
    /// Whether a `flash_sale_atmosphere` block was present.
    pub has_atmosphere: bool,
    /// `flash_sale_atmosphere.status`; 0 when absent.
    pub atmosphere_status: i32,
    /// `flash_sale_atmosphere.start_time` in server-defined units.
    pub atmosphere_start_time: i64,
    /// `flash_sale_atmosphere.end_time` in server-defined units.
    pub atmosphere_end_time: i64,
    /// `flash_sale_atmosphere.preheat_time` in server-defined units.
    pub atmosphere_preheat_time: i64,
    /// `flash_sale_atmosphere.pdp_viewer_count`; raw, 0 when absent.
    pub pdp_viewer_count: i32,
    /// Whether a `flash_sale_stock` block was present.
    pub has_stock: bool,
    /// `flash_sale_stock.activity_stock_status`; 0 when absent.
    pub activity_stock_status: i32,
    /// `flash_sale_stock.activity_stock`; raw, 0 when absent.
    pub activity_stock: i32,
    /// `flash_sale_stock.activity_stock_text`, verbatim.
    pub activity_stock_text: String,
    /// `flash_sale_stock.total_stock`; raw, 0 when absent.
    pub total_stock: i32,
}

/// The billboard block of an [`OecLiveShoppingEvent`] (`BillboardInfo`),
/// when sent. The `da_info` analytics map entries are not carried (only
/// their count); they remain in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecBillboardSummary {
    /// Raw `billboard_type`; meaning unconfirmed beyond its wire value.
    pub billboard_type: i32,
    /// Total billboard ids on the wire, before capping `billboard_ids`.
    pub billboard_id_count: u64,
    /// `billboard_ids`, capped at [`MAX_OEC_BILLBOARD_IDS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub billboard_ids: Vec<String>,
    /// Raw `source_from`; meaning unconfirmed beyond its wire value.
    pub source_from: i32,
    /// `born_time_ms`, verbatim (a wire string).
    pub born_time_ms: String,
    /// Raw `billboard_version`; meaning unconfirmed beyond its wire value.
    pub billboard_version: i32,
    /// Number of `da_info` entries on the wire; entries are not carried.
    pub da_info_count: u64,
}

/// The billboard display-result block of an [`OecLiveShoppingEvent`]
/// (`BillboardDisplayResult`), when sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecBillboardDisplayResultSummary {
    /// Raw `billboard_type`; meaning unconfirmed beyond its wire value.
    pub billboard_type: i32,
    pub billboard_id: String,
    /// Raw `display_result`; meaning unconfirmed beyond its wire value.
    pub display_result: i32,
}

/// One dispersion entry of an [`OecLiveShoppingEvent`] (`DispersionInfo`),
/// with its delay parameters flattened (0 when absent).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecDispersionSummary {
    /// Raw `dispersion_path`; meaning unconfirmed beyond its wire value.
    pub dispersion_path: i32,
    /// Whether a `delay_param` block was present.
    pub has_delay_param: bool,
    /// `delay_param.min_delay_ms`; 0 when absent.
    pub min_delay_ms: i64,
    /// `delay_param.max_delay_ms`; 0 when absent.
    pub max_delay_ms: i64,
}

/// The promotion block of an [`OecLiveShoppingEvent`] (`PromotionInfo`),
/// when sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecPromotionSummary {
    pub promotion_id: String,
    pub failed_message: String,
    /// Total product ids on the wire, before capping `product_ids`.
    pub product_id_count: u64,
    /// `product_ids`, capped at
    /// [`MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub product_ids: Vec<String>,
}

/// The campaign-banner display block of an [`OecLiveShoppingEvent`]
/// (`CampaignBannerDisplay`), when sent. The `da_info` analytics map
/// entries are not carried (only their count); they remain in the
/// retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecCampaignBannerDisplaySummary {
    /// `image_url`, verbatim; never fetched or validated.
    pub image_url: String,
    /// Wire `campaign_banner_is_display`, shortened here.
    pub is_display: bool,
    /// Raw `source_from`; meaning unconfirmed beyond its wire value.
    pub source_from: i32,
    /// `born_time_ms`, verbatim (a wire string).
    pub born_time_ms: String,
    /// Raw `billboard_version`; meaning unconfirmed beyond its wire value.
    pub billboard_version: i32,
    /// Number of `da_info` entries on the wire; entries are not carried.
    pub da_info_count: u64,
}

/// Bounded safe summary of a voucher (`Voucher`). The
/// `creator_operation_unique_id` internal operation identifier is
/// deliberately not carried and remains in the retained raw envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecVoucherSummary {
    /// Raw `voucher_type_id`; kept signed.
    pub voucher_type_id: i64,
    /// Raw `task_id`; kept signed.
    pub task_id: i64,
    /// Raw `task_type`; meaning unconfirmed beyond its wire value.
    pub task_type: i32,
    /// Raw `live_voucher_type`; meaning unconfirmed beyond its wire value.
    pub live_voucher_type: i32,
    /// `voucher_max_face_value`, verbatim (a wire string).
    pub voucher_max_face_value: String,
}

/// One v2 element-actions entry of an [`OecLiveShoppingV2Summary`]: a
/// single key of the `actions` map with its version. The atom-action
/// request detail is not carried; it remains in the retained raw
/// envelope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecElementActionsSummary {
    /// Map key; kept signed.
    pub key: i64,
    /// `version`, kept signed.
    pub version: i64,
    /// Number of `atom_actions` on the wire for this key.
    pub atom_action_count: u64,
}

/// Bounded safe summary of the v2 shopping block
/// (`data.oec_msg.OecLiveShoppingMessageV2`), when sent.
///
/// This is deliberately counts-and-scalars only: the detailed commerce
/// product/voucher entries, the pop-card block beyond its scalars, the
/// popup-window block (which carries auction-winner and payment-expiry
/// detail), the auction block, the atom-action request items and the
/// msg-meta reason strings are ecommerce customer/payment-sensitive or
/// opaque detail and are not modelled; they remain in the retained raw
/// envelope. `actions` is sorted by key and capped at
/// [`MAX_OEC_V2_ACTIONS_PER_EVENT`]; `action_count` is the wire total of
/// map entries before capping.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecLiveShoppingV2Summary {
    /// Total `actions` map entries on the wire, before capping `actions`.
    pub action_count: u64,
    /// `actions` entries, sorted by key and capped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<OecElementActionsSummary>,
    /// Whether a `commerce_info` block was present.
    pub has_commerce_info: bool,
    /// Number of `commerce_info.product_info` entries; entries are not
    /// carried.
    pub commerce_product_count: u64,
    /// Number of `commerce_info.voucher_info` entries; entries are not
    /// carried.
    pub commerce_voucher_count: u64,
    /// Whether `commerce_info.pop_card_info` was present.
    pub has_pop_card_info: bool,
    /// `pop_card_info.pop_product_id`; 0 when absent.
    pub pop_product_id: i64,
    /// `pop_card_info.pop_card_type`; 0 when absent.
    pub pop_card_type: i32,
    /// `pop_card_info.pop_card_id`; 0 when absent.
    pub pop_card_id: i64,
    /// Whether `commerce_info.popup_window_info` was present. Its
    /// auction-winner/payment detail is not modelled.
    pub has_popup_window_info: bool,
    /// Whether `commerce_info.auction_info` was present. Its detail is
    /// not modelled.
    pub has_auction_info: bool,
    /// Whether a `msg_meta` block was present.
    pub has_msg_meta: bool,
    /// `msg_meta.source_operate_ms` in server-defined units; 0 when absent.
    pub source_operate_ms: i64,
    /// `msg_meta.server_send_ms` in server-defined units; 0 when absent.
    pub server_send_ms: i64,
    /// Number of `msg_meta.reasons` entries; the strings are not carried.
    pub msg_meta_reason_count: u64,
}

/// An OEC live-shopping event (`WebcastOecLiveShoppingMessage`): live
/// product/card pinning and shopping-display scalars with bounded safe
/// shopping summaries.
///
/// This is a bounded summary, not a lossless model of the ecommerce
/// schema: the trace timing block beyond its presence, the flash-sale
/// enhancement (buyer) detail, billboard/campaign analytics-map entries,
/// the voucher operation identifier, product link URLs, and the detailed
/// v2 commerce/auction/popup blocks (see [`OecLiveShoppingV2Summary`])
/// are omitted and remain in the retained raw envelope — no trace,
/// customer, payment or tracking detail is promoted into the stable
/// struct. Every carried list is capped (see the `MAX_OEC_*` constants)
/// with its wire total beside it, and map-derived lists are sorted by
/// key first. All codes stay raw numbers. There is no primary `User`,
/// so [`LiveEvent::user`] is `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OecLiveShoppingEvent {
    /// Raw `action_type`; meaning unconfirmed beyond its wire value.
    pub action_type: i32,
    /// Raw `live_product_number`; kept as the wire value.
    pub live_product_number: i32,
    /// Raw `pin_card_delay_time`; unit unconfirmed.
    pub pin_card_delay_time: i64,
    /// Raw `card_type`; meaning unconfirmed beyond its wire value.
    pub card_type: i32,
    /// Raw `anchor_pin_card_reset_type`; meaning unconfirmed beyond its
    /// wire value.
    pub anchor_pin_card_reset_type: i32,
    /// Whether a `trace_info` block was present. Its timing detail is
    /// not modelled.
    pub has_trace_info: bool,
    /// `pop_product`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop_product: Option<OecPopProductSummary>,
    /// Total hot tags on the wire, before capping `hot_tags`.
    pub hot_tag_count: u64,
    /// `hot_tags`, capped at [`MAX_OEC_HOT_TAGS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hot_tags: Vec<OecHotTagSummary>,
    /// `atmosphere_tag_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere_tag_info: Option<OecAtmosphereTagSummary>,
    /// `live_permission_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_permission_info: Option<OecLivePermissionSummary>,
    /// `product_snap_shot`, when sent. Wire name kept (sic) for traceability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_snap_shot: Option<OecProductSnapshotSummary>,
    /// Total flash-sale entries on the wire, before capping.
    pub flash_sale_count: u64,
    /// `flash_sale_atmosphere_info`, capped at
    /// [`MAX_OEC_FLASH_SALE_INFOS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flash_sale_atmosphere_info: Vec<OecFlashSaleAtmosphereSummary>,
    /// `billboard_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billboard_info: Option<OecBillboardSummary>,
    /// `billboard_display_result`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billboard_display_result: Option<OecBillboardDisplayResultSummary>,
    /// Total dispersion entries on the wire, before capping.
    pub dispersion_count: u64,
    /// `dispersion_info`, capped at [`MAX_OEC_DISPERSION_INFOS_PER_EVENT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dispersion_info: Vec<OecDispersionSummary>,
    /// `promotion_info`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promotion_info: Option<OecPromotionSummary>,
    /// Whether a `campaign_banner_display_result` block was present.
    pub has_campaign_banner_display_result: bool,
    /// `campaign_banner_display_result.campaign_banner_display_result`;
    /// 0 when absent.
    pub campaign_banner_display_result: i32,
    /// `campaign_banner_display`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_banner_display: Option<OecCampaignBannerDisplaySummary>,
    /// Whether a `refresh_live_bag_info` block was present.
    pub has_refresh_live_bag_info: bool,
    /// Total refresh types on the wire, before capping.
    pub refresh_live_bag_type_count: u64,
    /// `refresh_live_bag_info.refresh_live_bag_types`, capped at
    /// [`MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT`]; raw values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refresh_live_bag_types: Vec<i32>,
    /// `voucher`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voucher: Option<OecVoucherSummary>,
    /// `oec_live_shopping_message_v2`, when sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oec_live_shopping_message_v2: Option<OecLiveShoppingV2Summary>,
}

/// The stable, listener-facing event API.
///
/// This type never exposes generated Prost structs, so the schema version can
/// change without breaking consumers. A schema-backed method we do not model
/// yet arrives as [`LiveEvent::Unknown`] with its bytes intact, while a
/// method with no descriptor in the pinned schema at all arrives as
/// [`LiveEvent::Wire`] — a bounded structural representation with no
/// invented field names or meanings (see [`crate::wire`]).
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
    /// A live intro (`WebcastLiveIntroMessage`).
    LiveIntro(LiveIntroEvent),
    /// A barrage/banner message (`WebcastBarrageMessage`).
    Barrage(BarrageEvent),
    /// An IM deletion (`WebcastImDeleteMessage`).
    ImDelete(ImDeleteEvent),
    /// An unauthorised member (`WebcastUnauthorizedMemberMessage`).
    UnauthorizedMember(UnauthorizedMemberEvent),
    /// An access recall (`WebcastAccessRecallMessage`).
    AccessRecall(AccessRecallEvent),
    /// A rank text announcement (`WebcastRankTextMessage`).
    RankText(RankTextEvent),
    /// A poll (`WebcastPollMessage`).
    Poll(PollEvent),
    /// A room verification notice (`WebcastRoomVerifyMessage`).
    RoomVerify(RoomVerifyEvent),
    /// A viewer-picks update (`WebcastViewerPicksUpdateMessage`).
    ViewerPicksUpdate(ViewerPicksUpdateEvent),
    /// A link-microphone fan-ticket notice (`WebcastLinkMicFanTicketMethod`).
    LinkMicFanTicket(LinkMicFanTicketEvent),
    /// A gift panel update (`WebcastGiftPanelUpdateMessage`).
    GiftPanelUpdate(GiftPanelUpdateEvent),
    /// A dynamic gift restriction (`WebcastGiftDynamicRestrictionMessage`).
    GiftDynamicRestriction(GiftDynamicRestrictionEvent),
    /// A link-layer message (`WebcastLinkLayerMessage`).
    LinkLayer(LinkLayerEvent),
    /// A linker message (`WebcastLinkMessage`).
    LinkMessage(LinkMessageEvent),
    /// A link-microphone layout state (`WebcastLinkMicLayoutStateMessage`).
    LinkMicLayoutState(LinkMicLayoutStateEvent),
    /// Link-microphone battle armies (`WebcastLinkMicArmies`).
    LinkMicArmies(LinkMicArmiesEvent),
    /// A link-microphone battle (`WebcastLinkMicBattle`).
    LinkMicBattle(LinkMicBattleEvent),
    /// A link-microphone battle item card (`WebcastLinkMicBattleItemCard`).
    LinkMicBattleItemCard(LinkMicBattleItemCardEvent),
    /// A link-microphone battle punish finish (`WebcastLinkMicBattlePunishFinish`).
    LinkMicBattlePunishFinish(LinkMicBattlePunishFinishEvent),
    /// A link-microphone battle task update (`WebcastLinkmicBattleTaskMessage`).
    LinkMicBattleTask(LinkMicBattleTaskEvent),
    /// A link-state update (`WebcastLinkStateMessage`).
    LinkState(LinkStateEvent),
    /// An access-control challenge (`WebcastAccessControlMessage`).
    AccessControl(AccessControlEvent),
    /// A boost-card update (`WebcastBoostCardMessage`).
    BoostCard(BoostCardEvent),
    /// A bottom-display notice (`WebcastBottomMessage`).
    Bottom(BottomEvent),
    /// A capsule notice (`WebcastCapsuleMessage`).
    Capsule(CapsuleEvent),
    /// A live caption (`WebcastCaptionMessage`).
    Caption(CaptionEvent),
    /// A game-rank notification (`WebcastGameRankNotifyMessage`).
    GameRankNotify(GameRankNotifyEvent),
    /// A gift broadcast (`WebcastGiftBroadcastMessage`).
    GiftBroadcast(GiftBroadcastEvent),
    /// A gift prompt (`WebcastGiftPromptMessage`).
    GiftPrompt(GiftPromptEvent),
    /// A guide prompt (`WebcastGuideMessage`).
    Guide(GuideEvent),
    /// An hourly-rank reward (`WebcastHourlyRankRewardMessage`).
    HourlyRankReward(HourlyRankRewardEvent),
    /// A live-game intro (`WebcastLiveGameIntroMessage`).
    LiveGameIntro(LiveGameIntroEvent),
    /// A marquee announcement (`WebcastMarqueeAnnouncementMessage`).
    MarqueeAnnouncement(MarqueeAnnouncementEvent),
    /// A message-detection report (`WebcastMsgDetectMessage`).
    MsgDetect(MsgDetectEvent),
    /// A system notice (`WebcastNoticeMessage`).
    Notice(NoticeEvent),
    /// A partnership drops update (`WebcastPartnershipDropsUpdateMessage`).
    PartnershipDropsUpdate(PartnershipDropsUpdateEvent),
    /// A partnership game-offline notice
    /// (`WebcastPartnershipGameOfflineMessage`).
    PartnershipGameOffline(PartnershipGameOfflineEvent),
    /// A partnership punish notice (`WebcastPartnershipPunishMessage`).
    PartnershipPunish(PartnershipPunishEvent),
    /// A perception message (`WebcastPerceptionMessage`).
    Perception(PerceptionEvent),
    /// A rank update (`WebcastRankUpdateMessage`).
    RankUpdate(RankUpdateEvent),
    /// A room notification (`WebcastRoomNotifyMessage`).
    RoomNotify(RoomNotifyEvent),
    /// A speaker marker (`WebcastSpeakerMessage`).
    Speaker(SpeakerEvent),
    /// A subscription pin event (`WebcastSubPinEventMessage`).
    SubPinEvent(SubPinEvent),
    /// A toast display (`WebcastToastMessage`).
    Toast(ToastEvent),
    /// An OEC live-shopping event (`WebcastOecLiveShoppingMessage`).
    /// Boxed to keep the enum small (the summary struct is large).
    OecLiveShopping(Box<OecLiveShoppingEvent>),
    /// A method with no descriptor in the pinned schema, retained structurally.
    ///
    /// `fields` are the top-level protobuf fields in wire order with bounded
    /// values (see [`crate::wire::WireField`]); no field names or meanings are
    /// invented, and text/nested classification of length-delimited data is a
    /// documented structural heuristic. `truncated` is set when a
    /// `MAX_WIRE_*` cap cut the retained representation short. The full
    /// payload is *not* duplicated here: it stays in the retained raw
    /// envelope (and in Full/Raw selected decoding, as before). Malformed
    /// wire never reaches this variant — it degrades to
    /// [`LiveEvent::Unknown`] exactly as before.
    Wire {
        method: String,
        fields: Vec<crate::wire::WireField>,
        truncated: bool,
    },
    /// An event we have no normaliser for. The payload is preserved verbatim so
    /// callers can decode it themselves and so nothing is ever silently lost.
    /// This covers schema-backed methods pending an explicit normaliser and
    /// any payload that could not be read (malformed wire, decode failure, or
    /// a rejected normalization limit).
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
            Self::LiveIntro(_) => crate::method::LIVE_INTRO,
            Self::Barrage(_) => crate::method::BARRAGE,
            Self::ImDelete(_) => crate::method::IM_DELETE,
            Self::UnauthorizedMember(_) => crate::method::UNAUTHORIZED_MEMBER,
            Self::AccessRecall(_) => crate::method::ACCESS_RECALL,
            Self::RankText(_) => crate::method::RANK_TEXT,
            Self::Poll(_) => crate::method::POLL,
            Self::RoomVerify(_) => crate::method::ROOM_VERIFY,
            Self::ViewerPicksUpdate(_) => crate::method::VIEWER_PICKS_UPDATE,
            Self::LinkMicFanTicket(_) => crate::method::LINK_MIC_FAN_TICKET,
            Self::GiftPanelUpdate(_) => crate::method::GIFT_PANEL_UPDATE,
            Self::GiftDynamicRestriction(_) => crate::method::GIFT_DYNAMIC_RESTRICTION,
            Self::LinkLayer(_) => crate::method::LINK_LAYER,
            Self::LinkMessage(_) => crate::method::LINK_MESSAGE,
            Self::LinkMicLayoutState(_) => crate::method::LINK_MIC_LAYOUT_STATE,
            Self::LinkMicArmies(_) => crate::method::LINK_MIC_ARMIES,
            Self::LinkMicBattle(_) => crate::method::LINK_MIC_BATTLE,
            Self::LinkMicBattleItemCard(_) => crate::method::LINK_MIC_BATTLE_ITEM_CARD,
            Self::LinkMicBattlePunishFinish(_) => crate::method::LINK_MIC_BATTLE_PUNISH_FINISH,
            Self::LinkMicBattleTask(_) => crate::method::LINKMIC_BATTLE_TASK,
            Self::LinkState(_) => crate::method::LINK_STATE,
            Self::AccessControl(_) => crate::method::ACCESS_CONTROL,
            Self::BoostCard(_) => crate::method::BOOST_CARD,
            Self::Bottom(_) => crate::method::BOTTOM,
            Self::Capsule(_) => crate::method::CAPSULE,
            Self::Caption(_) => crate::method::CAPTION,
            Self::GameRankNotify(_) => crate::method::GAME_RANK_NOTIFY,
            Self::GiftBroadcast(_) => crate::method::GIFT_BROADCAST,
            Self::GiftPrompt(_) => crate::method::GIFT_PROMPT,
            Self::Guide(_) => crate::method::GUIDE,
            Self::HourlyRankReward(_) => crate::method::HOURLY_RANK_REWARD,
            Self::LiveGameIntro(_) => crate::method::LIVE_GAME_INTRO,
            Self::MarqueeAnnouncement(_) => crate::method::MARQUEE_ANNOUNCEMENT,
            Self::MsgDetect(_) => crate::method::MSG_DETECT,
            Self::Notice(_) => crate::method::NOTICE,
            Self::PartnershipDropsUpdate(_) => crate::method::PARTNERSHIP_DROPS_UPDATE,
            Self::PartnershipGameOffline(_) => crate::method::PARTNERSHIP_GAME_OFFLINE,
            Self::PartnershipPunish(_) => crate::method::PARTNERSHIP_PUNISH,
            Self::Perception(_) => crate::method::PERCEPTION,
            Self::RankUpdate(_) => crate::method::RANK_UPDATE,
            Self::RoomNotify(_) => crate::method::ROOM_NOTIFY,
            Self::Speaker(_) => crate::method::SPEAKER,
            Self::SubPinEvent(_) => crate::method::SUB_PIN_EVENT,
            Self::Toast(_) => crate::method::TOAST,
            Self::OecLiveShopping(_) => crate::method::OEC_LIVE_SHOPPING,
            Self::Wire { method, .. } => method,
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
            Self::LiveIntro(event) => Some(&event.user),
            Self::Barrage(event) => Some(&event.user),
            // The standalone room-notify's direct top-level `user` block is
            // its subject; the same block nested inside a summary is not
            // wired as another event's user (see `RoomNotifyEvent`).
            Self::RoomNotify(event) => event.user.as_ref(),
            // Poll's operator is carried on the event but deliberately not
            // wired here: its role depends on the content block (see
            // `PollEvent`).
            Self::RoomUser(_)
            | Self::Envelope(_)
            | Self::Control(_)
            | Self::Room(_)
            | Self::Banner(_)
            | Self::GoalUpdate(_)
            | Self::LinkMic(_)
            | Self::ImDelete(_)
            | Self::UnauthorizedMember(_)
            | Self::AccessRecall(_)
            | Self::RankText(_)
            | Self::Poll(_)
            | Self::RoomVerify(_)
            | Self::ViewerPicksUpdate(_)
            | Self::LinkMicFanTicket(_)
            | Self::GiftPanelUpdate(_)
            | Self::GiftDynamicRestriction(_)
            // Link-layer/battle messages concern several users (or only
            // bare id scalars); none presents one clear primary User.
            | Self::LinkLayer(_)
            | Self::LinkMessage(_)
            | Self::LinkMicLayoutState(_)
            | Self::LinkMicArmies(_)
            | Self::LinkMicBattle(_)
            | Self::LinkMicBattleItemCard(_)
            | Self::LinkMicBattlePunishFinish(_)
            | Self::LinkMicBattleTask(_)
            // The remaining methods carry only bare id scalars (or, for the
            // notify-embedding ones, a user nested inside a summary), never
            // one clear primary `User`.
            | Self::LinkState(_)
            | Self::AccessControl(_)
            | Self::BoostCard(_)
            | Self::Bottom(_)
            | Self::Capsule(_)
            | Self::Caption(_)
            | Self::GameRankNotify(_)
            | Self::GiftBroadcast(_)
            | Self::GiftPrompt(_)
            | Self::Guide(_)
            | Self::HourlyRankReward(_)
            | Self::LiveGameIntro(_)
            | Self::MarqueeAnnouncement(_)
            | Self::MsgDetect(_)
            // The remaining methods carry only bare id scalars (or no
            // `User` message at all), never one clear primary `User`.
            | Self::Notice(_)
            | Self::PartnershipDropsUpdate(_)
            | Self::PartnershipGameOffline(_)
            | Self::PartnershipPunish(_)
            | Self::Perception(_)
            | Self::RankUpdate(_)
            | Self::Speaker(_)
            | Self::SubPinEvent(_)
            | Self::Toast(_)
            | Self::OecLiveShopping(_)
            | Self::Wire { .. }
            | Self::Unknown { .. } => None,
        }
    }

    /// Whether this event was preserved rather than normalised.
    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown { .. })
    }

    /// Whether this event is the bounded structural (wire-level)
    /// representation used for methods with no pinned-schema descriptor.
    pub fn is_wire(&self) -> bool {
        matches!(self, Self::Wire { .. })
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

    /// Method names in this batch still preserved as [`LiveEvent::Unknown`]:
    /// schema-backed methods pending an explicit normaliser, malformed or
    /// otherwise unreadable payloads, and limit-blocked events. Schema-less
    /// methods represented structurally as [`LiveEvent::Wire`] are not listed.
    /// Useful for deciding which semantic event to implement next.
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
