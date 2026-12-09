//! Roundtrip tests for the priority normalisers added after the initial
//! seven: subscribe, envelope, control, question, room pin, room, banner,
//! goal update and link-mic; and for the next group: live intro, barrage,
//! IM delete, unauthorized member, access recall, rank text, poll, room
//! verify, viewer picks update, link-mic fan ticket, gift panel update and
//! gift dynamic restriction; and for the link-mic/link-layer/battle group:
//! link layer, link message, link-mic layout state, link-mic armies,
//! link-mic battle, battle item card, battle punish finish and battle
//! task; and for the remaining schema-backed group: link state, access
//! control, boost card, bottom, capsule, caption, game-rank notify, gift
//! broadcast, gift prompt, guide, hourly-rank reward, live-game intro,
//! marquee announcement and msg-detect; and for the final schema-backed
//! group: notice, partnership drops update, partnership game offline,
//! partnership punish, perception, rank update, room notify, speaker,
//! sub-pin event, toast and OEC live shopping. Each test encodes a
//! synthetic prost message and asserts the normalised output, following
//! the emote tests' style.

use std::collections::HashMap;

use prost::Message;
use ttl_live_events::{
    decode_event, method, ControlKind, LiveEvent, MAX_BARRAGE_EVENT_PARAMS_PER_EVENT,
    MAX_BATTLE_ENTRIES_PER_EVENT, MAX_BATTLE_USERS_PER_EVENT, MAX_BOOST_CARDS_PER_EVENT,
    MAX_CAPTION_CONTENTS_PER_EVENT, MAX_FAN_TICKET_USERS_PER_EVENT,
    MAX_GIFT_PANEL_ENTRIES_PER_EVENT, MAX_GIFT_RESTRICTION_GIDS_PER_EVENT,
    MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT, MAX_GOAL_SUB_GOALS_PER_EVENT,
    MAX_HOURLY_RANK_WINNERS_PER_EVENT, MAX_IM_DELETE_IDS_PER_EVENT, MAX_LINKED_USERS_PER_EVENT,
    MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT, MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT,
    MAX_LINK_STATE_SPOTS_PER_EVENT, MAX_LINK_STATE_UI_POSITIONS_PER_EVENT,
    MAX_LINK_STATE_USER_STATES_PER_EVENT, MAX_LIVE_INTRO_BADGES_PER_EVENT,
    MAX_MARQUEE_ENTITIES_PER_EVENT, MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT,
    MAX_OEC_BILLBOARD_IDS_PER_EVENT, MAX_OEC_DISPERSION_INFOS_PER_EVENT,
    MAX_OEC_FLASH_SALE_INFOS_PER_EVENT, MAX_OEC_HOT_TAGS_PER_EVENT,
    MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT, MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT,
    MAX_OEC_V2_ACTIONS_PER_EVENT, MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT,
    MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT, MAX_POLL_OPTIONS_PER_EVENT,
    MAX_POLL_VOTERS_PER_OPTION, MAX_RANK_TABS_PER_EVENT, MAX_RANK_TAB_GROUPS_PER_EVENT,
    MAX_RANK_TYPE_IDS_PER_EVENT, MAX_RANK_UNION_ANIMATIONS_PER_EVENT, MAX_RANK_UPDATES_PER_EVENT,
    MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT, MAX_VIEWER_PICKS_PER_EVENT,
};
use ttl_live_proto::messages::common::{Text, TextPiece};
use ttl_live_proto::messages::redenvelope::{MessageRedEnvelopInfo, WebcastEnvelopeMessage};
use ttl_live_proto::messages::{
    AccessControlCaptcha, AddToCartButton, AffiliatedInfo, AnchorPair, AtmosphereTagInfo,
    AwardCardNotice, BarrageEvent as BarrageEventProto, BattleInviteeGiftPermission,
    BillboardDisplayResult, BillboardInfo, BoostCard, CampaignBannerDisplay,
    CampaignBannerDisplayResult, CapsuleBizParams, CaptionContent, DelayParam, DispersionInfo,
    FanTicketRoomNoticeContent, FlashSaleAtmosphere, FlashSaleAtmosphereInfo, FlashSaleStock,
    GalleryData, GiftInfo, GoalData, GuideMessageFrequencyRule, HourlyRankRewardInfo, Img,
    LinkerCreateContent, LinkmicUserToastContent, LivePermissionInfo, MessageEntity,
    OfflineGameInfo, PerceptionDialogInfo, PollBasicInfo, PollEndContent, PollOptionInfo,
    PollStartContent, PollUpdateVotesContent, ProductAtmosphereTag, ProductSnapShot, Progress,
    PromotionInfo, PunishEventInfo, Question, RankAnimationInfo, RankListTabInfo, RankUpdate,
    RefreshLiveBagInfo, RightLabel, RoomBasedGiftData, RoomBasedGifts,
    RoomNotifyMessageEventTracking, RoomNotifyMessageExtra, SpecialEffectNotice, TeamUsersInfo,
    TemplateContent, TimeInfo, TitleData, TriggerCondition, UnionAnimationInfo,
    UseCriticalStrikeCard, UseExtraTimeCard, UseVaultGloveCard, UserCountdownInfo, UserFanTicket,
    UserPlayInfo, ValidRanks, Voucher, WebcastAccessControlMessage, WebcastBarrageMessage,
    WebcastBoostCardMessage, WebcastBottomMessage, WebcastCapsuleMessage, WebcastCaptionMessage,
    WebcastChatMessage, WebcastControlMessage, WebcastGameRankNotifyMessage,
    WebcastGiftBroadcastMessage, WebcastGiftDynamicRestrictionMessage,
    WebcastGiftPanelUpdateMessage, WebcastGiftPromptMessage, WebcastGuideMessage,
    WebcastHourlyRankRewardMessage, WebcastImDeleteMessage, WebcastInRoomBannerMessage,
    WebcastLinkMessage, WebcastLinkMicArmies, WebcastLinkMicBattle, WebcastLinkMicBattleItemCard,
    WebcastLinkMicBattlePunishFinish, WebcastLinkMicFanTicketMethod, WebcastLinkMicMethod,
    WebcastLinkmicBattleTaskMessage, WebcastLiveGameIntroMessage, WebcastLiveIntroMessage,
    WebcastMarqueeAnnouncementMessage, WebcastMsgDetectMessage, WebcastNoticeMessage,
    WebcastPartnershipDropsUpdateMessage, WebcastPartnershipGameOfflineMessage,
    WebcastPartnershipPunishMessage, WebcastPerceptionMessage, WebcastPollMessage,
    WebcastQuestionNewMessage, WebcastRankTextMessage, WebcastRankUpdateMessage,
    WebcastRoomMessage, WebcastRoomNotifyMessage, WebcastRoomPinMessage, WebcastRoomVerifyMessage,
    WebcastSpeakerMessage, WebcastSubNotifyMessage, WebcastSubPinEventMessage, WebcastToastMessage,
    WebcastUnauthorizedMemberMessage, WebcastViewerPicksUpdateMessage,
};
use ttl_live_proto::webcast::chatroom::api::{
    SubGoalPinCard, SubPinCard, SubPinCardExtra, SubPinCardText, Text as SubPinText,
};
use ttl_live_proto::webcast::im::{
    BizLayoutState, BizSpotExtra, BizSpotInfo, CoHostBizLayoutExtra, JustDanceLayoutExtra,
    MultiGuestBizLayoutExtra, MultiGuestBizSpotExtra, SoundWareEffectExtra,
    WebcastLinkMicLayoutStateMessage, WebcastLinkStateMessage,
};
use ttl_live_proto::webcast::linkmic::common::{
    AvatarState, BackGroundImageState, CohostTypeLayoutExtra, CohostTypeSpotExtra, LayoutState,
    LinkUserState, MultiGuestLayoutExtra, MultiGuestSpotExtra, PosIdentity, SpotInfo,
};
use ttl_live_proto::webcast::message::proto::{
    PerceptionFeedbackOption, PerceptionSheetInfo, RankUserEnigmaInfo,
};
use ttl_live_proto::webcast::model::base::user::{
    BadgeStruct, ImageBadge, PrivilegeLogExtra, StringBadge, TextBadge, User,
};
use ttl_live_proto::webcast::model::base::ImageModel;
use ttl_live_proto::webcast::model::data::oec_msg::{
    AtomAction, CommerceInfo, EcomLiveElementActions, MsgMeta, OecLiveShoppingMessageV2,
    PopCardInfo,
};
use ttl_live_proto::webcast::model::game::WebcastAccessRecallMessage;
use ttl_live_proto::webcast::model::gift::model::{
    DynamicRestriction, ReceiverRestriction, SceneRestriction,
};
use ttl_live_proto::webcast::model::gift::model::{
    LiveStreamGoal, LiveStreamGoalIndicator, LiveStreamSubGoal, LiveStreamSubGoalGift,
    WebcastGoalUpdateMessage,
};
use ttl_live_proto::webcast::model::goal::{GoalPinInfo as GoalPinInfoProto, GoalStats};
use ttl_live_proto::webcast::model::live::r#match::{
    BattleBaseUserInfo, BattleBonusConfig, BattleComboInfo, BattlePrompt, BattleRivalTag,
    BattleTaskGiftAmountGuide, BattleTeamResult, BattleTeamUser, BattleTeamUserArmies,
    BattleUserInfo, CommonCardInfo, CriticalStrikeCardInfo, ExtraTimeCardInfo, GiftModeMeta,
    PreviewPeriod, VaultGloveCardInfo,
};
use ttl_live_proto::webcast::model::message::battle::{
    BattleResult, BattleRewardSettle, BattleSetting, BattleTaskSettle, BattleTaskStart,
    BattleTaskUpdate, BattleUserArmies, BattleUserArmy, BattleUserInfoWrapper,
    SupportedActionsWrapper, UserArmiesWrapper,
};
use ttl_live_proto::webcast::model::message::ext::{
    HotTag, PopProduct, TraceInfo, WebcastOecLiveShoppingMessage,
};
use ttl_live_proto::webcast::model::message::linkcore::{
    AllListUser, CreateChannelContent, InviteContent, LeaveContent, LinkLayerListUser,
    LinkPosition, MicPositionData, PermitApplyContent, Player, RtcEngineConfig, RtcExtraInfo,
    WebcastLinkLayerMessage,
};
use ttl_live_proto::webcast::model::message::linker::invite_message::LinkerInviteContent;
use ttl_live_proto::webcast::model::message::linker::reply_message::{
    LinkerReplyContent, LinkmicInfo,
};
use ttl_live_proto::webcast::model::rank::{ClassInfo, RankTabInfo};
use ttl_live_proto::webcast::model::viewer_picks::{
    GiftPick, GiftPickWithScore, ViewerPicksHeaderImage, ViewerPicksInfo,
};
use ttl_live_proto::webcast::model::{BorderInfo, Gift as GiftDetail, VoteUser};
use ttl_live_proto::webcast::shared::message::CommonMessageData;

fn user(id: i64, nickname: &str) -> User {
    User {
        id,
        nickname: nickname.to_owned(),
        display_id: nickname.to_lowercase(),
        ..Default::default()
    }
}

fn image(url: &str) -> ImageModel {
    ImageModel {
        url_list: vec![url.to_owned()],
        ..Default::default()
    }
}

#[test]
fn subscribe_roundtrip() {
    let payload = WebcastSubNotifyMessage {
        user: Some(user(42, "Subscriber")),
        exhibition_type: 2,
        sub_month: 3,
        subscribe_type: 1,
        old_subscribe_status: 1,
        message_type: 0,
        subscribing_status: 2,
        is_send: true,
        gift_source: 3,
        message_display_style: 1,
        package_id: "pkg-1".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::SUBSCRIBE, &payload);
    assert_eq!(event.method(), method::SUBSCRIBE);
    let LiveEvent::Subscribe(subscribe) = &event else {
        panic!("expected subscribe, got {event:?}");
    };
    assert_eq!(subscribe.user.unique_id, "subscriber");
    assert_eq!(subscribe.sub_month, 3);
    assert_eq!(subscribe.subscribe_type, 1);
    assert_eq!(subscribe.old_subscribe_status, 1);
    assert_eq!(subscribe.subscribing_status, 2);
    assert_eq!(subscribe.exhibition_type, 2);
    assert_eq!(
        subscribe.message_type, 0,
        "raw code preserved (absent-or-zero)"
    );
    assert_eq!(subscribe.gift_source, 3);
    assert_eq!(subscribe.message_display_style, 1);
    assert!(subscribe.is_send);
    assert!(!subscribe.is_custom);
    assert_eq!(subscribe.package_id, "pkg-1");
    assert!(event.user().is_some());

    // Signed wire counts clamp instead of wrapping.
    let negative = WebcastSubNotifyMessage {
        sub_month: -5,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Subscribe(negative) = decode_event(method::SUBSCRIBE, &negative) else {
        panic!("expected subscribe");
    };
    assert_eq!(negative.sub_month, 0);
}

#[test]
fn envelope_roundtrip() {
    let payload = WebcastEnvelopeMessage {
        envelope_info: Some(MessageRedEnvelopInfo {
            envelope_id: "env-1".to_owned(),
            business_type: 2,
            envelope_idc: "idc-1".to_owned(),
            send_user_name: "Sender".to_owned(),
            diamond_count: 99,
            people_count: 7,
            unpack_at: 12345,
            send_user_id: "1001".to_owned(),
            send_user_avatar: Some(ImageModel {
                url_list: vec![String::new(), "https://cdn.example/a.webp".to_owned()],
                ..Default::default()
            }),
            create_at: "2026-01-01".to_owned(),
            room_id: "555".to_owned(),
            follow_show_status: 1,
            skin_id: 4,
            vote_count: 12,
            super_fan_count: 2,
            ..Default::default()
        }),
        display: 1,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::ENVELOPE, &payload);
    let LiveEvent::Envelope(envelope) = &event else {
        panic!("expected envelope, got {event:?}");
    };
    assert_eq!(envelope.envelope_id, "env-1");
    assert_eq!(envelope.envelope_idc, "idc-1");
    assert_eq!(envelope.business_type, 2);
    assert_eq!(envelope.display, 1);
    assert_eq!(envelope.diamond_count, 99);
    assert_eq!(envelope.people_count, 7);
    assert_eq!(envelope.unpack_at, 12345);
    assert_eq!(envelope.send_user_name, "Sender");
    assert_eq!(envelope.send_user_id, "1001");
    assert_eq!(
        envelope.send_user_avatar_url.as_deref(),
        Some("https://cdn.example/a.webp"),
        "first non-empty avatar URL wins"
    );
    assert_eq!(envelope.room_id, "555");
    assert_eq!(envelope.vote_count, 12);
    assert_eq!(envelope.super_fan_count, 2);
    assert!(
        event.user().is_none(),
        "no User message on the wire to fabricate"
    );

    // A missing detail block degrades to defaults, not a dropped event.
    let bare = WebcastEnvelopeMessage::default().encode_to_vec();
    let LiveEvent::Envelope(bare) = decode_event(method::ENVELOPE, &bare) else {
        panic!("expected envelope");
    };
    assert_eq!(bare, ttl_live_events::EnvelopeEvent::default());
}

#[test]
fn control_roundtrip() {
    let payload = WebcastControlMessage {
        action: 1,
        tips: "paused".to_owned(),
        float_text: Some(Text {
            default_pattern: "paused text".to_owned(),
            ..Default::default()
        }),
        float_style: 2,
        perception_audience_text: Some(Text {
            pieces: vec![
                TextPiece {
                    string_value: "thanks".to_owned(),
                    ..Default::default()
                },
                TextPiece {
                    string_value: " all".to_owned(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::CONTROL, &payload);
    let LiveEvent::Control(control) = &event else {
        panic!("expected control, got {event:?}");
    };
    assert_eq!(control.action, 1, "raw code retained");
    assert_eq!(control.kind(), ControlKind::StreamPaused);
    assert_eq!(control.tips, "paused");
    assert_eq!(control.float_text, "paused text");
    assert_eq!(control.float_style, 2);
    assert_eq!(
        control.perception_audience_text, "thanks all",
        "string pieces are concatenated when there is no default pattern"
    );

    // An unconfirmed code stays Other with the raw value intact.
    let unknown = WebcastControlMessage {
        action: 99,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Control(unknown) = decode_event(method::CONTROL, &unknown) else {
        panic!("expected control");
    };
    assert_eq!(unknown.action, 99);
    assert_eq!(unknown.kind(), ControlKind::Other);
    assert!(unknown.is_unclassified());
}

#[test]
fn question_roundtrip() {
    let payload = WebcastQuestionNewMessage {
        data: Some(Question {
            question_id: 9_007_199_254_740_993,
            content: "when is the next song?".to_owned(),
            answer_status: 1,
            create_time: 1_700_000_000,
            user: Some(user(7, "Asker")),
            create_from: 2,
            answer_from: 3,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::QUESTION, &payload);
    let LiveEvent::Question(question) = &event else {
        panic!("expected question, got {event:?}");
    };
    assert_eq!(question.user.unique_id, "asker");
    assert_eq!(question.question_id, 9_007_199_254_740_993);
    assert_eq!(question.content, "when is the next song?");
    assert_eq!(question.answer_status, 1);
    assert_eq!(question.create_time, 1_700_000_000);
    assert_eq!(question.create_from, 2);
    assert_eq!(question.answer_from, 3);
    assert!(event.user().is_some());

    let bare = WebcastQuestionNewMessage::default().encode_to_vec();
    let LiveEvent::Question(bare) = decode_event(method::QUESTION, &bare) else {
        panic!("expected question");
    };
    assert_eq!(bare, ttl_live_events::QuestionEvent::default());
}

#[test]
fn room_pin_roundtrip_normalises_the_pinned_chat() {
    let payload = WebcastRoomPinMessage {
        chat_message: Some(WebcastChatMessage {
            user: Some(user(9, "Pinned")),
            content: "pinned hello".to_owned(),
            ..Default::default()
        }),
        method: "WebcastChatMessage".to_owned(),
        pin_time: 1_700_000_100,
        operator: Some(user(3, "Mod")),
        action: 1,
        display_duration: 60,
        pin_msg_id: 424242,
        ec_streamer_key: "key-1".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::ROOM_PIN, &payload);
    let LiveEvent::RoomPin(pin) = &event else {
        panic!("expected room pin, got {event:?}");
    };
    assert_eq!(pin.operator.unique_id, "mod");
    assert_eq!(event.user().map(|u| u.unique_id.as_str()), Some("mod"));
    assert_eq!(pin.action, 1);
    assert_eq!(pin.pinned_method, "WebcastChatMessage");
    assert_eq!(pin.pin_time, 1_700_000_100);
    assert_eq!(pin.display_duration, 60);
    assert_eq!(pin.pin_msg_id, 424242);
    assert_eq!(pin.ec_streamer_key, "key-1");

    let Some(pinned) = pin.pinned.as_deref() else {
        panic!("pinned message must be normalised, got None");
    };
    let LiveEvent::Chat(chat) = pinned else {
        panic!("expected pinned chat, got {pinned:?}");
    };
    assert_eq!(chat.comment, "pinned hello");
    assert_eq!(chat.user.unique_id, "pinned");

    // No nested block: the pin metadata still survives.
    let bare = WebcastRoomPinMessage {
        action: 2,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::RoomPin(bare) = decode_event(method::ROOM_PIN, &bare) else {
        panic!("expected room pin");
    };
    assert_eq!(bare.action, 2);
    assert!(bare.pinned.is_none());
}

#[test]
fn room_roundtrip() {
    let payload = WebcastRoomMessage {
        content: "welcome to the room".to_owned(),
        supprot_landscape: true,
        source: 5,
        icon: Some(image("https://cdn.example/icon.webp")),
        scene: "room_scene".to_owned(),
        is_welcome: true,
        show_duration_ms: 3000,
        sub_scene: "sub".to_owned(),
        schema: "sslocal://webcast_room".to_owned(),
        signature: "sig".to_owned(),
        signature_version: "v1".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let LiveEvent::Room(room) = decode_event(method::ROOM, &payload) else {
        panic!("expected room");
    };
    assert_eq!(room.content, "welcome to the room");
    assert!(room.support_landscape, "wire `supprot_landscape` (sic)");
    assert_eq!(room.source, 5);
    assert_eq!(
        room.icon_url.as_deref(),
        Some("https://cdn.example/icon.webp")
    );
    assert_eq!(room.scene, "room_scene");
    assert_eq!(room.sub_scene, "sub");
    assert!(room.is_welcome);
    assert_eq!(room.show_duration_ms, 3000);
    assert_eq!(room.schema, "sslocal://webcast_room");
    assert_eq!(room.signature, "sig");
    assert_eq!(room.signature_version, "v1");
}

#[test]
fn banner_roundtrip_uses_only_common_fields() {
    let payload = WebcastInRoomBannerMessage {
        common: Some(CommonMessageData {
            describe: "banner describe".to_owned(),
            display_text: Some(Text {
                default_pattern: "Banner text".to_owned(),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let LiveEvent::Banner(banner) = decode_event(method::IN_ROOM_BANNER, &payload) else {
        panic!("expected banner");
    };
    assert_eq!(banner.display_text, "Banner text");
    assert_eq!(banner.describe, "banner describe");

    // The pinned schema has no banner field beyond `common`.
    let bare = WebcastInRoomBannerMessage::default().encode_to_vec();
    let LiveEvent::Banner(bare) = decode_event(method::IN_ROOM_BANNER, &bare) else {
        panic!("expected banner");
    };
    assert_eq!(bare, ttl_live_events::BannerEvent::default());
}

fn subgoal(id: i64) -> LiveStreamSubGoal {
    LiveStreamSubGoal {
        r#type: 1,
        id,
        progress: 40,
        target: 100,
        gift: Some(LiveStreamSubGoalGift {
            name: "Rose".to_owned(),
            diamond_count: 1,
            ..Default::default()
        }),
        id_str: id.to_string(),
        recommended_text: "keep going".to_owned(),
        ..Default::default()
    }
}

#[test]
fn goal_update_roundtrip() {
    let payload = WebcastGoalUpdateMessage {
        indicator: Some(LiveStreamGoalIndicator {
            key: "goal_key".to_owned(),
            op: 1,
            ..Default::default()
        }),
        goal: Some(LiveStreamGoal {
            id: 77,
            r#type: 2,
            status: 1,
            sub_goals: vec![subgoal(11)],
            description: "100 roses".to_owned(),
            id_str: "77".to_owned(),
            stats: Some(GoalStats {
                total_coins: 1234,
                total_contributor: 56,
                ..Default::default()
            }),
            ..Default::default()
        }),
        contributor_id: 42,
        contributor_avatar: Some(image("https://cdn.example/c.webp")),
        contributor_display_id: "contributor42".to_owned(),
        contribute_subgoal: Some(subgoal(11)),
        contribute_count: 3,
        contribute_score: 300,
        gift_repeat_count: 3,
        contributor_id_str: "42".to_owned(),
        pin_info: Some(GoalPinInfoProto {
            pin: true,
            pin_end_time: 1_700_000_200,
            sub_goal_id: 11,
            sub_goal_id_str: "11".to_owned(),
            ..Default::default()
        }),
        update_source: 2,
        goal_extra: "extra".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GOAL_UPDATE, &payload);
    let LiveEvent::GoalUpdate(goal) = &event else {
        panic!("expected goal update, got {event:?}");
    };
    assert_eq!(goal.contributor_id, 42);
    assert_eq!(goal.contributor_id_str, "42");
    assert_eq!(goal.contributor_display_id, "contributor42");
    assert_eq!(
        goal.contributor_avatar_url.as_deref(),
        Some("https://cdn.example/c.webp")
    );
    assert_eq!(goal.contribute_count, 3);
    assert_eq!(goal.contribute_score, 300);
    assert_eq!(goal.gift_repeat_count, 3);
    assert_eq!(goal.update_source, 2);
    assert_eq!(goal.goal_extra, "extra");
    assert_eq!(goal.goal_id, 77);
    assert_eq!(goal.goal_id_str, "77");
    assert_eq!(goal.goal_type, 2);
    assert_eq!(goal.goal_status, 1);
    assert_eq!(goal.goal_description, "100 roses");
    assert_eq!(goal.indicator_key, "goal_key");
    assert_eq!(goal.indicator_op, 1);
    assert_eq!(goal.stats_total_coins, 1234);
    assert_eq!(goal.stats_total_contributor, 56);

    let contribute = goal
        .contribute_subgoal
        .as_ref()
        .expect("contribute subgoal");
    assert_eq!(contribute.id, 11);
    assert_eq!(contribute.progress, 40);
    assert_eq!(contribute.target, 100);
    assert_eq!(contribute.gift_name, "Rose");
    assert_eq!(contribute.gift_diamond_count, 1);
    assert_eq!(goal.sub_goals.len(), 1);
    assert_eq!(goal.sub_goals[0].recommended_text, "keep going");

    let pin = goal.pin_info.as_ref().expect("pin info");
    assert!(pin.pin);
    assert!(!pin.unpin);
    assert_eq!(pin.pin_end_time, 1_700_000_200);
    assert_eq!(pin.sub_goal_id, 11);
}

#[test]
fn goal_sub_goals_are_capped() {
    let payload = WebcastGoalUpdateMessage {
        goal: Some(LiveStreamGoal {
            sub_goals: (0..MAX_GOAL_SUB_GOALS_PER_EVENT as i64 + 5)
                .map(subgoal)
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::GoalUpdate(goal) = decode_event(method::GOAL_UPDATE, &payload) else {
        panic!("expected goal update");
    };
    assert_eq!(goal.sub_goals.len(), MAX_GOAL_SUB_GOALS_PER_EVENT);
}

#[test]
fn link_mic_roundtrip() {
    let payload = WebcastLinkMicMethod {
        message_type: 1,
        anchor_linkmic_id: 10,
        anchor_linkmic_id_str: "10".to_owned(),
        user_id: 42,
        fan_ticket: 500,
        total_linkmic_fan_ticket: 9000,
        channel_id: 7,
        layout: 2,
        vendor: 1,
        dimension: 3,
        theme: "battle".to_owned(),
        invite_uid: 43,
        answer: 1,
        start_time: 1_700_000_000,
        duration: 300,
        match_type: 4,
        win: true,
        prompts: "prompts".to_owned(),
        to_user_id: 44,
        linkmic_layout: 2,
        from_user_id: 45,
        tips: "tips".to_owned(),
        start_time_ms: 1_700_000_000_000,
        confluence_type: 1,
        from_room_id: 46,
        invite_type: 2,
        sub_type: 1,
        rival_anchor_id: 47,
        rival_linkmic_id: 12,
        rival_linkmic_id_str: "12".to_owned(),
        show_popup: true,
        sec_invite_uid: 48,
        scene: 9,
        sec_apply_uid: 49,
        linked_users: vec![user(42, "GuestA"), user(43, "GuestB")],
        sec_from_user_id: "sec45".to_owned(),
        reply_type: 1,
        reply_prompts: "ok".to_owned(),
        sec_to_user_id: "sec44".to_owned(),
        fan_ticket_icon_type: 3,
        access_key: "must-not-be-carried".to_owned(),
        app_sign: "must-not-be-carried".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC, &payload);
    let LiveEvent::LinkMic(link_mic) = &event else {
        panic!("expected link mic, got {event:?}");
    };
    assert_eq!(link_mic.message_type, 1);
    assert_eq!(link_mic.anchor_linkmic_id, 10);
    assert_eq!(link_mic.anchor_linkmic_id_str, "10");
    assert_eq!(link_mic.user_id, 42);
    assert_eq!(link_mic.fan_ticket, 500);
    assert_eq!(link_mic.total_linkmic_fan_ticket, 9000);
    assert_eq!(link_mic.channel_id, 7);
    assert_eq!(link_mic.theme, "battle");
    assert_eq!(link_mic.invite_uid, 43);
    assert_eq!(link_mic.start_time, 1_700_000_000);
    assert_eq!(link_mic.start_time_ms, 1_700_000_000_000);
    assert_eq!(link_mic.duration, 300);
    assert_eq!(link_mic.match_type, 4);
    assert!(link_mic.win);
    assert!(link_mic.show_popup);
    assert_eq!(link_mic.from_user_id, 45);
    assert_eq!(link_mic.to_user_id, 44);
    assert_eq!(link_mic.from_room_id, 46);
    assert_eq!(link_mic.rival_anchor_id, 47);
    assert_eq!(link_mic.rival_linkmic_id_str, "12");
    assert_eq!(link_mic.reply_type, 1);
    assert_eq!(link_mic.sec_from_user_id, "sec45");
    assert_eq!(link_mic.fan_ticket_icon_type, 3);
    assert_eq!(link_mic.linked_users.len(), 2);
    assert_eq!(link_mic.linked_users[0].unique_id, "guesta");
    assert_eq!(link_mic.linked_users[1].unique_id, "guestb");

    // Credential-bearing wire fields never reach the stable struct.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");
}

#[test]
fn linked_users_are_capped() {
    let payload = WebcastLinkMicMethod {
        linked_users: (0..MAX_LINKED_USERS_PER_EVENT as i64 + 3)
            .map(|i| user(i, &format!("guest{i}")))
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMic(link_mic) = decode_event(method::LINK_MIC, &payload) else {
        panic!("expected link mic");
    };
    assert_eq!(link_mic.linked_users.len(), MAX_LINKED_USERS_PER_EVENT);
}

fn text(pattern: &str) -> Text {
    Text {
        default_pattern: pattern.to_owned(),
        ..Default::default()
    }
}

fn badge() -> BadgeStruct {
    BadgeStruct {
        display_type: 2,
        priority_type: 3,
        scene_type: 4,
        position: 5,
        display_status: 6,
        greyed_by_client: 7,
        exhibition_type: 8,
        display: true,
        is_customized: true,
        text: Some(TextBadge {
            default_pattern: "Host".to_owned(),
            ..Default::default()
        }),
        str: Some(StringBadge {
            str: "VIP".to_owned(),
            ..Default::default()
        }),
        image: Some(ImageBadge {
            image: Some(image("https://cdn.example/badge.webp")),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn live_intro_roundtrip() {
    let payload = WebcastLiveIntroMessage {
        id: -9,
        audit_status: 1,
        content: "welcome in".to_owned(),
        user: Some(user(11, "Host")),
        intro_mode: 2,
        badges: vec![badge()],
        content_language: "en".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LIVE_INTRO, &payload);
    assert_eq!(event.method(), method::LIVE_INTRO);
    let LiveEvent::LiveIntro(intro) = &event else {
        panic!("expected live intro, got {event:?}");
    };
    assert_eq!(intro.id, -9, "raw signed id preserved");
    assert_eq!(intro.audit_status, 1);
    assert_eq!(intro.content, "welcome in");
    assert_eq!(intro.user.unique_id, "host");
    assert_eq!(intro.intro_mode, 2);
    assert_eq!(intro.content_language, "en");
    assert_eq!(intro.badge_count, 1);
    assert_eq!(intro.badges.len(), 1);
    let badge = &intro.badges[0];
    assert_eq!(badge.display_type, 2);
    assert_eq!(badge.priority_type, 3);
    assert_eq!(badge.scene_type, 4);
    assert_eq!(badge.position, 5);
    assert_eq!(badge.display_status, 6);
    assert_eq!(badge.greyed_by_client, 7);
    assert_eq!(badge.exhibition_type, 8);
    assert!(badge.display);
    assert!(badge.is_customized);
    assert_eq!(badge.text_default_pattern, "Host");
    assert_eq!(badge.str_value, "VIP");
    assert_eq!(
        badge.image_url.as_deref(),
        Some("https://cdn.example/badge.webp")
    );
    assert_eq!(
        event.user().map(|found| found.unique_id.as_str()),
        Some("host")
    );

    let bare = WebcastLiveIntroMessage::default().encode_to_vec();
    let LiveEvent::LiveIntro(bare) = decode_event(method::LIVE_INTRO, &bare) else {
        panic!("expected live intro");
    };
    assert_eq!(bare, ttl_live_events::LiveIntroEvent::default());
}

#[test]
fn live_intro_badges_are_capped() {
    let payload = WebcastLiveIntroMessage {
        badges: (0..MAX_LIVE_INTRO_BADGES_PER_EVENT + 3)
            .map(|_| badge())
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LiveIntro(intro) = decode_event(method::LIVE_INTRO, &payload) else {
        panic!("expected live intro");
    };
    assert_eq!(intro.badges.len(), MAX_LIVE_INTRO_BADGES_PER_EVENT);
    assert_eq!(
        intro.badge_count,
        (MAX_LIVE_INTRO_BADGES_PER_EVENT + 3) as u64,
        "badge_count reports the wire total before capping"
    );
}

#[test]
fn barrage_roundtrip() {
    let payload = WebcastBarrageMessage {
        event: Some(BarrageEventProto {
            event_name: "gift_gallery".to_owned(),
            params: HashMap::from([
                ("b".to_owned(), "2".to_owned()),
                ("a".to_owned(), "1".to_owned()),
            ]),
            ..Default::default()
        }),
        msg_type: 3,
        icon: Some(image("https://cdn.example/icon.webp")),
        content: Some(Text {
            pieces: vec![
                TextPiece {
                    string_value: "hello ".to_owned(),
                    ..Default::default()
                },
                TextPiece {
                    string_value: "world".to_owned(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        duration: 4500,
        background: Some(image("https://cdn.example/bg.webp")),
        right_icon: Some(image("https://cdn.example/right.webp")),
        display_config: 2,
        gallery_gift_id: 777,
        scene: "barrage_scene".to_owned(),
        right_label: Some(RightLabel {
            background_color: "#fff".to_owned(),
            content: Some(text("NEW")),
            height: 12,
            ..Default::default()
        }),
        use_marquee: true,
        show_type: 4,
        badge: Some(badge()),
        render_type: 5,
        left_icon_display_type: 6,
        ribbon_animation: Some(image("https://cdn.example/ribbon.webp")),
        hybrid_url: "https://hybrid.example/x".to_owned(),
        schema: "sslocal://barrage".to_owned(),
        sub_type: "sub".to_owned(),
        common_barrage_content: Some(text("common text")),
        user: Some(user(21, "Barrager")),
        privilege_log_extra: Some(PrivilegeLogExtra {
            privilege_order_id: "must-not-be-carried".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::BARRAGE, &payload);
    let LiveEvent::Barrage(barrage) = &event else {
        panic!("expected barrage, got {event:?}");
    };
    assert_eq!(barrage.user.unique_id, "barrager");
    assert_eq!(
        event.user().map(|found| found.unique_id.as_str()),
        Some("barrager")
    );
    assert_eq!(barrage.event_name, "gift_gallery");
    assert_eq!(
        barrage.event_params,
        [
            ttl_live_events::BarrageEventParam {
                key: "a".to_owned(),
                value: "1".to_owned(),
            },
            ttl_live_events::BarrageEventParam {
                key: "b".to_owned(),
                value: "2".to_owned(),
            },
        ],
        "params are sorted by key"
    );
    assert_eq!(barrage.msg_type, 3);
    assert_eq!(barrage.content, "hello world");
    assert_eq!(barrage.common_barrage_content, "common text");
    assert_eq!(barrage.duration, 4500);
    assert_eq!(barrage.scene, "barrage_scene");
    assert_eq!(barrage.sub_type, "sub");
    assert_eq!(barrage.display_config, 2);
    assert_eq!(barrage.show_type, 4);
    assert_eq!(barrage.render_type, 5);
    assert_eq!(barrage.left_icon_display_type, 6);
    assert_eq!(barrage.gallery_gift_id, 777);
    assert!(barrage.use_marquee);
    assert_eq!(barrage.schema, "sslocal://barrage");
    assert_eq!(barrage.hybrid_url, "https://hybrid.example/x");
    assert_eq!(barrage.right_label_background_color, "#fff");
    assert_eq!(barrage.right_label_content, "NEW");
    assert_eq!(barrage.right_label_height, 12);
    assert_eq!(
        barrage.icon_url.as_deref(),
        Some("https://cdn.example/icon.webp")
    );
    assert_eq!(
        barrage.background_url.as_deref(),
        Some("https://cdn.example/bg.webp")
    );
    assert_eq!(
        barrage.right_icon_url.as_deref(),
        Some("https://cdn.example/right.webp")
    );
    assert_eq!(
        barrage.ribbon_animation_url.as_deref(),
        Some("https://cdn.example/ribbon.webp")
    );

    // Omitted detail blocks (here `privilege_log_extra`) never reach the
    // stable struct.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastBarrageMessage::default().encode_to_vec();
    let LiveEvent::Barrage(bare) = decode_event(method::BARRAGE, &bare) else {
        panic!("expected barrage");
    };
    assert_eq!(bare, ttl_live_events::BarrageEvent::default());
}

#[test]
fn barrage_event_params_are_capped() {
    let params: HashMap<String, String> = (0..MAX_BARRAGE_EVENT_PARAMS_PER_EVENT + 2)
        .map(|i| (format!("k{i:03}"), format!("v{i}")))
        .collect();
    let payload = WebcastBarrageMessage {
        event: Some(BarrageEventProto {
            event_name: "e".to_owned(),
            params,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Barrage(barrage) = decode_event(method::BARRAGE, &payload) else {
        panic!("expected barrage");
    };
    assert_eq!(
        barrage.event_params.len(),
        MAX_BARRAGE_EVENT_PARAMS_PER_EVENT
    );
    assert_eq!(barrage.event_params[0].key, "k000");
}

#[test]
fn im_delete_roundtrip() {
    let payload = WebcastImDeleteMessage {
        delete_msg_ids: vec![-1, 101, 102],
        delete_user_ids: vec![201],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::IM_DELETE, &payload);
    assert_eq!(event.method(), method::IM_DELETE);
    let LiveEvent::ImDelete(delete) = &event else {
        panic!("expected im delete, got {event:?}");
    };
    assert_eq!(
        delete.delete_msg_ids,
        [-1, 101, 102],
        "raw signed ids, wire order"
    );
    assert_eq!(delete.delete_user_ids, [201]);
    assert!(event.user().is_none());

    let bare = WebcastImDeleteMessage::default().encode_to_vec();
    let LiveEvent::ImDelete(bare) = decode_event(method::IM_DELETE, &bare) else {
        panic!("expected im delete");
    };
    assert_eq!(bare, ttl_live_events::ImDeleteEvent::default());
}

#[test]
fn im_delete_ids_are_capped() {
    let ids: Vec<i64> = (0..MAX_IM_DELETE_IDS_PER_EVENT as i64 + 5).collect();
    let payload = WebcastImDeleteMessage {
        delete_msg_ids: ids.clone(),
        delete_user_ids: ids,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::ImDelete(delete) = decode_event(method::IM_DELETE, &payload) else {
        panic!("expected im delete");
    };
    assert_eq!(delete.delete_msg_ids.len(), MAX_IM_DELETE_IDS_PER_EVENT);
    assert_eq!(delete.delete_user_ids.len(), MAX_IM_DELETE_IDS_PER_EVENT);
}

#[test]
fn unauthorized_member_roundtrip() {
    let payload = WebcastUnauthorizedMemberMessage {
        action: 7,
        nick_name_prefix: Some(Text {
            pieces: vec![
                TextPiece {
                    string_value: "un".to_owned(),
                    ..Default::default()
                },
                TextPiece {
                    string_value: "auth".to_owned(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        nick_name: "Stranger".to_owned(),
        enter_text: Some(text("entered")),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::UNAUTHORIZED_MEMBER, &payload);
    let LiveEvent::UnauthorizedMember(member) = &event else {
        panic!("expected unauthorized member, got {event:?}");
    };
    assert_eq!(member.action, 7);
    assert_eq!(member.nick_name, "Stranger");
    assert_eq!(member.nick_name_prefix, "unauth");
    assert_eq!(member.enter_text, "entered");
    assert!(
        event.user().is_none(),
        "no User message on the wire to fabricate"
    );

    let bare = WebcastUnauthorizedMemberMessage::default().encode_to_vec();
    let LiveEvent::UnauthorizedMember(bare) = decode_event(method::UNAUTHORIZED_MEMBER, &bare)
    else {
        panic!("expected unauthorized member");
    };
    assert_eq!(bare, ttl_live_events::UnauthorizedMemberEvent::default());
}

#[test]
fn access_recall_roundtrip() {
    let payload = WebcastAccessRecallMessage {
        status: 2,
        duration: 3000,
        end_time: 1_700_000_300,
        scene: "recall_scene".to_owned(),
        notice: Some(Text {
            pieces: vec![TextPiece {
                string_value: "notice text".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        content: Some(text("recalled")),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::ACCESS_RECALL, &payload);
    let LiveEvent::AccessRecall(recall) = &event else {
        panic!("expected access recall, got {event:?}");
    };
    assert_eq!(recall.status, 2);
    assert_eq!(recall.duration, 3000);
    assert_eq!(recall.end_time, 1_700_000_300);
    assert_eq!(recall.scene, "recall_scene");
    assert_eq!(recall.notice, "notice text");
    assert_eq!(recall.content, "recalled");
    assert!(event.user().is_none());

    let bare = WebcastAccessRecallMessage::default().encode_to_vec();
    let LiveEvent::AccessRecall(bare) = decode_event(method::ACCESS_RECALL, &bare) else {
        panic!("expected access recall");
    };
    assert_eq!(bare, ttl_live_events::AccessRecallEvent::default());
}

#[test]
fn rank_text_roundtrip() {
    let payload = WebcastRankTextMessage {
        scene: 3,
        owner_idx_before_update: 2,
        owner_idx_after_update: 5,
        self_get_badge_msg: Some(text("you got a badge")),
        other_get_badge_msg: Some(Text {
            pieces: vec![TextPiece {
                string_value: "they got a badge".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        cur_user_id: 999,
        left_icon: Some(image("https://cdn.example/left.webp")),
        content: Some(text("rank content")),
        rank_type: 4,
        user_enigma_info: Some(RankUserEnigmaInfo {
            is_enigma_mask_on: true,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::RANK_TEXT, &payload);
    let LiveEvent::RankText(rank) = &event else {
        panic!("expected rank text, got {event:?}");
    };
    assert_eq!(rank.scene, 3);
    assert_eq!(rank.owner_idx_before_update, 2);
    assert_eq!(rank.owner_idx_after_update, 5);
    assert_eq!(rank.self_get_badge_msg, "you got a badge");
    assert_eq!(rank.other_get_badge_msg, "they got a badge");
    assert_eq!(rank.cur_user_id, 999);
    assert_eq!(rank.rank_type, 4);
    assert_eq!(rank.content, "rank content");
    assert!(rank.is_enigma_mask_on);
    assert_eq!(
        rank.left_icon_url.as_deref(),
        Some("https://cdn.example/left.webp")
    );
    assert!(
        event.user().is_none(),
        "cur_user_id is a bare scalar, not a User"
    );

    let bare = WebcastRankTextMessage::default().encode_to_vec();
    let LiveEvent::RankText(bare) = decode_event(method::RANK_TEXT, &bare) else {
        panic!("expected rank text");
    };
    assert_eq!(bare, ttl_live_events::RankTextEvent::default());
}

fn poll_option_proto(idx: i32) -> PollOptionInfo {
    PollOptionInfo {
        votes: 10 + i64::from(idx),
        display_content: format!("Option {idx}"),
        option_idx: idx,
        vote_user_list: vec![VoteUser {
            user_id: 31,
            nick_name: "Voter".to_owned(),
            avatar_thumb: Some(image("https://cdn.example/voter.webp")),
            vote_count: 3,
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn poll_roundtrip() {
    let payload = WebcastPollMessage {
        message_type: 1,
        poll_id: 555,
        poll_kind: 2,
        start_content: Some(PollStartContent {
            start_time: 100,
            end_time: 200,
            option_list: vec![
                poll_option_proto(0),
                PollOptionInfo {
                    votes: -4,
                    display_content: "No".to_owned(),
                    option_idx: 1,
                    ..Default::default()
                },
            ],
            title: "start title".to_owned(),
            operator: Some(user(9, "Starter")),
            ..Default::default()
        }),
        poll_basic_info: Some(PollBasicInfo {
            poll_sponsor: "sponsor".to_owned(),
            gift_id: 88,
            title: "Best song?".to_owned(),
            is_suggested_question: true,
            user_cnt: 77,
            gift: Some(GiftDetail {
                name: "Rose".to_owned(),
                diamond_count: 5,
                ..Default::default()
            }),
            poll_id_str: "poll-555".to_owned(),
            suggested_question_key: "key-1".to_owned(),
            poll_duration: 600,
            time_remain: 120,
            poll_index: 3,
            template_id: 44,
            ..Default::default()
        }),
        template_content: Some(TemplateContent {
            template_id: 99,
            template_id_str: "tpl-99".to_owned(),
            status: 1,
            poll_kind: 7,
            appeal_status: 2,
            violation_id_str: "viol-1".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::POLL, &payload);
    let LiveEvent::Poll(poll) = &event else {
        panic!("expected poll, got {event:?}");
    };
    assert_eq!(poll.message_type, 1);
    assert_eq!(poll.poll_id, 555);
    assert_eq!(poll.poll_kind, 2);
    assert_eq!(poll.poll_id_str, "poll-555");
    assert_eq!(
        poll.title, "Best song?",
        "basic info title wins over start title"
    );
    assert_eq!(poll.poll_sponsor, "sponsor");
    assert_eq!(poll.gift_id, 88);
    assert_eq!(poll.gift_name, "Rose");
    assert_eq!(poll.gift_diamond_count, 5);
    assert!(poll.is_suggested_question);
    assert_eq!(poll.user_cnt, 77);
    assert_eq!(poll.suggested_question_key, "key-1");
    assert_eq!(poll.poll_duration, 600);
    assert_eq!(poll.time_remain, 120);
    assert_eq!(poll.poll_index, 3);
    assert_eq!(poll.template_id, 44, "basic info template_id wins");
    assert_eq!(poll.template_id_str, "tpl-99");
    assert_eq!(poll.template_status, 1);
    assert_eq!(poll.template_poll_kind, 7);
    assert_eq!(poll.template_appeal_status, 2);
    assert_eq!(poll.violation_id_str, "viol-1");
    assert_eq!(poll.start_time, 100);
    assert_eq!(poll.end_time, 200);
    assert_eq!(poll.options.len(), 2);
    assert_eq!(poll.options[0].votes, 10);
    assert_eq!(poll.options[0].display_content, "Option 0");
    assert_eq!(poll.options[0].option_idx, 0);
    assert_eq!(poll.options[0].voters.len(), 1);
    assert_eq!(poll.options[0].voters[0].user_id, 31);
    assert_eq!(poll.options[0].voters[0].nick_name, "Voter");
    assert_eq!(
        poll.options[0].voters[0].avatar_url.as_deref(),
        Some("https://cdn.example/voter.webp")
    );
    assert_eq!(poll.options[0].voters[0].vote_count, 3);
    assert_eq!(poll.options[1].votes, 0, "negative votes clamp via count()");
    assert_eq!(
        poll.operator.as_ref().map(|found| found.unique_id.as_str()),
        Some("starter")
    );
    assert!(
        event.user().is_none(),
        "poll operator role depends on the content block; not the event actor"
    );

    // End-content block: end_type and its operator/options are selected.
    let ended = WebcastPollMessage {
        end_content: Some(PollEndContent {
            end_type: 3,
            option_list: vec![poll_option_proto(2)],
            operator: Some(user(8, "Ender")),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Poll(ended) = decode_event(method::POLL, &ended) else {
        panic!("expected poll");
    };
    assert_eq!(ended.end_type, 3);
    assert_eq!(ended.options.len(), 1);
    assert_eq!(
        ended
            .operator
            .as_ref()
            .map(|found| found.unique_id.as_str()),
        Some("ender")
    );

    // Update-votes block: options and operator are selected when it is the
    // only content block present.
    let updated = WebcastPollMessage {
        update_votes_content: Some(PollUpdateVotesContent {
            option_list: vec![poll_option_proto(4)],
            operator: Some(user(7, "Updater")),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Poll(updated) = decode_event(method::POLL, &updated) else {
        panic!("expected poll");
    };
    assert_eq!(updated.options.len(), 1);
    assert_eq!(updated.options[0].display_content, "Option 4");
    assert_eq!(
        updated
            .operator
            .as_ref()
            .map(|found| found.unique_id.as_str()),
        Some("updater")
    );

    let bare = WebcastPollMessage::default().encode_to_vec();
    let LiveEvent::Poll(bare) = decode_event(method::POLL, &bare) else {
        panic!("expected poll");
    };
    assert_eq!(bare, ttl_live_events::PollEvent::default());
}

#[test]
fn poll_options_and_voters_are_capped() {
    let option = PollOptionInfo {
        vote_user_list: (0..MAX_POLL_VOTERS_PER_OPTION as i64 + 2)
            .map(|i| VoteUser {
                user_id: i,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let payload = WebcastPollMessage {
        start_content: Some(PollStartContent {
            option_list: (0..MAX_POLL_OPTIONS_PER_EVENT + 3)
                .map(|_| option.clone())
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Poll(poll) = decode_event(method::POLL, &payload) else {
        panic!("expected poll");
    };
    assert_eq!(poll.options.len(), MAX_POLL_OPTIONS_PER_EVENT);
    assert_eq!(poll.options[0].voters.len(), MAX_POLL_VOTERS_PER_OPTION);
}

#[test]
fn room_verify_roundtrip() {
    let payload = WebcastRoomVerifyMessage {
        action: 2,
        content: "verify the room".to_owned(),
        notice_type: -3,
        close_room: true,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::ROOM_VERIFY, &payload);
    let LiveEvent::RoomVerify(verify) = &event else {
        panic!("expected room verify, got {event:?}");
    };
    assert_eq!(verify.action, 2);
    assert_eq!(verify.content, "verify the room");
    assert_eq!(verify.notice_type, -3, "raw signed value preserved");
    assert!(verify.close_room);
    assert!(event.user().is_none());

    let bare = WebcastRoomVerifyMessage::default().encode_to_vec();
    let LiveEvent::RoomVerify(bare) = decode_event(method::ROOM_VERIFY, &bare) else {
        panic!("expected room verify");
    };
    assert_eq!(bare, ttl_live_events::RoomVerifyEvent::default());
}

#[test]
fn viewer_picks_roundtrip() {
    let payload = WebcastViewerPicksUpdateMessage {
        update_type: 3,
        info: Some(ViewerPicksInfo {
            viewer_picks_id: 12345,
            gift_pick_list: vec![
                GiftPickWithScore {
                    gift_pick: Some(GiftPick {
                        gift_id: 77,
                        customized_desc: "pick me".to_owned(),
                        gift_icon: Some(image("https://cdn.example/pick.webp")),
                        gift_price: 25,
                        gift_pick_id: 9001,
                        gift_pick_id_str: "pick-9001".to_owned(),
                        is_priority_request: true,
                        desc_source: 4,
                        ..Default::default()
                    }),
                    score: 60,
                    ..Default::default()
                },
                GiftPickWithScore {
                    gift_pick: None,
                    score: -3,
                    ..Default::default()
                },
            ],
            status: 1,
            round_duration_sec: 30,
            start_time_ms: 1000,
            end_time_ms: 2000,
            has_duration: true,
            has_score: true,
            enable_auto_restart: true,
            started_from_auto_restart: false,
            viewer_picks_id_str: "vp-12345".to_owned(),
            display_mode: 2,
            scene: 5,
            header_image: Some(ViewerPicksHeaderImage {
                image: Some(image("https://cdn.example/header.webp")),
                schema_url: "sslocal://vp".to_owned(),
                ..Default::default()
            }),
            started_from_auto_start: true,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::VIEWER_PICKS_UPDATE, &payload);
    let LiveEvent::ViewerPicksUpdate(picks) = &event else {
        panic!("expected viewer picks update, got {event:?}");
    };
    assert_eq!(picks.update_type, 3);
    assert_eq!(picks.viewer_picks_id, 12345);
    assert_eq!(picks.viewer_picks_id_str, "vp-12345");
    assert_eq!(picks.status, 1);
    assert_eq!(picks.round_duration_sec, 30);
    assert_eq!(picks.start_time_ms, 1000);
    assert_eq!(picks.end_time_ms, 2000);
    assert!(picks.has_duration);
    assert!(picks.has_score);
    assert!(picks.enable_auto_restart);
    assert!(!picks.started_from_auto_restart);
    assert!(picks.started_from_auto_start);
    assert_eq!(picks.display_mode, 2);
    assert_eq!(picks.scene, 5);
    assert_eq!(
        picks.header_image_url.as_deref(),
        Some("https://cdn.example/header.webp")
    );
    assert_eq!(picks.header_schema_url, "sslocal://vp");
    assert_eq!(picks.gift_picks.len(), 2);
    let pick = &picks.gift_picks[0];
    assert_eq!(pick.gift_id, 77);
    assert_eq!(pick.customized_desc, "pick me");
    assert_eq!(
        pick.gift_icon_url.as_deref(),
        Some("https://cdn.example/pick.webp")
    );
    assert_eq!(pick.gift_price, 25);
    assert_eq!(pick.gift_pick_id, 9001);
    assert_eq!(pick.gift_pick_id_str, "pick-9001");
    assert!(pick.is_priority_request);
    assert_eq!(pick.desc_source, 4);
    assert_eq!(pick.score, 60);
    // An absent pick block falls back while the (clamped) score survives.
    assert_eq!(picks.gift_picks[1].gift_id, 0);
    assert_eq!(picks.gift_picks[1].score, 0);
    assert!(event.user().is_none());

    let bare = WebcastViewerPicksUpdateMessage::default().encode_to_vec();
    let LiveEvent::ViewerPicksUpdate(bare) = decode_event(method::VIEWER_PICKS_UPDATE, &bare)
    else {
        panic!("expected viewer picks update");
    };
    assert_eq!(bare, ttl_live_events::ViewerPicksUpdateEvent::default());
}

#[test]
fn viewer_picks_are_capped() {
    let payload = WebcastViewerPicksUpdateMessage {
        info: Some(ViewerPicksInfo {
            gift_pick_list: (0..MAX_VIEWER_PICKS_PER_EVENT as i64 + 2)
                .map(|i| GiftPickWithScore {
                    gift_pick: Some(GiftPick {
                        gift_pick_id: i,
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::ViewerPicksUpdate(picks) = decode_event(method::VIEWER_PICKS_UPDATE, &payload)
    else {
        panic!("expected viewer picks update");
    };
    assert_eq!(picks.gift_picks.len(), MAX_VIEWER_PICKS_PER_EVENT);
}

#[test]
fn link_mic_fan_ticket_roundtrip() {
    let payload = WebcastLinkMicFanTicketMethod {
        fan_ticket_room_notice: Some(FanTicketRoomNoticeContent {
            user_fan_ticket: vec![UserFanTicket {
                user_id: 31,
                fan_ticket: 500,
                match_total_score: 1200,
                match_rank: 1,
                countdown_info: Some(UserCountdownInfo {
                    countdown_id: 7,
                    score: 80,
                    target_score: 100,
                    completion_progress_percent: 80,
                    ..Default::default()
                }),
                play_info: Some(UserPlayInfo {
                    play_id: 66,
                    play_scene: 2,
                    score: 900,
                    rank: 1,
                    target_score: 2000,
                    user_tag: 3,
                    ..Default::default()
                }),
                icon_name: "icon".to_owned(),
                animation_name: "anim".to_owned(),
                ticket_ui_style: "style".to_owned(),
                completion_progress_percent: 75,
                top_guest_rank: 2,
                ticket_ui_style_v2: "style2".to_owned(),
                ..Default::default()
            }],
            total_linkmic_fan_ticket: 9999,
            match_id: 123,
            event_time: 1_700_000_000,
            fan_ticket_icon_url: "https://cdn.example/ticket.webp".to_owned(),
            play_id: 66,
            play_scene: 2,
            version: 3,
            score_type: 4,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_FAN_TICKET, &payload);
    let LiveEvent::LinkMicFanTicket(ticket) = &event else {
        panic!("expected link-mic fan ticket, got {event:?}");
    };
    assert_eq!(ticket.total_linkmic_fan_ticket, 9999);
    assert_eq!(ticket.match_id, 123);
    assert_eq!(ticket.event_time, 1_700_000_000);
    assert_eq!(
        ticket.fan_ticket_icon_url,
        "https://cdn.example/ticket.webp"
    );
    assert_eq!(ticket.play_id, 66);
    assert_eq!(ticket.play_scene, 2);
    assert_eq!(ticket.version, 3);
    assert_eq!(ticket.score_type, 4);
    assert_eq!(ticket.user_fan_tickets.len(), 1);
    let row = &ticket.user_fan_tickets[0];
    assert_eq!(row.user_id, 31);
    assert_eq!(row.fan_ticket, 500);
    assert_eq!(row.match_total_score, 1200);
    assert_eq!(row.match_rank, 1);
    assert_eq!(row.countdown_id, 7);
    assert_eq!(row.countdown_score, 80);
    assert_eq!(row.countdown_target_score, 100);
    assert_eq!(row.countdown_completion_progress_percent, 80);
    assert_eq!(row.play_id, 66);
    assert_eq!(row.play_scene, 2);
    assert_eq!(row.play_score, 900);
    assert_eq!(row.play_rank, 1);
    assert_eq!(row.play_target_score, 2000);
    assert_eq!(row.play_user_tag, 3);
    assert_eq!(row.icon_name, "icon");
    assert_eq!(row.animation_name, "anim");
    assert_eq!(row.ticket_ui_style, "style");
    assert_eq!(row.completion_progress_percent, 75);
    assert_eq!(row.top_guest_rank, 2);
    assert_eq!(row.ticket_ui_style_v2, "style2");
    assert!(event.user().is_none());

    let bare = WebcastLinkMicFanTicketMethod::default().encode_to_vec();
    let LiveEvent::LinkMicFanTicket(bare) = decode_event(method::LINK_MIC_FAN_TICKET, &bare) else {
        panic!("expected link-mic fan ticket");
    };
    assert_eq!(bare, ttl_live_events::LinkMicFanTicketEvent::default());
}

#[test]
fn link_mic_fan_ticket_users_are_capped() {
    let payload = WebcastLinkMicFanTicketMethod {
        fan_ticket_room_notice: Some(FanTicketRoomNoticeContent {
            user_fan_ticket: (0..MAX_FAN_TICKET_USERS_PER_EVENT as i64 + 3)
                .map(|i| UserFanTicket {
                    user_id: i,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicFanTicket(ticket) = decode_event(method::LINK_MIC_FAN_TICKET, &payload)
    else {
        panic!("expected link-mic fan ticket");
    };
    assert_eq!(
        ticket.user_fan_tickets.len(),
        MAX_FAN_TICKET_USERS_PER_EVENT
    );
}

#[test]
fn gift_panel_update_roundtrip() {
    let payload = WebcastGiftPanelUpdateMessage {
        room_id: 555,
        timestamp: 1_700_000_000_000,
        gallery_data: Some(GalleryData {
            progress: HashMap::from([
                (
                    20,
                    TitleData {
                        goal_count: 5,
                        current_sponsor_id: -7,
                        ..Default::default()
                    },
                ),
                (
                    10,
                    TitleData {
                        goal_count: 3,
                        current_sponsor_id: 42,
                        ..Default::default()
                    },
                ),
            ]),
            period: 3600,
            end_time_in_ms: 1_700_003_600_000,
            ..Default::default()
        }),
        goal_data: Some(GoalData {
            status: 1,
            goal_progress: HashMap::from([(
                9,
                Progress {
                    current_progress: 40,
                    target: 100,
                    expired_timestamp_in_ms: 1_700_000_000_000,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        }),
        room_based_gift_data: Some(RoomBasedGiftData {
            room_based_gifts: HashMap::from([
                (
                    200,
                    RoomBasedGifts {
                        gift_info: vec![GiftInfo {
                            id: 1,
                            price: 10,
                            ..Default::default()
                        }],
                        ..Default::default()
                    },
                ),
                (
                    100,
                    RoomBasedGifts {
                        gift_info: vec![
                            GiftInfo {
                                id: 2,
                                price: -5,
                                ..Default::default()
                            },
                            GiftInfo {
                                id: 3,
                                price: 30,
                                ..Default::default()
                            },
                        ],
                        ..Default::default()
                    },
                ),
            ]),
            ..Default::default()
        }),
        strategy_context: "ctx-1".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GIFT_PANEL_UPDATE, &payload);
    let LiveEvent::GiftPanelUpdate(panel) = &event else {
        panic!("expected gift panel update, got {event:?}");
    };
    assert_eq!(panel.room_id, 555);
    assert_eq!(panel.timestamp, 1_700_000_000_000);
    assert_eq!(panel.strategy_context, "ctx-1");
    assert_eq!(panel.gallery_period, 3600);
    assert_eq!(panel.gallery_end_time_in_ms, 1_700_003_600_000);
    assert_eq!(
        panel
            .gallery_progress
            .iter()
            .map(|entry| entry.key)
            .collect::<Vec<_>>(),
        [10, 20],
        "map-derived entries are sorted by key"
    );
    assert_eq!(panel.gallery_progress[0].goal_count, 3);
    assert_eq!(panel.gallery_progress[0].current_sponsor_id, 42);
    assert_eq!(panel.gallery_progress[1].goal_count, 5);
    assert_eq!(panel.gallery_progress[1].current_sponsor_id, -7);
    assert_eq!(panel.goal_status, 1);
    assert_eq!(panel.goal_progress.len(), 1);
    assert_eq!(panel.goal_progress[0].key, 9);
    assert_eq!(panel.goal_progress[0].current_progress, 40);
    assert_eq!(panel.goal_progress[0].target, 100);
    assert_eq!(
        panel.goal_progress[0].expired_timestamp_in_ms,
        1_700_000_000_000
    );
    assert_eq!(
        panel
            .room_based_gifts
            .iter()
            .map(|entry| (entry.room_id, entry.gift_id, entry.price))
            .collect::<Vec<_>>(),
        [(100, 2, 0), (100, 3, 30), (200, 1, 10)],
        "flattened by room key, wire order within a room, prices clamped"
    );
    assert!(event.user().is_none());

    let bare = WebcastGiftPanelUpdateMessage::default().encode_to_vec();
    let LiveEvent::GiftPanelUpdate(bare) = decode_event(method::GIFT_PANEL_UPDATE, &bare) else {
        panic!("expected gift panel update");
    };
    assert_eq!(bare, ttl_live_events::GiftPanelUpdateEvent::default());
}

#[test]
fn gift_panel_entries_are_capped() {
    let payload = WebcastGiftPanelUpdateMessage {
        gallery_data: Some(GalleryData {
            progress: (0..MAX_GIFT_PANEL_ENTRIES_PER_EVENT as i64 + 4)
                .map(|i| (i, TitleData::default()))
                .collect(),
            ..Default::default()
        }),
        goal_data: Some(GoalData {
            goal_progress: (0..MAX_GIFT_PANEL_ENTRIES_PER_EVENT as i64 + 2)
                .map(|i| (i, Progress::default()))
                .collect(),
            ..Default::default()
        }),
        room_based_gift_data: Some(RoomBasedGiftData {
            room_based_gifts: HashMap::from([(
                1,
                RoomBasedGifts {
                    gift_info: (0..MAX_GIFT_PANEL_ENTRIES_PER_EVENT as i64 + 3)
                        .map(|i| GiftInfo {
                            id: i,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                },
            )]),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::GiftPanelUpdate(panel) = decode_event(method::GIFT_PANEL_UPDATE, &payload)
    else {
        panic!("expected gift panel update");
    };
    assert_eq!(
        panel.gallery_progress.len(),
        MAX_GIFT_PANEL_ENTRIES_PER_EVENT
    );
    assert_eq!(panel.goal_progress.len(), MAX_GIFT_PANEL_ENTRIES_PER_EVENT);
    assert_eq!(
        panel.room_based_gifts.len(),
        MAX_GIFT_PANEL_ENTRIES_PER_EVENT
    );
}

#[test]
fn gift_dynamic_restriction_roundtrip() {
    let payload = WebcastGiftDynamicRestrictionMessage {
        dynamic_restriction: Some(DynamicRestriction {
            scenes: Some(SceneRestriction {
                normal_hidden_gids: vec![1, -2],
                match_hidden_gids: vec![3],
                cohost_hidden_gids: vec![],
                multiguest_hidden_gids: vec![4, 5],
                ..Default::default()
            }),
            receivers: vec![
                ReceiverRestriction {
                    user_id: 31,
                    hidden_gids: vec![9, 10],
                    ..Default::default()
                },
                ReceiverRestriction {
                    user_id: -7,
                    hidden_gids: vec![],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GIFT_DYNAMIC_RESTRICTION, &payload);
    let LiveEvent::GiftDynamicRestriction(restriction) = &event else {
        panic!("expected gift dynamic restriction, got {event:?}");
    };
    let scenes = restriction
        .scene_restriction
        .as_ref()
        .expect("scene restriction");
    assert_eq!(scenes.normal_hidden_gids, [1, -2], "raw signed gift ids");
    assert_eq!(scenes.match_hidden_gids, [3]);
    assert!(scenes.cohost_hidden_gids.is_empty());
    assert_eq!(scenes.multiguest_hidden_gids, [4, 5]);
    assert_eq!(restriction.receivers.len(), 2);
    assert_eq!(restriction.receivers[0].user_id, 31);
    assert_eq!(restriction.receivers[0].hidden_gids, [9, 10]);
    assert_eq!(restriction.receivers[1].user_id, -7);
    assert!(restriction.receivers[1].hidden_gids.is_empty());
    assert!(event.user().is_none());

    let bare = WebcastGiftDynamicRestrictionMessage::default().encode_to_vec();
    let LiveEvent::GiftDynamicRestriction(bare) =
        decode_event(method::GIFT_DYNAMIC_RESTRICTION, &bare)
    else {
        panic!("expected gift dynamic restriction");
    };
    assert_eq!(
        bare,
        ttl_live_events::GiftDynamicRestrictionEvent::default()
    );
}

#[test]
fn gift_dynamic_restriction_lists_are_capped() {
    let gids: Vec<i64> = (0..MAX_GIFT_RESTRICTION_GIDS_PER_EVENT as i64 + 2).collect();
    let payload = WebcastGiftDynamicRestrictionMessage {
        dynamic_restriction: Some(DynamicRestriction {
            scenes: Some(SceneRestriction {
                normal_hidden_gids: gids.clone(),
                ..Default::default()
            }),
            receivers: (0..MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT as i64 + 2)
                .map(|i| ReceiverRestriction {
                    user_id: i,
                    hidden_gids: gids.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::GiftDynamicRestriction(restriction) =
        decode_event(method::GIFT_DYNAMIC_RESTRICTION, &payload)
    else {
        panic!("expected gift dynamic restriction");
    };
    let scenes = restriction
        .scene_restriction
        .as_ref()
        .expect("scene restriction");
    assert_eq!(
        scenes.normal_hidden_gids.len(),
        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT
    );
    assert_eq!(
        restriction.receivers.len(),
        MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT
    );
    assert_eq!(
        restriction.receivers[0].hidden_gids.len(),
        MAX_GIFT_RESTRICTION_GIDS_PER_EVENT
    );
}

fn player(user_id: i64, room_id: i64) -> Player {
    Player {
        user_id,
        room_id,
        ..Default::default()
    }
}

fn battle_setting() -> BattleSetting {
    BattleSetting {
        battle_id: 900,
        start_time_ms: 1_700_000_000,
        duration: 60,
        channel_id: 91,
        status: 1,
        invite_type: 2,
        battle_type: 3,
        extra_duration_second: 15,
        end_time_ms: 1_700_000_060,
        scene: 4,
        source_type: 5,
        ice_showdown_setting: 6,
        gameplay_option: 7,
        gift_mode_meta: Some(GiftModeMeta {
            gift_id: 77,
            gift_name_key: "rose_key".to_owned(),
            gift_icon_image: Some(image("https://cdn.example/rose.webp")),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn battle_user_info(user_id: i64, nick_name: &str) -> BattleUserInfo {
    BattleUserInfo {
        user: Some(BattleBaseUserInfo {
            user_id,
            nick_name: nick_name.to_owned(),
            display_id: nick_name.to_lowercase(),
            room_id: 1001,
            invitation_role: 1,
            avatar_thumb: Some(image("https://cdn.example/battle-user.webp")),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn army_user(user_id: i64, nickname: &str, score: i64) -> BattleUserArmy {
    BattleUserArmy {
        user_id,
        score,
        nickname: nickname.to_owned(),
        avatar_thumb: Some(image("https://cdn.example/fan.webp")),
        diamond_score: 10,
        user_id_str: user_id.to_string(),
        enigma_score: 3,
        is_enigma: true,
        ..Default::default()
    }
}

#[test]
fn link_layer_roundtrip_invite_block_and_secrets_omitted() {
    let payload = WebcastLinkLayerMessage {
        message_type: 2,
        channel_id: -7,
        scene: 4,
        source: "source-1".to_owned(),
        centerized_idc: "idc-1".to_owned(),
        rtc_room_id: 555,
        version: 9,
        linker_mode: 2,
        wait_cross_data: true,
        invite_content: Some(InviteContent {
            invitor: Some(player(42, 1001)),
            invitee_rtc_ext_info: Some(RtcExtraInfo {
                live_rtc_engine_config: Some(RtcEngineConfig {
                    rtc_token: "rtc-secret-token".to_owned(),
                    rtc_app_id: "rtc-secret-app".to_owned(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            invitor_link_mic_id: "lm-invitor".to_owned(),
            invitee_link_mic_id: "lm-invitee".to_owned(),
            is_owner: true,
            invitee: Some(player(43, 1002)),
            invitee_linker_session_id: "sess-1".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_LAYER, &payload);
    assert_eq!(event.method(), method::LINK_LAYER);
    let LiveEvent::LinkLayer(layer) = &event else {
        panic!("expected link layer, got {event:?}");
    };
    assert_eq!(layer.message_type, 2, "raw enum code preserved");
    assert_eq!(layer.channel_id, -7, "raw signed id preserved");
    assert_eq!(layer.scene, 4);
    assert_eq!(layer.source, "source-1");
    assert_eq!(layer.centerized_idc, "idc-1");
    assert_eq!(layer.rtc_room_id, 555);
    assert_eq!(layer.version, 9);
    assert_eq!(layer.linker_mode, 2);
    assert!(layer.wait_cross_data);
    let content = layer.content.as_ref().expect("content summary");
    assert_eq!(content.block, "invite_content");
    assert_eq!(content.primary_user_id, 42);
    assert_eq!(content.primary_room_id, 1001);
    assert_eq!(content.secondary_user_id, 43);
    assert_eq!(content.secondary_room_id, 1002);
    assert_eq!(content.link_mic_id, "lm-invitor");
    assert_eq!(content.secondary_link_mic_id, "lm-invitee");
    assert_eq!(content.linker_session_id, "sess-1");
    assert!(content.is_owner);
    assert!(event.user().is_none());
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("rtc-secret-token"), "{json}");
    assert!(!json.contains("rtc-secret-app"), "{json}");
    assert!(json.contains("\"type\":\"link_layer\""), "{json}");

    // Create-channel block: owner is the subject player.
    let created = WebcastLinkLayerMessage {
        create_channel_content: Some(CreateChannelContent {
            owner: Some(player(50, 1005)),
            owner_link_mic_id: "lm-owner".to_owned(),
            owner_linker_session_id: "sess-owner".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkLayer(created) = decode_event(method::LINK_LAYER, &created) else {
        panic!("expected link layer");
    };
    let content = created.content.as_ref().expect("content summary");
    assert_eq!(content.block, "create_channel_content");
    assert_eq!(content.primary_user_id, 50);
    assert_eq!(content.primary_room_id, 1005);
    assert_eq!(content.link_mic_id, "lm-owner");
    assert_eq!(content.linker_session_id, "sess-owner");

    // Permit-apply block: reply status and spots are summarised, the RTC
    // token is not carried.
    let permitted = WebcastLinkLayerMessage {
        permit_apply_content: Some(PermitApplyContent {
            permiter: Some(player(51, 1006)),
            permiter_link_mic_id: "lm-permiter".to_owned(),
            reply_status: 1,
            applier: Some(player(52, 1007)),
            applier_link_mic_id: "lm-applier".to_owned(),
            applier_rtc_token: "apply-token-secret".to_owned(),
            spot_list: vec![SpotInfo::default(), SpotInfo::default()],
            applier_linker_session_id: "sess-applier".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let event = decode_event(method::LINK_LAYER, &permitted);
    let LiveEvent::LinkLayer(permitted) = &event else {
        panic!("expected link layer");
    };
    let content = permitted.content.as_ref().expect("content summary");
    assert_eq!(content.block, "permit_apply_content");
    assert_eq!(content.primary_user_id, 51);
    assert_eq!(content.secondary_user_id, 52);
    assert_eq!(content.reply_status, 1);
    assert_eq!(content.spot_count, 2);
    assert_eq!(content.linker_session_id, "sess-applier");
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("apply-token-secret"), "{json}");

    // List-change block: type and the four list sizes are summarised.
    let listed = WebcastLinkLayerMessage {
        list_change_content: Some(
            ttl_live_proto::webcast::model::message::linkcore::LinkListChangeContent {
                r#type: 3,
                list: Some(AllListUser {
                    linked_list: vec![LinkLayerListUser {
                        user: Some(player(60, 1010)),
                        linkmic_id: "lm-60".to_owned(),
                        ..Default::default()
                    }],
                    applied_list: vec![LinkLayerListUser::default(), LinkLayerListUser::default()],
                    ..Default::default()
                }),
                ..Default::default()
            },
        ),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkLayer(listed) = decode_event(method::LINK_LAYER, &listed) else {
        panic!("expected link layer");
    };
    let content = listed.content.as_ref().expect("content summary");
    assert_eq!(content.block, "list_change_content");
    assert_eq!(content.content_type, 3);
    assert_eq!(content.list_user_count, 3);

    // Leave block: the reason is carried raw.
    let left = WebcastLinkLayerMessage {
        leave_content: Some(LeaveContent {
            leaver: Some(player(61, 1011)),
            leave_reason: -4,
            leaver_linker_session_id: "sess-leaver".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkLayer(left) = decode_event(method::LINK_LAYER, &left) else {
        panic!("expected link layer");
    };
    let content = left.content.as_ref().expect("content summary");
    assert_eq!(content.block, "leave_content");
    assert_eq!(content.primary_user_id, 61);
    assert_eq!(content.reason, -4);
    assert_eq!(content.linker_session_id, "sess-leaver");

    // When several blocks arrive the first in wire-field order wins.
    let both = WebcastLinkLayerMessage {
        invite_content: Some(InviteContent {
            invitor: Some(player(70, 1020)),
            ..Default::default()
        }),
        create_channel_content: Some(CreateChannelContent {
            owner: Some(player(71, 1021)),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkLayer(both) = decode_event(method::LINK_LAYER, &both) else {
        panic!("expected link layer");
    };
    let content = both.content.as_ref().expect("content summary");
    assert_eq!(content.block, "create_channel_content");
    assert_eq!(content.primary_user_id, 71);

    let bare = WebcastLinkLayerMessage::default().encode_to_vec();
    let LiveEvent::LinkLayer(bare) = decode_event(method::LINK_LAYER, &bare) else {
        panic!("expected link layer");
    };
    assert_eq!(bare, ttl_live_events::LinkLayerEvent::default());
}

#[test]
fn link_message_roundtrip_invite_block_and_secrets_omitted() {
    let mut rtc_map = HashMap::new();
    rtc_map.insert(43_i64, "rtc-map-secret".to_owned());
    let payload = WebcastLinkMessage {
        message_type: 2,
        linker_id: -5,
        scene: 3,
        extra: "extra-1".to_owned(),
        expire_timestamp: 1_700_000_100,
        transfer_extra: "transfer-1".to_owned(),
        version: 7,
        invite_content: Some(LinkerInviteContent {
            from_user_id: 42,
            from_room_id: 1001,
            to_rtc_ext_info: "rtc-ext-secret".to_owned(),
            vendor: 1,
            sec_from_user_id: "sec42".to_owned(),
            to_linkmic_id_str: "lm-to".to_owned(),
            required_mic_idx: 2,
            rtc_ext_info_map: rtc_map,
            anchor_multi_live_enum: 4,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MESSAGE, &payload);
    assert_eq!(event.method(), method::LINK_MESSAGE);
    let LiveEvent::LinkMessage(link) = &event else {
        panic!("expected link message, got {event:?}");
    };
    assert_eq!(link.message_type, 2);
    assert_eq!(link.linker_id, -5, "raw signed id preserved");
    assert_eq!(link.scene, 3);
    assert_eq!(link.extra, "extra-1");
    assert_eq!(link.expire_timestamp, 1_700_000_100);
    assert_eq!(link.transfer_extra, "transfer-1");
    assert_eq!(link.version, 7);
    let content = link.content.as_ref().expect("content summary");
    assert_eq!(content.block, "invite_content");
    assert_eq!(content.from_user_id, 42);
    assert_eq!(content.from_room_id, 1001);
    assert_eq!(content.sec_from_user_id, "sec42");
    assert_eq!(content.vendor, 1);
    assert_eq!(content.required_mic_idx, 2);
    assert_eq!(content.anchor_multi_live_enum, 4);
    assert!(event.user().is_none());
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("rtc-ext-secret"), "{json}");
    assert!(!json.contains("rtc-map-secret"), "{json}");
    assert!(json.contains("\"type\":\"link_message\""), "{json}");

    // Create block: owner scalars are summarised.
    let created = WebcastLinkMessage {
        create_content: Some(LinkerCreateContent {
            owner_id: 80,
            owner_room_id: 1080,
            link_type: 9,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMessage(created) = decode_event(method::LINK_MESSAGE, &created) else {
        panic!("expected link message");
    };
    let content = created.content.as_ref().expect("content summary");
    assert_eq!(content.block, "create_content");
    assert_eq!(content.user_id, 80);
    assert_eq!(content.room_id, 1080);
    assert_eq!(content.link_type, 9);

    // Reply block: linkmic access blobs are not carried.
    let replied = WebcastLinkMessage {
        reply_content: Some(LinkerReplyContent {
            from_user_id: 81,
            from_room_id: 1081,
            from_user_linkmic_info: Some(LinkmicInfo {
                access_key: "access-key-secret".to_owned(),
                rtc_app_sign: "app-sign-secret".to_owned(),
                rtc_ext_info: "rtc-info-secret".to_owned(),
                ..Default::default()
            }),
            to_user_id: 82,
            link_type: 5,
            reply_status: 1,
            action_id: 9001,
            source_type: 6,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let event = decode_event(method::LINK_MESSAGE, &replied);
    let LiveEvent::LinkMessage(replied) = &event else {
        panic!("expected link message");
    };
    let content = replied.content.as_ref().expect("content summary");
    assert_eq!(content.block, "reply_content");
    assert_eq!(content.from_user_id, 81);
    assert_eq!(content.to_user_id, 82);
    assert_eq!(content.link_type, 5);
    assert_eq!(content.reply_status, 1);
    assert_eq!(content.action_id, 9001);
    assert_eq!(content.source_type, 6);
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("access-key-secret"), "{json}");
    assert!(!json.contains("app-sign-secret"), "{json}");
    assert!(!json.contains("rtc-info-secret"), "{json}");

    // User-toast block: the display text is rendered via the Text helper.
    let toasted = WebcastLinkMessage {
        user_toast_content: Some(LinkmicUserToastContent {
            user_id: 31,
            room_id: 2002,
            display_text: Some(text("toast text")),
            leaved_user_id: 32,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMessage(toasted) = decode_event(method::LINK_MESSAGE, &toasted) else {
        panic!("expected link message");
    };
    let content = toasted.content.as_ref().expect("content summary");
    assert_eq!(content.block, "user_toast_content");
    assert_eq!(content.user_id, 31);
    assert_eq!(content.room_id, 2002);
    assert_eq!(content.display_text, "toast text");
    assert_eq!(content.leaved_user_id, 32);

    let bare = WebcastLinkMessage::default().encode_to_vec();
    let LiveEvent::LinkMessage(bare) = decode_event(method::LINK_MESSAGE, &bare) else {
        panic!("expected link message");
    };
    assert_eq!(bare, ttl_live_events::LinkMessageEvent::default());
}

#[test]
fn link_mic_layout_state_roundtrip() {
    let payload = WebcastLinkMicLayoutStateMessage {
        channel_id: -3,
        scene: 4,
        version: 9,
        biz_layout_state: Some(BizLayoutState {
            multi_guest_biz_layout_extra: Some(MultiGuestBizLayoutExtra {
                just_dance_layout_extra: Some(JustDanceLayoutExtra {
                    just_dance_song_title: "song-a".to_owned(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            co_host_biz_layout_extra: Some(CoHostBizLayoutExtra {}),
            ..Default::default()
        }),
        biz_spot_list: vec![BizSpotInfo {
            spot_id: 2,
            pos_identity: Some(PosIdentity {
                r#type: 3,
                value: "user-42".to_owned(),
                ..Default::default()
            }),
            biz_spot_extra: Some(BizSpotExtra {
                multi_guest_biz_spot_extra: Some(MultiGuestBizSpotExtra {
                    sound_ware_effect_extra: Some(SoundWareEffectExtra {
                        static_image_name: "static.png".to_owned(),
                        dynamic_image_name: "dynamic.gif".to_owned(),
                        user_right_id: 7,
                        right_id: 8,
                        ..Default::default()
                    }),
                    just_dance_extra: Some(ttl_live_proto::webcast::im::JustDanceExtra {}),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_LAYOUT_STATE, &payload);
    assert_eq!(event.method(), method::LINK_MIC_LAYOUT_STATE);
    let LiveEvent::LinkMicLayoutState(layout) = &event else {
        panic!("expected link mic layout state, got {event:?}");
    };
    assert_eq!(layout.channel_id, -3, "raw signed id preserved");
    assert_eq!(layout.scene, 4);
    assert_eq!(layout.version, 9);
    assert!(layout.has_multi_guest_biz_layout_extra);
    assert!(layout.has_co_host_biz_layout_extra);
    assert_eq!(layout.just_dance_song_title, "song-a");
    assert_eq!(layout.spot_count, 1);
    assert_eq!(layout.spots.len(), 1);
    let spot = &layout.spots[0];
    assert_eq!(spot.spot_id, 2);
    assert_eq!(spot.pos_identity_type, 3);
    assert_eq!(spot.pos_identity_value, "user-42");
    assert!(spot.has_multi_guest_biz_spot_extra);
    assert!(!spot.has_co_host_biz_spot_extra);
    assert!(spot.has_sound_ware_effect_extra);
    assert_eq!(spot.sound_ware_static_image_name, "static.png");
    assert_eq!(spot.sound_ware_dynamic_image_name, "dynamic.gif");
    assert_eq!(spot.sound_ware_user_right_id, 7);
    assert_eq!(spot.sound_ware_right_id, 8);
    assert!(spot.has_just_dance_extra);
    assert!(event.user().is_none());

    let bare = WebcastLinkMicLayoutStateMessage::default().encode_to_vec();
    let LiveEvent::LinkMicLayoutState(bare) = decode_event(method::LINK_MIC_LAYOUT_STATE, &bare)
    else {
        panic!("expected link mic layout state");
    };
    assert_eq!(bare, ttl_live_events::LinkMicLayoutStateEvent::default());
}

#[test]
fn link_mic_layout_spots_are_capped() {
    let payload = WebcastLinkMicLayoutStateMessage {
        biz_spot_list: (0..MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT as i32 + 3)
            .map(|spot_id| BizSpotInfo {
                spot_id,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicLayoutState(layout) =
        decode_event(method::LINK_MIC_LAYOUT_STATE, &payload)
    else {
        panic!("expected link mic layout state");
    };
    assert_eq!(layout.spots.len(), MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT);
    assert_eq!(
        layout.spot_count,
        (MAX_LINK_MIC_LAYOUT_SPOTS_PER_EVENT + 3) as u64,
        "spot_count reports the wire total before capping"
    );
}

#[test]
fn link_mic_armies_roundtrip() {
    let payload = WebcastLinkMicArmies {
        battle_id: 900,
        armies: HashMap::from([
            (
                20,
                BattleUserArmies {
                    user_armies: vec![army_user(32, "FanB", 250)],
                    hostscore: 700,
                    anchor_id_str: "anchor-20".to_owned(),
                    host_enigma_score: 20,
                    host_enigma_uv: 6,
                    ..Default::default()
                },
            ),
            (
                10,
                BattleUserArmies {
                    user_armies: vec![army_user(31, "FanA", -5), army_user(33, "FanC", 100)],
                    hostscore: 500,
                    anchor_id_str: "anchor-10".to_owned(),
                    host_enigma_score: 12,
                    host_enigma_uv: 4,
                    ..Default::default()
                },
            ),
        ]),
        channel_id: 91,
        send_gift_success_time: 1_700_000_010,
        update_battle_score_time: 1_700_000_020,
        trigger_reason: 1,
        from_user_id: 31,
        gift_id: 77,
        gift_count: 3,
        gift_icon_image: Some(image("https://cdn.example/gift.webp")),
        total_diamond_count: 30,
        repeat_count: 2,
        team_armies: vec![BattleTeamUserArmies {
            team_id: 1,
            team_user: vec![BattleTeamUser {
                user_id: 31,
                score: 400,
                user_id_str: "31".to_owned(),
                enigma_score: 2,
                ..Default::default()
            }],
            team_total_score: 900,
            user_armies: Some(BattleUserArmies {
                user_armies: vec![army_user(31, "FanA", 400)],
                hostscore: 900,
                anchor_id_str: "anchor-10".to_owned(),
                ..Default::default()
            }),
            host_rank: -1,
            team_total_enigma_score: 5,
            team_total_enigma_uv: 2,
            ..Default::default()
        }],
        trigger_critical_strike: true,
        log_id: "log-1".to_owned(),
        battle_settings: Some(battle_setting()),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_ARMIES, &payload);
    assert_eq!(event.method(), method::LINK_MIC_ARMIES);
    let LiveEvent::LinkMicArmies(armies) = &event else {
        panic!("expected link mic armies, got {event:?}");
    };
    assert_eq!(armies.battle_id, 900);
    assert_eq!(armies.channel_id, 91);
    assert_eq!(armies.send_gift_success_time, 1_700_000_010);
    assert_eq!(armies.update_battle_score_time, 1_700_000_020);
    assert_eq!(armies.trigger_reason, 1, "raw enum code preserved");
    assert_eq!(armies.from_user_id, 31);
    assert_eq!(armies.gift_id, 77);
    assert_eq!(armies.gift_count, 3);
    assert_eq!(armies.total_diamond_count, 30);
    assert_eq!(armies.repeat_count, 2);
    assert!(armies.trigger_critical_strike);
    assert!(!armies.has_team_match_mvp_sfx);
    assert_eq!(armies.log_id, "log-1");
    assert_eq!(
        armies.gift_icon_image_url.as_deref(),
        Some("https://cdn.example/gift.webp")
    );
    let settings = armies.battle_settings.as_ref().expect("battle settings");
    assert_eq!(settings.battle_id, 900);
    assert_eq!(settings.channel_id, 91);
    assert_eq!(settings.status, 1);
    assert_eq!(settings.battle_type, 3);
    assert_eq!(settings.gift_mode_gift_id, 77);
    assert_eq!(settings.gift_mode_gift_name_key, "rose_key");
    assert_eq!(
        settings.gift_mode_gift_icon_url.as_deref(),
        Some("https://cdn.example/rose.webp")
    );
    assert_eq!(
        armies
            .armies
            .iter()
            .map(|entry| entry.key)
            .collect::<Vec<_>>(),
        [10, 20],
        "map-derived armies are sorted by key"
    );
    let entry = &armies.armies[0];
    assert_eq!(entry.hostscore, 500);
    assert_eq!(entry.anchor_id_str, "anchor-10");
    assert_eq!(entry.host_enigma_score, 12);
    assert_eq!(entry.host_enigma_uv, 4);
    assert_eq!(entry.user_count, 2);
    assert_eq!(entry.users.len(), 2);
    assert_eq!(entry.users[0].user_id, 31);
    assert_eq!(entry.users[0].nickname, "FanA");
    assert_eq!(entry.users[0].score, 0, "negative scores clamp via count()");
    assert_eq!(entry.users[0].diamond_score, 10);
    assert_eq!(entry.users[0].enigma_score, 3);
    assert!(entry.users[0].is_enigma);
    assert_eq!(
        entry.users[0].avatar_url.as_deref(),
        Some("https://cdn.example/fan.webp")
    );
    assert_eq!(armies.team_armies.len(), 1);
    let team = &armies.team_armies[0];
    assert_eq!(team.team_id, 1);
    assert_eq!(team.team_total_score, 900);
    assert_eq!(team.host_rank, -1, "raw signed rank preserved");
    assert_eq!(team.team_user_count, 1);
    assert_eq!(team.team_users[0].user_id, 31);
    assert_eq!(team.team_users[0].score, 400);
    assert_eq!(team.army_hostscore, 900);
    assert_eq!(team.army_anchor_id_str, "anchor-10");
    assert_eq!(team.army_user_count, 1);
    assert_eq!(team.army_users[0].nickname, "FanA");
    assert!(event.user().is_none());

    let bare = WebcastLinkMicArmies::default().encode_to_vec();
    let LiveEvent::LinkMicArmies(bare) = decode_event(method::LINK_MIC_ARMIES, &bare) else {
        panic!("expected link mic armies");
    };
    assert_eq!(bare, ttl_live_events::LinkMicArmiesEvent::default());
}

#[test]
fn link_mic_armies_collections_are_capped() {
    let armies: HashMap<i64, BattleUserArmies> = (0..MAX_BATTLE_ENTRIES_PER_EVENT as i64 + 2)
        .map(|key| {
            (
                key,
                BattleUserArmies {
                    user_armies: (0..MAX_BATTLE_USERS_PER_EVENT as i64 + 2)
                        .map(|user_id| BattleUserArmy {
                            user_id,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                },
            )
        })
        .collect();
    // Only the first team entry carries overflowing user lists; the rest
    // are empty so the payload stays within the single-event wire budget
    // while still proving the top-level team list cap.
    let mut team_armies: Vec<BattleTeamUserArmies> = (0..MAX_BATTLE_ENTRIES_PER_EVENT + 1)
        .map(|team_id| BattleTeamUserArmies {
            team_id: team_id as i64,
            ..Default::default()
        })
        .collect();
    team_armies[0].team_user = (0..MAX_BATTLE_USERS_PER_EVENT + 1)
        .map(|user_id| BattleTeamUser {
            user_id: user_id as i64,
            ..Default::default()
        })
        .collect();
    team_armies[0].user_armies = Some(BattleUserArmies {
        user_armies: (0..MAX_BATTLE_USERS_PER_EVENT as i64 + 1)
            .map(|user_id| BattleUserArmy {
                user_id,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    });
    let payload = WebcastLinkMicArmies {
        armies,
        team_armies,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicArmies(armies) = decode_event(method::LINK_MIC_ARMIES, &payload) else {
        panic!("expected link mic armies");
    };
    assert_eq!(armies.armies.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
    assert_eq!(
        armies.armies[0].users.len(),
        MAX_BATTLE_USERS_PER_EVENT,
        "nested army users are capped"
    );
    assert_eq!(
        armies.armies[0].user_count,
        (MAX_BATTLE_USERS_PER_EVENT + 2) as u64
    );
    assert_eq!(armies.team_armies.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
    assert_eq!(
        armies.team_armies[0].team_users.len(),
        MAX_BATTLE_USERS_PER_EVENT
    );
    assert_eq!(
        armies.team_armies[0].army_users.len(),
        MAX_BATTLE_USERS_PER_EVENT
    );
}

#[test]
fn link_mic_battle_roundtrip() {
    let payload = WebcastLinkMicBattle {
        battle_id: 900,
        battle_settings: Some(battle_setting()),
        action: 4,
        battle_result: HashMap::from([
            (
                20,
                BattleResult {
                    user_id: 20,
                    result: 1,
                    score: 800,
                    diamond_score: 80,
                    enigma_score: 8,
                    enigma_uv: 3,
                    ..Default::default()
                },
            ),
            (
                10,
                BattleResult {
                    user_id: 10,
                    result: 2,
                    score: -9,
                    diamond_score: 90,
                    ..Default::default()
                },
            ),
        ]),
        invitee_gift_permission_type: 2,
        armies: vec![UserArmiesWrapper {
            key: 10,
            value: Some(BattleUserArmies {
                user_armies: vec![army_user(31, "FanA", 400)],
                hostscore: 400,
                anchor_id_str: "anchor-10".to_owned(),
                ..Default::default()
            }),
            ..Default::default()
        }],
        anchors_info: vec![BattleUserInfoWrapper {
            key: 10,
            value: Some(BattleUserInfo {
                user: Some(BattleBaseUserInfo {
                    user_id: 10,
                    nick_name: "Host".to_owned(),
                    avatar_thumb: Some(image("https://cdn.example/host.webp")),
                    display_id: "host10".to_owned(),
                    room_id: 1001,
                    invitation_role: 1,
                    ..Default::default()
                }),
                tags: vec![BattleRivalTag::default()],
                ..Default::default()
            }),
            ..Default::default()
        }],
        bubble_text: "go!".to_owned(),
        supported_actions: vec![SupportedActionsWrapper {
            key: 10,
            value: true,
            ..Default::default()
        }],
        battle_combo_v2: HashMap::from([(
            10,
            BattleComboInfo {
                user_id: 31,
                combo_status: 1,
                combo_count: 5,
                combo_icon_url: "https://cdn.example/combo.webp".to_owned(),
                combo_type: 2,
                user_id_str: "31".to_owned(),
                combo_count_str: "5".to_owned(),
                ..Default::default()
            },
        )]),
        team_member: vec![TeamUsersInfo {
            team_id: 1,
            user_id: vec![10, -20],
            ..Default::default()
        }],
        invitees_gift_permission_type: vec![BattleInviteeGiftPermission {
            user_id: 20,
            gift_permission_type: 3,
            ..Default::default()
        }],
        action_by_user_id: 42,
        team_battle_result: vec![BattleTeamResult {
            team_id: 1,
            team_user: vec![BattleTeamUser {
                user_id: 10,
                score: 800,
                user_id_str: "10".to_owned(),
                enigma_score: 8,
                ..Default::default()
            }],
            result: 1,
            total_score: 800,
            total_enigma_score: 8,
            total_enigma_uv: 3,
            ..Default::default()
        }],
        team_armies: vec![BattleTeamUserArmies {
            team_id: 1,
            team_total_score: 800,
            host_rank: 1,
            ..Default::default()
        }],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_BATTLE, &payload);
    assert_eq!(event.method(), method::LINK_MIC_BATTLE);
    let LiveEvent::LinkMicBattle(battle) = &event else {
        panic!("expected link mic battle, got {event:?}");
    };
    assert_eq!(battle.battle_id, 900);
    assert_eq!(battle.action, 4, "raw action code preserved");
    assert_eq!(battle.invitee_gift_permission_type, 2);
    assert_eq!(battle.bubble_text, "go!");
    assert_eq!(battle.action_by_user_id, 42);
    assert_eq!(
        battle.battle_settings.as_ref().map(|s| s.battle_id),
        Some(900)
    );
    assert_eq!(
        battle
            .battle_results
            .iter()
            .map(|result| result.key)
            .collect::<Vec<_>>(),
        [10, 20],
        "map-derived results are sorted by key"
    );
    assert_eq!(battle.battle_results[0].user_id, 10);
    assert_eq!(battle.battle_results[0].result, 2);
    assert_eq!(battle.battle_results[0].score, 0, "negative scores clamp");
    assert_eq!(battle.battle_results[1].diamond_score, 80);
    assert_eq!(battle.battle_results[1].enigma_uv, 3);
    assert_eq!(battle.armies.len(), 1);
    assert_eq!(battle.armies[0].key, 10);
    assert_eq!(battle.armies[0].users[0].nickname, "FanA");
    assert_eq!(battle.anchors_info.len(), 1);
    let anchor = &battle.anchors_info[0];
    assert_eq!(anchor.key, 10);
    assert_eq!(anchor.user_id, 10);
    assert_eq!(anchor.nick_name, "Host");
    assert_eq!(anchor.display_id, "host10");
    assert_eq!(anchor.room_id, 1001);
    assert_eq!(anchor.invitation_role, 1);
    assert_eq!(
        anchor.avatar_url.as_deref(),
        Some("https://cdn.example/host.webp")
    );
    assert_eq!(anchor.tag_count, 1);
    assert_eq!(battle.supported_actions.len(), 1);
    assert_eq!(battle.supported_actions[0].key, 10);
    assert!(battle.supported_actions[0].supported);
    assert_eq!(battle.battle_combos.len(), 1);
    let combo = &battle.battle_combos[0];
    assert_eq!(combo.key, 10);
    assert_eq!(combo.user_id, 31);
    assert_eq!(combo.combo_status, 1);
    assert_eq!(combo.combo_count, 5);
    assert_eq!(combo.combo_count_str, "5");
    assert_eq!(combo.combo_type, 2);
    assert_eq!(combo.combo_icon_url, "https://cdn.example/combo.webp");
    assert_eq!(battle.team_members.len(), 1);
    assert_eq!(battle.team_members[0].team_id, 1);
    assert_eq!(battle.team_members[0].user_ids, [10, -20]);
    assert_eq!(battle.invitee_permissions.len(), 1);
    assert_eq!(battle.invitee_permissions[0].user_id, 20);
    assert_eq!(battle.invitee_permissions[0].gift_permission_type, 3);
    assert_eq!(battle.team_results.len(), 1);
    assert_eq!(battle.team_results[0].result, 1);
    assert_eq!(battle.team_results[0].total_score, 800);
    assert_eq!(battle.team_results[0].team_users[0].user_id, 10);
    assert_eq!(battle.team_armies.len(), 1);
    assert_eq!(battle.team_armies[0].team_total_score, 800);
    assert!(event.user().is_none());

    let bare = WebcastLinkMicBattle::default().encode_to_vec();
    let LiveEvent::LinkMicBattle(bare) = decode_event(method::LINK_MIC_BATTLE, &bare) else {
        panic!("expected link mic battle");
    };
    assert_eq!(bare, ttl_live_events::LinkMicBattleEvent::default());
}

#[test]
fn link_mic_battle_collections_are_capped() {
    let payload = WebcastLinkMicBattle {
        battle_result: (0..MAX_BATTLE_ENTRIES_PER_EVENT as i64 + 2)
            .map(|key| (key, BattleResult::default()))
            .collect(),
        armies: (0..MAX_BATTLE_ENTRIES_PER_EVENT + 1)
            .map(|key| UserArmiesWrapper {
                key: key as i64,
                value: Some(BattleUserArmies {
                    user_armies: (0..MAX_BATTLE_USERS_PER_EVENT as i64 + 1)
                        .map(|user_id| BattleUserArmy {
                            user_id,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                }),
                ..Default::default()
            })
            .collect(),
        battle_combo_v2: (0..MAX_BATTLE_ENTRIES_PER_EVENT as i64 + 1)
            .map(|key| (key, BattleComboInfo::default()))
            .collect(),
        team_member: vec![TeamUsersInfo {
            team_id: 1,
            user_id: (0..MAX_BATTLE_USERS_PER_EVENT as i64 + 3).collect(),
            ..Default::default()
        }],
        invitees_gift_permission_type: (0..MAX_BATTLE_ENTRIES_PER_EVENT + 1)
            .map(|user_id| BattleInviteeGiftPermission {
                user_id: user_id as i64,
                ..Default::default()
            })
            .collect(),
        team_battle_result: vec![BattleTeamResult {
            team_id: 1,
            team_user: (0..MAX_BATTLE_USERS_PER_EVENT + 2)
                .map(|_| BattleTeamUser::default())
                .collect(),
            ..Default::default()
        }],
        team_armies: (0..MAX_BATTLE_ENTRIES_PER_EVENT + 1)
            .map(|team_id| BattleTeamUserArmies {
                team_id: team_id as i64,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattle(battle) = decode_event(method::LINK_MIC_BATTLE, &payload) else {
        panic!("expected link mic battle");
    };
    assert_eq!(battle.battle_results.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
    assert_eq!(battle.armies.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
    assert_eq!(
        battle.armies[0].users.len(),
        MAX_BATTLE_USERS_PER_EVENT,
        "nested army users are capped"
    );
    assert_eq!(battle.battle_combos.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
    assert_eq!(
        battle.team_members[0].user_ids.len(),
        MAX_BATTLE_USERS_PER_EVENT
    );
    assert_eq!(
        battle.team_members[0].user_count,
        (MAX_BATTLE_USERS_PER_EVENT + 3) as u64
    );
    assert_eq!(
        battle.invitee_permissions.len(),
        MAX_BATTLE_ENTRIES_PER_EVENT
    );
    assert_eq!(
        battle.team_results[0].team_users.len(),
        MAX_BATTLE_USERS_PER_EVENT
    );
    assert_eq!(battle.team_armies.len(), MAX_BATTLE_ENTRIES_PER_EVENT);
}

#[test]
fn link_mic_battle_item_card_roundtrip() {
    let payload = WebcastLinkMicBattleItemCard {
        battle_id: 900,
        msg_type: 2,
        award_reason: 7,
        use_critical_strike_card: Some(UseCriticalStrikeCard {
            card_info: Some(CriticalStrikeCardInfo {
                card_name_key: "strike".to_owned(),
                card_image: Some(image("https://cdn.example/strike.webp")),
                send_time_sec: 1_700,
                send_user: Some(battle_user_info(31, "Striker")),
                effect_last_duration: 10,
                critical_strike_rate_low: 2,
                critical_strike_rate_high: 5,
                multiple: 3,
                effect_time_sec: 1_800,
                to_anchor_id: 10,
                ..Default::default()
            }),
            anchor_id: 10,
            display_content: Some(text("strike!")),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &payload);
    assert_eq!(event.method(), method::LINK_MIC_BATTLE_ITEM_CARD);
    let LiveEvent::LinkMicBattleItemCard(card) = &event else {
        panic!("expected battle item card, got {event:?}");
    };
    assert_eq!(card.battle_id, 900);
    assert_eq!(card.msg_type, 2, "raw msg_type code preserved");
    assert_eq!(card.award_reason, 7, "raw award reason preserved");
    assert_eq!(
        card.content_block.as_deref(),
        Some("use_critical_strike_card")
    );
    assert_eq!(card.card_anchor_id, 10);
    assert_eq!(card.card_to_anchor_id, 10);
    assert_eq!(card.card_send_user_id, 31);
    assert_eq!(card.card_send_user_nick_name, "Striker");
    assert_eq!(card.card_name_key, "strike");
    assert_eq!(
        card.card_image_url.as_deref(),
        Some("https://cdn.example/strike.webp")
    );
    assert_eq!(card.card_send_time_sec, 1_700);
    assert_eq!(card.card_effect_last_duration, 10);
    assert_eq!(card.card_effect_time_sec, 1_800);
    assert_eq!(card.card_display_content, "strike!");
    assert_eq!(card.critical_strike_rate_low, 2);
    assert_eq!(card.critical_strike_rate_high, 5);
    assert_eq!(card.card_multiple, 3);
    assert!(event.user().is_none());

    // Award notice: awarded users are counted, not carried.
    let awarded = WebcastLinkMicBattleItemCard {
        msg_type: 4,
        award_card_notice: Some(AwardCardNotice {
            display_content: Some(text("you got a card")),
            awarded_users: vec![battle_user_info(31, "FanA"), battle_user_info(32, "FanB")],
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleItemCard(awarded) =
        decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &awarded)
    else {
        panic!("expected battle item card");
    };
    assert_eq!(awarded.content_block.as_deref(), Some("award_card_notice"));
    assert_eq!(awarded.card_display_content, "you got a card");
    assert_eq!(awarded.awarded_user_count, 2);

    // Extra-time card: the extra duration is flattened.
    let extra_time = WebcastLinkMicBattleItemCard {
        use_extra_time_card: Some(UseExtraTimeCard {
            card_info: Some(ExtraTimeCardInfo {
                card_name_key: "extra_time".to_owned(),
                send_time_sec: 1_700,
                effect_last_duration: 30,
                effect_time_sec: 1_800,
                to_anchor_id: 10,
                extra_duration_sec: 45,
                ..Default::default()
            }),
            anchor_id: 10,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleItemCard(extra_time) =
        decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &extra_time)
    else {
        panic!("expected battle item card");
    };
    assert_eq!(
        extra_time.content_block.as_deref(),
        Some("use_extra_time_card")
    );
    assert_eq!(extra_time.card_name_key, "extra_time");
    assert_eq!(extra_time.extra_duration_sec, 45);

    // Vault-glove card: the common info plus its multiples/rates.
    let vault = WebcastLinkMicBattleItemCard {
        use_vault_glove_card: Some(UseVaultGloveCard {
            card_info: Some(VaultGloveCardInfo {
                common: Some(CommonCardInfo {
                    card_name_key: "glove".to_owned(),
                    card_image: Some(image("https://cdn.example/glove.webp")),
                    send_time_sec: 1_700,
                    send_user: Some(battle_user_info(31, "Gloved")),
                    effect_last_duration: 12,
                    effect_time_sec: 1_800,
                    to_anchor_id: 10,
                    ..Default::default()
                }),
                multiple: 2,
                multiple_other: 1,
                critical_strike_rate_low: 1,
                critical_strike_rate_high: 4,
                ..Default::default()
            }),
            anchor_id: 10,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleItemCard(vault) =
        decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &vault)
    else {
        panic!("expected battle item card");
    };
    assert_eq!(vault.content_block.as_deref(), Some("use_vault_glove_card"));
    assert_eq!(vault.card_name_key, "glove");
    assert_eq!(vault.card_send_user_nick_name, "Gloved");
    assert_eq!(vault.card_multiple, 2);
    assert_eq!(vault.card_multiple_other, 1);
    assert_eq!(vault.critical_strike_rate_low, 1);
    assert_eq!(vault.critical_strike_rate_high, 4);

    // Special-effect notice: score clamps, pairs are counted.
    let noticed = WebcastLinkMicBattleItemCard {
        special_effect_notice: Some(SpecialEffectNotice {
            score: -3,
            from_user_id: 31,
            to_anchor_id: 10,
            affected_anchor_pairs: vec![AnchorPair {
                source_anchor_id: 10,
                target_anchor_id: 20,
                ..Default::default()
            }],
            effect_type: 4,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleItemCard(noticed) =
        decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &noticed)
    else {
        panic!("expected battle item card");
    };
    assert_eq!(
        noticed.content_block.as_deref(),
        Some("special_effect_notice")
    );
    assert_eq!(
        noticed.special_score, 0,
        "negative scores clamp via count()"
    );
    assert_eq!(noticed.special_from_user_id, 31);
    assert_eq!(noticed.card_anchor_id, 10);
    assert_eq!(noticed.effect_type, 4);
    assert_eq!(noticed.affected_anchor_pair_count, 1);

    let bare = WebcastLinkMicBattleItemCard::default().encode_to_vec();
    let LiveEvent::LinkMicBattleItemCard(bare) =
        decode_event(method::LINK_MIC_BATTLE_ITEM_CARD, &bare)
    else {
        panic!("expected battle item card");
    };
    assert_eq!(bare, ttl_live_events::LinkMicBattleItemCardEvent::default());
}

#[test]
fn link_mic_battle_punish_finish_roundtrip() {
    let payload = WebcastLinkMicBattlePunishFinish {
        channel_id: 91,
        op_uid: -7,
        reason: 1,
        battle_id: 900,
        battle_settings: Some(battle_setting()),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_MIC_BATTLE_PUNISH_FINISH, &payload);
    assert_eq!(event.method(), method::LINK_MIC_BATTLE_PUNISH_FINISH);
    let LiveEvent::LinkMicBattlePunishFinish(punish) = &event else {
        panic!("expected battle punish finish, got {event:?}");
    };
    assert_eq!(punish.channel_id, 91);
    assert_eq!(punish.op_uid, -7, "raw signed id preserved");
    assert_eq!(punish.reason, 1, "raw reason code preserved");
    assert_eq!(punish.battle_id, 900);
    let settings = punish.battle_settings.as_ref().expect("battle settings");
    assert_eq!(settings.channel_id, 91);
    assert_eq!(settings.duration, 60);
    assert_eq!(settings.gift_mode_gift_name_key, "rose_key");
    assert!(event.user().is_none());

    let bare = WebcastLinkMicBattlePunishFinish::default().encode_to_vec();
    let LiveEvent::LinkMicBattlePunishFinish(bare) =
        decode_event(method::LINK_MIC_BATTLE_PUNISH_FINISH, &bare)
    else {
        panic!("expected battle punish finish");
    };
    assert_eq!(
        bare,
        ttl_live_events::LinkMicBattlePunishFinishEvent::default()
    );
}

#[test]
fn link_mic_battle_task_roundtrip() {
    let payload = WebcastLinkmicBattleTaskMessage {
        task_message_type: 1,
        task_update: Some(BattleTaskUpdate {
            progress: 40,
            from_user_id: 31,
            prompt_key: "task-key".to_owned(),
            log_id: "log-9".to_owned(),
            ..Default::default()
        }),
        battle_id: 900,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINKMIC_BATTLE_TASK, &payload);
    assert_eq!(event.method(), method::LINKMIC_BATTLE_TASK);
    assert_eq!(
        method::LINKMIC_BATTLE_TASK,
        "WebcastLinkmicBattleTaskMessage",
        "wire method keeps its lowercase `mic`"
    );
    let LiveEvent::LinkMicBattleTask(task) = &event else {
        panic!("expected battle task, got {event:?}");
    };
    assert_eq!(task.battle_id, 900);
    assert_eq!(task.task_message_type, 1, "raw task type preserved");
    assert_eq!(task.content_block.as_deref(), Some("task_update"));
    assert_eq!(task.progress, 40);
    assert_eq!(task.from_user_id, 31);
    assert_eq!(task.prompt_key, "task-key");
    assert_eq!(task.log_id, "log-9");
    assert!(event.user().is_none());
    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("\"type\":\"link_mic_battle_task\""), "{json}");

    // Start block wins over a simultaneously-sent update (wire order).
    let mut gift_guides = HashMap::new();
    gift_guides.insert(77_i64, BattleTaskGiftAmountGuide::default());
    let started = WebcastLinkmicBattleTaskMessage {
        task_message_type: 0,
        start: Some(BattleTaskStart {
            config: Some(BattleBonusConfig {
                preview_start_time: 100,
                preview_config: vec![
                    PreviewPeriod {
                        duration: 10,
                        ..Default::default()
                    },
                    PreviewPeriod {
                        duration: 20,
                        ..Default::default()
                    },
                ],
                gift_amount_guide: gift_guides,
                preview_start_timestamp: 1_000,
                ..Default::default()
            }),
            ..Default::default()
        }),
        task_update: Some(BattleTaskUpdate {
            progress: 99,
            ..Default::default()
        }),
        battle_id: 901,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleTask(started) = decode_event(method::LINKMIC_BATTLE_TASK, &started)
    else {
        panic!("expected battle task");
    };
    assert_eq!(started.content_block.as_deref(), Some("start"));
    assert_eq!(started.battle_id, 901);
    assert_eq!(started.preview_start_time, 100);
    assert_eq!(started.preview_start_timestamp, 1_000);
    assert_eq!(started.preview_config_count, 2);
    assert_eq!(started.gift_amount_guide_count, 1);
    assert_eq!(started.progress, 0, "start block wins over task_update");

    // Settle block.
    let settled = WebcastLinkmicBattleTaskMessage {
        task_settle: Some(BattleTaskSettle {
            result: 2,
            reward_start_time: 200,
            reward_start_timestamp: 2_000,
            ..Default::default()
        }),
        battle_id: 902,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleTask(settled) = decode_event(method::LINKMIC_BATTLE_TASK, &settled)
    else {
        panic!("expected battle task");
    };
    assert_eq!(settled.content_block.as_deref(), Some("task_settle"));
    assert_eq!(settled.result, 2, "raw settle result preserved");
    assert_eq!(settled.reward_start_time, 200);
    assert_eq!(settled.reward_start_timestamp, 2_000);

    // Reward block: the prompt key falls back to the reward prompt.
    let rewarded = WebcastLinkmicBattleTaskMessage {
        reward: Some(BattleRewardSettle {
            prompt: Some(BattlePrompt {
                prompt_key: "reward-key".to_owned(),
                ..Default::default()
            }),
            status: 1,
            ..Default::default()
        }),
        battle_id: 903,
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkMicBattleTask(rewarded) =
        decode_event(method::LINKMIC_BATTLE_TASK, &rewarded)
    else {
        panic!("expected battle task");
    };
    assert_eq!(rewarded.content_block.as_deref(), Some("reward"));
    assert_eq!(rewarded.reward_status, 1);
    assert_eq!(rewarded.prompt_key, "reward-key");

    let bare = WebcastLinkmicBattleTaskMessage::default().encode_to_vec();
    let LiveEvent::LinkMicBattleTask(bare) = decode_event(method::LINKMIC_BATTLE_TASK, &bare)
    else {
        panic!("expected battle task");
    };
    assert_eq!(bare, ttl_live_events::LinkMicBattleTaskEvent::default());
}

#[test]
fn genuinely_schema_missing_method_falls_back_to_wire_not_unknown() {
    // No descriptor and no semantic normaliser: the payload is retained
    // structurally as wire fields instead of collapsing to opaque Unknown,
    // and it must never be misread as the typed event its bytes resemble.
    let payload = WebcastChatMessage {
        user: Some(user(1, "Someone")),
        content: "hello".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();
    let event = decode_event("WebcastFutureMessage", &payload);
    assert!(event.is_wire(), "{event:?}");
    assert!(!event.is_unknown(), "{event:?}");
    assert_eq!(event.method(), "WebcastFutureMessage");
}

#[test]
fn malformed_payloads_degrade_to_unknown_for_every_new_method() {
    let garbage = vec![0xff, 0xff, 0xff, 0xff];
    for method in [
        ttl_live_events::method::SUBSCRIBE,
        ttl_live_events::method::ENVELOPE,
        ttl_live_events::method::CONTROL,
        ttl_live_events::method::QUESTION,
        ttl_live_events::method::ROOM_PIN,
        ttl_live_events::method::ROOM,
        ttl_live_events::method::IN_ROOM_BANNER,
        ttl_live_events::method::GOAL_UPDATE,
        ttl_live_events::method::LINK_MIC,
        ttl_live_events::method::LIVE_INTRO,
        ttl_live_events::method::BARRAGE,
        ttl_live_events::method::IM_DELETE,
        ttl_live_events::method::UNAUTHORIZED_MEMBER,
        ttl_live_events::method::ACCESS_RECALL,
        ttl_live_events::method::RANK_TEXT,
        ttl_live_events::method::POLL,
        ttl_live_events::method::ROOM_VERIFY,
        ttl_live_events::method::VIEWER_PICKS_UPDATE,
        ttl_live_events::method::LINK_MIC_FAN_TICKET,
        ttl_live_events::method::GIFT_PANEL_UPDATE,
        ttl_live_events::method::GIFT_DYNAMIC_RESTRICTION,
        ttl_live_events::method::LINK_LAYER,
        ttl_live_events::method::LINK_MESSAGE,
        ttl_live_events::method::LINK_MIC_LAYOUT_STATE,
        ttl_live_events::method::LINK_MIC_ARMIES,
        ttl_live_events::method::LINK_MIC_BATTLE,
        ttl_live_events::method::LINK_MIC_BATTLE_ITEM_CARD,
        ttl_live_events::method::LINK_MIC_BATTLE_PUNISH_FINISH,
        ttl_live_events::method::LINKMIC_BATTLE_TASK,
        ttl_live_events::method::LINK_STATE,
        ttl_live_events::method::ACCESS_CONTROL,
        ttl_live_events::method::BOOST_CARD,
        ttl_live_events::method::BOTTOM,
        ttl_live_events::method::CAPSULE,
        ttl_live_events::method::CAPTION,
        ttl_live_events::method::GAME_RANK_NOTIFY,
        ttl_live_events::method::GIFT_BROADCAST,
        ttl_live_events::method::GIFT_PROMPT,
        ttl_live_events::method::GUIDE,
        ttl_live_events::method::HOURLY_RANK_REWARD,
        ttl_live_events::method::LIVE_GAME_INTRO,
        ttl_live_events::method::MARQUEE_ANNOUNCEMENT,
        ttl_live_events::method::MSG_DETECT,
        ttl_live_events::method::NOTICE,
        ttl_live_events::method::PARTNERSHIP_DROPS_UPDATE,
        ttl_live_events::method::PARTNERSHIP_GAME_OFFLINE,
        ttl_live_events::method::PARTNERSHIP_PUNISH,
        ttl_live_events::method::PERCEPTION,
        ttl_live_events::method::RANK_UPDATE,
        ttl_live_events::method::ROOM_NOTIFY,
        ttl_live_events::method::SPEAKER,
        ttl_live_events::method::SUB_PIN_EVENT,
        ttl_live_events::method::TOAST,
        ttl_live_events::method::OEC_LIVE_SHOPPING,
    ] {
        let event = decode_event(method, &garbage);
        assert!(event.is_unknown(), "{method}: {event:?}");
        assert_eq!(event.method(), method);
    }
}

fn link_state_spot_proto(spot_id: i32) -> SpotInfo {
    SpotInfo {
        spot_id,
        pos_identity: Some(PosIdentity {
            r#type: 1,
            value: format!("rtc-{spot_id}"),
            ..Default::default()
        }),
        multi_guest_spot_extra: Some(MultiGuestSpotExtra {
            is_enlarged: true,
            spot_rank: 3,
            content_position_type: 1,
            ..Default::default()
        }),
        cohost_spot_extra: Some(CohostTypeSpotExtra {
            is_enlarged: false,
            content_type: 4,
            pre_enlarge_spot_id: 8,
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn link_state_roundtrip() {
    let payload = WebcastLinkStateMessage {
        channel_id: 7,
        scene: 4,
        version: 3,
        need_ack: 1,
        layout: Some(LayoutState {
            layout_id: "layout-1".to_owned(),
            layout_key: "grid".to_owned(),
            multi_guest_layout_extra: Some(MultiGuestLayoutExtra {
                origin_layout_style: 1,
                current_layout_style: 3,
                origin_max_position: 6,
                current_max_position: 4,
                enlarge_status: 1,
                current_panel_layout_type: 2,
                ..Default::default()
            }),
            cohost_layout_extra: Some(CohostTypeLayoutExtra {
                is_zoom_layout: 1,
                offset_y: -5,
                scene: 2,
                local_layout_only: true,
                is_enlarge_mode: 3,
                disable_match_component: true,
                rematch_spot_id: 9,
                ..Default::default()
            }),
            ..Default::default()
        }),
        user_states: vec![LinkUserState {
            user: Some(Player {
                room_id: 100,
                user_id: 42,
                ..Default::default()
            }),
            linkmic_id: "lm-1".to_owned(),
            pos: Some(MicPositionData {
                r#type: 1,
                link: Some(LinkPosition {
                    position: 2,
                    opt: 5,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            linked_time_nano: 1_700_000_000,
            online_user_state: 1,
            audio_muted: 2,
            video_muted: 1,
            rtc_connection: 1,
            network_state: 2,
            avatar: Some(AvatarState {
                avatar_id: 77,
                ..Default::default()
            }),
            linker_session_id: "sess-1".to_owned(),
            ..Default::default()
        }],
        client_send_time: 1_700_000_100,
        state_type: 10,
        background: Some(BackGroundImageState {
            sticker_id: "sticker-1".to_owned(),
            ..Default::default()
        }),
        wallpaper_url: "https://cdn.example/wall.webp".to_owned(),
        ui_pos: vec![PosIdentity {
            r#type: 3,
            value: "42".to_owned(),
            ..Default::default()
        }],
        spot_list: vec![link_state_spot_proto(2)],
        audio_muted_remote_channels: vec![-1, 55],
        linker_mode: 2,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LINK_STATE, &payload);
    assert_eq!(event.method(), method::LINK_STATE);
    let LiveEvent::LinkState(state) = &event else {
        panic!("expected link state, got {event:?}");
    };
    assert_eq!(state.channel_id, 7);
    assert_eq!(state.scene, 4, "raw scene code preserved");
    assert_eq!(state.version, 3);
    assert_eq!(state.need_ack, 1);
    assert_eq!(state.client_send_time, 1_700_000_100);
    assert_eq!(state.state_type, 10, "raw state_type code preserved");
    assert_eq!(state.linker_mode, 2, "raw linker_mode code preserved");
    assert_eq!(state.wallpaper_url, "https://cdn.example/wall.webp");
    assert_eq!(state.background_sticker_id, "sticker-1");
    assert!(state.has_background);
    let layout = state.layout.as_ref().expect("layout summary");
    assert_eq!(layout.layout_id, "layout-1");
    assert_eq!(layout.layout_key, "grid");
    assert!(layout.has_multi_guest_layout_extra);
    assert_eq!(layout.multi_guest_origin_layout_style, 1);
    assert_eq!(layout.multi_guest_current_layout_style, 3);
    assert_eq!(layout.multi_guest_origin_max_position, 6);
    assert_eq!(layout.multi_guest_current_max_position, 4);
    assert_eq!(layout.multi_guest_enlarge_status, 1);
    assert_eq!(layout.multi_guest_current_panel_layout_type, 2);
    assert!(layout.has_cohost_layout_extra);
    assert_eq!(layout.cohost_is_zoom_layout, 1);
    assert_eq!(layout.cohost_offset_y, -5);
    assert_eq!(layout.cohost_scene, 2);
    assert!(layout.cohost_local_layout_only);
    assert_eq!(layout.cohost_is_enlarge_mode, 3);
    assert!(layout.cohost_disable_match_component);
    assert_eq!(layout.cohost_rematch_spot_id, 9);
    assert_eq!(state.user_state_count, 1);
    assert_eq!(state.user_states.len(), 1);
    let user_state = &state.user_states[0];
    assert_eq!(user_state.user_id, 42);
    assert_eq!(user_state.room_id, 100);
    assert_eq!(user_state.link_mic_id, "lm-1");
    assert_eq!(user_state.pos_type, 1);
    assert_eq!(user_state.pos_position, 2);
    assert_eq!(user_state.pos_opt, 5);
    assert_eq!(user_state.linked_time_nano, 1_700_000_000);
    assert_eq!(user_state.online_user_state, 1);
    assert_eq!(user_state.audio_muted, 2);
    assert_eq!(user_state.video_muted, 1);
    assert_eq!(user_state.rtc_connection, 1);
    assert_eq!(user_state.network_state, 2);
    assert_eq!(user_state.avatar_id, 77);
    assert_eq!(user_state.linker_session_id, "sess-1");
    assert_eq!(state.ui_positions.len(), 1);
    assert_eq!(state.ui_positions[0].identity_type, 3);
    assert_eq!(state.ui_positions[0].value, "42");
    assert_eq!(state.spot_count, 1);
    assert_eq!(state.spots.len(), 1);
    let spot = &state.spots[0];
    assert_eq!(spot.spot_id, 2);
    assert_eq!(spot.pos_identity_type, 1);
    assert_eq!(spot.pos_identity_value, "rtc-2");
    assert!(spot.has_multi_guest_spot_extra);
    assert!(spot.multi_guest_is_enlarged);
    assert_eq!(spot.multi_guest_spot_rank, 3);
    assert_eq!(spot.multi_guest_content_position_type, 1);
    assert!(spot.has_cohost_spot_extra);
    assert!(!spot.cohost_is_enlarged);
    assert_eq!(spot.cohost_content_type, 4);
    assert_eq!(spot.cohost_pre_enlarge_spot_id, 8);
    assert_eq!(state.audio_muted_remote_channels, [-1, 55]);
    assert!(event.user().is_none(), "per-user rows are bare player ids");
    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("\"type\":\"link_state\""), "{json}");

    let bare = WebcastLinkStateMessage::default().encode_to_vec();
    let LiveEvent::LinkState(bare) = decode_event(method::LINK_STATE, &bare) else {
        panic!("expected link state");
    };
    assert_eq!(bare, ttl_live_events::LinkStateEvent::default());
}

#[test]
fn link_state_lists_are_capped() {
    let payload = WebcastLinkStateMessage {
        user_states: (0..MAX_LINK_STATE_USER_STATES_PER_EVENT + 2)
            .map(|_| LinkUserState::default())
            .collect(),
        ui_pos: (0..MAX_LINK_STATE_UI_POSITIONS_PER_EVENT + 2)
            .map(|_| PosIdentity::default())
            .collect(),
        spot_list: (0..MAX_LINK_STATE_SPOTS_PER_EVENT + 2)
            .map(|i| link_state_spot_proto(i as i32))
            .collect(),
        audio_muted_remote_channels: (0..MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT as i64 + 3)
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::LinkState(state) = decode_event(method::LINK_STATE, &payload) else {
        panic!("expected link state");
    };
    assert_eq!(
        state.user_states.len(),
        MAX_LINK_STATE_USER_STATES_PER_EVENT
    );
    assert_eq!(
        state.user_state_count,
        (MAX_LINK_STATE_USER_STATES_PER_EVENT + 2) as u64,
        "count reports the wire total before capping"
    );
    assert_eq!(
        state.ui_positions.len(),
        MAX_LINK_STATE_UI_POSITIONS_PER_EVENT
    );
    assert_eq!(state.spots.len(), MAX_LINK_STATE_SPOTS_PER_EVENT);
    assert_eq!(
        state.spot_count,
        (MAX_LINK_STATE_SPOTS_PER_EVENT + 2) as u64
    );
    assert_eq!(
        state.audio_muted_remote_channels.len(),
        MAX_LINK_STATE_MUTED_CHANNELS_PER_EVENT
    );
}

#[test]
fn access_control_roundtrip() {
    let payload = WebcastAccessControlMessage {
        captcha: Some(AccessControlCaptcha {
            captcha_record_id: 987_654_321,
            room_id: 555,
            verify_duration_in_sec: 120,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::ACCESS_CONTROL, &payload);
    assert_eq!(event.method(), method::ACCESS_CONTROL);
    let LiveEvent::AccessControl(control) = &event else {
        panic!("expected access control, got {event:?}");
    };
    assert!(control.has_captcha);
    assert_eq!(control.captcha_room_id, 555);
    assert_eq!(control.verify_duration_in_sec, 120);
    assert!(event.user().is_none());
    // The verification identifier never reaches the stable struct.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("987654321"), "{json}");

    let bare = WebcastAccessControlMessage::default().encode_to_vec();
    let LiveEvent::AccessControl(bare) = decode_event(method::ACCESS_CONTROL, &bare) else {
        panic!("expected access control");
    };
    assert_eq!(bare, ttl_live_events::AccessControlEvent::default());
}

fn boost_card_proto(card_id: i64) -> BoostCard {
    BoostCard {
        m_card_id: card_id,
        task_source: 2,
        task_id: 77,
        ..Default::default()
    }
}

#[test]
fn boost_card_roundtrip() {
    let payload = WebcastBoostCardMessage {
        cards: vec![boost_card_proto(-9), boost_card_proto(101)],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::BOOST_CARD, &payload);
    let LiveEvent::BoostCard(boost) = &event else {
        panic!("expected boost card, got {event:?}");
    };
    assert_eq!(boost.card_count, 2);
    assert_eq!(boost.cards.len(), 2);
    assert_eq!(boost.cards[0].card_id, -9, "raw signed card id preserved");
    assert_eq!(boost.cards[0].task_source, 2);
    assert_eq!(boost.cards[0].task_id, 77);
    assert_eq!(boost.cards[1].card_id, 101);
    assert!(event.user().is_none());

    let bare = WebcastBoostCardMessage::default().encode_to_vec();
    let LiveEvent::BoostCard(bare) = decode_event(method::BOOST_CARD, &bare) else {
        panic!("expected boost card");
    };
    assert_eq!(bare, ttl_live_events::BoostCardEvent::default());
}

#[test]
fn boost_cards_are_capped() {
    let payload = WebcastBoostCardMessage {
        cards: (0..MAX_BOOST_CARDS_PER_EVENT as i64 + 3)
            .map(boost_card_proto)
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::BoostCard(boost) = decode_event(method::BOOST_CARD, &payload) else {
        panic!("expected boost card");
    };
    assert_eq!(boost.cards.len(), MAX_BOOST_CARDS_PER_EVENT);
    assert_eq!(
        boost.card_count,
        (MAX_BOOST_CARDS_PER_EVENT + 3) as u64,
        "card_count reports the wire total before capping"
    );
}

#[test]
fn bottom_roundtrip() {
    let payload = WebcastBottomMessage {
        content: "bottom text".to_owned(),
        show_type: 2,
        text_type: 3,
        duration: 4000,
        biz_type: 1,
        violation_user_id: -12,
        punish_info: Some(PunishEventInfo::default()),
        style: 5,
        detail_url: "https://example.com/detail".to_owned(),
        float_style: 6,
        float_icon_type: 7,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::BOTTOM, &payload);
    let LiveEvent::Bottom(bottom) = &event else {
        panic!("expected bottom, got {event:?}");
    };
    assert_eq!(bottom.content, "bottom text");
    assert_eq!(bottom.show_type, 2, "raw code preserved");
    assert_eq!(bottom.text_type, 3);
    assert_eq!(bottom.duration, 4000);
    assert_eq!(bottom.biz_type, 1);
    assert_eq!(bottom.violation_user_id, -12, "raw signed id preserved");
    assert_eq!(bottom.style, 5);
    assert_eq!(bottom.detail_url, "https://example.com/detail");
    assert_eq!(bottom.float_style, 6);
    assert_eq!(bottom.float_icon_type, 7);
    assert!(bottom.has_punish_info);
    assert!(event.user().is_none());

    let bare = WebcastBottomMessage::default().encode_to_vec();
    let LiveEvent::Bottom(bare) = decode_event(method::BOTTOM, &bare) else {
        panic!("expected bottom");
    };
    assert_eq!(bare, ttl_live_events::BottomEvent::default());
}

#[test]
fn capsule_roundtrip() {
    let payload = WebcastCapsuleMessage {
        icon: Some(image("https://cdn.example/capsule.webp")),
        desc: Some(Text {
            pieces: vec![TextPiece {
                string_value: "capsule ".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        button_text: Some(text("Open")),
        schema: "sslocal://capsule".to_owned(),
        r#type: 3,
        scene: "capsule_scene".to_owned(),
        biz_params: Some(CapsuleBizParams::default()),
        sub_scene: "sub".to_owned(),
        style: 2,
        skip_fc: true,
        report_action: true,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::CAPSULE, &payload);
    let LiveEvent::Capsule(capsule) = &event else {
        panic!("expected capsule, got {event:?}");
    };
    assert_eq!(capsule.description, "capsule ");
    assert_eq!(capsule.button_text, "Open");
    assert_eq!(capsule.schema, "sslocal://capsule");
    assert_eq!(capsule.capsule_type, 3, "raw type code preserved");
    assert_eq!(capsule.scene, "capsule_scene");
    assert_eq!(capsule.sub_scene, "sub");
    assert_eq!(capsule.style, 2);
    assert!(capsule.skip_fc);
    assert!(capsule.report_action);
    assert_eq!(
        capsule.icon_url.as_deref(),
        Some("https://cdn.example/capsule.webp")
    );
    assert!(capsule.has_biz_params);
    assert!(event.user().is_none());

    let bare = WebcastCapsuleMessage::default().encode_to_vec();
    let LiveEvent::Capsule(bare) = decode_event(method::CAPSULE, &bare) else {
        panic!("expected capsule");
    };
    assert_eq!(bare, ttl_live_events::CapsuleEvent::default());
}

#[test]
fn caption_roundtrip() {
    let payload = WebcastCaptionMessage {
        timestamp_ms: 1000,
        duration_ms: 250,
        content: vec![
            CaptionContent {
                lang: "en".to_owned(),
                content: "hello".to_owned(),
                ..Default::default()
            },
            CaptionContent {
                lang: "fr".to_owned(),
                content: "bonjour".to_owned(),
                ..Default::default()
            },
        ],
        sentence_id: 11,
        sequence_id: 12,
        definite: true,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::CAPTION, &payload);
    let LiveEvent::Caption(caption) = &event else {
        panic!("expected caption, got {event:?}");
    };
    assert_eq!(caption.timestamp_ms, 1000);
    assert_eq!(caption.duration_ms, 250);
    assert_eq!(caption.sentence_id, 11);
    assert_eq!(caption.sequence_id, 12);
    assert!(caption.definite);
    assert_eq!(caption.content_count, 2);
    assert_eq!(caption.contents.len(), 2);
    assert_eq!(caption.contents[0].lang, "en");
    assert_eq!(caption.contents[0].content, "hello");
    assert_eq!(caption.contents[1].lang, "fr");
    assert_eq!(caption.contents[1].content, "bonjour");
    assert!(event.user().is_none());

    let bare = WebcastCaptionMessage::default().encode_to_vec();
    let LiveEvent::Caption(bare) = decode_event(method::CAPTION, &bare) else {
        panic!("expected caption");
    };
    assert_eq!(bare, ttl_live_events::CaptionEvent::default());
}

#[test]
fn caption_contents_are_capped() {
    let payload = WebcastCaptionMessage {
        content: (0..MAX_CAPTION_CONTENTS_PER_EVENT + 2)
            .map(|_| CaptionContent {
                lang: "en".to_owned(),
                content: "x".to_owned(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Caption(caption) = decode_event(method::CAPTION, &payload) else {
        panic!("expected caption");
    };
    assert_eq!(caption.contents.len(), MAX_CAPTION_CONTENTS_PER_EVENT);
    assert_eq!(
        caption.content_count,
        (MAX_CAPTION_CONTENTS_PER_EVENT + 2) as u64
    );
}

#[test]
fn game_rank_notify_roundtrip() {
    let payload = WebcastGameRankNotifyMessage {
        msg_type: 4,
        notify_text: Some(Text {
            pieces: vec![TextPiece {
                string_value: "rank up".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GAME_RANK_NOTIFY, &payload);
    let LiveEvent::GameRankNotify(notify) = &event else {
        panic!("expected game rank notify, got {event:?}");
    };
    assert_eq!(notify.msg_type, 4, "raw code preserved");
    assert_eq!(notify.notify_text, "rank up");
    assert!(event.user().is_none());

    let bare = WebcastGameRankNotifyMessage::default().encode_to_vec();
    let LiveEvent::GameRankNotify(bare) = decode_event(method::GAME_RANK_NOTIFY, &bare) else {
        panic!("expected game rank notify");
    };
    assert_eq!(bare, ttl_live_events::GameRankNotifyEvent::default());
}

fn room_notify() -> WebcastRoomNotifyMessage {
    WebcastRoomNotifyMessage {
        schema: "sslocal://notify".to_owned(),
        notify_type: 42,
        content: "notify content".to_owned(),
        user: Some(user(31, "NotifyUser")),
        extra: Some(RoomNotifyMessageExtra {
            duration: 3000,
            ..Default::default()
        }),
        notify_class: 2,
        flex_setting: vec![1, -2, 3],
        source: "notify_source".to_owned(),
        from_user_id: 31,
        privilege_log_extra: Some(PrivilegeLogExtra {
            privilege_order_id: "must-not-be-carried".to_owned(),
            ..Default::default()
        }),
        to_anchor_id: 99,
        event_tracking: Some(RoomNotifyMessageEventTracking {
            gift_sub_sender_id: 111,
            gift_sub_receiver_id: 222,
            anchor_id: 99,
            gift_sub_order_create_time: 333,
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn assert_room_notify_summary(summary: &ttl_live_events::RoomNotifySummary) {
    assert_eq!(summary.notify_type, 42);
    assert_eq!(summary.content, "notify content");
    assert_eq!(summary.schema, "sslocal://notify");
    assert_eq!(summary.notify_class, 2);
    assert_eq!(summary.source, "notify_source");
    assert_eq!(summary.from_user_id, 31);
    assert_eq!(summary.to_anchor_id, 99);
    assert_eq!(summary.extra_duration, 3000);
    assert!(summary.has_extra);
    assert_eq!(summary.flex_setting, [1, -2, 3]);
    assert_eq!(
        summary.user.as_ref().map(|found| found.unique_id.as_str()),
        Some("notifyuser")
    );
}

#[test]
fn gift_broadcast_roundtrip() {
    let payload = WebcastGiftBroadcastMessage {
        from_user_id: 42,
        left_icon: Some(image("https://cdn.example/left.webp")),
        notify: Some(room_notify()),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GIFT_BROADCAST, &payload);
    let LiveEvent::GiftBroadcast(broadcast) = &event else {
        panic!("expected gift broadcast, got {event:?}");
    };
    assert_eq!(broadcast.from_user_id, 42);
    assert_eq!(
        broadcast.left_icon_url.as_deref(),
        Some("https://cdn.example/left.webp")
    );
    let notify = broadcast.notify.as_ref().expect("notify summary");
    assert_room_notify_summary(notify);
    assert!(
        event.user().is_none(),
        "from_user_id is a bare scalar; the notify user is nested evidence"
    );
    // Order-bearing notify detail never reaches the stable struct.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastGiftBroadcastMessage::default().encode_to_vec();
    let LiveEvent::GiftBroadcast(bare) = decode_event(method::GIFT_BROADCAST, &bare) else {
        panic!("expected gift broadcast");
    };
    assert_eq!(bare, ttl_live_events::GiftBroadcastEvent::default());
}

#[test]
fn room_notify_flex_setting_is_capped() {
    let mut notify = room_notify();
    notify.flex_setting = (0..MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT as i64 + 3).collect();
    let payload = WebcastGiftBroadcastMessage {
        notify: Some(notify),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::GiftBroadcast(broadcast) = decode_event(method::GIFT_BROADCAST, &payload) else {
        panic!("expected gift broadcast");
    };
    let summary = broadcast.notify.as_ref().expect("notify summary");
    assert_eq!(
        summary.flex_setting.len(),
        MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT
    );
}

#[test]
fn gift_prompt_roundtrip() {
    let payload = WebcastGiftPromptMessage {
        title: "prompt title".to_owned(),
        body: "prompt body".to_owned(),
        block_num_days: 7,
        order_id: "must-not-be-carried-order".to_owned(),
        order_timestamp: 1_700_000_400,
        in_user_gifting_addiction_expr: true,
        pop_up_schema: "sslocal://gift_prompt".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GIFT_PROMPT, &payload);
    let LiveEvent::GiftPrompt(prompt) = &event else {
        panic!("expected gift prompt, got {event:?}");
    };
    assert_eq!(prompt.title, "prompt title");
    assert_eq!(prompt.body, "prompt body");
    assert_eq!(prompt.block_num_days, 7);
    assert_eq!(prompt.order_timestamp, 1_700_000_400);
    assert!(prompt.in_user_gifting_addiction_expr);
    assert_eq!(prompt.pop_up_schema, "sslocal://gift_prompt");
    assert!(event.user().is_none());
    // The payment-sensitive order id is deliberately omitted.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried-order"), "{json}");

    let bare = WebcastGiftPromptMessage::default().encode_to_vec();
    let LiveEvent::GiftPrompt(bare) = decode_event(method::GIFT_PROMPT, &bare) else {
        panic!("expected gift prompt");
    };
    assert_eq!(bare, ttl_live_events::GiftPromptEvent::default());
}

#[test]
fn guide_roundtrip() {
    let payload = WebcastGuideMessage {
        guide_type: 3,
        gift_id: 88,
        description: "guide desc".to_owned(),
        duration: 5000,
        display_style: 2,
        scene: "guide_scene".to_owned(),
        frequency_rule: Some(GuideMessageFrequencyRule {
            room_show_count: 4,
            day_show_count: 9,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::GUIDE, &payload);
    let LiveEvent::Guide(guide) = &event else {
        panic!("expected guide, got {event:?}");
    };
    assert_eq!(guide.guide_type, 3);
    assert_eq!(guide.gift_id, 88);
    assert_eq!(guide.description, "guide desc");
    assert_eq!(guide.duration, 5000);
    assert_eq!(guide.display_style, 2);
    assert_eq!(guide.scene, "guide_scene");
    assert!(guide.has_frequency_rule);
    assert_eq!(guide.frequency_room_show_count, 4);
    assert_eq!(guide.frequency_day_show_count, 9);
    assert!(event.user().is_none());

    let bare = WebcastGuideMessage::default().encode_to_vec();
    let LiveEvent::Guide(bare) = decode_event(method::GUIDE, &bare) else {
        panic!("expected guide");
    };
    assert_eq!(bare, ttl_live_events::GuideEvent::default());
}

fn hourly_winner(user_id: i64) -> HourlyRankRewardInfo {
    HourlyRankRewardInfo {
        user_id,
        asset_id: 77,
        notify: Some(room_notify()),
        avatar_border: Some(BorderInfo {
            icon: Some(image("https://cdn.example/border.webp")),
            level: 5,
            source: "border_src".to_owned(),
            border_privilege_log_extra: Some(PrivilegeLogExtra {
                privilege_order_id: "must-not-be-carried".to_owned(),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn hourly_rank_reward_roundtrip() {
    let payload = WebcastHourlyRankRewardMessage {
        winners: vec![hourly_winner(42)],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::HOURLY_RANK_REWARD, &payload);
    let LiveEvent::HourlyRankReward(reward) = &event else {
        panic!("expected hourly rank reward, got {event:?}");
    };
    assert_eq!(reward.winner_count, 1);
    assert_eq!(reward.winners.len(), 1);
    let winner = &reward.winners[0];
    assert_eq!(winner.user_id, 42);
    assert_eq!(winner.asset_id, 77);
    assert_room_notify_summary(winner.notify.as_ref().expect("notify summary"));
    assert_eq!(winner.avatar_border_level, 5);
    assert_eq!(winner.avatar_border_source, "border_src");
    assert_eq!(
        winner.avatar_border_icon_url.as_deref(),
        Some("https://cdn.example/border.webp")
    );
    assert!(event.user().is_none());
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastHourlyRankRewardMessage::default().encode_to_vec();
    let LiveEvent::HourlyRankReward(bare) = decode_event(method::HOURLY_RANK_REWARD, &bare) else {
        panic!("expected hourly rank reward");
    };
    assert_eq!(bare, ttl_live_events::HourlyRankRewardEvent::default());
}

#[test]
fn hourly_rank_winners_are_capped() {
    let payload = WebcastHourlyRankRewardMessage {
        winners: (0..MAX_HOURLY_RANK_WINNERS_PER_EVENT as i64 + 2)
            .map(hourly_winner)
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::HourlyRankReward(reward) = decode_event(method::HOURLY_RANK_REWARD, &payload)
    else {
        panic!("expected hourly rank reward");
    };
    assert_eq!(reward.winners.len(), MAX_HOURLY_RANK_WINNERS_PER_EVENT);
    assert_eq!(
        reward.winner_count,
        (MAX_HOURLY_RANK_WINNERS_PER_EVENT + 2) as u64
    );
}

#[test]
fn live_game_intro_roundtrip() {
    let payload = WebcastLiveGameIntroMessage {
        content: Some(Text {
            pieces: vec![TextPiece {
                string_value: "game intro".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        has_rank_info: true,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::LIVE_GAME_INTRO, &payload);
    let LiveEvent::LiveGameIntro(intro) = &event else {
        panic!("expected live game intro, got {event:?}");
    };
    assert_eq!(intro.content, "game intro");
    assert!(intro.has_rank_info);
    assert!(event.user().is_none());

    let bare = WebcastLiveGameIntroMessage::default().encode_to_vec();
    let LiveEvent::LiveGameIntro(bare) = decode_event(method::LIVE_GAME_INTRO, &bare) else {
        panic!("expected live game intro");
    };
    assert_eq!(bare, ttl_live_events::LiveGameIntroEvent::default());
}

#[test]
fn marquee_announcement_roundtrip() {
    let payload = WebcastMarqueeAnnouncementMessage {
        message_scene: "marquee_scene".to_owned(),
        message_entity: vec![
            MessageEntity {
                notify: Some(room_notify()),
                ..Default::default()
            },
            MessageEntity::default(),
        ],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::MARQUEE_ANNOUNCEMENT, &payload);
    let LiveEvent::MarqueeAnnouncement(marquee) = &event else {
        panic!("expected marquee announcement, got {event:?}");
    };
    assert_eq!(marquee.message_scene, "marquee_scene");
    assert_eq!(marquee.entity_count, 2);
    assert_eq!(marquee.entities.len(), 2);
    assert_room_notify_summary(
        marquee.entities[0]
            .notify
            .as_ref()
            .expect("first entity notify"),
    );
    assert!(
        marquee.entities[1].notify.is_none(),
        "an empty entity keeps its wire position without a summary"
    );
    assert!(event.user().is_none());
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastMarqueeAnnouncementMessage::default().encode_to_vec();
    let LiveEvent::MarqueeAnnouncement(bare) = decode_event(method::MARQUEE_ANNOUNCEMENT, &bare)
    else {
        panic!("expected marquee announcement");
    };
    assert_eq!(bare, ttl_live_events::MarqueeAnnouncementEvent::default());
}

#[test]
fn marquee_entities_are_capped() {
    let payload = WebcastMarqueeAnnouncementMessage {
        message_entity: (0..MAX_MARQUEE_ENTITIES_PER_EVENT + 2)
            .map(|_| MessageEntity::default())
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::MarqueeAnnouncement(marquee) =
        decode_event(method::MARQUEE_ANNOUNCEMENT, &payload)
    else {
        panic!("expected marquee announcement");
    };
    assert_eq!(marquee.entities.len(), MAX_MARQUEE_ENTITIES_PER_EVENT);
    assert_eq!(
        marquee.entity_count,
        (MAX_MARQUEE_ENTITIES_PER_EVENT + 2) as u64
    );
}

#[test]
fn msg_detect_roundtrip() {
    let payload = WebcastMsgDetectMessage {
        d_type: 3,
        t_condition: Some(TriggerCondition {
            uplink_detect_http: true,
            uplink_detect_websocket: false,
            detect_p2p_msg: true,
            detect_room_msg: false,
            http_optimize: true,
            ..Default::default()
        }),
        t_info: Some(TimeInfo {
            client_start_ms: 100,
            api_recv_time_ms: 200,
            api_send_to_goim_ms: 300,
            ..Default::default()
        }),
        trigger_by: 2,
        from_region: "eu".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::MSG_DETECT, &payload);
    let LiveEvent::MsgDetect(detect) = &event else {
        panic!("expected msg detect, got {event:?}");
    };
    assert_eq!(detect.d_type, 3, "raw code preserved");
    assert_eq!(detect.trigger_by, 2, "raw code preserved");
    assert_eq!(detect.from_region, "eu");
    assert!(detect.has_trigger_condition);
    assert!(detect.uplink_detect_http);
    assert!(!detect.uplink_detect_websocket);
    assert!(detect.detect_p2p_msg);
    assert!(!detect.detect_room_msg);
    assert!(detect.http_optimize);
    assert!(detect.has_time_info);
    assert_eq!(detect.client_start_ms, 100);
    assert_eq!(detect.api_recv_time_ms, 200);
    assert_eq!(detect.api_send_to_goim_ms, 300);
    assert!(event.user().is_none());

    let bare = WebcastMsgDetectMessage::default().encode_to_vec();
    let LiveEvent::MsgDetect(bare) = decode_event(method::MSG_DETECT, &bare) else {
        panic!("expected msg detect");
    };
    assert_eq!(bare, ttl_live_events::MsgDetectEvent::default());
}

#[test]
fn remaining_methods_serialise_with_stable_type_names() {
    // Bare payloads normalise to typed defaults (never Unknown/Wire), each
    // under its own stable snake_case `type` tag.
    for (method_name, type_name) in [
        (method::LINK_STATE, "link_state"),
        (method::ACCESS_CONTROL, "access_control"),
        (method::BOOST_CARD, "boost_card"),
        (method::BOTTOM, "bottom"),
        (method::CAPSULE, "capsule"),
        (method::CAPTION, "caption"),
        (method::GAME_RANK_NOTIFY, "game_rank_notify"),
        (method::GIFT_BROADCAST, "gift_broadcast"),
        (method::GIFT_PROMPT, "gift_prompt"),
        (method::GUIDE, "guide"),
        (method::HOURLY_RANK_REWARD, "hourly_rank_reward"),
        (method::LIVE_GAME_INTRO, "live_game_intro"),
        (method::MARQUEE_ANNOUNCEMENT, "marquee_announcement"),
        (method::MSG_DETECT, "msg_detect"),
        (method::NOTICE, "notice"),
        (method::PARTNERSHIP_DROPS_UPDATE, "partnership_drops_update"),
        (method::PARTNERSHIP_GAME_OFFLINE, "partnership_game_offline"),
        (method::PARTNERSHIP_PUNISH, "partnership_punish"),
        (method::PERCEPTION, "perception"),
        (method::RANK_UPDATE, "rank_update"),
        (method::ROOM_NOTIFY, "room_notify"),
        (method::SPEAKER, "speaker"),
        (method::SUB_PIN_EVENT, "sub_pin_event"),
        (method::TOAST, "toast"),
        (method::OEC_LIVE_SHOPPING, "oec_live_shopping"),
    ] {
        let event = decode_event(method_name, &[]);
        assert_eq!(event.method(), method_name);
        assert!(!event.is_unknown(), "{method_name}: {event:?}");
        assert!(!event.is_wire(), "{method_name}: {event:?}");
        let json = serde_json::to_string(&event).unwrap();
        assert!(
            json.contains(&format!("\"type\":\"{type_name}\"")),
            "{method_name}: {json}"
        );
        // Roundtrip through serde preserves the event.
        let roundtrip: LiveEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(roundtrip, event);
    }
}

#[test]
fn notice_roundtrip() {
    let payload = WebcastNoticeMessage {
        content: "notice content".to_owned(),
        notice_type: 3,
        style: "warning".to_owned(),
        title: Some(text("Notice title")),
        violation_reason: Some(text("Violation reason")),
        display_text: Some(Text {
            pieces: vec![TextPiece {
                string_value: "display ".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        tips_title: Some(text("Tips title")),
        tips_url: "https://example.com/tips".to_owned(),
        notice_title: Some(text("Notice head")),
        notice_content: Some(text("Notice body")),
        scene: "notice_scene".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::NOTICE, &payload);
    let LiveEvent::Notice(notice) = &event else {
        panic!("expected notice, got {event:?}");
    };
    assert_eq!(notice.content, "notice content");
    assert_eq!(notice.notice_type, 3, "raw code preserved");
    assert_eq!(notice.style, "warning");
    assert_eq!(notice.scene, "notice_scene");
    assert_eq!(notice.title, "Notice title");
    assert_eq!(notice.violation_reason, "Violation reason");
    assert_eq!(notice.display_text, "display ");
    assert_eq!(notice.tips_title, "Tips title");
    assert_eq!(notice.tips_url, "https://example.com/tips");
    assert_eq!(notice.notice_title, "Notice head");
    assert_eq!(notice.notice_content, "Notice body");
    assert!(event.user().is_none());
    assert_eq!(event.method(), method::NOTICE);

    let bare = WebcastNoticeMessage::default().encode_to_vec();
    let LiveEvent::Notice(bare) = decode_event(method::NOTICE, &bare) else {
        panic!("expected notice");
    };
    assert_eq!(bare, ttl_live_events::NoticeEvent::default());
}

#[test]
fn partnership_drops_update_roundtrip() {
    let payload = WebcastPartnershipDropsUpdateMessage {
        change_mode: 2,
        drops_id: "drops-1".to_owned(),
        task_id: "task-1".to_owned(),
        event_id: "event-1".to_owned(),
        anchor_uid: 4242,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::PARTNERSHIP_DROPS_UPDATE, &payload);
    let LiveEvent::PartnershipDropsUpdate(update) = &event else {
        panic!("expected partnership drops update, got {event:?}");
    };
    assert_eq!(update.change_mode, 2, "raw enum preserved");
    assert_eq!(update.drops_id, "drops-1");
    assert_eq!(update.task_id, "task-1");
    assert_eq!(update.event_id, "event-1");
    assert_eq!(update.anchor_uid, 4242);
    assert!(event.user().is_none());

    let bare = WebcastPartnershipDropsUpdateMessage::default().encode_to_vec();
    let LiveEvent::PartnershipDropsUpdate(bare) =
        decode_event(method::PARTNERSHIP_DROPS_UPDATE, &bare)
    else {
        panic!("expected partnership drops update");
    };
    assert_eq!(
        bare,
        ttl_live_events::PartnershipDropsUpdateEvent::default()
    );
}

fn offline_game(task_id: &str) -> OfflineGameInfo {
    OfflineGameInfo {
        task_id: task_id.to_owned(),
        toast_text: "game offline".to_owned(),
        task_list_len: 4,
        offline_type: 2,
        toast_title: "Offline".to_owned(),
        game_id: "game-7".to_owned(),
        task_type: 3,
        ..Default::default()
    }
}

#[test]
fn partnership_game_offline_roundtrip() {
    let payload = WebcastPartnershipGameOfflineMessage {
        offline_game_list: vec![offline_game("task-1"), OfflineGameInfo::default()],
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::PARTNERSHIP_GAME_OFFLINE, &payload);
    let LiveEvent::PartnershipGameOffline(offline) = &event else {
        panic!("expected partnership game offline, got {event:?}");
    };
    assert_eq!(offline.game_count, 2);
    assert_eq!(offline.games.len(), 2);
    let first = &offline.games[0];
    assert_eq!(first.task_id, "task-1");
    assert_eq!(first.toast_title, "Offline");
    assert_eq!(first.toast_text, "game offline");
    assert_eq!(first.task_list_len, 4);
    assert_eq!(first.offline_type, 2, "raw enum preserved");
    assert_eq!(first.game_id, "game-7");
    assert_eq!(first.task_type, 3, "raw enum preserved");
    assert_eq!(
        offline.games[1],
        ttl_live_events::PartnershipOfflineGameSummary::default()
    );
    assert!(event.user().is_none());

    let bare = WebcastPartnershipGameOfflineMessage::default().encode_to_vec();
    let LiveEvent::PartnershipGameOffline(bare) =
        decode_event(method::PARTNERSHIP_GAME_OFFLINE, &bare)
    else {
        panic!("expected partnership game offline");
    };
    assert_eq!(
        bare,
        ttl_live_events::PartnershipGameOfflineEvent::default()
    );
}

#[test]
fn partnership_offline_games_are_capped() {
    let payload = WebcastPartnershipGameOfflineMessage {
        offline_game_list: (0..MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT + 2)
            .map(|index| offline_game(&format!("task-{index}")))
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::PartnershipGameOffline(offline) =
        decode_event(method::PARTNERSHIP_GAME_OFFLINE, &payload)
    else {
        panic!("expected partnership game offline");
    };
    assert_eq!(offline.games.len(), MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT);
    assert_eq!(
        offline.game_count,
        (MAX_PARTNERSHIP_OFFLINE_GAMES_PER_EVENT + 2) as u64
    );
}

fn punish_info_proto() -> PunishEventInfo {
    PunishEventInfo {
        punish_type: "mute".to_owned(),
        punish_reason: "spam content".to_owned(),
        punish_id: "must-not-be-carried-punish-id".to_owned(),
        violation_uid: -77,
        punish_type_id: 5,
        duration: 3600,
        punish_perception_code: "must-not-be-carried-perception-code".to_owned(),
        end_time: 1_700_000_100,
        violation_uid_str: "77".to_owned(),
        show_reason: "shown reason".to_owned(),
        ..Default::default()
    }
}

fn assert_punish_summary(summary: &ttl_live_events::PunishSummary) {
    assert_eq!(summary.punish_type, "mute");
    assert_eq!(summary.punish_reason, "spam content");
    assert_eq!(summary.show_reason, "shown reason");
    assert_eq!(summary.violation_uid, -77, "raw signed id preserved");
    assert_eq!(summary.violation_uid_str, "77");
    assert_eq!(summary.punish_type_id, 5, "raw enum preserved");
    assert_eq!(summary.duration, 3600);
    assert_eq!(summary.end_time, 1_700_000_100);
}

#[test]
fn partnership_punish_roundtrip() {
    let payload = WebcastPartnershipPunishMessage {
        punish_info: Some(punish_info_proto()),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::PARTNERSHIP_PUNISH, &payload);
    let LiveEvent::PartnershipPunish(punish) = &event else {
        panic!("expected partnership punish, got {event:?}");
    };
    let summary = punish.punish_info.as_ref().expect("punish summary");
    assert_punish_summary(summary);
    assert!(event.user().is_none());
    // Internal punish identifiers never reach the stable struct.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastPartnershipPunishMessage::default().encode_to_vec();
    let LiveEvent::PartnershipPunish(bare) = decode_event(method::PARTNERSHIP_PUNISH, &bare) else {
        panic!("expected partnership punish");
    };
    assert_eq!(bare, ttl_live_events::PartnershipPunishEvent::default());
    assert!(bare.punish_info.is_none());
}

#[test]
fn perception_roundtrip() {
    let payload = WebcastPerceptionMessage {
        dialog: Some(PerceptionDialogInfo {
            icon_type: 2,
            title: Some(text("Dialog title")),
            sub_title: Some(text("Dialog sub")),
            advice_action_text: Some(text("Advice")),
            default_action_text: Some(text("Default action")),
            violation_detail_url: "https://example.com/violation".to_owned(),
            scene: 7,
            target_user_id: 881,
            target_room_id: 882,
            count_down_time: 30,
            show_feedback: true,
            feedback_options: vec![
                PerceptionFeedbackOption {
                    id: 1,
                    content_key: "appeal".to_owned(),
                    ..Default::default()
                },
                PerceptionFeedbackOption {
                    id: -2,
                    content_key: "dismiss".to_owned(),
                    ..Default::default()
                },
            ],
            policy_tip: 9,
            appeal_popup: 3,
            close_action_text: Some(text("Close")),
            ..Default::default()
        }),
        punish_info: Some(punish_info_proto()),
        end_time: 999,
        show_violation_warning: true,
        toast: Some(Text {
            pieces: vec![TextPiece {
                string_value: "toast text".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        float_style: 4,
        float_text: Some(text("float text")),
        sheet: Some(PerceptionSheetInfo {
            title: Some(text("sheet-secret-must-not-be-carried")),
            scene: 5,
            ..Default::default()
        }),
        float_icon_type: 6,
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::PERCEPTION, &payload);
    let LiveEvent::Perception(perception) = &event else {
        panic!("expected perception, got {event:?}");
    };
    let dialog = perception.dialog.as_ref().expect("dialog summary");
    assert_eq!(dialog.icon_type, 2, "raw enum preserved");
    assert_eq!(dialog.title, "Dialog title");
    assert_eq!(dialog.sub_title, "Dialog sub");
    assert_eq!(dialog.advice_action_text, "Advice");
    assert_eq!(dialog.default_action_text, "Default action");
    assert_eq!(dialog.close_action_text, "Close");
    assert_eq!(dialog.violation_detail_url, "https://example.com/violation");
    assert_eq!(dialog.scene, 7);
    assert_eq!(dialog.target_user_id, 881);
    assert_eq!(dialog.target_room_id, 882);
    assert_eq!(dialog.count_down_time, 30);
    assert!(dialog.show_feedback);
    assert_eq!(dialog.policy_tip, 9);
    assert_eq!(dialog.appeal_popup, 3);
    assert_eq!(dialog.feedback_option_count, 2);
    assert_eq!(dialog.feedback_options.len(), 2);
    assert_eq!(dialog.feedback_options[0].id, 1);
    assert_eq!(dialog.feedback_options[0].content_key, "appeal");
    assert_eq!(dialog.feedback_options[1].id, -2);
    assert_punish_summary(perception.punish_info.as_ref().expect("punish summary"));
    assert_eq!(perception.end_time, 999);
    assert!(perception.show_violation_warning);
    assert_eq!(perception.toast, "toast text");
    assert_eq!(perception.float_style, 4);
    assert_eq!(perception.float_text, "float text");
    assert_eq!(perception.float_icon_type, 6, "raw enum preserved");
    assert!(perception.has_sheet);
    assert!(event.user().is_none());
    // Sheet detail and internal punish identifiers stay in the raw envelope.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("sheet-secret"), "{json}");
    assert!(!json.contains("must-not-be-carried"), "{json}");

    let bare = WebcastPerceptionMessage::default().encode_to_vec();
    let LiveEvent::Perception(bare) = decode_event(method::PERCEPTION, &bare) else {
        panic!("expected perception");
    };
    assert_eq!(bare, ttl_live_events::PerceptionEvent::default());
}

#[test]
fn perception_feedback_options_are_capped() {
    let payload = WebcastPerceptionMessage {
        dialog: Some(PerceptionDialogInfo {
            feedback_options: (0..MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT as i64 + 3)
                .map(|id| PerceptionFeedbackOption {
                    id,
                    content_key: "key".to_owned(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Perception(perception) = decode_event(method::PERCEPTION, &payload) else {
        panic!("expected perception");
    };
    let dialog = perception.dialog.as_ref().expect("dialog summary");
    assert_eq!(
        dialog.feedback_options.len(),
        MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT
    );
    assert_eq!(
        dialog.feedback_option_count,
        (MAX_PERCEPTION_FEEDBACK_OPTIONS_PER_EVENT + 3) as u64
    );
}

fn rank_tab_proto(rank_type: i32) -> RankTabInfo {
    RankTabInfo {
        rank_type,
        title: "Rank tab".to_owned(),
        title_text: Some(text("Rank tab text")),
        list_lynx_type: 11,
        ..Default::default()
    }
}

#[test]
fn rank_update_roundtrip() {
    let payload = WebcastRankUpdateMessage {
        updates: vec![RankUpdate {
            rank_type: 3,
            own_rank: 2,
            default_content: Some(text("rank content")),
            prompt: vec![0xaa, 0xbb],
            show_entrance_animation: true,
            countdown: 60,
            animation_info: Some(RankAnimationInfo {
                r#type: 1,
                background_color_string: "#ffffff".to_owned(),
                content_text: Some(text("animation text")),
                duration: 5,
                tile_content: vec![text("tile one"), text("tile two")],
                ..Default::default()
            }),
            belong_type: 2,
            request_first_show_type: 4,
            supported_version: 7,
            owneronrank: true,
            entranceicon: Some(image("https://cdn.example/rank.webp")),
            affiliated_info: Some(AffiliatedInfo {
                text_content: Some(text("affiliated-secret-must-not-be-carried")),
                ..Default::default()
            }),
            class_info: Some(ClassInfo {
                class_type: 5,
                star_count: 3,
                ..Default::default()
            }),
            current_score: 1234,
            list_schema: "sslocal://rank".to_owned(),
            ..Default::default()
        }],
        group_type: 1,
        op_type: 2,
        rank_priority: 9,
        tabs: vec![rank_tab_proto(3)],
        is_animation_loop_play: true,
        animation_loop_for_off: false,
        union_animation: vec![UnionAnimationInfo {
            union_type: 2,
            rank_type_array: vec![3, 4],
            supported_version: 8,
            ..Default::default()
        }],
        tab_info: vec![RankListTabInfo {
            tabs: vec![rank_tab_proto(3), rank_tab_proto(4)],
            supported_version: 6,
            ..Default::default()
        }],
        valid_ranks: Some(ValidRanks {
            is_effect: true,
            rank_types: vec![3, 5],
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::RANK_UPDATE, &payload);
    let LiveEvent::RankUpdate(rank) = &event else {
        panic!("expected rank update, got {event:?}");
    };
    assert_eq!(rank.group_type, 1, "raw enum preserved");
    assert_eq!(rank.op_type, 2, "raw enum preserved");
    assert_eq!(rank.rank_priority, 9);
    assert!(rank.is_animation_loop_play);
    assert!(!rank.animation_loop_for_off);
    assert_eq!(rank.update_count, 1);
    assert_eq!(rank.updates.len(), 1);
    let update = &rank.updates[0];
    assert_eq!(update.rank_type, 3);
    assert_eq!(update.own_rank, 2);
    assert_eq!(update.default_content, "rank content");
    assert!(update.show_entrance_animation);
    assert_eq!(update.countdown, 60);
    assert_eq!(update.belong_type, 2);
    assert_eq!(update.request_first_show_type, 4);
    assert_eq!(update.supported_version, 7);
    assert!(update.owner_on_rank);
    assert_eq!(update.current_score, 1234);
    assert_eq!(update.list_schema, "sslocal://rank");
    assert_eq!(
        update.entrance_icon_url.as_deref(),
        Some("https://cdn.example/rank.webp")
    );
    let animation = update.animation.as_ref().expect("animation summary");
    assert_eq!(animation.animation_type, 1);
    assert_eq!(animation.background_color_string, "#ffffff");
    assert_eq!(animation.content_text, "animation text");
    assert_eq!(animation.duration, 5);
    assert_eq!(animation.tile_content_count, 2);
    assert!(update.has_class_info);
    assert_eq!(update.class_type, 5);
    assert_eq!(update.class_star_count, 3);
    assert!(update.has_affiliated_info);
    assert!(update.has_prompt);
    assert_eq!(rank.tab_count, 1);
    assert_eq!(rank.tabs.len(), 1);
    assert_eq!(rank.tabs[0].rank_type, 3);
    assert_eq!(rank.tabs[0].title, "Rank tab");
    assert_eq!(rank.tabs[0].title_text, "Rank tab text");
    assert_eq!(rank.tabs[0].list_lynx_type, 11);
    assert_eq!(rank.union_animation_count, 1);
    assert_eq!(rank.union_animations.len(), 1);
    assert_eq!(rank.union_animations[0].union_type, 2);
    assert_eq!(rank.union_animations[0].supported_version, 8);
    assert_eq!(rank.union_animations[0].rank_type_count, 2);
    assert_eq!(rank.union_animations[0].rank_types, [3, 4]);
    assert_eq!(rank.tab_group_count, 1);
    assert_eq!(rank.tab_groups.len(), 1);
    assert_eq!(rank.tab_groups[0].supported_version, 6);
    assert_eq!(rank.tab_groups[0].tab_count, 2);
    assert_eq!(rank.tab_groups[0].tabs.len(), 2);
    assert_eq!(rank.tab_groups[0].tabs[1].rank_type, 4);
    let valid = rank.valid_ranks.as_ref().expect("valid ranks summary");
    assert!(valid.is_effect);
    assert_eq!(valid.rank_type_count, 2);
    assert_eq!(valid.rank_types, [3, 5]);
    assert!(event.user().is_none());
    // Affiliated detail stays in the raw envelope.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("affiliated-secret"), "{json}");

    let bare = WebcastRankUpdateMessage::default().encode_to_vec();
    let LiveEvent::RankUpdate(bare) = decode_event(method::RANK_UPDATE, &bare) else {
        panic!("expected rank update");
    };
    assert_eq!(bare, ttl_live_events::RankUpdateEvent::default());
}

#[test]
fn rank_update_lists_are_capped() {
    let payload = WebcastRankUpdateMessage {
        updates: (0..MAX_RANK_UPDATES_PER_EVENT + 2)
            .map(|_| RankUpdate::default())
            .collect(),
        tabs: (0..MAX_RANK_TABS_PER_EVENT + 2)
            .map(|_| rank_tab_proto(1))
            .collect(),
        union_animation: vec![
            UnionAnimationInfo {
                rank_type_array: (0..MAX_RANK_TYPE_IDS_PER_EVENT as i32 + 1).collect(),
                ..Default::default()
            },
            UnionAnimationInfo::default(),
        ],
        tab_info: vec![
            RankListTabInfo {
                tabs: (0..MAX_RANK_TABS_PER_EVENT + 1)
                    .map(|_| rank_tab_proto(1))
                    .collect(),
                ..Default::default()
            },
            RankListTabInfo::default(),
        ],
        valid_ranks: Some(ValidRanks {
            rank_types: (0..MAX_RANK_TYPE_IDS_PER_EVENT as i32 + 1).collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();
    // Pad the union list past its cap in a second payload below; here the
    // per-entry id caps and the other list caps are exercised together.
    let LiveEvent::RankUpdate(rank) = decode_event(method::RANK_UPDATE, &payload) else {
        panic!("expected rank update");
    };
    assert_eq!(rank.updates.len(), MAX_RANK_UPDATES_PER_EVENT);
    assert_eq!(rank.update_count, (MAX_RANK_UPDATES_PER_EVENT + 2) as u64);
    assert_eq!(rank.tabs.len(), MAX_RANK_TABS_PER_EVENT);
    assert_eq!(rank.tab_count, (MAX_RANK_TABS_PER_EVENT + 2) as u64);
    assert_eq!(rank.union_animations.len(), 2);
    assert_eq!(
        rank.union_animations[0].rank_types.len(),
        MAX_RANK_TYPE_IDS_PER_EVENT
    );
    assert_eq!(
        rank.union_animations[0].rank_type_count,
        (MAX_RANK_TYPE_IDS_PER_EVENT + 1) as u64
    );
    assert_eq!(rank.tab_groups.len(), 2);
    assert_eq!(rank.tab_groups[0].tabs.len(), MAX_RANK_TABS_PER_EVENT);
    assert_eq!(
        rank.tab_groups[0].tab_count,
        (MAX_RANK_TABS_PER_EVENT + 1) as u64
    );
    let valid = rank.valid_ranks.as_ref().expect("valid ranks summary");
    assert_eq!(valid.rank_types.len(), MAX_RANK_TYPE_IDS_PER_EVENT);
    assert_eq!(
        valid.rank_type_count,
        (MAX_RANK_TYPE_IDS_PER_EVENT + 1) as u64
    );

    let unions = WebcastRankUpdateMessage {
        union_animation: (0..MAX_RANK_UNION_ANIMATIONS_PER_EVENT + 2)
            .map(|_| UnionAnimationInfo::default())
            .collect(),
        tab_info: (0..MAX_RANK_TAB_GROUPS_PER_EVENT + 2)
            .map(|_| RankListTabInfo::default())
            .collect(),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::RankUpdate(rank) = decode_event(method::RANK_UPDATE, &unions) else {
        panic!("expected rank update");
    };
    assert_eq!(
        rank.union_animations.len(),
        MAX_RANK_UNION_ANIMATIONS_PER_EVENT
    );
    assert_eq!(
        rank.union_animation_count,
        (MAX_RANK_UNION_ANIMATIONS_PER_EVENT + 2) as u64
    );
    assert_eq!(rank.tab_groups.len(), MAX_RANK_TAB_GROUPS_PER_EVENT);
    assert_eq!(
        rank.tab_group_count,
        (MAX_RANK_TAB_GROUPS_PER_EVENT + 2) as u64
    );
}

#[test]
fn room_notify_roundtrip() {
    let payload = room_notify().encode_to_vec();

    let event = decode_event(method::ROOM_NOTIFY, &payload);
    let LiveEvent::RoomNotify(notify) = &event else {
        panic!("expected room notify, got {event:?}");
    };
    assert_eq!(notify.notify_type, 42);
    assert_eq!(notify.content, "notify content");
    assert_eq!(notify.schema, "sslocal://notify");
    assert_eq!(notify.notify_class, 2);
    assert_eq!(notify.source, "notify_source");
    assert_eq!(notify.from_user_id, 31);
    assert_eq!(notify.to_anchor_id, 99);
    assert_eq!(notify.extra_duration, 3000);
    assert!(notify.has_extra);
    assert_eq!(notify.flex_setting, [1, -2, 3]);
    assert!(notify.has_event_tracking);
    assert_eq!(notify.event_tracking_anchor_id, 99);
    assert_eq!(
        notify.user.as_ref().map(|found| found.unique_id.as_str()),
        Some("notifyuser")
    );
    assert_eq!(
        event.user().map(|found| found.unique_id.as_str()),
        Some("notifyuser"),
        "the direct notify user is the standalone event's primary user"
    );
    assert_eq!(event.method(), method::ROOM_NOTIFY);
    // Privilege/order and event-tracking detail never reaches the
    // stable struct (the anchor id above is the only tracking scalar).
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");
    assert!(!json.contains("111"), "{json}");
    assert!(!json.contains("222"), "{json}");
    assert!(!json.contains("333"), "{json}");

    let bare = WebcastRoomNotifyMessage::default().encode_to_vec();
    let LiveEvent::RoomNotify(bare) = decode_event(method::ROOM_NOTIFY, &bare) else {
        panic!("expected room notify");
    };
    assert_eq!(bare, ttl_live_events::RoomNotifyEvent::default());
    assert!(event.user().is_some());
}

#[test]
fn standalone_room_notify_flex_setting_is_capped() {
    let mut notify = room_notify();
    notify.flex_setting = (0..MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT as i64 + 3).collect();
    let payload = notify.encode_to_vec();
    let LiveEvent::RoomNotify(notify) = decode_event(method::ROOM_NOTIFY, &payload) else {
        panic!("expected room notify");
    };
    assert_eq!(
        notify.flex_setting.len(),
        MAX_ROOM_NOTIFY_FLEX_SETTINGS_PER_EVENT
    );
}

#[test]
fn speaker_roundtrip() {
    let payload = WebcastSpeakerMessage {
        common: Some(CommonMessageData::default()),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::SPEAKER, &payload);
    assert_eq!(event.method(), method::SPEAKER);
    let LiveEvent::Speaker(speaker) = &event else {
        panic!("expected speaker, got {event:?}");
    };
    assert_eq!(*speaker, ttl_live_events::SpeakerEvent {});
    assert!(event.user().is_none());

    let bare = WebcastSpeakerMessage::default().encode_to_vec();
    let LiveEvent::Speaker(bare) = decode_event(method::SPEAKER, &bare) else {
        panic!("expected speaker");
    };
    assert_eq!(bare, ttl_live_events::SpeakerEvent::default());
}

#[test]
fn sub_pin_event_roundtrip() {
    let payload = WebcastSubPinEventMessage {
        action_type: 2,
        operator_user_id: 777,
        card: Some(SubPinCard {
            time_to_live: 111,
            title: Some(SubPinText {
                r#type: 1,
                content: "Card title".to_owned(),
                ..Default::default()
            }),
            desc: Some(SubPinText {
                r#type: 2,
                content: "Card desc".to_owned(),
                ..Default::default()
            }),
            image: Some(image("https://cdn.example/pin.webp")),
            r#type: 3,
            id: 42,
            template_id: 43,
            goal_pin_card: Some(SubGoalPinCard {
                goal_id: 44,
                time_to_live: 45,
                desc: Some(SubPinCardText {
                    r#type: 4,
                    content: "Goal desc".to_owned(),
                    ..Default::default()
                }),
                target: 100,
                progress: 25,
                ..Default::default()
            }),
            action_schema: "sslocal://sub_pin".to_owned(),
            last_pin_timestamp: 999,
            extra_info: Some(SubPinCardExtra::default()),
            highlight_text_num: 1,
            icons: vec![
                image("https://cdn.example/icon1.webp"),
                image("https://cdn.example/icon2.webp"),
            ],
            pin_source: 5,
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::SUB_PIN_EVENT, &payload);
    let LiveEvent::SubPinEvent(pin) = &event else {
        panic!("expected sub pin event, got {event:?}");
    };
    assert_eq!(pin.action_type, 2, "raw enum preserved");
    assert_eq!(pin.operator_user_id, 777);
    let card = pin.card.as_ref().expect("card summary");
    assert_eq!(card.time_to_live, 111);
    assert_eq!(card.title, "Card title");
    assert_eq!(card.title_type, 1);
    assert_eq!(card.description, "Card desc");
    assert_eq!(card.description_type, 2);
    assert_eq!(
        card.image_url.as_deref(),
        Some("https://cdn.example/pin.webp")
    );
    assert_eq!(card.card_type, 3, "raw enum preserved");
    assert_eq!(card.card_id, 42);
    assert_eq!(card.template_id, 43);
    assert_eq!(card.action_schema, "sslocal://sub_pin");
    assert_eq!(card.last_pin_timestamp, 999);
    assert_eq!(card.highlight_text_num, 1);
    assert_eq!(card.pin_source, 5);
    assert_eq!(card.icon_count, 2);
    assert!(card.has_extra_info);
    let goal = card.goal_pin_card.as_ref().expect("goal pin summary");
    assert_eq!(goal.goal_id, 44);
    assert_eq!(goal.time_to_live, 45);
    assert_eq!(goal.description, "Goal desc");
    assert_eq!(goal.description_type, 4);
    assert_eq!(goal.target, 100);
    assert_eq!(goal.progress, 25);
    assert!(event.user().is_none(), "operator is a bare id scalar");

    let bare = WebcastSubPinEventMessage::default().encode_to_vec();
    let LiveEvent::SubPinEvent(bare) = decode_event(method::SUB_PIN_EVENT, &bare) else {
        panic!("expected sub pin event");
    };
    assert_eq!(bare, ttl_live_events::SubPinEvent::default());
    assert!(bare.card.is_none());
}

#[test]
fn toast_roundtrip() {
    let payload = WebcastToastMessage {
        display_duration_millisecond: 3000,
        delay_display_duration_millisecond: 250,
        scene: "toast_scene".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::TOAST, &payload);
    let LiveEvent::Toast(toast) = &event else {
        panic!("expected toast, got {event:?}");
    };
    assert_eq!(toast.display_duration_millisecond, 3000);
    assert_eq!(toast.delay_display_duration_millisecond, 250);
    assert_eq!(toast.scene, "toast_scene");
    assert!(event.user().is_none());

    let bare = WebcastToastMessage::default().encode_to_vec();
    let LiveEvent::Toast(bare) = decode_event(method::TOAST, &bare) else {
        panic!("expected toast");
    };
    assert_eq!(bare, ttl_live_events::ToastEvent::default());
}

#[test]
fn oec_live_shopping_roundtrip() {
    let payload = WebcastOecLiveShoppingMessage {
        action_type: 2,
        live_product_number: 7,
        pop_product: Some(PopProduct {
            title: "Popped product".to_owned(),
            price: "$9.99".to_owned(),
            image_url: "https://cdn.example/pop.webp".to_owned(),
            open_url: "https://must-not-be-carried-open.example/".to_owned(),
            product_type: "physical".to_owned(),
            product_id: 1001,
            source: "pop_source".to_owned(),
            source_from: 3,
            schema: "sslocal://must-not-be-carried-schema".to_owned(),
            platform: 2,
            product_status: 1,
            ..Default::default()
        }),
        trace_info: Some(TraceInfo {
            operate_time: 987_654,
            arrival_time: 987_655,
            send_time: 987_656,
            ..Default::default()
        }),
        hot_tags: vec![
            HotTag {
                product_id: "1001".to_owned(),
                hot_count: 55,
                ..Default::default()
            },
            HotTag {
                product_id: "1002".to_owned(),
                hot_count: -1,
                ..Default::default()
            },
        ],
        atmosphere_tag_info: Some(AtmosphereTagInfo {
            tag_type: 2,
            atmosphere_tags: vec![ProductAtmosphereTag {
                product_id: "1001".to_owned(),
                tag_desc: "hot tag".to_owned(),
                count: 9,
                ..Default::default()
            }],
            pin_atmosphere_tags: vec![ProductAtmosphereTag {
                product_id: "1002".to_owned(),
                tag_desc: "pinned tag".to_owned(),
                count: 3,
                ..Default::default()
            }],
            ..Default::default()
        }),
        live_permission_info: Some(LivePermissionInfo {
            end_time: 777,
            reason: "permission reason".to_owned(),
            ..Default::default()
        }),
        product_snap_shot: Some(ProductSnapShot {
            product_id: "1001".to_owned(),
            title: "Snapshot title".to_owned(),
            cover: Some(Img {
                key: "cover-key".to_owned(),
                width: 640,
                height: 480,
                url: "https://cdn.example/cover.webp".to_owned(),
                ..Default::default()
            }),
            stock_type: 1,
            timestamp: 12_345,
            add_to_cart_button: Some(AddToCartButton {
                status: 2,
                click_hint_starling: "must-not-be-carried-starling".to_owned(),
                ..Default::default()
            }),
            ..Default::default()
        }),
        pin_card_delay_time: 1500,
        flash_sale_atmosphere_info: vec![FlashSaleAtmosphereInfo {
            product_id: "1001".to_owned(),
            activity_id: 555,
            flash_sale_atmosphere: Some(FlashSaleAtmosphere {
                status: 1,
                start_time: 10,
                end_time: 20,
                preheat_time: 5,
                pdp_viewer_count: 77,
                ..Default::default()
            }),
            flash_sale_stock: Some(FlashSaleStock {
                activity_stock_status: 2,
                activity_stock: 3,
                activity_stock_text: "Only 3 left".to_owned(),
                total_stock: 100,
                ..Default::default()
            }),
            pinned_product: true,
            live_only_channel: false,
            creator_limit_type: 4,
            ..Default::default()
        }],
        card_type: 6,
        billboard_info: Some(BillboardInfo {
            billboard_type: 1,
            billboard_ids: vec!["bb-1".to_owned(), "bb-2".to_owned()],
            source_from: 2,
            born_time_ms: "12345".to_owned(),
            billboard_version: 3,
            da_info: HashMap::from([("secret_key".to_owned(), "secret_value".to_owned())]),
            ..Default::default()
        }),
        billboard_display_result: Some(BillboardDisplayResult {
            billboard_type: 1,
            billboard_id: "bb-1".to_owned(),
            display_result: 2,
            ..Default::default()
        }),
        dispersion_info: vec![DispersionInfo {
            dispersion_path: 3,
            delay_param: Some(DelayParam {
                min_delay_ms: 10,
                max_delay_ms: 20,
                ..Default::default()
            }),
            ..Default::default()
        }],
        promotion_info: Some(PromotionInfo {
            promotion_id: "promo-1".to_owned(),
            failed_message: "promotion failed".to_owned(),
            product_ids: vec!["1001".to_owned(), "1002".to_owned()],
            ..Default::default()
        }),
        campaign_banner_display_result: Some(CampaignBannerDisplayResult {
            campaign_banner_display_result: 2,
            ..Default::default()
        }),
        campaign_banner_display: Some(CampaignBannerDisplay {
            image_url: "https://cdn.example/campaign.webp".to_owned(),
            campaign_banner_is_display: true,
            source_from: 4,
            born_time_ms: "6789".to_owned(),
            billboard_version: 5,
            da_info: HashMap::from([(
                "campaign_secret_key".to_owned(),
                "campaign_secret_value".to_owned(),
            )]),
            ..Default::default()
        }),
        refresh_live_bag_info: Some(RefreshLiveBagInfo {
            refresh_live_bag_types: vec![1, 2],
            ..Default::default()
        }),
        anchor_pin_card_reset_type: 8,
        voucher: Some(Voucher {
            voucher_type_id: 11,
            task_id: 12,
            task_type: 3,
            live_voucher_type: 4,
            creator_operation_unique_id: "must-not-be-carried".to_owned(),
            voucher_max_face_value: "5".to_owned(),
            ..Default::default()
        }),
        oec_live_shopping_message_v2: Some(OecLiveShoppingMessageV2 {
            actions: HashMap::from([(
                1001_i64,
                EcomLiveElementActions {
                    atom_actions: vec![AtomAction {
                        r#type: 7,
                        request_item: Some(Default::default()),
                        ..Default::default()
                    }],
                    version: 9,
                    ..Default::default()
                },
            )]),
            commerce_info: Some(CommerceInfo {
                product_info: HashMap::from([(1001_i64, Default::default())]),
                pop_card_info: Some(PopCardInfo {
                    pop_product_id: 1001,
                    pop_card_type: 2,
                    pop_card_id: 33,
                    ..Default::default()
                }),
                popup_window_info: Some(Default::default()),
                voucher_info: HashMap::from([(2002_i64, Default::default())]),
                auction_info: Some(Default::default()),
                ..Default::default()
            }),
            msg_meta: Some(MsgMeta {
                source_operate_ms: 111_000,
                server_send_ms: 222_000,
                reasons: vec!["secret-reason-must-not-be-carried".to_owned()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let event = decode_event(method::OEC_LIVE_SHOPPING, &payload);
    let LiveEvent::OecLiveShopping(shopping) = &event else {
        panic!("expected oec live shopping, got {event:?}");
    };
    assert_eq!(shopping.action_type, 2, "raw code preserved");
    assert_eq!(shopping.live_product_number, 7);
    assert_eq!(shopping.pin_card_delay_time, 1500);
    assert_eq!(shopping.card_type, 6);
    assert_eq!(shopping.anchor_pin_card_reset_type, 8);
    assert!(shopping.has_trace_info);
    let pop = shopping.pop_product.as_ref().expect("pop product summary");
    assert_eq!(pop.title, "Popped product");
    assert_eq!(pop.price, "$9.99");
    assert_eq!(pop.image_url, "https://cdn.example/pop.webp");
    assert_eq!(pop.product_type, "physical");
    assert_eq!(pop.product_id, 1001);
    assert_eq!(pop.source, "pop_source");
    assert_eq!(pop.source_from, 3);
    assert_eq!(pop.platform, 2);
    assert_eq!(pop.product_status, 1);
    assert_eq!(shopping.hot_tag_count, 2);
    assert_eq!(shopping.hot_tags.len(), 2);
    assert_eq!(shopping.hot_tags[0].product_id, "1001");
    assert_eq!(shopping.hot_tags[0].hot_count, 55);
    assert_eq!(shopping.hot_tags[1].hot_count, 0, "signed counts clamp");
    let atmosphere = shopping
        .atmosphere_tag_info
        .as_ref()
        .expect("atmosphere summary");
    assert_eq!(atmosphere.tag_type, 2);
    assert_eq!(atmosphere.atmosphere_tag_count, 1);
    assert_eq!(atmosphere.atmosphere_tags[0].tag_desc, "hot tag");
    assert_eq!(atmosphere.atmosphere_tags[0].count, 9);
    assert_eq!(atmosphere.pin_atmosphere_tag_count, 1);
    assert_eq!(atmosphere.pin_atmosphere_tags[0].product_id, "1002");
    let permission = shopping
        .live_permission_info
        .as_ref()
        .expect("live permission summary");
    assert_eq!(permission.end_time, 777);
    assert_eq!(permission.reason, "permission reason");
    let snapshot = shopping
        .product_snap_shot
        .as_ref()
        .expect("snapshot summary");
    assert_eq!(snapshot.product_id, "1001");
    assert_eq!(snapshot.title, "Snapshot title");
    assert_eq!(snapshot.cover_url, "https://cdn.example/cover.webp");
    assert_eq!(snapshot.cover_key, "cover-key");
    assert_eq!(snapshot.cover_width, 640);
    assert_eq!(snapshot.cover_height, 480);
    assert_eq!(snapshot.stock_type, 1);
    assert_eq!(snapshot.timestamp, 12_345);
    assert!(snapshot.has_add_to_cart_button);
    assert_eq!(snapshot.add_to_cart_status, 2);
    assert_eq!(shopping.flash_sale_count, 1);
    let flash = &shopping.flash_sale_atmosphere_info[0];
    assert_eq!(flash.product_id, "1001");
    assert_eq!(flash.activity_id, 555);
    assert!(flash.pinned_product);
    assert!(!flash.live_only_channel);
    assert_eq!(flash.creator_limit_type, 4);
    assert!(flash.has_atmosphere);
    assert_eq!(flash.atmosphere_status, 1);
    assert_eq!(flash.atmosphere_start_time, 10);
    assert_eq!(flash.atmosphere_end_time, 20);
    assert_eq!(flash.atmosphere_preheat_time, 5);
    assert_eq!(flash.pdp_viewer_count, 77);
    assert!(flash.has_stock);
    assert_eq!(flash.activity_stock_status, 2);
    assert_eq!(flash.activity_stock, 3);
    assert_eq!(flash.activity_stock_text, "Only 3 left");
    assert_eq!(flash.total_stock, 100);
    let billboard = shopping.billboard_info.as_ref().expect("billboard summary");
    assert_eq!(billboard.billboard_type, 1);
    assert_eq!(billboard.billboard_id_count, 2);
    assert_eq!(billboard.billboard_ids, ["bb-1", "bb-2"]);
    assert_eq!(billboard.source_from, 2);
    assert_eq!(billboard.born_time_ms, "12345");
    assert_eq!(billboard.billboard_version, 3);
    assert_eq!(billboard.da_info_count, 1);
    let result = shopping
        .billboard_display_result
        .as_ref()
        .expect("billboard display result summary");
    assert_eq!(result.billboard_type, 1);
    assert_eq!(result.billboard_id, "bb-1");
    assert_eq!(result.display_result, 2);
    assert_eq!(shopping.dispersion_count, 1);
    assert_eq!(shopping.dispersion_info[0].dispersion_path, 3);
    assert!(shopping.dispersion_info[0].has_delay_param);
    assert_eq!(shopping.dispersion_info[0].min_delay_ms, 10);
    assert_eq!(shopping.dispersion_info[0].max_delay_ms, 20);
    let promotion = shopping.promotion_info.as_ref().expect("promotion summary");
    assert_eq!(promotion.promotion_id, "promo-1");
    assert_eq!(promotion.failed_message, "promotion failed");
    assert_eq!(promotion.product_id_count, 2);
    assert_eq!(promotion.product_ids, ["1001", "1002"]);
    assert!(shopping.has_campaign_banner_display_result);
    assert_eq!(shopping.campaign_banner_display_result, 2);
    let campaign = shopping
        .campaign_banner_display
        .as_ref()
        .expect("campaign banner summary");
    assert_eq!(campaign.image_url, "https://cdn.example/campaign.webp");
    assert!(campaign.is_display);
    assert_eq!(campaign.source_from, 4);
    assert_eq!(campaign.born_time_ms, "6789");
    assert_eq!(campaign.billboard_version, 5);
    assert_eq!(campaign.da_info_count, 1);
    assert!(shopping.has_refresh_live_bag_info);
    assert_eq!(shopping.refresh_live_bag_type_count, 2);
    assert_eq!(shopping.refresh_live_bag_types, [1, 2]);
    let voucher = shopping.voucher.as_ref().expect("voucher summary");
    assert_eq!(voucher.voucher_type_id, 11);
    assert_eq!(voucher.task_id, 12);
    assert_eq!(voucher.task_type, 3);
    assert_eq!(voucher.live_voucher_type, 4);
    assert_eq!(voucher.voucher_max_face_value, "5");
    let v2 = shopping
        .oec_live_shopping_message_v2
        .as_ref()
        .expect("v2 summary");
    assert_eq!(v2.action_count, 1);
    assert_eq!(v2.actions.len(), 1);
    assert_eq!(v2.actions[0].key, 1001);
    assert_eq!(v2.actions[0].version, 9);
    assert_eq!(v2.actions[0].atom_action_count, 1);
    assert!(v2.has_commerce_info);
    assert_eq!(v2.commerce_product_count, 1);
    assert_eq!(v2.commerce_voucher_count, 1);
    assert!(v2.has_pop_card_info);
    assert_eq!(v2.pop_product_id, 1001);
    assert_eq!(v2.pop_card_type, 2);
    assert_eq!(v2.pop_card_id, 33);
    assert!(v2.has_popup_window_info);
    assert!(v2.has_auction_info);
    assert!(v2.has_msg_meta);
    assert_eq!(v2.source_operate_ms, 111_000);
    assert_eq!(v2.server_send_ms, 222_000);
    assert_eq!(v2.msg_meta_reason_count, 1);
    assert!(event.user().is_none());
    assert_eq!(event.method(), method::OEC_LIVE_SHOPPING);
    // Trace timings, product links, analytics entries, button hints, the
    // voucher operation id and v2 reason strings stay in the raw envelope.
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("must-not-be-carried"), "{json}");
    assert!(!json.contains("secret"), "{json}");
    assert!(!json.contains("987654"), "{json}");

    let bare = WebcastOecLiveShoppingMessage::default().encode_to_vec();
    let LiveEvent::OecLiveShopping(bare) = decode_event(method::OEC_LIVE_SHOPPING, &bare) else {
        panic!("expected oec live shopping");
    };
    assert_eq!(*bare, ttl_live_events::OecLiveShoppingEvent::default());
}

#[test]
fn oec_live_shopping_lists_are_capped() {
    let payload = WebcastOecLiveShoppingMessage {
        hot_tags: (0..MAX_OEC_HOT_TAGS_PER_EVENT + 2)
            .map(|_| HotTag::default())
            .collect(),
        atmosphere_tag_info: Some(AtmosphereTagInfo {
            atmosphere_tags: (0..MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT + 2)
                .map(|_| ProductAtmosphereTag::default())
                .collect(),
            pin_atmosphere_tags: (0..MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT + 1)
                .map(|_| ProductAtmosphereTag::default())
                .collect(),
            ..Default::default()
        }),
        flash_sale_atmosphere_info: (0..MAX_OEC_FLASH_SALE_INFOS_PER_EVENT + 2)
            .map(|_| FlashSaleAtmosphereInfo::default())
            .collect(),
        billboard_info: Some(BillboardInfo {
            billboard_ids: (0..MAX_OEC_BILLBOARD_IDS_PER_EVENT + 2)
                .map(|index| format!("bb-{index}"))
                .collect(),
            ..Default::default()
        }),
        dispersion_info: (0..MAX_OEC_DISPERSION_INFOS_PER_EVENT + 2)
            .map(|_| DispersionInfo::default())
            .collect(),
        promotion_info: Some(PromotionInfo {
            product_ids: (0..MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT + 2)
                .map(|index| format!("p-{index}"))
                .collect(),
            ..Default::default()
        }),
        refresh_live_bag_info: Some(RefreshLiveBagInfo {
            refresh_live_bag_types: (0..MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT as i32 + 2)
                .collect(),
            ..Default::default()
        }),
        oec_live_shopping_message_v2: Some(OecLiveShoppingMessageV2 {
            actions: (0..MAX_OEC_V2_ACTIONS_PER_EVENT as i64 + 2)
                .map(|key| (key, EcomLiveElementActions::default()))
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
    .encode_to_vec();

    let LiveEvent::OecLiveShopping(shopping) = decode_event(method::OEC_LIVE_SHOPPING, &payload)
    else {
        panic!("expected oec live shopping");
    };
    assert_eq!(shopping.hot_tags.len(), MAX_OEC_HOT_TAGS_PER_EVENT);
    assert_eq!(
        shopping.hot_tag_count,
        (MAX_OEC_HOT_TAGS_PER_EVENT + 2) as u64
    );
    let atmosphere = shopping
        .atmosphere_tag_info
        .as_ref()
        .expect("atmosphere summary");
    assert_eq!(
        atmosphere.atmosphere_tags.len(),
        MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT
    );
    assert_eq!(
        atmosphere.atmosphere_tag_count,
        (MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT + 2) as u64
    );
    assert_eq!(
        atmosphere.pin_atmosphere_tags.len(),
        MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT
    );
    assert_eq!(
        atmosphere.pin_atmosphere_tag_count,
        (MAX_OEC_ATMOSPHERE_TAGS_PER_EVENT + 1) as u64
    );
    assert_eq!(
        shopping.flash_sale_atmosphere_info.len(),
        MAX_OEC_FLASH_SALE_INFOS_PER_EVENT
    );
    assert_eq!(
        shopping.flash_sale_count,
        (MAX_OEC_FLASH_SALE_INFOS_PER_EVENT + 2) as u64
    );
    let billboard = shopping.billboard_info.as_ref().expect("billboard summary");
    assert_eq!(
        billboard.billboard_ids.len(),
        MAX_OEC_BILLBOARD_IDS_PER_EVENT
    );
    assert_eq!(
        billboard.billboard_id_count,
        (MAX_OEC_BILLBOARD_IDS_PER_EVENT + 2) as u64
    );
    assert_eq!(
        shopping.dispersion_info.len(),
        MAX_OEC_DISPERSION_INFOS_PER_EVENT
    );
    assert_eq!(
        shopping.dispersion_count,
        (MAX_OEC_DISPERSION_INFOS_PER_EVENT + 2) as u64
    );
    let promotion = shopping.promotion_info.as_ref().expect("promotion summary");
    assert_eq!(
        promotion.product_ids.len(),
        MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT
    );
    assert_eq!(
        promotion.product_id_count,
        (MAX_OEC_PROMOTION_PRODUCT_IDS_PER_EVENT + 2) as u64
    );
    assert_eq!(
        shopping.refresh_live_bag_types.len(),
        MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT
    );
    assert_eq!(
        shopping.refresh_live_bag_type_count,
        (MAX_OEC_REFRESH_LIVE_BAG_TYPES_PER_EVENT + 2) as u64
    );
    let v2 = shopping
        .oec_live_shopping_message_v2
        .as_ref()
        .expect("v2 summary");
    assert_eq!(v2.actions.len(), MAX_OEC_V2_ACTIONS_PER_EVENT);
    assert_eq!(v2.action_count, (MAX_OEC_V2_ACTIONS_PER_EVENT + 2) as u64);
    assert_eq!(v2.actions[0].key, 0, "map entries are sorted by key");
    assert_eq!(
        v2.actions[v2.actions.len() - 1].key,
        MAX_OEC_V2_ACTIONS_PER_EVENT as i64 - 1
    );
}

#[test]
fn synthetic_and_transport_methods_keep_the_unknown_fallback() {
    // A schema-backed transport/synthetic method with no semantic
    // normaliser stays `Unknown` with its bytes intact — never a typed
    // event, never the structural wire representation.
    let payload = ttl_live_proto::webcast::im::WebcastPushFrame {
        seq_id: 42,
        ..Default::default()
    }
    .encode_to_vec();
    let event = decode_event("WebcastPushFrame", &payload);
    assert_eq!(
        event,
        LiveEvent::Unknown {
            method: "WebcastPushFrame".to_owned(),
            payload: payload.clone(),
        },
        "{event:?}"
    );

    let payload = ttl_live_proto::webcast::im::WebcastSystemMessage {
        message: "system".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();
    assert_eq!(
        decode_event("WebcastSystemMessage", &payload),
        LiveEvent::Unknown {
            method: "WebcastSystemMessage".to_owned(),
            payload,
        }
    );
}
