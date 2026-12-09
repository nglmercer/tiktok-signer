//! Roundtrip tests for the priority normalisers added after the initial
//! seven: subscribe, envelope, control, question, room pin, room, banner,
//! goal update and link-mic; and for the next group: live intro, barrage,
//! IM delete, unauthorized member, access recall, rank text, poll, room
//! verify, viewer picks update, link-mic fan ticket, gift panel update and
//! gift dynamic restriction. Each test encodes a synthetic prost message and
//! asserts the normalised output, following the emote tests' style.

use std::collections::HashMap;

use prost::Message;
use ttl_live_events::{
    decode_event, method, ControlKind, LiveEvent, MAX_BARRAGE_EVENT_PARAMS_PER_EVENT,
    MAX_FAN_TICKET_USERS_PER_EVENT, MAX_GIFT_PANEL_ENTRIES_PER_EVENT,
    MAX_GIFT_RESTRICTION_GIDS_PER_EVENT, MAX_GIFT_RESTRICTION_RECEIVERS_PER_EVENT,
    MAX_GOAL_SUB_GOALS_PER_EVENT, MAX_IM_DELETE_IDS_PER_EVENT, MAX_LINKED_USERS_PER_EVENT,
    MAX_LIVE_INTRO_BADGES_PER_EVENT, MAX_POLL_OPTIONS_PER_EVENT, MAX_POLL_VOTERS_PER_OPTION,
    MAX_VIEWER_PICKS_PER_EVENT,
};
use ttl_live_proto::messages::common::{Text, TextPiece};
use ttl_live_proto::messages::redenvelope::{MessageRedEnvelopInfo, WebcastEnvelopeMessage};
use ttl_live_proto::messages::{
    BarrageEvent as BarrageEventProto, FanTicketRoomNoticeContent, GalleryData, GiftInfo, GoalData,
    PollBasicInfo, PollEndContent, PollOptionInfo, PollStartContent, PollUpdateVotesContent,
    Progress, Question, RightLabel, RoomBasedGiftData, RoomBasedGifts, TemplateContent, TitleData,
    UserCountdownInfo, UserFanTicket, UserPlayInfo, WebcastBarrageMessage, WebcastChatMessage,
    WebcastControlMessage, WebcastGiftDynamicRestrictionMessage, WebcastGiftPanelUpdateMessage,
    WebcastImDeleteMessage, WebcastInRoomBannerMessage, WebcastLinkMicFanTicketMethod,
    WebcastLinkMicMethod, WebcastLiveIntroMessage, WebcastPollMessage, WebcastQuestionNewMessage,
    WebcastRankTextMessage, WebcastRoomMessage, WebcastRoomPinMessage, WebcastRoomVerifyMessage,
    WebcastSubNotifyMessage, WebcastUnauthorizedMemberMessage, WebcastViewerPicksUpdateMessage,
};
use ttl_live_proto::webcast::message::proto::RankUserEnigmaInfo;
use ttl_live_proto::webcast::model::base::user::{
    BadgeStruct, ImageBadge, PrivilegeLogExtra, StringBadge, TextBadge, User,
};
use ttl_live_proto::webcast::model::base::ImageModel;
use ttl_live_proto::webcast::model::game::WebcastAccessRecallMessage;
use ttl_live_proto::webcast::model::gift::model::{
    DynamicRestriction, ReceiverRestriction, SceneRestriction,
};
use ttl_live_proto::webcast::model::gift::model::{
    LiveStreamGoal, LiveStreamGoalIndicator, LiveStreamSubGoal, LiveStreamSubGoalGift,
    WebcastGoalUpdateMessage,
};
use ttl_live_proto::webcast::model::goal::{GoalPinInfo as GoalPinInfoProto, GoalStats};
use ttl_live_proto::webcast::model::viewer_picks::{
    GiftPick, GiftPickWithScore, ViewerPicksHeaderImage, ViewerPicksInfo,
};
use ttl_live_proto::webcast::model::{Gift as GiftDetail, VoteUser};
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

#[test]
fn genuinely_unmodelled_method_still_falls_back_to_unknown() {
    let payload = WebcastChatMessage {
        user: Some(user(1, "Someone")),
        content: "hello".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();
    let event = decode_event("WebcastFutureMessage", &payload);
    assert!(event.is_unknown(), "{event:?}");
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
    ] {
        let event = decode_event(method, &garbage);
        assert!(event.is_unknown(), "{method}: {event:?}");
        assert_eq!(event.method(), method);
    }
}
