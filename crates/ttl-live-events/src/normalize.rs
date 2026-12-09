//! Schema-version-specific normalisers.
//!
//! Every function here maps one generated v3 message onto a stable event struct.
//! When a v4 schema lands, it gets its own module of normalisers producing the
//! same output types, and consumers are unaffected.

use prost::Message;
use ttl_live_proto::messages::common::Text;
use ttl_live_proto::messages::ext::{HotTag, PopProduct, WebcastOecLiveShoppingMessage};
use ttl_live_proto::messages::redenvelope::WebcastEnvelopeMessage;
use ttl_live_proto::messages::{
    AtmosphereTagInfo, BillboardInfo, BoostCard, CampaignBannerDisplay, CaptionContent,
    Contributor, DispersionInfo, FlashSaleAtmosphereInfo, HourlyRankRewardInfo, MessageEntity,
    OfflineGameInfo, PerceptionDialogInfo, PollOptionInfo, ProductAtmosphereTag, ProductSnapShot,
    PromotionInfo, PunishEventInfo, RankAnimationInfo, RankUpdate, UnionAnimationInfo,
    UserFanTicket, Voucher, WebcastAccessControlMessage, WebcastBarrageMessage,
    WebcastBoostCardMessage, WebcastBottomMessage, WebcastCapsuleMessage, WebcastCaptionMessage,
    WebcastChatMessage, WebcastControlMessage, WebcastEmoteChatMessage,
    WebcastGameRankNotifyMessage, WebcastGiftBroadcastMessage,
    WebcastGiftDynamicRestrictionMessage, WebcastGiftMessage, WebcastGiftPanelUpdateMessage,
    WebcastGiftPromptMessage, WebcastGuideMessage, WebcastHourlyRankRewardMessage,
    WebcastImDeleteMessage, WebcastInRoomBannerMessage, WebcastLikeMessage, WebcastLinkMessage,
    WebcastLinkMicArmies, WebcastLinkMicBattle, WebcastLinkMicBattleItemCard,
    WebcastLinkMicBattlePunishFinish, WebcastLinkMicFanTicketMethod, WebcastLinkMicMethod,
    WebcastLinkmicBattleTaskMessage, WebcastLiveGameIntroMessage, WebcastLiveIntroMessage,
    WebcastMarqueeAnnouncementMessage, WebcastMemberMessage, WebcastMsgDetectMessage,
    WebcastNoticeMessage, WebcastPartnershipDropsUpdateMessage,
    WebcastPartnershipGameOfflineMessage, WebcastPartnershipPunishMessage,
    WebcastPerceptionMessage, WebcastPollMessage, WebcastQuestionNewMessage,
    WebcastRankTextMessage, WebcastRankUpdateMessage, WebcastRoomMessage, WebcastRoomNotifyMessage,
    WebcastRoomPinMessage, WebcastRoomUserSeqMessage, WebcastRoomVerifyMessage,
    WebcastSocialMessage, WebcastSpeakerMessage, WebcastSubNotifyMessage,
    WebcastSubPinEventMessage, WebcastToastMessage, WebcastUnauthorizedMemberMessage,
    WebcastViewerPicksUpdateMessage,
};
use ttl_live_proto::webcast::chatroom::api::SubPinCard;
use ttl_live_proto::webcast::im::{
    BizSpotInfo, WebcastLinkMicLayoutStateMessage, WebcastLinkStateMessage,
};
use ttl_live_proto::webcast::linkmic::common::{
    GroupChannelAllUser, GroupPlayer, LayoutState, LinkUserState, SpotInfo,
};
use ttl_live_proto::webcast::model::base::emoji::EmoteModel;
use ttl_live_proto::webcast::model::base::user::BadgeStruct;
use ttl_live_proto::webcast::model::base::ImageModel;
use ttl_live_proto::webcast::model::data::oec_msg::OecLiveShoppingMessageV2;
use ttl_live_proto::webcast::model::game::WebcastAccessRecallMessage;
use ttl_live_proto::webcast::model::gift::model::{LiveStreamSubGoal, WebcastGoalUpdateMessage};
use ttl_live_proto::webcast::model::live::r#match::{
    BattleComboInfo, BattleTeamResult, BattleTeamUser, BattleTeamUserArmies, BattleUserInfo,
    CommonCardInfo,
};
use ttl_live_proto::webcast::model::message::battle::{
    BattleResult, BattleSetting, BattleUserArmies, BattleUserArmy,
};
use ttl_live_proto::webcast::model::message::linkcore::{
    AllListUser, Player, WebcastLinkLayerMessage,
};
use ttl_live_proto::webcast::model::rank::RankTabInfo;
use ttl_live_proto::webcast::model::viewer_picks::GiftPickWithScore;
use ttl_live_proto::webcast::model::Gift;
use ttl_live_proto::webcast::model::VoteUser;
use url::Url;

use crate::event::{
    AccessControlEvent, AccessRecallEvent, BannerEvent, BarrageEvent, BarrageEventParam,
    BattleAnchorSummary, BattleArmyEntry, BattleArmyUser, BattleComboSummary,
    BattleInviteePermissionSummary, BattleResultSummary, BattleSettingSummary,
    BattleSupportedAction, BattleTeamArmySummary, BattleTeamMemberSummary, BattleTeamResultSummary,
    BattleTeamUserSummary, BoostCardEvent, BoostCardSummary, BottomEvent, CapsuleEvent,
    CaptionContentSummary, CaptionEvent, ChatEvent, ControlEvent, EmoteChatEvent, EnvelopeEvent,
    GameRankNotifyEvent, GiftBroadcastEvent, GiftDynamicRestrictionEvent, GiftEvent,
    GiftPanelGalleryProgressEntry, GiftPanelGoalProgressEntry, GiftPanelRoomBasedGiftEntry,
    GiftPanelUpdateEvent, GiftPromptEvent, GiftReceiverRestriction, GiftSceneRestriction,
    GoalPinInfo, GoalSubGoal, GoalUpdateEvent, GuideEvent, HourlyRankRewardEvent, HourlyRankWinner,
    ImDeleteEvent, LikeEvent, LinkLayerContentSummary, LinkLayerEvent, LinkMessageContentSummary,
    LinkMessageEvent, LinkMicArmiesEvent, LinkMicBattleEvent, LinkMicBattleItemCardEvent,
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
    RoomEvent, RoomNotifyEvent, RoomNotifySummary, RoomPinEvent, RoomUserEvent, RoomVerifyEvent,
    SocialEvent, SpeakerEvent, SubGoalPinCardSummary, SubPinCardSummary, SubPinEvent,
    SubscribeEvent, ToastEvent, UnauthorizedMemberEvent, ValidRanksSummary, ViewerGiftPick,
    ViewerPicksUpdateEvent, MAX_BARRAGE_EVENT_PARAMS_PER_EVENT, MAX_BATTLE_ENTRIES_PER_EVENT,
    MAX_BATTLE_USERS_PER_EVENT, MAX_BOOST_CARDS_PER_EVENT, MAX_CAPTION_CONTENTS_PER_EVENT,
    MAX_EMOTES_PER_EVENT, MAX_EMOTE_ID_LENGTH, MAX_EMOTE_URL_LENGTH,
    MAX_FAN_TICKET_USERS_PER_EVENT, MAX_GIFT_PANEL_ENTRIES_PER_EVENT,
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
use crate::user::EventUser;

/// Protobuf integers are signed; the stable API reports counts as unsigned.
/// Negatives are impossible for these fields in practice, and clamping keeps a
/// corrupt value from wrapping into an absurd number.
fn count(value: impl Into<i64>) -> u64 {
    value.into().max(0) as u64
}

pub(crate) fn chat(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastChatMessage::decode(payload)?;
    let user =
        EventUser::normalize_with_identity(message.user.as_ref(), message.user_identity.as_ref());
    let comment = message.content;
    // Move each emote out of the decoded message instead of cloning it: the
    // decoded message is dropped at the end of this function, so there is
    // nothing left to keep the borrowed fields alive for.
    let emotes = collect_emotes(
        message
            .emotes
            .into_iter()
            .map(|inline| (inline.emote, Some(inline.index))),
    );
    Ok(LiveEvent::Chat(ChatEvent {
        user,
        comment,
        emotes,
    }))
}

pub(crate) fn emote_chat(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastEmoteChatMessage::decode(payload)?;
    let user =
        EventUser::normalize_with_identity(message.user.as_ref(), message.user_identity.as_ref());
    // Standalone emotes carry no `EmoteWithIndex`, so there is no index.
    let emotes = collect_emotes(
        message
            .emote_list
            .into_iter()
            .map(|emote| (Some(emote), None)),
    );
    Ok(LiveEvent::EmoteChat(EmoteChatEvent { user, emotes }))
}

/// Normalises emotes in wire order, stopping as soon as [`MAX_EMOTES_PER_EVENT`]
/// usable ones have been collected.
///
/// Bounded iteration (not `filter().take()` over a fully-normalised intermediate
/// `Vec`) is what keeps a hostile payload from materialising one allocation per
/// emote: at most the cap is ever built, and the underlying iterator is abandoned
/// once the cap is reached.
fn collect_emotes(
    emotes: impl Iterator<Item = (Option<EmoteModel>, Option<i32>)>,
) -> Vec<LiveEmote> {
    let mut collected = Vec::with_capacity(emotes.size_hint().0.min(MAX_EMOTES_PER_EVENT));
    for (emote, index) in emotes {
        if collected.len() >= MAX_EMOTES_PER_EVENT {
            break;
        }
        if let Some(normalized) = normalize_emote(emote, index) {
            collected.push(normalized);
        }
    }
    collected
}

/// Maps one generated `EmoteModel` (plus the enclosing index, when the message
/// supplies one) onto the stable [`LiveEmote`].
///
/// Consumes the decoded emote so its `emote_id` and `package_id` move into the
/// result rather than being cloned. Infallible: every failure path degrades by
/// keeping the emote with less metadata, never by failing the whole chat
/// message. `None` is returned only when there is nothing usable to keep — no id
/// and no artwork.
fn normalize_emote(emote: Option<EmoteModel>, index: Option<i32>) -> Option<LiveEmote> {
    let mut emote = emote?;
    if emote.emote_id.len() > MAX_EMOTE_ID_LENGTH {
        // A mangled id is worse than a missing one: never truncate into a
        // colliding identifier.
        return None;
    }
    let image_url = emote_image_url(emote.image.take());
    if emote.emote_id.is_empty() && image_url.is_none() {
        return None;
    }
    Some(LiveEmote {
        id: emote.emote_id,
        // No v3 field is verified to be the textual shortcode; see `LiveEmote`.
        shortcode: None,
        image_url,
        index,
        emote_type: (emote.emote_type != 0).then_some(emote.emote_type),
        package_id: (!emote.package_id.is_empty()).then_some(emote.package_id),
    })
}

/// First usable artwork URL from the emote's `ImageModel`, taking ownership of
/// the chosen string so the accepted URL is never cloned.
fn emote_image_url(image: Option<ImageModel>) -> Option<String> {
    image?
        .url_list
        .into_iter()
        .find(|url| sanitize_image_url(url).is_some())
}

/// Accepts an absolute `http`/`https` URL with a real hostname and rejects
/// everything else: unsafe schemes (`javascript:`, `data:`, `file:`), embedded
/// credentials, control characters or spaces, a missing/empty host, and
/// over-long values. All metadata here is untrusted.
///
/// Validation uses the `url` crate rather than a string prefix so IPv6 literals
/// (`http://[::1]:8080/x`), explicit ports, and Unicode hostnames (decoded via
/// IDNA) are all handled the same way a browser would. The original string is
/// returned unchanged; the parse is only used to validate.
fn sanitize_image_url(url: &str) -> Option<&str> {
    if url.len() > MAX_EMOTE_URL_LENGTH {
        return None;
    }
    if url.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    // Require an explicit, non-empty authority. A lenient WHATWG parser reads
    // `https:///no-host` as `https://no-host/` and accepts `http:example.com`
    // as `http://example.com/`; neither is the absolute `http://` form the
    // contract promises, so reject them before the parser can "repair" them.
    let separator = url.find("://")?;
    let after_scheme = &url[separator + 3..];
    if after_scheme.is_empty() || after_scheme.starts_with('/') {
        return None;
    }
    let parsed = Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    // Reject `http://user:pass@host/...`; an emote image must never carry
    // credentials, and a parser that ignores them could hide an unexpected host.
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return None;
    }
    // `host_str` is already punycode-decoded for Unicode hostnames; `None` or an
    // empty host means there is no usable destination.
    if parsed.host_str().is_none_or(str::is_empty) {
        return None;
    }
    Some(url)
}

pub(crate) fn gift(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGiftMessage::decode(payload)?;
    // The nested `gift` detail block is frequently omitted on repeat messages,
    // so name and diamond count fall back to empty rather than failing.
    let detail = message.gift.as_ref();
    Ok(LiveEvent::Gift(GiftEvent {
        user: EventUser::normalize_with_identity(
            message.user.as_ref(),
            message.user_identity.as_ref(),
        ),
        gift_id: count(message.gift_id),
        gift_name: detail.map(|gift| gift.name.clone()).unwrap_or_default(),
        diamond_count: detail.map(|gift| count(gift.diamond_count)).unwrap_or(0),
        repeat_count: count(message.repeat_count),
        combo_count: count(message.combo_count),
        group_id: count(message.group_id),
        repeat_end: message.repeat_end != 0,
        gift_image_url: detail.and_then(gift_image_url),
    }))
}

pub(crate) fn like(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLikeMessage::decode(payload)?;
    Ok(LiveEvent::Like(LikeEvent {
        user: EventUser::normalize(message.user.as_ref()),
        count: count(message.count),
        total: count(message.total),
    }))
}

pub(crate) fn member(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastMemberMessage::decode(payload)?;
    Ok(LiveEvent::Member(MemberEvent {
        user: EventUser::normalize(message.user.as_ref()),
        member_count: count(message.member_count),
        action: message.action,
    }))
}

pub(crate) fn social(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastSocialMessage::decode(payload)?;
    Ok(LiveEvent::Social(SocialEvent {
        user: EventUser::normalize(message.user.as_ref()),
        action: message.action,
        follow_count: count(message.follow_count),
        share_count: count(message.share_count),
        // Retained verbatim as classification evidence; see `crate::social`.
        share_type: message.share_type,
        share_target: message.share_target,
        share_display_style: message.share_display_style,
        follow_type: message.follow_type,
        scene: message.scene,
        target_user_id: message.target_user_id,
    }))
}

pub(crate) fn room_user(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRoomUserSeqMessage::decode(payload)?;
    Ok(LiveEvent::RoomUser(RoomUserEvent {
        total: count(message.total),
        popularity: count(message.popularity),
        total_user: count(message.total_user),
        anonymous: count(message.anonymous),
        top_viewers: message.ranks.iter().map(top_viewer).collect(),
        ranked_viewers: message.ranks.iter().map(top_viewer).collect(),
    }))
}

pub(crate) fn subscribe(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastSubNotifyMessage::decode(payload)?;
    Ok(LiveEvent::Subscribe(SubscribeEvent {
        user: EventUser::normalize(message.user.as_ref()),
        sub_month: count(message.sub_month),
        subscribe_type: message.subscribe_type,
        old_subscribe_status: message.old_subscribe_status,
        subscribing_status: message.subscribing_status,
        exhibition_type: message.exhibition_type,
        message_type: message.message_type,
        gift_source: message.gift_source,
        message_display_style: message.message_display_style,
        is_send: message.is_send,
        is_custom: message.is_custom,
        package_id: message.package_id,
    }))
}

pub(crate) fn envelope(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastEnvelopeMessage::decode(payload)?;
    // The detail block is frequently omitted, so every field falls back to
    // empty rather than failing the event (same rule as the gift detail).
    let info = message.envelope_info.as_ref();
    Ok(LiveEvent::Envelope(EnvelopeEvent {
        envelope_id: info
            .map(|info| info.envelope_id.clone())
            .unwrap_or_default(),
        envelope_idc: info
            .map(|info| info.envelope_idc.clone())
            .unwrap_or_default(),
        business_type: info.map(|info| info.business_type).unwrap_or(0),
        display: message.display,
        diamond_count: info.map(|info| count(info.diamond_count)).unwrap_or(0),
        people_count: info.map(|info| count(info.people_count)).unwrap_or(0),
        unpack_at: info.map(|info| info.unpack_at).unwrap_or(0),
        send_user_name: info
            .map(|info| info.send_user_name.clone())
            .unwrap_or_default(),
        send_user_id: info
            .map(|info| info.send_user_id.clone())
            .unwrap_or_default(),
        send_user_avatar_url: info
            .and_then(|info| first_model_image_url(info.send_user_avatar.as_ref())),
        create_at: info.map(|info| info.create_at.clone()).unwrap_or_default(),
        room_id: info.map(|info| info.room_id.clone()).unwrap_or_default(),
        follow_show_status: info.map(|info| info.follow_show_status).unwrap_or(0),
        skin_id: info.map(|info| info.skin_id).unwrap_or(0),
        vote_count: info.map(|info| count(info.vote_count)).unwrap_or(0),
        super_fan_count: info.map(|info| count(info.super_fan_count)).unwrap_or(0),
    }))
}

pub(crate) fn control(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastControlMessage::decode(payload)?;
    Ok(LiveEvent::Control(ControlEvent {
        action: message.action,
        tips: message.tips,
        float_text: text_string(message.float_text.as_ref()),
        float_style: message.float_style,
        perception_audience_text: text_string(message.perception_audience_text.as_ref()),
    }))
}

pub(crate) fn question(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastQuestionNewMessage::decode(payload)?;
    // `data` is optional on the wire; an absent block yields an empty question
    // rather than dropping the event.
    let data = message.data.as_ref();
    Ok(LiveEvent::Question(QuestionEvent {
        user: EventUser::normalize(data.and_then(|data| data.user.as_ref())),
        question_id: data.map(|data| data.question_id).unwrap_or(0),
        content: data.map(|data| data.content.clone()).unwrap_or_default(),
        answer_status: data.map(|data| data.answer_status).unwrap_or(0),
        create_time: data.map(|data| data.create_time).unwrap_or(0),
        create_from: data.map(|data| data.create_from).unwrap_or(0),
        answer_from: data.map(|data| data.answer_from).unwrap_or(0),
    }))
}

pub(crate) fn room_pin(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRoomPinMessage::decode(payload)?;
    let pinned = pinned_event(&message);
    Ok(LiveEvent::RoomPin(RoomPinEvent {
        operator: EventUser::normalize(message.operator.as_ref()),
        action: message.action,
        pinned_method: message.method,
        pin_time: message.pin_time,
        display_duration: message.display_duration,
        pin_msg_id: message.pin_msg_id,
        ec_streamer_key: message.ec_streamer_key,
        pinned,
    }))
}

/// Normalises the pinned nested message with its standalone normaliser.
///
/// The nested block is re-encoded so the existing byte-based normalisers are
/// reused unchanged; encoding a just-decoded message cannot fail in practice,
/// and any failure degrades to `Unknown` for that nested message alone. When
/// several blocks are present the first in wire-field order wins (see
/// [`RoomPinEvent`]).
fn pinned_event(message: &WebcastRoomPinMessage) -> Option<Box<LiveEvent>> {
    if let Some(chat_message) = &message.chat_message {
        let bytes = chat_message.encode_to_vec();
        return Some(Box::new(
            chat(&bytes).unwrap_or_else(|_| unknown_nested(bytes, crate::method::CHAT)),
        ));
    }
    if let Some(social_message) = &message.social_message {
        let bytes = social_message.encode_to_vec();
        return Some(Box::new(
            social(&bytes).unwrap_or_else(|_| unknown_nested(bytes, crate::method::SOCIAL)),
        ));
    }
    if let Some(gift_message) = &message.gift_message {
        let bytes = gift_message.encode_to_vec();
        return Some(Box::new(
            gift(&bytes).unwrap_or_else(|_| unknown_nested(bytes, crate::method::GIFT)),
        ));
    }
    if let Some(member_message) = &message.member_message {
        let bytes = member_message.encode_to_vec();
        return Some(Box::new(
            member(&bytes).unwrap_or_else(|_| unknown_nested(bytes, crate::method::MEMBER)),
        ));
    }
    if let Some(like_message) = &message.like_message {
        let bytes = like_message.encode_to_vec();
        return Some(Box::new(
            like(&bytes).unwrap_or_else(|_| unknown_nested(bytes, crate::method::LIKE)),
        ));
    }
    None
}

fn unknown_nested(payload: Vec<u8>, method: &'static str) -> LiveEvent {
    LiveEvent::Unknown {
        method: method.to_owned(),
        payload,
    }
}

pub(crate) fn room(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRoomMessage::decode(payload)?;
    Ok(LiveEvent::Room(RoomEvent {
        content: message.content,
        source: message.source,
        scene: message.scene,
        sub_scene: message.sub_scene,
        is_welcome: message.is_welcome,
        support_landscape: message.supprot_landscape,
        show_duration_ms: message.show_duration_ms,
        schema: message.schema,
        signature: message.signature,
        signature_version: message.signature_version,
        icon_url: first_model_image_url(message.icon.as_ref()),
    }))
}

pub(crate) fn banner(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastInRoomBannerMessage::decode(payload)?;
    // The pinned schema has no banner-specific field: only `common` exists.
    let common = message.common.as_ref();
    Ok(LiveEvent::Banner(BannerEvent {
        display_text: text_string(common.and_then(|common| common.display_text.as_ref())),
        describe: common
            .map(|common| common.describe.clone())
            .unwrap_or_default(),
    }))
}

pub(crate) fn goal_update(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGoalUpdateMessage::decode(payload)?;
    let goal = message.goal.as_ref();
    Ok(LiveEvent::GoalUpdate(GoalUpdateEvent {
        contributor_id: message.contributor_id,
        contributor_id_str: message.contributor_id_str,
        contributor_display_id: message.contributor_display_id,
        contributor_avatar_url: first_model_image_url(message.contributor_avatar.as_ref()),
        contribute_count: count(message.contribute_count),
        contribute_score: count(message.contribute_score),
        gift_repeat_count: count(message.gift_repeat_count),
        update_source: message.update_source,
        goal_extra: message.goal_extra,
        goal_id: goal.map(|goal| goal.id).unwrap_or(0),
        goal_id_str: goal.map(|goal| goal.id_str.clone()).unwrap_or_default(),
        goal_type: goal.map(|goal| goal.r#type).unwrap_or(0),
        goal_status: goal.map(|goal| goal.status).unwrap_or(0),
        goal_description: goal
            .map(|goal| goal.description.clone())
            .unwrap_or_default(),
        indicator_key: message
            .indicator
            .as_ref()
            .map(|indicator| indicator.key.clone())
            .unwrap_or_default(),
        indicator_op: message
            .indicator
            .as_ref()
            .map(|indicator| indicator.op)
            .unwrap_or(0),
        contribute_subgoal: message.contribute_subgoal.as_ref().map(goal_subgoal),
        sub_goals: goal
            .map(|goal| {
                goal.sub_goals
                    .iter()
                    .take(MAX_GOAL_SUB_GOALS_PER_EVENT)
                    .map(goal_subgoal)
                    .collect()
            })
            .unwrap_or_default(),
        pin_info: message.pin_info.as_ref().map(goal_pin),
        stats_total_coins: goal
            .and_then(|goal| goal.stats.as_ref())
            .map(|stats| count(stats.total_coins))
            .unwrap_or(0),
        stats_total_contributor: goal
            .and_then(|goal| goal.stats.as_ref())
            .map(|stats| count(stats.total_contributor))
            .unwrap_or(0),
    }))
}

fn goal_subgoal(sub_goal: &LiveStreamSubGoal) -> GoalSubGoal {
    // The nested gift detail is frequently omitted on repeats.
    let gift = sub_goal.gift.as_ref();
    GoalSubGoal {
        subgoal_type: sub_goal.r#type,
        id: sub_goal.id,
        id_str: sub_goal.id_str.clone(),
        progress: count(sub_goal.progress),
        target: count(sub_goal.target),
        gift_name: gift.map(|gift| gift.name.clone()).unwrap_or_default(),
        gift_diamond_count: gift.map(|gift| count(gift.diamond_count)).unwrap_or(0),
        recommended_text: sub_goal.recommended_text.clone(),
        recommended_header: sub_goal.recommended_header.clone(),
    }
}

fn goal_pin(pin: &ttl_live_proto::webcast::model::goal::GoalPinInfo) -> GoalPinInfo {
    GoalPinInfo {
        pin: pin.pin,
        unpin: pin.unpin,
        pin_end_time: pin.pin_end_time,
        sub_goal_id: pin.sub_goal_id,
        sub_goal_id_str: pin.sub_goal_id_str.clone(),
    }
}

pub(crate) fn link_mic(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicMethod::decode(payload)?;
    Ok(LiveEvent::LinkMic(LinkMicEvent {
        message_type: message.message_type,
        anchor_linkmic_id: message.anchor_linkmic_id,
        anchor_linkmic_id_str: message.anchor_linkmic_id_str,
        user_id: message.user_id,
        fan_ticket: count(message.fan_ticket),
        total_linkmic_fan_ticket: count(message.total_linkmic_fan_ticket),
        channel_id: message.channel_id,
        layout: message.layout,
        vendor: message.vendor,
        dimension: message.dimension,
        theme: message.theme,
        invite_uid: message.invite_uid,
        answer: message.answer,
        start_time: message.start_time,
        start_time_ms: message.start_time_ms,
        duration: message.duration,
        match_type: message.match_type,
        win: message.win,
        show_popup: message.show_popup,
        prompts: message.prompts,
        to_user_id: message.to_user_id,
        linkmic_layout: message.linkmic_layout,
        from_user_id: message.from_user_id,
        tips: message.tips,
        confluence_type: message.confluence_type,
        from_room_id: message.from_room_id,
        invite_type: message.invite_type,
        sub_type: message.sub_type,
        rival_anchor_id: message.rival_anchor_id,
        rival_linkmic_id: message.rival_linkmic_id,
        rival_linkmic_id_str: message.rival_linkmic_id_str,
        sec_invite_uid: message.sec_invite_uid,
        scene: message.scene,
        sec_apply_uid: message.sec_apply_uid,
        sec_from_user_id: message.sec_from_user_id,
        sec_to_user_id: message.sec_to_user_id,
        reply_type: message.reply_type,
        reply_prompts: message.reply_prompts,
        fan_ticket_icon_type: message.fan_ticket_icon_type,
        linked_users: message
            .linked_users
            .iter()
            .take(MAX_LINKED_USERS_PER_EVENT)
            .map(|user| EventUser::normalize(Some(user)))
            .collect(),
    }))
}

pub(crate) fn live_intro(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLiveIntroMessage::decode(payload)?;
    let badge_count = message.badges.len() as u64;
    Ok(LiveEvent::LiveIntro(LiveIntroEvent {
        id: message.id,
        audit_status: message.audit_status,
        content: message.content,
        user: EventUser::normalize(message.user.as_ref()),
        intro_mode: message.intro_mode,
        content_language: message.content_language,
        badge_count,
        badges: message
            .badges
            .iter()
            .take(MAX_LIVE_INTRO_BADGES_PER_EVENT)
            .map(live_intro_badge)
            .collect(),
    }))
}

fn live_intro_badge(badge: &BadgeStruct) -> LiveIntroBadge {
    LiveIntroBadge {
        display_type: badge.display_type,
        priority_type: badge.priority_type,
        scene_type: badge.scene_type,
        position: badge.position,
        display_status: badge.display_status,
        greyed_by_client: badge.greyed_by_client,
        exhibition_type: badge.exhibition_type,
        display: badge.display,
        is_customized: badge.is_customized,
        // The badge blocks' own text fields, verbatim — not `common.Text`.
        text_default_pattern: badge
            .text
            .as_ref()
            .map(|text| text.default_pattern.clone())
            .unwrap_or_default(),
        str_value: badge
            .str
            .as_ref()
            .map(|string| string.str.clone())
            .unwrap_or_default(),
        image_url: badge
            .image
            .as_ref()
            .and_then(|image| image.image.as_ref())
            .and_then(|image| first_model_image_url(Some(image))),
    }
}

pub(crate) fn barrage(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastBarrageMessage::decode(payload)?;
    // Map order is wire/arbitrary; sorting by key keeps the capped list
    // deterministic (smallest keys retained when truncated).
    let mut params: Vec<(&String, &String)> = message
        .event
        .as_ref()
        .map(|event| event.params.iter().collect())
        .unwrap_or_default();
    params.sort_by(|left, right| left.0.cmp(right.0));
    let right_label = message.right_label.as_ref();
    Ok(LiveEvent::Barrage(BarrageEvent {
        user: EventUser::normalize(message.user.as_ref()),
        event_name: message
            .event
            .as_ref()
            .map(|event| event.event_name.clone())
            .unwrap_or_default(),
        event_params: params
            .into_iter()
            .take(MAX_BARRAGE_EVENT_PARAMS_PER_EVENT)
            .map(|(key, value)| BarrageEventParam {
                key: key.clone(),
                value: value.clone(),
            })
            .collect(),
        msg_type: message.msg_type,
        content: text_string(message.content.as_ref()),
        common_barrage_content: text_string(message.common_barrage_content.as_ref()),
        duration: message.duration,
        scene: message.scene,
        sub_type: message.sub_type,
        display_config: message.display_config,
        show_type: message.show_type,
        render_type: message.render_type,
        left_icon_display_type: message.left_icon_display_type,
        gallery_gift_id: message.gallery_gift_id,
        use_marquee: message.use_marquee,
        schema: message.schema,
        hybrid_url: message.hybrid_url,
        right_label_background_color: right_label
            .map(|label| label.background_color.clone())
            .unwrap_or_default(),
        right_label_content: text_string(right_label.and_then(|label| label.content.as_ref())),
        right_label_height: right_label.map(|label| label.height).unwrap_or(0),
        icon_url: first_model_image_url(message.icon.as_ref()),
        background_url: first_model_image_url(message.background.as_ref()),
        right_icon_url: first_model_image_url(message.right_icon.as_ref()),
        ribbon_animation_url: first_model_image_url(message.ribbon_animation.as_ref()),
    }))
}

pub(crate) fn im_delete(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastImDeleteMessage::decode(payload)?;
    Ok(LiveEvent::ImDelete(ImDeleteEvent {
        delete_msg_ids: capped_ids(&message.delete_msg_ids, MAX_IM_DELETE_IDS_PER_EVENT),
        delete_user_ids: capped_ids(&message.delete_user_ids, MAX_IM_DELETE_IDS_PER_EVENT),
    }))
}

pub(crate) fn unauthorized_member(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastUnauthorizedMemberMessage::decode(payload)?;
    Ok(LiveEvent::UnauthorizedMember(UnauthorizedMemberEvent {
        action: message.action,
        nick_name: message.nick_name,
        nick_name_prefix: text_string(message.nick_name_prefix.as_ref()),
        enter_text: text_string(message.enter_text.as_ref()),
    }))
}

pub(crate) fn access_recall(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastAccessRecallMessage::decode(payload)?;
    Ok(LiveEvent::AccessRecall(AccessRecallEvent {
        status: message.status,
        duration: message.duration,
        end_time: message.end_time,
        scene: message.scene,
        notice: text_string(message.notice.as_ref()),
        content: text_string(message.content.as_ref()),
    }))
}

pub(crate) fn rank_text(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRankTextMessage::decode(payload)?;
    Ok(LiveEvent::RankText(RankTextEvent {
        scene: message.scene,
        owner_idx_before_update: message.owner_idx_before_update,
        owner_idx_after_update: message.owner_idx_after_update,
        self_get_badge_msg: text_string(message.self_get_badge_msg.as_ref()),
        other_get_badge_msg: text_string(message.other_get_badge_msg.as_ref()),
        cur_user_id: message.cur_user_id,
        rank_type: message.rank_type,
        content: text_string(message.content.as_ref()),
        is_enigma_mask_on: message
            .user_enigma_info
            .as_ref()
            .map(|info| info.is_enigma_mask_on)
            .unwrap_or(false),
        left_icon_url: first_model_image_url(message.left_icon.as_ref()),
    }))
}

pub(crate) fn poll(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastPollMessage::decode(payload)?;
    let basic = message.poll_basic_info.as_ref();
    let template = message.template_content.as_ref();
    let (option_list, operator) = poll_content(&message);
    let basic_gift = basic.and_then(|basic| basic.gift.as_ref());
    Ok(LiveEvent::Poll(PollEvent {
        message_type: message.message_type,
        poll_id: message.poll_id,
        poll_kind: message.poll_kind,
        poll_id_str: basic
            .map(|basic| basic.poll_id_str.clone())
            .unwrap_or_default(),
        title: basic
            .map(|basic| basic.title.clone())
            .filter(|title| !title.is_empty())
            .or_else(|| {
                message
                    .start_content
                    .as_ref()
                    .map(|start| start.title.clone())
            })
            .unwrap_or_default(),
        poll_sponsor: basic
            .map(|basic| basic.poll_sponsor.clone())
            .unwrap_or_default(),
        gift_id: basic.map(|basic| basic.gift_id).unwrap_or(0),
        gift_name: basic_gift.map(|gift| gift.name.clone()).unwrap_or_default(),
        gift_diamond_count: basic_gift
            .map(|gift| count(gift.diamond_count))
            .unwrap_or(0),
        is_suggested_question: basic
            .map(|basic| basic.is_suggested_question)
            .unwrap_or(false),
        user_cnt: basic.map(|basic| count(basic.user_cnt)).unwrap_or(0),
        suggested_question_key: basic
            .map(|basic| basic.suggested_question_key.clone())
            .unwrap_or_default(),
        poll_duration: basic.map(|basic| basic.poll_duration).unwrap_or(0),
        time_remain: basic.map(|basic| basic.time_remain).unwrap_or(0),
        poll_index: basic.map(|basic| basic.poll_index).unwrap_or(0),
        template_id: basic
            .map(|basic| basic.template_id)
            .or_else(|| template.map(|template| template.template_id))
            .unwrap_or(0),
        template_id_str: template
            .map(|template| template.template_id_str.clone())
            .unwrap_or_default(),
        template_status: template.map(|template| template.status).unwrap_or(0),
        template_poll_kind: template.map(|template| template.poll_kind).unwrap_or(0),
        template_appeal_status: template.map(|template| template.appeal_status).unwrap_or(0),
        violation_id_str: template
            .map(|template| template.violation_id_str.clone())
            .unwrap_or_default(),
        start_time: message
            .start_content
            .as_ref()
            .map(|start| start.start_time)
            .unwrap_or(0),
        end_time: message
            .start_content
            .as_ref()
            .map(|start| start.end_time)
            .unwrap_or(0),
        end_type: message
            .end_content
            .as_ref()
            .map(|end| end.end_type)
            .unwrap_or(0),
        operator,
        options: option_list
            .map(|list| {
                list.iter()
                    .take(MAX_POLL_OPTIONS_PER_EVENT)
                    .map(poll_option)
                    .collect()
            })
            .unwrap_or_default(),
    }))
}

/// The option list and operator of a poll, from the first content block
/// present in wire-field order (start, end, update-votes). See [`PollEvent`].
fn poll_content(message: &WebcastPollMessage) -> (Option<&Vec<PollOptionInfo>>, Option<EventUser>) {
    if let Some(start) = &message.start_content {
        return (
            Some(&start.option_list),
            start
                .operator
                .as_ref()
                .map(|user| EventUser::normalize(Some(user))),
        );
    }
    if let Some(end) = &message.end_content {
        return (
            Some(&end.option_list),
            end.operator
                .as_ref()
                .map(|user| EventUser::normalize(Some(user))),
        );
    }
    if let Some(update) = &message.update_votes_content {
        return (
            Some(&update.option_list),
            update
                .operator
                .as_ref()
                .map(|user| EventUser::normalize(Some(user))),
        );
    }
    (None, None)
}

fn poll_option(option: &PollOptionInfo) -> PollOption {
    PollOption {
        votes: count(option.votes),
        display_content: option.display_content.clone(),
        option_idx: option.option_idx,
        voters: option
            .vote_user_list
            .iter()
            .take(MAX_POLL_VOTERS_PER_OPTION)
            .map(poll_voter)
            .collect(),
    }
}

fn poll_voter(voter: &VoteUser) -> PollVoter {
    PollVoter {
        user_id: voter.user_id,
        nick_name: voter.nick_name.clone(),
        avatar_url: first_model_image_url(voter.avatar_thumb.as_ref()),
        vote_count: count(voter.vote_count),
    }
}

pub(crate) fn room_verify(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRoomVerifyMessage::decode(payload)?;
    Ok(LiveEvent::RoomVerify(RoomVerifyEvent {
        action: message.action,
        content: message.content,
        notice_type: message.notice_type,
        close_room: message.close_room,
    }))
}

pub(crate) fn viewer_picks_update(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastViewerPicksUpdateMessage::decode(payload)?;
    let info = message.info.as_ref();
    let header = info.and_then(|info| info.header_image.as_ref());
    Ok(LiveEvent::ViewerPicksUpdate(ViewerPicksUpdateEvent {
        update_type: message.update_type,
        viewer_picks_id: info.map(|info| info.viewer_picks_id).unwrap_or(0),
        viewer_picks_id_str: info
            .map(|info| info.viewer_picks_id_str.clone())
            .unwrap_or_default(),
        status: info.map(|info| info.status).unwrap_or(0),
        round_duration_sec: info.map(|info| info.round_duration_sec).unwrap_or(0),
        start_time_ms: info.map(|info| info.start_time_ms).unwrap_or(0),
        end_time_ms: info.map(|info| info.end_time_ms).unwrap_or(0),
        has_duration: info.map(|info| info.has_duration).unwrap_or(false),
        has_score: info.map(|info| info.has_score).unwrap_or(false),
        enable_auto_restart: info.map(|info| info.enable_auto_restart).unwrap_or(false),
        started_from_auto_restart: info
            .map(|info| info.started_from_auto_restart)
            .unwrap_or(false),
        started_from_auto_start: info
            .map(|info| info.started_from_auto_start)
            .unwrap_or(false),
        display_mode: info.map(|info| info.display_mode).unwrap_or(0),
        scene: info.map(|info| info.scene).unwrap_or(0),
        header_image_url: header.and_then(|header| first_model_image_url(header.image.as_ref())),
        header_schema_url: header
            .map(|header| header.schema_url.clone())
            .unwrap_or_default(),
        gift_picks: info
            .map(|info| {
                info.gift_pick_list
                    .iter()
                    .take(MAX_VIEWER_PICKS_PER_EVENT)
                    .map(viewer_gift_pick)
                    .collect()
            })
            .unwrap_or_default(),
    }))
}

fn viewer_gift_pick(pick: &GiftPickWithScore) -> ViewerGiftPick {
    // The nested pick block is frequently omitted; its fields fall back while
    // `score` is still carried.
    let detail = pick.gift_pick.as_ref();
    ViewerGiftPick {
        gift_id: detail.map(|pick| pick.gift_id).unwrap_or(0),
        customized_desc: detail
            .map(|pick| pick.customized_desc.clone())
            .unwrap_or_default(),
        gift_icon_url: detail.and_then(|pick| first_model_image_url(pick.gift_icon.as_ref())),
        gift_price: detail.map(|pick| count(pick.gift_price)).unwrap_or(0),
        gift_pick_id: detail.map(|pick| pick.gift_pick_id).unwrap_or(0),
        gift_pick_id_str: detail
            .map(|pick| pick.gift_pick_id_str.clone())
            .unwrap_or_default(),
        is_priority_request: detail.map(|pick| pick.is_priority_request).unwrap_or(false),
        desc_source: detail.map(|pick| pick.desc_source).unwrap_or(0),
        score: count(pick.score),
    }
}

pub(crate) fn link_mic_fan_ticket(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicFanTicketMethod::decode(payload)?;
    let notice = message.fan_ticket_room_notice.as_ref();
    Ok(LiveEvent::LinkMicFanTicket(LinkMicFanTicketEvent {
        total_linkmic_fan_ticket: notice
            .map(|notice| count(notice.total_linkmic_fan_ticket))
            .unwrap_or(0),
        match_id: notice.map(|notice| notice.match_id).unwrap_or(0),
        event_time: notice.map(|notice| notice.event_time).unwrap_or(0),
        fan_ticket_icon_url: notice
            .map(|notice| notice.fan_ticket_icon_url.clone())
            .unwrap_or_default(),
        play_id: notice.map(|notice| notice.play_id).unwrap_or(0),
        play_scene: notice.map(|notice| notice.play_scene).unwrap_or(0),
        version: notice.map(|notice| notice.version).unwrap_or(0),
        score_type: notice.map(|notice| notice.score_type).unwrap_or(0),
        user_fan_tickets: notice
            .map(|notice| {
                notice
                    .user_fan_ticket
                    .iter()
                    .take(MAX_FAN_TICKET_USERS_PER_EVENT)
                    .map(link_mic_fan_ticket_user)
                    .collect()
            })
            .unwrap_or_default(),
    }))
}

fn link_mic_fan_ticket_user(row: &UserFanTicket) -> LinkMicFanTicketUser {
    let countdown = row.countdown_info.as_ref();
    let play = row.play_info.as_ref();
    LinkMicFanTicketUser {
        user_id: row.user_id,
        fan_ticket: count(row.fan_ticket),
        match_total_score: count(row.match_total_score),
        match_rank: row.match_rank,
        countdown_id: countdown.map(|info| info.countdown_id).unwrap_or(0),
        countdown_score: countdown.map(|info| count(info.score)).unwrap_or(0),
        countdown_target_score: countdown.map(|info| count(info.target_score)).unwrap_or(0),
        countdown_completion_progress_percent: countdown
            .map(|info| info.completion_progress_percent)
            .unwrap_or(0),
        play_id: play.map(|info| info.play_id).unwrap_or(0),
        play_scene: play.map(|info| info.play_scene).unwrap_or(0),
        play_score: play.map(|info| count(info.score)).unwrap_or(0),
        play_rank: play.map(|info| info.rank).unwrap_or(0),
        play_target_score: play.map(|info| count(info.target_score)).unwrap_or(0),
        play_user_tag: play.map(|info| info.user_tag).unwrap_or(0),
        icon_name: row.icon_name.clone(),
        animation_name: row.animation_name.clone(),
        ticket_ui_style: row.ticket_ui_style.clone(),
        completion_progress_percent: row.completion_progress_percent,
        top_guest_rank: row.top_guest_rank,
        ticket_ui_style_v2: row.ticket_ui_style_v2.clone(),
    }
}

pub(crate) fn gift_panel_update(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGiftPanelUpdateMessage::decode(payload)?;
    let gallery = message.gallery_data.as_ref();
    let goal = message.goal_data.as_ref();
    // Map-derived lists are sorted by key before capping so the retained
    // entries are deterministic (smallest keys first).
    let mut gallery_progress: Vec<_> = gallery
        .map(|gallery| gallery.progress.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    gallery_progress.sort_by_key(|(key, _)| **key);
    let mut goal_progress: Vec<_> = goal
        .map(|goal| goal.goal_progress.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    goal_progress.sort_by_key(|(key, _)| **key);
    let mut room_based: Vec<_> = message
        .room_based_gift_data
        .as_ref()
        .map(|data| data.room_based_gifts.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    room_based.sort_by_key(|(key, _)| **key);
    let mut room_based_gifts = Vec::new();
    for (room_id, gifts) in room_based {
        for gift in &gifts.gift_info {
            if room_based_gifts.len() >= MAX_GIFT_PANEL_ENTRIES_PER_EVENT {
                break;
            }
            room_based_gifts.push(GiftPanelRoomBasedGiftEntry {
                room_id: *room_id,
                gift_id: gift.id,
                price: count(gift.price),
            });
        }
        if room_based_gifts.len() >= MAX_GIFT_PANEL_ENTRIES_PER_EVENT {
            break;
        }
    }
    Ok(LiveEvent::GiftPanelUpdate(GiftPanelUpdateEvent {
        room_id: message.room_id,
        timestamp: message.timestamp,
        strategy_context: message.strategy_context,
        gallery_period: gallery.map(|gallery| gallery.period).unwrap_or(0),
        gallery_end_time_in_ms: gallery.map(|gallery| gallery.end_time_in_ms).unwrap_or(0),
        gallery_progress: gallery_progress
            .into_iter()
            .take(MAX_GIFT_PANEL_ENTRIES_PER_EVENT)
            .map(|(key, title)| GiftPanelGalleryProgressEntry {
                key: *key,
                goal_count: count(title.goal_count),
                current_sponsor_id: title.current_sponsor_id,
            })
            .collect(),
        goal_status: goal.map(|goal| goal.status).unwrap_or(0),
        goal_progress: goal_progress
            .into_iter()
            .take(MAX_GIFT_PANEL_ENTRIES_PER_EVENT)
            .map(|(key, progress)| GiftPanelGoalProgressEntry {
                key: *key,
                current_progress: count(progress.current_progress),
                target: count(progress.target),
                expired_timestamp_in_ms: progress.expired_timestamp_in_ms,
            })
            .collect(),
        room_based_gifts,
    }))
}

pub(crate) fn gift_dynamic_restriction(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGiftDynamicRestrictionMessage::decode(payload)?;
    let restriction = message.dynamic_restriction.as_ref();
    Ok(LiveEvent::GiftDynamicRestriction(
        GiftDynamicRestrictionEvent {
            scene_restriction: restriction
                .and_then(|restriction| restriction.scenes.as_ref())
                .map(|scenes| GiftSceneRestriction {
                    normal_hidden_gids: capped_ids(
                        &scenes.normal_hidden_gids,
                        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
                    ),
                    match_hidden_gids: capped_ids(
                        &scenes.match_hidden_gids,
                        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
                    ),
                    cohost_hidden_gids: capped_ids(
                        &scenes.cohost_hidden_gids,
                        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
                    ),
                    multiguest_hidden_gids: capped_ids(
                        &scenes.multiguest_hidden_gids,
                        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
                    ),
                }),
            receivers: restriction
                .map(|restriction| {
                    restriction
                        .receivers
                        .iter()
                        .take(MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT)
                        .map(|receiver| GiftReceiverRestriction {
                            user_id: receiver.user_id,
                            hidden_gids: capped_ids(
                                &receiver.hidden_gids,
                                MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
                            ),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        },
    ))
}

pub(crate) fn link_layer(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkLayerMessage::decode(payload)?;
    let content = link_layer_content(&message);
    Ok(LiveEvent::LinkLayer(LinkLayerEvent {
        message_type: message.message_type,
        channel_id: message.channel_id,
        scene: message.scene,
        source: message.source,
        centerized_idc: message.centerized_idc,
        rtc_room_id: message.rtc_room_id,
        version: message.version,
        linker_mode: message.linker_mode,
        wait_cross_data: message.wait_cross_data,
        content,
    }))
}

/// The summarised content block of a link-layer message: the first present
/// in wire-field order (see [`LinkLayerContentSummary`]). RTC extra info
/// and tokens are never read into the summary.
fn link_layer_content(message: &WebcastLinkLayerMessage) -> Option<LinkLayerContentSummary> {
    if let Some(content) = &message.create_channel_content {
        let mut summary = layer_summary("create_channel_content");
        let (user_id, room_id) = player_ids(content.owner.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.link_mic_id = content.owner_link_mic_id.clone();
        summary.linker_session_id = content.owner_linker_session_id.clone();
        return Some(summary);
    }
    if let Some(content) = &message.list_change_content {
        let mut summary = layer_summary("list_change_content");
        summary.content_type = content.r#type;
        summary.list_user_count = all_list_user_count(content.list.as_ref());
        summary.content_pos_count = content.content_pos.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.invite_content {
        let mut summary = layer_summary("invite_content");
        let (user_id, room_id) = player_ids(content.invitor.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        let (user_id, room_id) = player_ids(content.invitee.as_ref());
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.link_mic_id = content.invitor_link_mic_id.clone();
        summary.secondary_link_mic_id = content.invitee_link_mic_id.clone();
        summary.linker_session_id = content.invitee_linker_session_id.clone();
        summary.is_owner = content.is_owner;
        return Some(summary);
    }
    if let Some(content) = &message.apply_content {
        let mut summary = layer_summary("apply_content");
        let (user_id, room_id) = player_ids(content.applier.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.link_mic_id = content.applier_link_mic_id.clone();
        summary.linker_session_id = content.applier_linker_session_id.clone();
        return Some(summary);
    }
    if let Some(content) = &message.permit_apply_content {
        let mut summary = layer_summary("permit_apply_content");
        let (user_id, room_id) = player_ids(content.permiter.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        let (user_id, room_id) = player_ids(content.applier.as_ref());
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.link_mic_id = content.permiter_link_mic_id.clone();
        summary.secondary_link_mic_id = content.applier_link_mic_id.clone();
        summary.linker_session_id = content.applier_linker_session_id.clone();
        summary.reply_status = content.reply_status;
        summary.spot_count = content.spot_list.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.reply_invite_content {
        let mut summary = layer_summary("reply_invite_content");
        let (user_id, room_id) = player_ids(content.invitee.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        let (user_id, room_id) = player_ids(content.invite_operator_user.as_ref());
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.link_mic_id = content.invitee_link_mic_id.clone();
        summary.linker_session_id = content.invitee_linker_session_id.clone();
        summary.reply_status = content.reply_status;
        summary.spot_count = content.spot_list.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.kick_out_content {
        let mut summary = layer_summary("kick_out_content");
        let (user_id, room_id) = player_ids(content.offliner.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.linker_session_id = content.offliner_linker_session_id.clone();
        summary.reason = i64::from(content.kickout_reason);
        summary.spot_count = content.spot_list.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.cancel_apply_content {
        let mut summary = layer_summary("cancel_apply_content");
        let (user_id, room_id) = player_ids(content.applier.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.link_mic_id = content.applier_link_mic_id.clone();
        summary.linker_session_id = content.applier_linker_session_id.clone();
        return Some(summary);
    }
    if let Some(content) = &message.cancel_invite_content {
        let mut summary = layer_summary("cancel_invite_content");
        let (user_id, room_id) = player_ids(content.invitor.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        let (user_id, room_id) = player_ids(content.invitee.as_ref());
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.link_mic_id = content.invitor_link_mic_id.clone();
        summary.secondary_link_mic_id = content.invitee_link_mic_id.clone();
        summary.linker_session_id = content.invitee_linker_session_id.clone();
        summary.invite_seq_id = content.invite_seq_id;
        return Some(summary);
    }
    if let Some(content) = &message.leave_content {
        let mut summary = layer_summary("leave_content");
        let (user_id, room_id) = player_ids(content.leaver.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.linker_session_id = content.leaver_linker_session_id.clone();
        summary.reason = content.leave_reason;
        summary.spot_count = content.spot_list.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.finish_content {
        let mut summary = layer_summary("finish_content");
        let (user_id, room_id) = player_ids(content.owner.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.reason = content.finish_reason;
        return Some(summary);
    }
    if let Some(content) = &message.join_direct_content {
        let mut summary = layer_summary("join_direct_content");
        if let Some(joiner) = &content.joiner {
            let (user_id, room_id) = player_ids(joiner.user.as_ref());
            summary.primary_user_id = user_id;
            summary.primary_room_id = room_id;
            summary.link_mic_id = joiner.linkmic_id.clone();
            summary.linker_session_id = joiner.linker_session_id.clone();
        }
        summary.list_user_count = all_list_user_count(content.all_users.as_ref());
        return Some(summary);
    }
    if let Some(content) = &message.join_group_content {
        let mut summary = layer_summary("join_group_content");
        let (channel_id, user_id, room_id) = group_player_ids(content.join_user.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.group_channel_id =
            group_channel_all_user_channel(content.group_user.as_ref(), channel_id);
        summary.content_type = content.r#type;
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        return Some(summary);
    }
    if let Some(content) = &message.permit_group_content {
        let mut summary = layer_summary("permit_group_content");
        let (channel_id, user_id, room_id) = group_player_ids(content.approver.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.group_channel_id =
            group_channel_all_user_channel(content.group_user.as_ref(), channel_id);
        summary.reply_status = content.agree_status;
        summary.content_type = content.r#type;
        summary.permit_group_type = content.permit_group_type;
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        return Some(summary);
    }
    if let Some(content) = &message.cancel_group_content {
        let mut summary = layer_summary("cancel_group_content");
        let (channel_id, user_id, room_id) = group_player_ids(content.operator.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        let (user_id, room_id) = content
            .leaver
            .first()
            .map(|leaver| player_ids(leaver.user.as_ref()))
            .unwrap_or_default();
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.group_channel_id =
            group_channel_all_user_channel(content.group_user.as_ref(), channel_id);
        summary.content_type = content.r#type;
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        return Some(summary);
    }
    if let Some(content) = &message.leave_group_content {
        let mut summary = layer_summary("leave_group_content");
        let (_channel_id, user_id, room_id) = group_player_ids(content.operator.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.group_channel_id = content.group_channel_id;
        summary.leave_source = content.leave_source.clone();
        return Some(summary);
    }
    if let Some(content) = &message.p2p_group_change_content {
        let mut summary = layer_summary("p2p_group_change_content");
        summary.group_channel_id = group_channel_all_user_channel(content.group_user.as_ref(), 0);
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        summary.content_pos_count = content.content_pos.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.group_change_content {
        let mut summary = layer_summary("group_change_content");
        summary.group_channel_id = group_channel_all_user_channel(content.group_user.as_ref(), 0);
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        return Some(summary);
    }
    if let Some(content) = &message.join_group_direct_content {
        let mut summary = layer_summary("join_group_direct_content");
        summary.group_channel_id = group_channel_all_user_channel(content.group_user.as_ref(), 0);
        summary.group_user_count = group_channel_all_user_count(content.group_user.as_ref());
        summary.content_pos_count = content.content_pos.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.join_room_direct_content {
        let mut summary = layer_summary("join_room_direct_content");
        let (user_id, room_id) = player_ids(content.joiner.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.link_mic_id = content.joiner_link_mic_id.clone();
        summary.spot_count = content.spot_list.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.link_envelope_content {
        let mut summary = layer_summary("link_envelope_content");
        let (user_id, room_id, link_mic_id, channel_id) =
            link_user_identity(content.sender.as_ref());
        summary.primary_user_id = user_id;
        summary.primary_room_id = room_id;
        summary.link_mic_id = link_mic_id;
        summary.group_channel_id = channel_id;
        let (user_id, room_id, link_mic_id, _) = link_user_identity(content.receiver.as_ref());
        summary.secondary_user_id = user_id;
        summary.secondary_room_id = room_id;
        summary.secondary_link_mic_id = link_mic_id;
        summary.content_type = content
            .message_payload
            .as_ref()
            .map(|payload| payload.message_type)
            .unwrap_or(0);
        return Some(summary);
    }
    if let Some(content) = &message.business_content {
        let mut summary = layer_summary("business_content");
        summary.over_length = content.over_length;
        summary.has_multi_live_content = content.multi_live_content.is_some();
        summary.has_cohost_content = content.cohost_content.is_some();
        return Some(summary);
    }
    None
}

fn layer_summary(block: &str) -> LinkLayerContentSummary {
    LinkLayerContentSummary {
        block: block.to_owned(),
        ..Default::default()
    }
}

fn player_ids(player: Option<&Player>) -> (i64, i64) {
    player
        .map(|player| (player.user_id, player.room_id))
        .unwrap_or_default()
}

fn group_player_ids(player: Option<&GroupPlayer>) -> (i64, i64, i64) {
    // (channel_id, user_id, room_id)
    player
        .map(|player| {
            let (user_id, room_id) = player_ids(player.user.as_ref());
            (player.channel_id, user_id, room_id)
        })
        .unwrap_or_default()
}

fn link_user_identity(
    identity: Option<&ttl_live_proto::webcast::linkmic::common::LinkUserIdentity>,
) -> (i64, i64, String, i64) {
    identity
        .map(|identity| {
            let (user_id, room_id) = player_ids(identity.player.as_ref());
            (
                user_id,
                room_id,
                identity.link_mic_id.clone(),
                identity.channel_id,
            )
        })
        .unwrap_or_default()
}

fn all_list_user_count(list: Option<&AllListUser>) -> u64 {
    list.map(|list| {
        (list.linked_list.len()
            + list.applied_list.len()
            + list.invited_list.len()
            + list.ready_list.len()) as u64
    })
    .unwrap_or(0)
}

fn group_channel_all_user_count(group: Option<&GroupChannelAllUser>) -> u64 {
    group.map(|group| group.user.len() as u64).unwrap_or(0)
}

fn group_channel_all_user_channel(group: Option<&GroupChannelAllUser>, fallback: i64) -> i64 {
    group
        .map(|group| group.group_channel_id)
        .unwrap_or(fallback)
}

pub(crate) fn link_message(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMessage::decode(payload)?;
    let content = link_message_content(&message);
    Ok(LiveEvent::LinkMessage(LinkMessageEvent {
        message_type: message.message_type,
        linker_id: message.linker_id,
        scene: message.scene,
        extra: message.extra,
        expire_timestamp: message.expire_timestamp,
        transfer_extra: message.transfer_extra,
        version: message.version,
        content,
    }))
}

/// The summarised content block of a linker message: the first present in
/// wire-field order (see [`LinkMessageContentSummary`]). RTC ext info and
/// linkmic access blobs are never read into the summary.
fn link_message_content(message: &WebcastLinkMessage) -> Option<LinkMessageContentSummary> {
    if let Some(content) = &message.invite_content {
        let mut summary = link_summary("invite_content");
        summary.from_user_id = content.from_user_id;
        summary.from_room_id = content.from_room_id;
        summary.sec_from_user_id = content.sec_from_user_id.clone();
        summary.vendor = content.vendor;
        summary.required_mic_idx = content.required_mic_idx;
        summary.anchor_multi_live_enum = content.anchor_multi_live_enum;
        return Some(summary);
    }
    if let Some(content) = &message.reply_content {
        let mut summary = link_summary("reply_content");
        summary.from_user_id = content.from_user_id;
        summary.from_room_id = content.from_room_id;
        summary.to_user_id = content.to_user_id;
        summary.link_type = content.link_type;
        summary.reply_status = content.reply_status;
        summary.action_id = content.action_id;
        summary.source_type = content.source_type;
        summary.anchor_multi_live_enum = content.anchor_multi_live_enum;
        return Some(summary);
    }
    if let Some(content) = &message.create_content {
        let mut summary = link_summary("create_content");
        summary.user_id = content.owner_id;
        summary.room_id = content.owner_room_id;
        summary.link_type = content.link_type;
        return Some(summary);
    }
    if message.close_content.is_some() {
        return Some(link_summary("close_content"));
    }
    if let Some(content) = &message.enter_content {
        let mut summary = link_summary("enter_content");
        summary.linked_user_count = content.linked_users.len() as u64;
        summary.anchor_multi_live_enum = content.anchor_multi_live_enum;
        return Some(summary);
    }
    if let Some(content) = &message.leave_content {
        let mut summary = link_summary("leave_content");
        summary.user_id = content.user_id;
        summary.from_user_id = content.send_leave_uid;
        summary.link_mic_id_str = content.linkmic_id_str.clone();
        summary.leave_reason = content.leave_reason;
        return Some(summary);
    }
    if let Some(content) = &message.cancel_content {
        let mut summary = link_summary("cancel_content");
        summary.from_user_id = content.from_user_id;
        summary.to_user_id = content.to_user_id;
        summary.cancel_type = content.cancel_type;
        summary.action_id = content.action_id;
        return Some(summary);
    }
    if let Some(content) = &message.kick_out_content {
        let mut summary = link_summary("kick_out_content");
        summary.from_user_id = content.from_user_id;
        summary.kickout_reason = content.kickout_reason;
        return Some(summary);
    }
    if let Some(content) = &message.linked_list_change_content {
        let mut summary = link_summary("linked_list_change_content");
        summary.linked_user_count = content.linked_users.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.update_user_content {
        let mut summary = link_summary("update_user_content");
        summary.from_user_id = content.from_user_id;
        summary.to_user_id = content.to_user_id;
        return Some(summary);
    }
    if message.waiting_list_change_content.is_some() {
        return Some(link_summary("waiting_list_change_content"));
    }
    if let Some(content) = &message.mute_content {
        let mut summary = link_summary("mute_content");
        summary.user_id = content.user_id;
        summary.mute_status = content.mute_status;
        return Some(summary);
    }
    if let Some(content) = &message.random_match_content {
        let mut summary = link_summary("random_match_content");
        summary.user_id = content.user.as_ref().map(|user| user.id).unwrap_or(0);
        summary.room_id = content.room_id;
        summary.invite_type = content.invite_type;
        summary.match_id = content.match_id.clone();
        summary.inner_channel_id = content.inner_channel_id;
        summary.source_type = content.source_type;
        summary.group_channel_id = content.group_channel_id;
        summary.play_type = content.play_type;
        return Some(summary);
    }
    if let Some(content) = &message.update_user_setting_content {
        let mut summary = link_summary("update_user_setting_content");
        summary.reset_point_after_leave = content.reset_point_after_leave;
        return Some(summary);
    }
    if let Some(content) = &message.mic_idx_update_content {
        let mut summary = link_summary("mic_idx_update_content");
        if let Some(info) = &content.mic_idx_update_info {
            summary.op = info.op;
            summary.user_id = info.user_id;
            summary.mic_idx = info.mic_idx;
        }
        return Some(summary);
    }
    if let Some(content) = &message.list_change_content {
        let mut summary = link_summary("list_change_content");
        summary.linked_user_count = (content.linked_users.len()
            + content.applied_users.len()
            + content.connecting_users.len()) as u64;
        return Some(summary);
    }
    if let Some(content) = &message.cohost_list_change_content {
        let mut summary = link_summary("cohost_list_change_content");
        summary.linked_user_count = content.users.len() as u64;
        return Some(summary);
    }
    if let Some(content) = &message.media_change_content {
        let mut summary = link_summary("media_change_content");
        summary.op = content.op;
        summary.to_user_id = content.to_user_id;
        summary.user_id = content.anchor_id;
        summary.room_id = content.room_id;
        summary.change_scene = content.change_scene;
        return Some(summary);
    }
    if let Some(content) = &message.reply_accept_notice_content {
        let mut summary = link_summary("reply_accept_notice_content");
        summary.from_user_id = content.from_user_id;
        summary.from_room_id = content.from_room_id;
        summary.to_user_id = content.to_user_id;
        return Some(summary);
    }
    if let Some(content) = &message.sys_kick_out_content {
        let mut summary = link_summary("sys_kick_out_content");
        summary.user_id = content.user_id;
        summary.link_mic_id_str = content.linkmic_id_str.clone();
        return Some(summary);
    }
    if let Some(content) = &message.user_toast_content {
        let mut summary = link_summary("user_toast_content");
        summary.user_id = content.user_id;
        summary.room_id = content.room_id;
        summary.display_text = text_string(content.display_text.as_ref());
        summary.leaved_user_id = content.leaved_user_id;
        return Some(summary);
    }
    None
}

fn link_summary(block: &str) -> LinkMessageContentSummary {
    LinkMessageContentSummary {
        block: block.to_owned(),
        ..Default::default()
    }
}

pub(crate) fn link_mic_layout_state(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicLayoutStateMessage::decode(payload)?;
    let biz_layout = message.biz_layout_state.as_ref();
    let multi_guest = biz_layout.and_then(|layout| layout.multi_guest_biz_layout_extra.as_ref());
    Ok(LiveEvent::LinkMicLayoutState(LinkMicLayoutStateEvent {
        channel_id: message.channel_id,
        scene: message.scene,
        version: message.version,
        has_multi_guest_biz_layout_extra: multi_guest.is_some(),
        has_co_host_biz_layout_extra: biz_layout
            .map(|layout| layout.co_host_biz_layout_extra.is_some())
            .unwrap_or(false),
        just_dance_song_title: multi_guest
            .and_then(|extra| extra.just_dance_layout_extra.as_ref())
            .map(|extra| extra.just_dance_song_title.clone())
            .unwrap_or_default(),
        spot_count: message.biz_spot_list.len() as u64,
        spots: message
            .biz_spot_list
            .iter()
            .take(MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT)
            .map(link_mic_layout_spot)
            .collect(),
    }))
}

fn link_mic_layout_spot(spot: &BizSpotInfo) -> LinkMicLayoutSpot {
    let extra = spot.biz_spot_extra.as_ref();
    let multi = extra.and_then(|extra| extra.multi_guest_biz_spot_extra.as_ref());
    let sound = multi.and_then(|extra| extra.sound_ware_effect_extra.as_ref());
    LinkMicLayoutSpot {
        spot_id: spot.spot_id,
        pos_identity_type: spot
            .pos_identity
            .as_ref()
            .map(|pos| pos.r#type)
            .unwrap_or(0),
        pos_identity_value: spot
            .pos_identity
            .as_ref()
            .map(|pos| pos.value.clone())
            .unwrap_or_default(),
        has_multi_guest_biz_spot_extra: multi.is_some(),
        has_co_host_biz_spot_extra: extra
            .map(|extra| extra.co_host_biz_spot_extra.is_some())
            .unwrap_or(false),
        has_sound_ware_effect_extra: sound.is_some(),
        sound_ware_static_image_name: sound
            .map(|sound| sound.static_image_name.clone())
            .unwrap_or_default(),
        sound_ware_dynamic_image_name: sound
            .map(|sound| sound.dynamic_image_name.clone())
            .unwrap_or_default(),
        sound_ware_user_right_id: sound.map(|sound| sound.user_right_id).unwrap_or(0),
        sound_ware_right_id: sound.map(|sound| sound.right_id).unwrap_or(0),
        has_just_dance_extra: multi
            .map(|extra| extra.just_dance_extra.is_some())
            .unwrap_or(false),
    }
}

fn battle_setting_summary(setting: Option<&BattleSetting>) -> Option<BattleSettingSummary> {
    setting.map(|setting| {
        let gift_mode = setting.gift_mode_meta.as_ref();
        BattleSettingSummary {
            battle_id: setting.battle_id,
            channel_id: setting.channel_id,
            start_time_ms: setting.start_time_ms,
            end_time_ms: setting.end_time_ms,
            duration: setting.duration,
            extra_duration_second: setting.extra_duration_second,
            status: setting.status,
            invite_type: setting.invite_type,
            battle_type: setting.battle_type,
            scene: setting.scene,
            source_type: setting.source_type,
            ice_showdown_setting: setting.ice_showdown_setting,
            gameplay_option: setting.gameplay_option,
            gift_mode_gift_id: gift_mode.map(|meta| meta.gift_id).unwrap_or(0),
            gift_mode_gift_name_key: gift_mode
                .map(|meta| meta.gift_name_key.clone())
                .unwrap_or_default(),
            gift_mode_gift_icon_url: gift_mode
                .and_then(|meta| first_model_image_url(meta.gift_icon_image.as_ref())),
        }
    })
}

fn battle_army_user(user: &BattleUserArmy) -> BattleArmyUser {
    BattleArmyUser {
        user_id: user.user_id,
        user_id_str: user.user_id_str.clone(),
        nickname: user.nickname.clone(),
        score: count(user.score),
        diamond_score: count(user.diamond_score),
        enigma_score: count(user.enigma_score),
        is_enigma: user.is_enigma,
        avatar_url: first_model_image_url(user.avatar_thumb.as_ref()),
    }
}

fn battle_army_entry(key: i64, armies: Option<&BattleUserArmies>) -> BattleArmyEntry {
    BattleArmyEntry {
        key,
        hostscore: armies.map(|armies| count(armies.hostscore)).unwrap_or(0),
        anchor_id_str: armies
            .map(|armies| armies.anchor_id_str.clone())
            .unwrap_or_default(),
        host_enigma_score: armies
            .map(|armies| count(armies.host_enigma_score))
            .unwrap_or(0),
        host_enigma_uv: armies
            .map(|armies| count(armies.host_enigma_uv))
            .unwrap_or(0),
        user_count: armies
            .map(|armies| armies.user_armies.len() as u64)
            .unwrap_or(0),
        users: armies
            .map(|armies| {
                armies
                    .user_armies
                    .iter()
                    .take(MAX_BATTLE_USERS_PER_EVENT)
                    .map(battle_army_user)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn battle_team_user(user: &BattleTeamUser) -> BattleTeamUserSummary {
    BattleTeamUserSummary {
        user_id: user.user_id,
        user_id_str: user.user_id_str.clone(),
        score: count(user.score),
        enigma_score: count(user.enigma_score),
    }
}

fn battle_team_army_summary(team: &BattleTeamUserArmies) -> BattleTeamArmySummary {
    let armies = team.user_armies.as_ref();
    BattleTeamArmySummary {
        team_id: team.team_id,
        team_total_score: count(team.team_total_score),
        host_rank: team.host_rank,
        team_total_enigma_score: count(team.team_total_enigma_score),
        team_total_enigma_uv: count(team.team_total_enigma_uv),
        team_user_count: team.team_user.len() as u64,
        team_users: team
            .team_user
            .iter()
            .take(MAX_BATTLE_USERS_PER_EVENT)
            .map(battle_team_user)
            .collect(),
        army_hostscore: armies.map(|armies| count(armies.hostscore)).unwrap_or(0),
        army_anchor_id_str: armies
            .map(|armies| armies.anchor_id_str.clone())
            .unwrap_or_default(),
        army_host_enigma_score: armies
            .map(|armies| count(armies.host_enigma_score))
            .unwrap_or(0),
        army_host_enigma_uv: armies
            .map(|armies| count(armies.host_enigma_uv))
            .unwrap_or(0),
        army_user_count: armies
            .map(|armies| armies.user_armies.len() as u64)
            .unwrap_or(0),
        army_users: armies
            .map(|armies| {
                armies
                    .user_armies
                    .iter()
                    .take(MAX_BATTLE_USERS_PER_EVENT)
                    .map(battle_army_user)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

pub(crate) fn link_mic_armies(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicArmies::decode(payload)?;
    // Map order is arbitrary; sorting by key keeps the capped list
    // deterministic (smallest keys retained when truncated).
    let mut armies: Vec<_> = message.armies.iter().collect();
    armies.sort_by_key(|(key, _)| **key);
    Ok(LiveEvent::LinkMicArmies(LinkMicArmiesEvent {
        battle_id: message.battle_id,
        channel_id: message.channel_id,
        send_gift_success_time: message.send_gift_success_time,
        update_battle_score_time: message.update_battle_score_time,
        trigger_reason: message.trigger_reason,
        from_user_id: message.from_user_id,
        gift_id: message.gift_id,
        gift_count: count(i64::from(message.gift_count)),
        total_diamond_count: count(i64::from(message.total_diamond_count)),
        repeat_count: count(i64::from(message.repeat_count)),
        trigger_critical_strike: message.trigger_critical_strike,
        has_team_match_mvp_sfx: message.has_team_match_mvp_sfx,
        log_id: message.log_id,
        gift_icon_image_url: first_model_image_url(message.gift_icon_image.as_ref()),
        battle_settings: battle_setting_summary(message.battle_settings.as_ref()),
        armies: armies
            .into_iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|(key, armies)| battle_army_entry(*key, Some(armies)))
            .collect(),
        team_armies: message
            .team_armies
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(battle_team_army_summary)
            .collect(),
    }))
}

pub(crate) fn link_mic_battle(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicBattle::decode(payload)?;
    let mut battle_results: Vec<_> = message.battle_result.iter().collect();
    battle_results.sort_by_key(|(key, _)| **key);
    let mut battle_combos: Vec<_> = message.battle_combo_v2.iter().collect();
    battle_combos.sort_by_key(|(key, _)| **key);
    Ok(LiveEvent::LinkMicBattle(LinkMicBattleEvent {
        battle_id: message.battle_id,
        action: message.action,
        invitee_gift_permission_type: message.invitee_gift_permission_type,
        bubble_text: message.bubble_text,
        action_by_user_id: message.action_by_user_id,
        battle_settings: battle_setting_summary(message.battle_settings.as_ref()),
        battle_results: battle_results
            .into_iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|(key, result)| battle_result_summary(*key, result))
            .collect(),
        armies: message
            .armies
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|wrapper| battle_army_entry(wrapper.key, wrapper.value.as_ref()))
            .collect(),
        anchors_info: message
            .anchors_info
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(battle_anchor_summary)
            .collect(),
        supported_actions: message
            .supported_actions
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|wrapper| BattleSupportedAction {
                key: wrapper.key,
                supported: wrapper.value,
            })
            .collect(),
        battle_combos: battle_combos
            .into_iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|(key, combo)| battle_combo_summary(*key, combo))
            .collect(),
        team_members: message
            .team_member
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|member| BattleTeamMemberSummary {
                team_id: member.team_id,
                user_count: member.user_id.len() as u64,
                user_ids: capped_ids(&member.user_id, MAX_BATTLE_USERS_PER_EVENT),
            })
            .collect(),
        invitee_permissions: message
            .invitees_gift_permission_type
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(|permission| BattleInviteePermissionSummary {
                user_id: permission.user_id,
                gift_permission_type: permission.gift_permission_type,
            })
            .collect(),
        team_results: message
            .team_battle_result
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(battle_team_result_summary)
            .collect(),
        team_armies: message
            .team_armies
            .iter()
            .take(MAX_BATTLE_ENTRIES_PER_EVENT)
            .map(battle_team_army_summary)
            .collect(),
    }))
}

fn battle_result_summary(key: i64, result: &BattleResult) -> BattleResultSummary {
    BattleResultSummary {
        key,
        user_id: result.user_id,
        result: result.result,
        score: count(result.score),
        diamond_score: count(result.diamond_score),
        enigma_score: count(result.enigma_score),
        enigma_uv: count(result.enigma_uv),
    }
}

fn battle_anchor_summary(
    wrapper: &ttl_live_proto::webcast::model::message::battle::BattleUserInfoWrapper,
) -> BattleAnchorSummary {
    let value = wrapper.value.as_ref();
    let user = value.and_then(|value| value.user.as_ref());
    BattleAnchorSummary {
        key: wrapper.key,
        user_id: user.map(|user| user.user_id).unwrap_or(0),
        nick_name: user.map(|user| user.nick_name.clone()).unwrap_or_default(),
        display_id: user.map(|user| user.display_id.clone()).unwrap_or_default(),
        room_id: user.map(|user| user.room_id).unwrap_or(0),
        invitation_role: user.map(|user| user.invitation_role).unwrap_or(0),
        avatar_url: user.and_then(|user| first_model_image_url(user.avatar_thumb.as_ref())),
        tag_count: value.map(|value| value.tags.len() as u64).unwrap_or(0),
    }
}

fn battle_combo_summary(key: i64, combo: &BattleComboInfo) -> BattleComboSummary {
    BattleComboSummary {
        key,
        user_id: combo.user_id,
        user_id_str: combo.user_id_str.clone(),
        combo_status: combo.combo_status,
        combo_count: count(combo.combo_count),
        combo_count_str: combo.combo_count_str.clone(),
        combo_type: combo.combo_type,
        combo_icon_url: combo.combo_icon_url.clone(),
    }
}

fn battle_team_result_summary(result: &BattleTeamResult) -> BattleTeamResultSummary {
    BattleTeamResultSummary {
        team_id: result.team_id,
        result: result.result,
        total_score: count(result.total_score),
        total_enigma_score: count(result.total_enigma_score),
        total_enigma_uv: count(result.total_enigma_uv),
        user_count: result.team_user.len() as u64,
        team_users: result
            .team_user
            .iter()
            .take(MAX_BATTLE_USERS_PER_EVENT)
            .map(battle_team_user)
            .collect(),
    }
}

/// Flattens one `*_card_info` detail (or a `CommonCardInfo`) into the
/// shared card summary fields. The many card types repeat these fields;
/// each call site passes its own block's values.
#[allow(clippy::too_many_arguments)]
fn fill_card_info(
    event: &mut LinkMicBattleItemCardEvent,
    card_name_key: &str,
    card_image: Option<&ImageModel>,
    send_time_sec: i64,
    effect_last_duration: i64,
    effect_time_sec: i64,
    to_anchor_id: i64,
    send_user: Option<&BattleUserInfo>,
) {
    event.card_name_key = card_name_key.to_owned();
    event.card_image_url = first_model_image_url(card_image);
    event.card_send_time_sec = send_time_sec;
    event.card_effect_last_duration = effect_last_duration;
    event.card_effect_time_sec = effect_time_sec;
    event.card_to_anchor_id = to_anchor_id;
    let user = send_user.and_then(|send_user| send_user.user.as_ref());
    event.card_send_user_id = user.map(|user| user.user_id).unwrap_or(0);
    event.card_send_user_nick_name = user.map(|user| user.nick_name.clone()).unwrap_or_default();
}

fn fill_card_common(event: &mut LinkMicBattleItemCardEvent, common: &CommonCardInfo) {
    fill_card_info(
        event,
        &common.card_name_key,
        common.card_image.as_ref(),
        common.send_time_sec,
        common.effect_last_duration,
        common.effect_time_sec,
        common.to_anchor_id,
        common.send_user.as_ref(),
    );
}

pub(crate) fn link_mic_battle_item_card(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicBattleItemCard::decode(payload)?;
    let mut event = LinkMicBattleItemCardEvent {
        battle_id: message.battle_id,
        msg_type: message.msg_type,
        award_reason: message.award_reason,
        ..Default::default()
    };
    if let Some(card) = &message.card_obtain_guide {
        event.content_block = Some("card_obtain_guide".to_owned());
        event.card_obtain_guide_not_in_use = card.not_in_use;
    } else if let Some(card) = &message.use_critical_strike_card {
        event.content_block = Some("use_critical_strike_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
            event.critical_strike_rate_low = info.critical_strike_rate_low;
            event.critical_strike_rate_high = info.critical_strike_rate_high;
            event.card_multiple = info.multiple;
        }
    } else if let Some(card) = &message.use_smoke_card {
        event.content_block = Some("use_smoke_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
        }
    } else if let Some(card) = &message.award_card_notice {
        event.content_block = Some("award_card_notice".to_owned());
        event.card_display_content = text_string(card.display_content.as_ref());
        event.awarded_user_count = card.awarded_users.len() as u64;
    } else if let Some(card) = &message.use_extra_time_card {
        event.content_block = Some("use_extra_time_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
            event.extra_duration_sec = info.extra_duration_sec;
        }
    } else if let Some(card) = &message.use_special_effect_card {
        event.content_block = Some("use_special_effect_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        event.effect_type = card.effect_type;
        event.affected_anchor_pair_count = card.affected_anchor_pairs.len() as u64;
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
        }
    } else if let Some(card) = &message.use_potion_card {
        event.content_block = Some("use_potion_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
        }
    } else if let Some(card) = &message.use_wave_card {
        event.content_block = Some("use_wave_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            fill_card_info(
                &mut event,
                &info.card_name_key,
                info.card_image.as_ref(),
                info.send_time_sec,
                info.effect_last_duration,
                info.effect_time_sec,
                info.to_anchor_id,
                info.send_user.as_ref(),
            );
        }
    } else if let Some(card) = &message.special_effect_notice {
        event.content_block = Some("special_effect_notice".to_owned());
        event.special_score = count(card.score);
        event.special_from_user_id = card.from_user_id;
        event.card_anchor_id = card.to_anchor_id;
        event.effect_type = card.effect_type;
        event.affected_anchor_pair_count = card.affected_anchor_pairs.len() as u64;
    } else if let Some(card) = &message.use_top2_card {
        event.content_block = Some("use_top2_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(common) = card
            .card_info
            .as_ref()
            .and_then(|info| info.common.as_ref())
        {
            fill_card_common(&mut event, common);
        }
    } else if let Some(card) = &message.use_top3_card {
        event.content_block = Some("use_top3_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(common) = card
            .card_info
            .as_ref()
            .and_then(|info| info.common.as_ref())
        {
            fill_card_common(&mut event, common);
        }
    } else if let Some(card) = &message.use_vault_glove_card {
        event.content_block = Some("use_vault_glove_card".to_owned());
        event.card_anchor_id = card.anchor_id;
        event.card_display_content = text_string(card.display_content.as_ref());
        if let Some(info) = &card.card_info {
            if let Some(common) = info.common.as_ref() {
                fill_card_common(&mut event, common);
            }
            if event.card_name_key.is_empty() {
                event.card_name_key = info.gift_name_key.clone();
            }
            event.critical_strike_rate_low = info.critical_strike_rate_low;
            event.critical_strike_rate_high = info.critical_strike_rate_high;
            event.card_multiple = info.multiple;
            event.card_multiple_other = info.multiple_other;
        }
    }
    Ok(LiveEvent::LinkMicBattleItemCard(event))
}

pub(crate) fn link_mic_battle_punish_finish(
    payload: &[u8],
) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkMicBattlePunishFinish::decode(payload)?;
    Ok(LiveEvent::LinkMicBattlePunishFinish(
        LinkMicBattlePunishFinishEvent {
            channel_id: message.channel_id,
            op_uid: message.op_uid,
            reason: message.reason,
            battle_id: message.battle_id,
            battle_settings: battle_setting_summary(message.battle_settings.as_ref()),
        },
    ))
}

pub(crate) fn link_mic_battle_task(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkmicBattleTaskMessage::decode(payload)?;
    let mut event = LinkMicBattleTaskEvent {
        battle_id: message.battle_id,
        task_message_type: message.task_message_type,
        ..Default::default()
    };
    if let Some(start) = &message.start {
        event.content_block = Some("start".to_owned());
        if let Some(config) = start.config.as_ref() {
            event.preview_start_time = config.preview_start_time;
            event.preview_start_timestamp = config.preview_start_timestamp;
            event.preview_config_count = config.preview_config.len() as u64;
            event.gift_amount_guide_count = config.gift_amount_guide.len() as u64;
        }
    } else if let Some(update) = &message.task_update {
        event.content_block = Some("task_update".to_owned());
        event.progress = count(update.progress);
        event.from_user_id = update.from_user_id;
        event.prompt_key = update.prompt_key.clone();
        event.log_id = update.log_id.clone();
    } else if let Some(settle) = &message.task_settle {
        event.content_block = Some("task_settle".to_owned());
        event.result = settle.result;
        event.reward_start_time = settle.reward_start_time;
        event.reward_start_timestamp = settle.reward_start_timestamp;
    } else if let Some(reward) = &message.reward {
        event.content_block = Some("reward".to_owned());
        event.reward_status = reward.status;
        event.prompt_key = reward
            .prompt
            .as_ref()
            .map(|prompt| prompt.prompt_key.clone())
            .unwrap_or_default();
    }
    Ok(LiveEvent::LinkMicBattleTask(event))
}

pub(crate) fn link_state(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLinkStateMessage::decode(payload)?;
    Ok(LiveEvent::LinkState(LinkStateEvent {
        channel_id: message.channel_id,
        scene: message.scene,
        version: message.version,
        need_ack: message.need_ack,
        client_send_time: message.client_send_time,
        state_type: message.state_type,
        linker_mode: message.linker_mode,
        wallpaper_url: message.wallpaper_url,
        background_sticker_id: message
            .background
            .as_ref()
            .map(|background| background.sticker_id.clone())
            .unwrap_or_default(),
        has_background: message.background.is_some(),
        layout: message.layout.as_ref().map(link_state_layout),
        user_state_count: message.user_states.len() as u64,
        user_states: message
            .user_states
            .iter()
            .take(MAX_LINK_STATE_USER_STATES_PER_EVENT)
            .map(link_state_user_state)
            .collect(),
        ui_positions: message
            .ui_pos
            .iter()
            .take(MAX_LINK_STATE_UI_POSITIONS_PER_EVENT)
            .map(|pos| LinkStatePosIdentity {
                identity_type: pos.r#type,
                value: pos.value.clone(),
            })
            .collect(),
        spot_count: message.spot_list.len() as u64,
        spots: message
            .spot_list
            .iter()
            .take(MAX_LINK_STATE_SPOTS_PER_EVENT)
            .map(link_state_spot)
            .collect(),
        audio_muted_remote_channels: capped_ids(
            &message.audio_muted_remote_channels,
            MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT,
        ),
    }))
}

fn link_state_layout(layout: &LayoutState) -> LinkStateLayoutSummary {
    let multi = layout.multi_guest_layout_extra.as_ref();
    let cohost = layout.cohost_layout_extra.as_ref();
    LinkStateLayoutSummary {
        layout_id: layout.layout_id.clone(),
        layout_key: layout.layout_key.clone(),
        has_multi_guest_layout_extra: multi.is_some(),
        multi_guest_origin_layout_style: multi.map(|extra| extra.origin_layout_style).unwrap_or(0),
        multi_guest_current_layout_style: multi
            .map(|extra| extra.current_layout_style)
            .unwrap_or(0),
        multi_guest_origin_max_position: multi.map(|extra| extra.origin_max_position).unwrap_or(0),
        multi_guest_current_max_position: multi
            .map(|extra| extra.current_max_position)
            .unwrap_or(0),
        multi_guest_enlarge_status: multi.map(|extra| extra.enlarge_status).unwrap_or(0),
        multi_guest_current_panel_layout_type: multi
            .map(|extra| extra.current_panel_layout_type)
            .unwrap_or(0),
        has_cohost_layout_extra: cohost.is_some(),
        cohost_is_zoom_layout: cohost.map(|extra| extra.is_zoom_layout).unwrap_or(0),
        cohost_offset_y: cohost.map(|extra| extra.offset_y).unwrap_or(0),
        cohost_scene: cohost.map(|extra| extra.scene).unwrap_or(0),
        cohost_local_layout_only: cohost.map(|extra| extra.local_layout_only).unwrap_or(false),
        cohost_is_enlarge_mode: cohost.map(|extra| extra.is_enlarge_mode).unwrap_or(0),
        cohost_disable_match_component: cohost
            .map(|extra| extra.disable_match_component)
            .unwrap_or(false),
        cohost_rematch_spot_id: cohost.map(|extra| extra.rematch_spot_id).unwrap_or(0),
    }
}

fn link_state_user_state(state: &LinkUserState) -> LinkStateUserState {
    let player = state.user.as_ref();
    let pos = state.pos.as_ref();
    let link = pos.and_then(|pos| pos.link.as_ref());
    LinkStateUserState {
        user_id: player.map(|player| player.user_id).unwrap_or(0),
        room_id: player.map(|player| player.room_id).unwrap_or(0),
        link_mic_id: state.linkmic_id.clone(),
        pos_type: pos.map(|pos| pos.r#type).unwrap_or(0),
        pos_position: link.map(|link| link.position).unwrap_or(0),
        pos_opt: link.map(|link| link.opt).unwrap_or(0),
        linked_time_nano: state.linked_time_nano,
        online_user_state: state.online_user_state,
        audio_muted: state.audio_muted,
        video_muted: state.video_muted,
        rtc_connection: state.rtc_connection,
        network_state: state.network_state,
        avatar_id: state
            .avatar
            .as_ref()
            .map(|avatar| avatar.avatar_id)
            .unwrap_or(0),
        linker_session_id: state.linker_session_id.clone(),
    }
}

fn link_state_spot(spot: &SpotInfo) -> LinkStateSpot {
    let multi = spot.multi_guest_spot_extra.as_ref();
    let cohost = spot.cohost_spot_extra.as_ref();
    LinkStateSpot {
        spot_id: spot.spot_id,
        pos_identity_type: spot
            .pos_identity
            .as_ref()
            .map(|pos| pos.r#type)
            .unwrap_or(0),
        pos_identity_value: spot
            .pos_identity
            .as_ref()
            .map(|pos| pos.value.clone())
            .unwrap_or_default(),
        has_multi_guest_spot_extra: multi.is_some(),
        multi_guest_is_enlarged: multi.map(|extra| extra.is_enlarged).unwrap_or(false),
        multi_guest_spot_rank: multi.map(|extra| extra.spot_rank).unwrap_or(0),
        multi_guest_content_position_type: multi
            .map(|extra| extra.content_position_type)
            .unwrap_or(0),
        has_cohost_spot_extra: cohost.is_some(),
        cohost_is_enlarged: cohost.map(|extra| extra.is_enlarged).unwrap_or(false),
        cohost_content_type: cohost.map(|extra| extra.content_type).unwrap_or(0),
        cohost_pre_enlarge_spot_id: cohost.map(|extra| extra.pre_enlarge_spot_id).unwrap_or(0),
    }
}

pub(crate) fn access_control(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastAccessControlMessage::decode(payload)?;
    // `captcha_record_id` is a verification identifier and is deliberately
    // never read into the stable struct (see `AccessControlEvent`).
    let captcha = message.captcha.as_ref();
    Ok(LiveEvent::AccessControl(AccessControlEvent {
        has_captcha: captcha.is_some(),
        captcha_room_id: captcha.map(|captcha| captcha.room_id).unwrap_or(0),
        verify_duration_in_sec: captcha
            .map(|captcha| captcha.verify_duration_in_sec)
            .unwrap_or(0),
    }))
}

pub(crate) fn boost_card(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastBoostCardMessage::decode(payload)?;
    Ok(LiveEvent::BoostCard(BoostCardEvent {
        card_count: message.cards.len() as u64,
        cards: message
            .cards
            .iter()
            .take(MAX_BOOST_CARDS_PER_EVENT)
            .map(boost_card_summary)
            .collect(),
    }))
}

fn boost_card_summary(card: &BoostCard) -> BoostCardSummary {
    BoostCardSummary {
        card_id: card.m_card_id,
        task_source: card.task_source,
        task_id: card.task_id,
    }
}

pub(crate) fn bottom(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastBottomMessage::decode(payload)?;
    Ok(LiveEvent::Bottom(BottomEvent {
        content: message.content,
        show_type: message.show_type,
        text_type: message.text_type,
        duration: message.duration,
        biz_type: message.biz_type,
        violation_user_id: message.violation_user_id,
        style: message.style,
        detail_url: message.detail_url,
        float_style: message.float_style,
        float_icon_type: message.float_icon_type,
        has_punish_info: message.punish_info.is_some(),
    }))
}

pub(crate) fn capsule(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastCapsuleMessage::decode(payload)?;
    Ok(LiveEvent::Capsule(CapsuleEvent {
        description: text_string(message.desc.as_ref()),
        button_text: text_string(message.button_text.as_ref()),
        schema: message.schema,
        capsule_type: message.r#type,
        scene: message.scene,
        sub_scene: message.sub_scene,
        style: message.style,
        skip_fc: message.skip_fc,
        report_action: message.report_action,
        icon_url: first_model_image_url(message.icon.as_ref()),
        has_biz_params: message.biz_params.is_some(),
    }))
}

pub(crate) fn caption(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastCaptionMessage::decode(payload)?;
    Ok(LiveEvent::Caption(CaptionEvent {
        timestamp_ms: message.timestamp_ms,
        duration_ms: message.duration_ms,
        sentence_id: message.sentence_id,
        sequence_id: message.sequence_id,
        definite: message.definite,
        content_count: message.content.len() as u64,
        contents: message
            .content
            .iter()
            .take(MAX_CAPTION_CONTENTS_PER_EVENT)
            .map(caption_content_summary)
            .collect(),
    }))
}

fn caption_content_summary(content: &CaptionContent) -> CaptionContentSummary {
    CaptionContentSummary {
        lang: content.lang.clone(),
        content: content.content.clone(),
    }
}

pub(crate) fn game_rank_notify(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGameRankNotifyMessage::decode(payload)?;
    Ok(LiveEvent::GameRankNotify(GameRankNotifyEvent {
        msg_type: message.msg_type,
        notify_text: text_string(message.notify_text.as_ref()),
    }))
}

/// Bounded summary of a nested room-notify block. The
/// `privilege_log_extra` (order identifiers) and `event_tracking` detail
/// blocks are never read here (see [`RoomNotifySummary`]).
fn room_notify_summary(notify: &WebcastRoomNotifyMessage) -> RoomNotifySummary {
    RoomNotifySummary {
        notify_type: notify.notify_type,
        content: notify.content.clone(),
        schema: notify.schema.clone(),
        notify_class: notify.notify_class,
        source: notify.source.clone(),
        from_user_id: notify.from_user_id,
        to_anchor_id: notify.to_anchor_id,
        extra_duration: notify
            .extra
            .as_ref()
            .map(|extra| extra.duration)
            .unwrap_or(0),
        has_extra: notify.extra.is_some(),
        flex_setting: capped_ids(
            &notify.flex_setting,
            MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT,
        ),
        user: notify
            .user
            .as_ref()
            .map(|user| EventUser::normalize(Some(user))),
    }
}

pub(crate) fn gift_broadcast(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGiftBroadcastMessage::decode(payload)?;
    Ok(LiveEvent::GiftBroadcast(GiftBroadcastEvent {
        from_user_id: message.from_user_id,
        left_icon_url: first_model_image_url(message.left_icon.as_ref()),
        notify: message.notify.as_ref().map(room_notify_summary),
    }))
}

pub(crate) fn gift_prompt(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGiftPromptMessage::decode(payload)?;
    // `order_id` is deliberately never read into the stable struct: it is a
    // payment-sensitive order identifier (see `GiftPromptEvent`).
    Ok(LiveEvent::GiftPrompt(GiftPromptEvent {
        title: message.title,
        body: message.body,
        block_num_days: message.block_num_days,
        order_timestamp: message.order_timestamp,
        in_user_gifting_addiction_expr: message.in_user_gifting_addiction_expr,
        pop_up_schema: message.pop_up_schema,
    }))
}

pub(crate) fn guide(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastGuideMessage::decode(payload)?;
    let frequency = message.frequency_rule.as_ref();
    Ok(LiveEvent::Guide(GuideEvent {
        guide_type: message.guide_type,
        gift_id: message.gift_id,
        description: message.description,
        duration: message.duration,
        display_style: message.display_style,
        scene: message.scene,
        has_frequency_rule: frequency.is_some(),
        frequency_room_show_count: frequency.map(|rule| rule.room_show_count).unwrap_or(0),
        frequency_day_show_count: frequency.map(|rule| rule.day_show_count).unwrap_or(0),
    }))
}

pub(crate) fn hourly_rank_reward(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastHourlyRankRewardMessage::decode(payload)?;
    Ok(LiveEvent::HourlyRankReward(HourlyRankRewardEvent {
        winner_count: message.winners.len() as u64,
        winners: message
            .winners
            .iter()
            .take(MAX_HOURLY_RANK_WINNERS_PER_EVENT)
            .map(hourly_rank_winner)
            .collect(),
    }))
}

fn hourly_rank_winner(winner: &HourlyRankRewardInfo) -> HourlyRankWinner {
    let border = winner.avatar_border.as_ref();
    HourlyRankWinner {
        user_id: winner.user_id,
        asset_id: winner.asset_id,
        notify: winner.notify.as_ref().map(room_notify_summary),
        avatar_border_level: border.map(|border| border.level).unwrap_or(0),
        avatar_border_source: border
            .map(|border| border.source.clone())
            .unwrap_or_default(),
        avatar_border_icon_url: border
            .and_then(|border| first_model_image_url(border.icon.as_ref())),
    }
}

pub(crate) fn live_game_intro(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastLiveGameIntroMessage::decode(payload)?;
    Ok(LiveEvent::LiveGameIntro(LiveGameIntroEvent {
        content: text_string(message.content.as_ref()),
        has_rank_info: message.has_rank_info,
    }))
}

pub(crate) fn marquee_announcement(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastMarqueeAnnouncementMessage::decode(payload)?;
    Ok(LiveEvent::MarqueeAnnouncement(MarqueeAnnouncementEvent {
        message_scene: message.message_scene,
        entity_count: message.message_entity.len() as u64,
        entities: message
            .message_entity
            .iter()
            .take(MAX_MARQUEE_ENTITIES_PER_EVENT)
            .map(marquee_entity)
            .collect(),
    }))
}

fn marquee_entity(entity: &MessageEntity) -> MarqueeAnnouncementEntity {
    MarqueeAnnouncementEntity {
        notify: entity.notify.as_ref().map(room_notify_summary),
    }
}

pub(crate) fn msg_detect(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastMsgDetectMessage::decode(payload)?;
    let condition = message.t_condition.as_ref();
    let time_info = message.t_info.as_ref();
    Ok(LiveEvent::MsgDetect(MsgDetectEvent {
        d_type: message.d_type,
        trigger_by: message.trigger_by,
        from_region: message.from_region,
        has_trigger_condition: condition.is_some(),
        uplink_detect_http: condition.map(|c| c.uplink_detect_http).unwrap_or(false),
        uplink_detect_websocket: condition
            .map(|c| c.uplink_detect_websocket)
            .unwrap_or(false),
        detect_p2p_msg: condition.map(|c| c.detect_p2p_msg).unwrap_or(false),
        detect_room_msg: condition.map(|c| c.detect_room_msg).unwrap_or(false),
        http_optimize: condition.map(|c| c.http_optimize).unwrap_or(false),
        has_time_info: time_info.is_some(),
        client_start_ms: time_info.map(|info| info.client_start_ms).unwrap_or(0),
        api_recv_time_ms: time_info.map(|info| info.api_recv_time_ms).unwrap_or(0),
        api_send_to_goim_ms: time_info.map(|info| info.api_send_to_goim_ms).unwrap_or(0),
    }))
}

pub(crate) fn notice(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastNoticeMessage::decode(payload)?;
    Ok(LiveEvent::Notice(NoticeEvent {
        content: message.content,
        notice_type: message.notice_type,
        style: message.style,
        scene: message.scene,
        title: text_string(message.title.as_ref()),
        violation_reason: text_string(message.violation_reason.as_ref()),
        display_text: text_string(message.display_text.as_ref()),
        tips_title: text_string(message.tips_title.as_ref()),
        tips_url: message.tips_url,
        notice_title: text_string(message.notice_title.as_ref()),
        notice_content: text_string(message.notice_content.as_ref()),
    }))
}

pub(crate) fn partnership_drops_update(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastPartnershipDropsUpdateMessage::decode(payload)?;
    Ok(LiveEvent::PartnershipDropsUpdate(
        PartnershipDropsUpdateEvent {
            change_mode: message.change_mode,
            drops_id: message.drops_id,
            task_id: message.task_id,
            event_id: message.event_id,
            anchor_uid: message.anchor_uid,
        },
    ))
}

pub(crate) fn partnership_game_offline(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastPartnershipGameOfflineMessage::decode(payload)?;
    Ok(LiveEvent::PartnershipGameOffline(
        PartnershipGameOfflineEvent {
            game_count: message.offline_game_list.len() as u64,
            games: message
                .offline_game_list
                .iter()
                .take(MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT)
                .map(partnership_offline_game)
                .collect(),
        },
    ))
}

fn partnership_offline_game(game: &OfflineGameInfo) -> PartnershipOfflineGameSummary {
    PartnershipOfflineGameSummary {
        task_id: game.task_id.clone(),
        toast_title: game.toast_title.clone(),
        toast_text: game.toast_text.clone(),
        task_list_len: game.task_list_len,
        offline_type: game.offline_type,
        game_id: game.game_id.clone(),
        task_type: game.task_type,
    }
}

pub(crate) fn partnership_punish(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastPartnershipPunishMessage::decode(payload)?;
    Ok(LiveEvent::PartnershipPunish(PartnershipPunishEvent {
        punish_info: message.punish_info.as_ref().map(punish_summary),
    }))
}

/// Bounded summary of a punish block. `punish_id` and
/// `punish_perception_code` are deliberately never read here (see
/// [`PunishSummary`]).
fn punish_summary(punish: &PunishEventInfo) -> PunishSummary {
    PunishSummary {
        punish_type: punish.punish_type.clone(),
        punish_reason: punish.punish_reason.clone(),
        show_reason: punish.show_reason.clone(),
        violation_uid: punish.violation_uid,
        violation_uid_str: punish.violation_uid_str.clone(),
        punish_type_id: punish.punish_type_id,
        duration: punish.duration,
        end_time: punish.end_time,
    }
}

pub(crate) fn perception(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastPerceptionMessage::decode(payload)?;
    Ok(LiveEvent::Perception(PerceptionEvent {
        dialog: message.dialog.as_ref().map(perception_dialog),
        punish_info: message.punish_info.as_ref().map(punish_summary),
        end_time: message.end_time,
        show_violation_warning: message.show_violation_warning,
        toast: text_string(message.toast.as_ref()),
        float_style: message.float_style,
        float_text: text_string(message.float_text.as_ref()),
        float_icon_type: message.float_icon_type,
        // The sheet detail is large and duplicative of the dialog; only
        // its presence is carried (see `PerceptionEvent`).
        has_sheet: message.sheet.is_some(),
    }))
}

fn perception_dialog(dialog: &PerceptionDialogInfo) -> PerceptionDialogSummary {
    PerceptionDialogSummary {
        icon_type: dialog.icon_type,
        title: text_string(dialog.title.as_ref()),
        sub_title: text_string(dialog.sub_title.as_ref()),
        advice_action_text: text_string(dialog.advice_action_text.as_ref()),
        default_action_text: text_string(dialog.default_action_text.as_ref()),
        close_action_text: text_string(dialog.close_action_text.as_ref()),
        violation_detail_url: dialog.violation_detail_url.clone(),
        scene: dialog.scene,
        target_user_id: dialog.target_user_id,
        target_room_id: dialog.target_room_id,
        count_down_time: dialog.count_down_time,
        show_feedback: dialog.show_feedback,
        policy_tip: dialog.policy_tip,
        appeal_popup: dialog.appeal_popup,
        feedback_option_count: dialog.feedback_options.len() as u64,
        feedback_options: dialog
            .feedback_options
            .iter()
            .take(MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT)
            .map(|option| PerceptionFeedbackOptionSummary {
                id: option.id,
                content_key: option.content_key.clone(),
            })
            .collect(),
    }
}

pub(crate) fn rank_update(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRankUpdateMessage::decode(payload)?;
    Ok(LiveEvent::RankUpdate(RankUpdateEvent {
        group_type: message.group_type,
        op_type: message.op_type,
        rank_priority: message.rank_priority,
        is_animation_loop_play: message.is_animation_loop_play,
        animation_loop_for_off: message.animation_loop_for_off,
        update_count: message.updates.len() as u64,
        updates: message
            .updates
            .iter()
            .take(MAX_RANK_UPDATES_PER_EVENT)
            .map(rank_update_summary)
            .collect(),
        tab_count: message.tabs.len() as u64,
        tabs: message
            .tabs
            .iter()
            .take(MAX_RANK_TABS_PER_EVENT)
            .map(rank_tab_summary)
            .collect(),
        union_animation_count: message.union_animation.len() as u64,
        union_animations: message
            .union_animation
            .iter()
            .take(MAX_RANK_UNION_ANIMATIONS_PER_EVENT)
            .map(rank_union_animation)
            .collect(),
        tab_group_count: message.tab_info.len() as u64,
        tab_groups: message
            .tab_info
            .iter()
            .take(MAX_RANK_TAB_GROUPS_PER_EVENT)
            .map(|group| RankListTabSummary {
                supported_version: group.supported_version,
                tab_count: group.tabs.len() as u64,
                tabs: group
                    .tabs
                    .iter()
                    .take(MAX_RANK_TABS_PER_EVENT)
                    .map(rank_tab_summary)
                    .collect(),
            })
            .collect(),
        valid_ranks: message.valid_ranks.as_ref().map(|valid| ValidRanksSummary {
            is_effect: valid.is_effect,
            rank_type_count: valid.rank_types.len() as u64,
            rank_types: valid
                .rank_types
                .iter()
                .take(MAX_RANK_TYPE_IDS_PER_EVENT)
                .copied()
                .collect(),
        }),
    }))
}

fn rank_update_summary(update: &RankUpdate) -> RankUpdateSummary {
    // The opaque `prompt` bytes and the `affiliated_info` detail are
    // deliberately never read into the stable struct (see
    // `RankUpdateSummary`); only their presence is recorded.
    let class_info = update.class_info.as_ref();
    RankUpdateSummary {
        rank_type: update.rank_type,
        own_rank: update.own_rank,
        default_content: text_string(update.default_content.as_ref()),
        show_entrance_animation: update.show_entrance_animation,
        countdown: update.countdown,
        belong_type: update.belong_type,
        request_first_show_type: update.request_first_show_type,
        supported_version: update.supported_version,
        owner_on_rank: update.owneronrank,
        current_score: update.current_score,
        list_schema: update.list_schema.clone(),
        entrance_icon_url: first_model_image_url(update.entranceicon.as_ref()),
        animation: update.animation_info.as_ref().map(rank_animation),
        has_class_info: class_info.is_some(),
        class_type: class_info.map(|info| info.class_type).unwrap_or(0),
        class_star_count: class_info.map(|info| info.star_count).unwrap_or(0),
        has_affiliated_info: update.affiliated_info.is_some(),
        has_prompt: !update.prompt.is_empty(),
    }
}

fn rank_animation(animation: &RankAnimationInfo) -> RankAnimationSummary {
    RankAnimationSummary {
        animation_type: animation.r#type,
        background_color_string: animation.background_color_string.clone(),
        content_text: text_string(animation.content_text.as_ref()),
        duration: animation.duration,
        tile_content_count: animation.tile_content.len() as u64,
    }
}

fn rank_tab_summary(tab: &RankTabInfo) -> RankTabSummary {
    RankTabSummary {
        rank_type: tab.rank_type,
        title: tab.title.clone(),
        title_text: text_string(tab.title_text.as_ref()),
        list_lynx_type: tab.list_lynx_type,
    }
}

fn rank_union_animation(union: &UnionAnimationInfo) -> RankUnionAnimationSummary {
    RankUnionAnimationSummary {
        union_type: union.union_type,
        supported_version: union.supported_version,
        rank_type_count: union.rank_type_array.len() as u64,
        rank_types: union
            .rank_type_array
            .iter()
            .take(MAX_RANK_TYPE_IDS_PER_EVENT)
            .copied()
            .collect(),
    }
}

pub(crate) fn room_notify(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastRoomNotifyMessage::decode(payload)?;
    // `privilege_log_extra` (order identifiers) and the `event_tracking`
    // sender/receiver/order detail are deliberately never read here; only
    // the tracking block's presence and anchor id are carried (see
    // `RoomNotifyEvent`).
    Ok(LiveEvent::RoomNotify(RoomNotifyEvent {
        notify_type: message.notify_type,
        content: message.content,
        schema: message.schema,
        notify_class: message.notify_class,
        source: message.source,
        from_user_id: message.from_user_id,
        to_anchor_id: message.to_anchor_id,
        extra_duration: message
            .extra
            .as_ref()
            .map(|extra| extra.duration)
            .unwrap_or(0),
        has_extra: message.extra.is_some(),
        flex_setting: capped_ids(
            &message.flex_setting,
            MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT,
        ),
        has_event_tracking: message.event_tracking.is_some(),
        event_tracking_anchor_id: message
            .event_tracking
            .as_ref()
            .map(|tracking| tracking.anchor_id)
            .unwrap_or(0),
        user: message
            .user
            .as_ref()
            .map(|user| EventUser::normalize(Some(user))),
    }))
}

pub(crate) fn speaker(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    // The schema carries only `common` for this method; the decoded
    // message is validated and then dropped, keeping a pure marker event.
    let _message = WebcastSpeakerMessage::decode(payload)?;
    Ok(LiveEvent::Speaker(SpeakerEvent {}))
}

pub(crate) fn sub_pin_event(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastSubPinEventMessage::decode(payload)?;
    Ok(LiveEvent::SubPinEvent(SubPinEvent {
        action_type: message.action_type,
        operator_user_id: message.operator_user_id,
        card: message.card.as_ref().map(sub_pin_card_summary),
    }))
}

fn sub_pin_card_summary(card: &SubPinCard) -> SubPinCardSummary {
    // `title`/`desc` are the chatroom schema's own text blocks, not
    // `common.Text`: their content strings and raw type codes are carried
    // verbatim and never go through `text_string` (see `SubPinCardSummary`).
    SubPinCardSummary {
        time_to_live: card.time_to_live,
        title: card
            .title
            .as_ref()
            .map(|title| title.content.clone())
            .unwrap_or_default(),
        title_type: card.title.as_ref().map(|title| title.r#type).unwrap_or(0),
        description: card
            .desc
            .as_ref()
            .map(|desc| desc.content.clone())
            .unwrap_or_default(),
        description_type: card.desc.as_ref().map(|desc| desc.r#type).unwrap_or(0),
        image_url: first_model_image_url(card.image.as_ref()),
        card_type: card.r#type,
        card_id: card.id,
        template_id: card.template_id,
        action_schema: card.action_schema.clone(),
        last_pin_timestamp: card.last_pin_timestamp,
        highlight_text_num: card.highlight_text_num,
        pin_source: card.pin_source,
        icon_count: card.icons.len() as u64,
        has_extra_info: card.extra_info.is_some(),
        goal_pin_card: card
            .goal_pin_card
            .as_ref()
            .map(|goal| SubGoalPinCardSummary {
                goal_id: goal.goal_id,
                time_to_live: goal.time_to_live,
                description: goal
                    .desc
                    .as_ref()
                    .map(|desc| desc.content.clone())
                    .unwrap_or_default(),
                description_type: goal.desc.as_ref().map(|desc| desc.r#type).unwrap_or(0),
                target: count(goal.target),
                progress: count(goal.progress),
            }),
    }
}

pub(crate) fn toast(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastToastMessage::decode(payload)?;
    Ok(LiveEvent::Toast(ToastEvent {
        display_duration_millisecond: message.display_duration_millisecond,
        delay_display_duration_millisecond: message.delay_display_duration_millisecond,
        scene: message.scene,
    }))
}

pub(crate) fn oec_live_shopping(payload: &[u8]) -> Result<LiveEvent, prost::DecodeError> {
    let message = WebcastOecLiveShoppingMessage::decode(payload)?;
    // The trace timing block, product link URLs, analytics-map entries,
    // flash-sale enhancement (buyer) detail, the voucher operation id and
    // the detailed v2 commerce blocks are deliberately never read into
    // the stable struct beyond the documented presence/count scalars
    // (see `OecLiveShoppingEvent` and `OecLiveShoppingV2Summary`).
    let campaign_result = message.campaign_banner_display_result.as_ref();
    let refresh = message.refresh_live_bag_info.as_ref();
    Ok(LiveEvent::OecLiveShopping(Box::new(OecLiveShoppingEvent {
        action_type: message.action_type,
        live_product_number: message.live_product_number,
        pin_card_delay_time: message.pin_card_delay_time,
        card_type: message.card_type,
        anchor_pin_card_reset_type: message.anchor_pin_card_reset_type,
        has_trace_info: message.trace_info.is_some(),
        pop_product: message.pop_product.as_ref().map(oec_pop_product),
        hot_tag_count: message.hot_tags.len() as u64,
        hot_tags: message
            .hot_tags
            .iter()
            .take(MAX_OEC_HOT_TAGS_PER_EVENT)
            .map(oec_hot_tag)
            .collect(),
        atmosphere_tag_info: message
            .atmosphere_tag_info
            .as_ref()
            .map(oec_atmosphere_tag_info),
        live_permission_info: message.live_permission_info.as_ref().map(|info| {
            OecLivePermissionSummary {
                end_time: info.end_time,
                reason: info.reason.clone(),
            }
        }),
        product_snap_shot: message.product_snap_shot.as_ref().map(oec_product_snapshot),
        flash_sale_count: message.flash_sale_atmosphere_info.len() as u64,
        flash_sale_atmosphere_info: message
            .flash_sale_atmosphere_info
            .iter()
            .take(MAX_OEC_FLASH_SALE_INFOS_PER_EVENT)
            .map(oec_flash_sale)
            .collect(),
        billboard_info: message.billboard_info.as_ref().map(oec_billboard_info),
        billboard_display_result: message.billboard_display_result.as_ref().map(|result| {
            OecBillboardDisplayResultSummary {
                billboard_type: result.billboard_type,
                billboard_id: result.billboard_id.clone(),
                display_result: result.display_result,
            }
        }),
        dispersion_count: message.dispersion_info.len() as u64,
        dispersion_info: message
            .dispersion_info
            .iter()
            .take(MAX_OEC_DISPERSION_INFOS_PER_EVENT)
            .map(oec_dispersion)
            .collect(),
        promotion_info: message.promotion_info.as_ref().map(oec_promotion),
        has_campaign_banner_display_result: campaign_result.is_some(),
        campaign_banner_display_result: campaign_result
            .map(|result| result.campaign_banner_display_result)
            .unwrap_or(0),
        campaign_banner_display: message
            .campaign_banner_display
            .as_ref()
            .map(oec_campaign_banner_display),
        has_refresh_live_bag_info: refresh.is_some(),
        refresh_live_bag_type_count: refresh
            .map(|info| info.refresh_live_bag_types.len() as u64)
            .unwrap_or(0),
        refresh_live_bag_types: refresh
            .map(|info| {
                info.refresh_live_bag_types
                    .iter()
                    .take(MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT)
                    .copied()
                    .collect()
            })
            .unwrap_or_default(),
        voucher: message.voucher.as_ref().map(oec_voucher),
        oec_live_shopping_message_v2: message
            .oec_live_shopping_message_v2
            .as_ref()
            .map(oec_live_shopping_v2),
    })))
}

fn oec_pop_product(product: &PopProduct) -> OecPopProductSummary {
    // `open_url` and `schema` are deliberately never read here (see
    // `OecPopProductSummary`).
    OecPopProductSummary {
        title: product.title.clone(),
        price: product.price.clone(),
        image_url: product.image_url.clone(),
        product_type: product.product_type.clone(),
        product_id: product.product_id,
        source: product.source.clone(),
        source_from: product.source_from,
        platform: product.platform,
        product_status: product.product_status,
    }
}

fn oec_hot_tag(tag: &HotTag) -> OecHotTagSummary {
    OecHotTagSummary {
        product_id: tag.product_id.clone(),
        hot_count: count(tag.hot_count),
    }
}

fn oec_product_atmosphere_tag(tag: &ProductAtmosphereTag) -> OecProductAtmosphereTagSummary {
    OecProductAtmosphereTagSummary {
        product_id: tag.product_id.clone(),
        tag_desc: tag.tag_desc.clone(),
        count: count(tag.count),
    }
}

fn oec_atmosphere_tag_info(info: &AtmosphereTagInfo) -> OecAtmosphereTagSummary {
    OecAtmosphereTagSummary {
        tag_type: info.tag_type,
        atmosphere_tag_count: info.atmosphere_tags.len() as u64,
        atmosphere_tags: info
            .atmosphere_tags
            .iter()
            .take(MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT)
            .map(oec_product_atmosphere_tag)
            .collect(),
        pin_atmosphere_tag_count: info.pin_atmosphere_tags.len() as u64,
        pin_atmosphere_tags: info
            .pin_atmosphere_tags
            .iter()
            .take(MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT)
            .map(oec_product_atmosphere_tag)
            .collect(),
    }
}

fn oec_product_snapshot(snapshot: &ProductSnapShot) -> OecProductSnapshotSummary {
    let cover = snapshot.cover.as_ref();
    let button = snapshot.add_to_cart_button.as_ref();
    OecProductSnapshotSummary {
        product_id: snapshot.product_id.clone(),
        title: snapshot.title.clone(),
        cover_url: cover.map(|cover| cover.url.clone()).unwrap_or_default(),
        cover_key: cover.map(|cover| cover.key.clone()).unwrap_or_default(),
        cover_width: cover.map(|cover| cover.width).unwrap_or(0),
        cover_height: cover.map(|cover| cover.height).unwrap_or(0),
        stock_type: snapshot.stock_type,
        timestamp: snapshot.timestamp,
        has_add_to_cart_button: button.is_some(),
        add_to_cart_status: button.map(|button| button.status).unwrap_or(0),
    }
}

fn oec_flash_sale(info: &FlashSaleAtmosphereInfo) -> OecFlashSaleAtmosphereSummary {
    // `enhancement_info` (buyer detail) is deliberately never read here.
    let atmosphere = info.flash_sale_atmosphere.as_ref();
    let stock = info.flash_sale_stock.as_ref();
    OecFlashSaleAtmosphereSummary {
        product_id: info.product_id.clone(),
        activity_id: info.activity_id,
        pinned_product: info.pinned_product,
        live_only_channel: info.live_only_channel,
        creator_limit_type: info.creator_limit_type,
        has_atmosphere: atmosphere.is_some(),
        atmosphere_status: atmosphere.map(|block| block.status).unwrap_or(0),
        atmosphere_start_time: atmosphere.map(|block| block.start_time).unwrap_or(0),
        atmosphere_end_time: atmosphere.map(|block| block.end_time).unwrap_or(0),
        atmosphere_preheat_time: atmosphere.map(|block| block.preheat_time).unwrap_or(0),
        pdp_viewer_count: atmosphere.map(|block| block.pdp_viewer_count).unwrap_or(0),
        has_stock: stock.is_some(),
        activity_stock_status: stock.map(|block| block.activity_stock_status).unwrap_or(0),
        activity_stock: stock.map(|block| block.activity_stock).unwrap_or(0),
        activity_stock_text: stock
            .map(|block| block.activity_stock_text.clone())
            .unwrap_or_default(),
        total_stock: stock.map(|block| block.total_stock).unwrap_or(0),
    }
}

fn oec_billboard_info(info: &BillboardInfo) -> OecBillboardSummary {
    // The `da_info` analytics entries are deliberately never read here;
    // only their count is carried.
    OecBillboardSummary {
        billboard_type: info.billboard_type,
        billboard_id_count: info.billboard_ids.len() as u64,
        billboard_ids: info
            .billboard_ids
            .iter()
            .take(MAX_OEC_BILLBOARD_IDS_PER_EVENT)
            .cloned()
            .collect(),
        source_from: info.source_from,
        born_time_ms: info.born_time_ms.clone(),
        billboard_version: info.billboard_version,
        da_info_count: info.da_info.len() as u64,
    }
}

fn oec_dispersion(info: &DispersionInfo) -> OecDispersionSummary {
    let delay = info.delay_param.as_ref();
    OecDispersionSummary {
        dispersion_path: info.dispersion_path,
        has_delay_param: delay.is_some(),
        min_delay_ms: delay.map(|param| param.min_delay_ms).unwrap_or(0),
        max_delay_ms: delay.map(|param| param.max_delay_ms).unwrap_or(0),
    }
}

fn oec_promotion(info: &PromotionInfo) -> OecPromotionSummary {
    OecPromotionSummary {
        promotion_id: info.promotion_id.clone(),
        failed_message: info.failed_message.clone(),
        product_id_count: info.product_ids.len() as u64,
        product_ids: info
            .product_ids
            .iter()
            .take(MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT)
            .cloned()
            .collect(),
    }
}

fn oec_campaign_banner_display(display: &CampaignBannerDisplay) -> OecCampaignBannerDisplaySummary {
    // The `da_info` analytics entries are deliberately never read here;
    // only their count is carried.
    OecCampaignBannerDisplaySummary {
        image_url: display.image_url.clone(),
        is_display: display.campaign_banner_is_display,
        source_from: display.source_from,
        born_time_ms: display.born_time_ms.clone(),
        billboard_version: display.billboard_version,
        da_info_count: display.da_info.len() as u64,
    }
}

fn oec_voucher(voucher: &Voucher) -> OecVoucherSummary {
    // `creator_operation_unique_id` is deliberately never read here.
    OecVoucherSummary {
        voucher_type_id: voucher.voucher_type_id,
        task_id: voucher.task_id,
        task_type: voucher.task_type,
        live_voucher_type: voucher.live_voucher_type,
        voucher_max_face_value: voucher.voucher_max_face_value.clone(),
    }
}

fn oec_live_shopping_v2(v2: &OecLiveShoppingMessageV2) -> OecLiveShoppingV2Summary {
    // Detailed commerce product/voucher entries, the popup block
    // (auction-winner/payment detail), the auction block, atom-action
    // request items and msg-meta reason strings are deliberately never
    // read here (see `OecLiveShoppingV2Summary`); only counts, presence
    // flags and the safe pop-card scalars are carried.
    let mut actions: Vec<_> = v2.actions.iter().collect();
    actions.sort_by_key(|(key, _)| **key);
    let commerce = v2.commerce_info.as_ref();
    let pop_card = commerce.and_then(|commerce| commerce.pop_card_info.as_ref());
    let meta = v2.msg_meta.as_ref();
    OecLiveShoppingV2Summary {
        action_count: v2.actions.len() as u64,
        actions: actions
            .into_iter()
            .take(MAX_OEC_V2_ACTIONS_PER_EVENT)
            .map(|(key, entry)| OecElementActionsSummary {
                key: *key,
                version: entry.version,
                atom_action_count: entry.atom_actions.len() as u64,
            })
            .collect(),
        has_commerce_info: commerce.is_some(),
        commerce_product_count: commerce
            .map(|commerce| commerce.product_info.len() as u64)
            .unwrap_or(0),
        commerce_voucher_count: commerce
            .map(|commerce| commerce.voucher_info.len() as u64)
            .unwrap_or(0),
        has_pop_card_info: pop_card.is_some(),
        pop_product_id: pop_card.map(|card| card.pop_product_id).unwrap_or(0),
        pop_card_type: pop_card.map(|card| card.pop_card_type).unwrap_or(0),
        pop_card_id: pop_card.map(|card| card.pop_card_id).unwrap_or(0),
        has_popup_window_info: commerce
            .map(|commerce| commerce.popup_window_info.is_some())
            .unwrap_or(false),
        has_auction_info: commerce
            .map(|commerce| commerce.auction_info.is_some())
            .unwrap_or(false),
        has_msg_meta: meta.is_some(),
        source_operate_ms: meta.map(|meta| meta.source_operate_ms).unwrap_or(0),
        server_send_ms: meta.map(|meta| meta.server_send_ms).unwrap_or(0),
        msg_meta_reason_count: meta.map(|meta| meta.reasons.len() as u64).unwrap_or(0),
    }
}

/// First `cap` ids in wire order, raw signed values preserved.
fn capped_ids(ids: &[i64], cap: usize) -> Vec<i64> {
    ids.iter().take(cap).copied().collect()
}

/// First usable URL from an `ImageModel`, following the gift-artwork rule:
/// the first non-empty entry wins. Emote artwork keeps the stricter
/// validation in [`sanitize_image_url`]; this helper is for the looser
/// icon/avatar fields the existing gift path already treats this way.
fn first_model_image_url(image: Option<&ImageModel>) -> Option<String> {
    image?.url_list.iter().find(|url| !url.is_empty()).cloned()
}

/// Best-effort string form of a `Text` block.
///
/// When `default_pattern` is non-empty it is used verbatim: the placeholders
/// in it (`{user}`-style) are **not** substituted with the pieces, so the
/// result may contain raw placeholders. Otherwise the `string_value` pieces
/// are concatenated in wire order, reading at most
/// [`MAX_TEXT_PIECES_PER_TEXT`] pieces. Non-string pieces contribute nothing.
/// This is a display convenience, not a confirmed rendering of TikTok's
/// `Text` semantics, which is why it is documented rather than presented as
/// the message text.
fn text_string(text: Option<&Text>) -> String {
    let Some(text) = text else {
        return String::new();
    };
    if !text.default_pattern.is_empty() {
        return text.default_pattern.clone();
    }
    let mut rendered = String::new();
    for piece in text.pieces.iter().take(MAX_TEXT_PIECES_PER_TEXT) {
        rendered.push_str(&piece.string_value);
    }
    rendered
}

/// Best available gift artwork: the full `image`, then the small `icon`,
/// then the `preview_image`. Each is an `ImageModel` whose first URL wins.
fn gift_image_url(detail: &Gift) -> Option<String> {
    [&detail.image, &detail.icon, &detail.preview_image]
        .into_iter()
        .flatten()
        .find_map(|image| {
            image
                .url_list
                .first()
                .filter(|url| !url.is_empty())
                .cloned()
        })
}

fn top_viewer(contributor: &Contributor) -> crate::event::TopViewer {
    crate::event::TopViewer {
        rank: count(contributor.rank),
        score: count(contributor.score),
        delta: count(contributor.delta),
        user: EventUser::normalize(contributor.user.as_ref()),
    }
}
