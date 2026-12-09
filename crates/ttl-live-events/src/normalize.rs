//! Schema-version-specific normalisers.
//!
//! Every function here maps one generated v3 message onto a stable event struct.
//! When a v4 schema lands, it gets its own module of normalisers producing the
//! same output types, and consumers are unaffected.

use prost::Message;
use ttl_live_proto::messages::common::Text;
use ttl_live_proto::messages::redenvelope::WebcastEnvelopeMessage;
use ttl_live_proto::messages::{
    Contributor, WebcastChatMessage, WebcastControlMessage, WebcastEmoteChatMessage,
    WebcastGiftMessage, WebcastInRoomBannerMessage, WebcastLikeMessage, WebcastLinkMicMethod,
    WebcastMemberMessage, WebcastQuestionNewMessage, WebcastRoomMessage, WebcastRoomPinMessage,
    WebcastRoomUserSeqMessage, WebcastSocialMessage, WebcastSubNotifyMessage,
};
use ttl_live_proto::webcast::model::base::emoji::EmoteModel;
use ttl_live_proto::webcast::model::base::ImageModel;
use ttl_live_proto::webcast::model::gift::model::{LiveStreamSubGoal, WebcastGoalUpdateMessage};
use ttl_live_proto::webcast::model::Gift;
use url::Url;

use crate::event::{
    BannerEvent, ChatEvent, ControlEvent, EmoteChatEvent, EnvelopeEvent, GiftEvent, GoalPinInfo,
    GoalSubGoal, GoalUpdateEvent, LikeEvent, LinkMicEvent, LiveEmote, LiveEvent, MemberEvent,
    QuestionEvent, RoomEvent, RoomPinEvent, RoomUserEvent, SocialEvent, SubscribeEvent,
    MAX_EMOTES_PER_EVENT, MAX_EMOTE_ID_LENGTH, MAX_EMOTE_URL_LENGTH, MAX_GOAL_SUB_GOALS_PER_EVENT,
    MAX_LINKED_USERS_PER_EVENT, MAX_TEXT_PIECES_PER_TEXT,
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
