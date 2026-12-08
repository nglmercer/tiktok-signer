//! `UserIdentity` is message-scoped rather than part of `User`: chat, emote
//! chat and gift events must carry subscriber/moderator status through the
//! stable user contract without inventing it for events that lack the block.

use prost::Message;
use ttl_live_events::{decode_event, method, LiveEvent};
use ttl_live_proto::messages::{WebcastChatMessage, WebcastEmoteChatMessage, WebcastGiftMessage};
use ttl_live_proto::webcast::model::base::user::User;
use ttl_live_proto::webcast::model::data::UserIdentity;

fn user() -> User {
    User {
        id: 42,
        nickname: "Ay".to_owned(),
        display_id: "ay".to_owned(),
        ..Default::default()
    }
}

fn identity(subscriber: bool, moderator: bool) -> UserIdentity {
    UserIdentity {
        is_subscriber_of_anchor: subscriber,
        is_moderator_of_anchor: moderator,
        ..Default::default()
    }
}

#[test]
fn chat_carries_subscriber_and_moderator_status() {
    let payload = WebcastChatMessage {
        user: Some(user()),
        user_identity: Some(identity(true, true)),
        content: "hola".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let LiveEvent::Chat(chat) = decode_event(method::CHAT, &payload) else {
        panic!("expected chat")
    };
    assert_eq!(chat.user.is_subscriber, Some(true));
    assert_eq!(chat.user.is_moderator, Some(true));
}

#[test]
fn gift_and_emote_chat_carry_user_identity() {
    let gift_payload = WebcastGiftMessage {
        user: Some(user()),
        user_identity: Some(identity(true, false)),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::Gift(gift) = decode_event(method::GIFT, &gift_payload) else {
        panic!("expected gift")
    };
    assert_eq!(gift.user.is_subscriber, Some(true));
    assert_eq!(gift.user.is_moderator, Some(false));

    let emote_payload = WebcastEmoteChatMessage {
        user: Some(user()),
        user_identity: Some(identity(false, true)),
        ..Default::default()
    }
    .encode_to_vec();
    let LiveEvent::EmoteChat(emote) = decode_event(method::EMOTE_CHAT, &emote_payload) else {
        panic!("expected emote chat")
    };
    assert_eq!(emote.user.is_subscriber, Some(false));
    assert_eq!(emote.user.is_moderator, Some(true));
}

#[test]
fn absent_user_identity_stays_unknown_and_is_omitted_from_json() {
    let payload = WebcastChatMessage {
        user: Some(user()),
        content: "hola".to_owned(),
        ..Default::default()
    }
    .encode_to_vec();

    let LiveEvent::Chat(chat) = decode_event(method::CHAT, &payload) else {
        panic!("expected chat")
    };
    assert_eq!(chat.user.is_subscriber, None);
    assert_eq!(chat.user.is_moderator, None);
    let json = serde_json::to_string(&chat.user).unwrap();
    assert!(!json.contains("is_subscriber"), "{json}");
    assert!(!json.contains("is_moderator"), "{json}");
}
