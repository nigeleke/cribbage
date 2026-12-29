use std::assert_matches;

use cribbage_domain::prelude::Player;
use tellus::ReplyTo;

use crate::{
    game::{GameId, Users},
    game_session::{AckReply, GameSessionEvent},
    test_support::EntityFixture,
    user::UserId,
};

use super::*;

#[test]
fn create_session() {
    let session_id = GameSessionId::new();
    let users = Users::new(UserId::new(), UserId::new());
    let game_id = GameId::new();

    EntityFixture::new(GameSessionEntity::new(session_id))
        .when_ask_hosted(|reply_to| GameSessionCommand::Create {
            users,
            game_id,
            reply_to,
        })
        .then_reply(|actual| assert_matches!(actual, session_id if actual == session_id))
        .then_state(|actual| assert_eq!(actual.game_id(), Some(game_id)));
}

#[test]
fn acks_cut_for_deal() {
    let make_given = |user_id| GameSessionEvent::CutForDealAcked { user_id };
    let make_command = |reply_to, user_id| GameSessionCommand::AckCutForDeal { user_id, reply_to };
    let is_acked = |actual: &GameSessionState| actual.cut_for_deal_is_acked();
    test_ack(&make_given, &make_command, &is_acked);
}

#[test]
fn acks_starter_cut() {
    let make_given = |user_id| GameSessionEvent::StarterCutAcked { user_id };
    let make_command = |reply_to, user_id| GameSessionCommand::AckStarterCut { user_id, reply_to };
    let is_acked = |actual: &GameSessionState| actual.starter_cut_is_acked();
    test_ack(&make_given, &make_command, &is_acked);
}

#[test]
fn acks_pone_score() {
    let make_given = |user_id| GameSessionEvent::PoneScoreAcked { user_id };
    let make_command = |reply_to, user_id| GameSessionCommand::AckPoneScore { user_id, reply_to };
    let is_acked = |actual: &GameSessionState| actual.pone_score_is_acked();
    test_ack(&make_given, &make_command, &is_acked);
}

#[test]
fn acks_dealer_score() {
    let make_given = |user_id| GameSessionEvent::DealerScoreAcked { user_id };
    let make_command = |reply_to, user_id| GameSessionCommand::AckDealerScore { user_id, reply_to };
    let is_acked = |actual: &GameSessionState| actual.dealer_score_is_acked();
    test_ack(&make_given, &make_command, &is_acked);
}

#[test]
fn acks_crib_score() {
    let make_given = |user_id| GameSessionEvent::CribScoreAcked { user_id };
    let make_command = |reply_to, user_id| GameSessionCommand::AckCribScore { user_id, reply_to };
    let is_acked = |actual: &GameSessionState| actual.crib_score_is_acked();
    test_ack(&make_given, &make_command, &is_acked);
}

fn test_ack(
    make_given: &impl Fn(UserId) -> GameSessionEvent,
    make_command: &impl Fn(ReplyTo<Result<AckReply, GameSessionError>>, UserId) -> GameSessionCommand,
    is_acked: &impl Fn(&GameSessionState) -> bool,
) {
    first_user_acks(make_command, |actual| assert!(!is_acked(actual)));
    second_user_acks(make_given, make_command, |actual| assert!(is_acked(actual)));
    invalid_user_rejected(make_command);
}

fn first_user_acks(
    make_command: &impl Fn(ReplyTo<Result<AckReply, GameSessionError>>, UserId) -> GameSessionCommand,
    assert_state: impl Fn(&GameSessionState),
) {
    let session_id = GameSessionId::new();
    let game_id = GameId::new();
    let users = Users::new(UserId::new(), UserId::new());
    let user_id = users.user(Player::Player0);

    EntityFixture::new(GameSessionEntity::new(session_id))
        .given_event(GameSessionEvent::Created { users, game_id })
        .when_ask_hosted(|reply_to| make_command(reply_to, user_id))
        .then_reply(|actual| assert_matches!(actual, Ok(reply) if reply == &AckReply::Pending))
        .then_state(assert_state);
}

fn second_user_acks(
    make_given: &impl Fn(UserId) -> GameSessionEvent,
    make_command: &impl Fn(ReplyTo<Result<AckReply, GameSessionError>>, UserId) -> GameSessionCommand,
    assert_state: impl Fn(&GameSessionState),
) {
    let session_id = GameSessionId::new();
    let game_id = GameId::new();
    let users = Users::new(UserId::new(), UserId::new());
    let user_id0 = users.user(Player::Player0);
    let user_id1 = users.user(Player::Player1);

    EntityFixture::new(GameSessionEntity::new(session_id))
        .given([
            GameSessionEvent::Created { users, game_id },
            make_given(user_id0),
        ])
        .when_ask_hosted(|reply_to| make_command(reply_to, user_id1))
        .then_reply(|actual| assert_matches!(actual, Ok(reply) if reply == &AckReply::Acked))
        .then_state(assert_state);
}

fn invalid_user_rejected(
    make_command: &impl Fn(ReplyTo<Result<AckReply, GameSessionError>>, UserId) -> GameSessionCommand,
) {
    let session_id = GameSessionId::new();
    let game_id = GameId::new();
    let users = Users::new(UserId::new(), UserId::new());

    EntityFixture::new(GameSessionEntity::new(session_id))
        .given_event(GameSessionEvent::Created { users, game_id })
        .when_ask_hosted(|reply_to| make_command(reply_to, UserId::new()))
        .then_reply(|actual| assert_matches!(actual, Err(GameSessionError::UnknownUser(_))))
        .then_ok_without_events();
}
