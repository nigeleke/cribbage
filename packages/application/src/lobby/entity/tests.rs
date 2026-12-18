use std::assert_matches;

use tellus::Actor;

use crate::{test_support::EntityFixture, user::UserId};

use super::*;

#[test]
fn host_enters_lobby() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();

    EntityFixture::new(lobby)
        .when_ask_hosted(|reply_to| LobbyCommand::Create { host, reply_to })
        .then_reply(|actual| assert_matches!(&actual, &Ok(actual_id) if actual_id == &id))
        .then_state(|actual| {
            assert_matches!(
                actual,
                LobbyState::WaitingForGuest { host: actual_host, .. }
                    if actual_host == &host,
                "expected WaitingForGuest with the specified host, got {actual:?}");
        });
}

#[test]
fn guest_enters_lobby() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();
    let guest = UserId::new();

    EntityFixture::new(lobby)
        .given_event(LobbyEvent::LobbyCreated { host })
        .when_ask_hosted(|reply_to| LobbyCommand::Join { guest, reply_to })
        .then_reply(|actual| assert_matches!(actual, Ok(())))
        .then_state(|actual| {
            assert_matches!(
                actual,
                LobbyState::Paired {
                    host: actual_host,
                    guest: actual_guest,
                    ..
                } if actual_host == &host && actual_guest == &guest,
                "expected Paired with the specified host and guest, got {actual:?}"
            );
        });
}

#[test]
fn host_cannot_enter_lobby_twice() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();

    EntityFixture::new(lobby)
        .given_event(LobbyEvent::LobbyCreated { host })
        .when_ask_hosted(|reply_to| LobbyCommand::Create { host, reply_to })
        .then_reply(|actual| assert_matches!(actual, Err(LobbyError::LobbyExists)))
        .then_ok_without_events();
}

#[test]
fn host_cannot_join_their_lobby() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();

    EntityFixture::new(lobby)
        .given_event(LobbyEvent::LobbyCreated { host })
        .when_ask_hosted(|reply_to| LobbyCommand::Join {
            guest: host,
            reply_to,
        })
        .then_reply(|actual| assert_matches!(actual, Err(LobbyError::HostAlreadyJoined)))
        .then_ok_without_events();
}

#[test]
fn guest_cannot_join_lobby_twice() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();
    let guest = UserId::new();

    EntityFixture::new(lobby)
        .given([
            LobbyEvent::LobbyCreated { host },
            LobbyEvent::GuestJoined { guest },
        ])
        .when_ask_hosted(|reply_to| LobbyCommand::Join { guest, reply_to })
        .then_reply(|actual| assert_matches!(actual, Err(LobbyError::LobbyFull)))
        .then_ok_without_events();
}

#[test]
fn another_guest_cannot_join_lobby() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let host = UserId::new();
    let guest0 = UserId::new();
    let guest1 = UserId::new();

    EntityFixture::new(lobby)
        .given([
            LobbyEvent::LobbyCreated { host },
            LobbyEvent::GuestJoined { guest: guest0 },
        ])
        .when_ask_hosted(|reply_to| LobbyCommand::Join {
            guest: guest1,
            reply_to,
        })
        .then_reply(|actual| assert_matches!(actual, Err(LobbyError::LobbyFull)))
        .then_ok_without_events();
}

#[test]
fn guest_cannot_join_empty_lobby() {
    let id = LobbyId::new();
    let lobby = LobbyEntity::new(id);
    let guest = UserId::new();

    EntityFixture::new(lobby)
        .when_ask_hosted(|reply_to| LobbyCommand::Join { guest, reply_to })
        .then_reply(|actual| assert_matches!(actual, Err(LobbyError::LobbyEmpty)))
        .then_ok_without_events();
}
