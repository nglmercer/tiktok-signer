//! Roundtrip tests for the priority normalisers added after the initial
//! seven: subscribe, envelope, control, question, room pin, room, banner,
//! goal update and link-mic. Each test encodes a synthetic prost message and
//! asserts the normalised output, following the emote tests' style.

use prost::Message;
use ttl_live_events::{
    decode_event, method, ControlKind, LiveEvent, MAX_GOAL_SUB_GOALS_PER_EVENT,
    MAX_LINKED_USERS_PER_EVENT,
};
use ttl_live_proto::messages::common::{Text, TextPiece};
use ttl_live_proto::messages::redenvelope::{MessageRedEnvelopInfo, WebcastEnvelopeMessage};
use ttl_live_proto::messages::{
    Question, WebcastChatMessage, WebcastControlMessage, WebcastInRoomBannerMessage,
    WebcastLinkMicMethod, WebcastQuestionNewMessage, WebcastRoomMessage, WebcastRoomPinMessage,
    WebcastSubNotifyMessage,
};
use ttl_live_proto::webcast::model::base::user::User;
use ttl_live_proto::webcast::model::base::ImageModel;
use ttl_live_proto::webcast::model::gift::model::{
    LiveStreamGoal, LiveStreamGoalIndicator, LiveStreamSubGoal, LiveStreamSubGoalGift,
    WebcastGoalUpdateMessage,
};
use ttl_live_proto::webcast::model::goal::{GoalPinInfo as GoalPinInfoProto, GoalStats};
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
    ] {
        let event = decode_event(method, &garbage);
        assert!(event.is_unknown(), "{method}: {event:?}");
        assert_eq!(event.method(), method);
    }
}
