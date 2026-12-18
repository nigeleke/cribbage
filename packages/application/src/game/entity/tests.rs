use std::{assert_matches, collections::HashSet};

use cribbage_domain::prelude::{HasHands, HasPlayState, HasRoles, Player};

use crate::{
    game::Users,
    test_support::{GameScenario, ShuffledDeckSource},
    user::UserId,
};

use super::*;

#[test]
fn game_is_created() {
    use crate::game::DeckSource;

    let scenario = GameScenario::default();
    let users = Users::new(UserId::new(), UserId::new());
    let deck = ShuffledDeckSource::new().new_deck();

    scenario
        .to_fixture()
        .when_ask_hosted(|reply_to| GameCommand::CreateGame {
            users,
            deck,
            reply_to,
        })
        .then_state(|actual| assert_matches!(actual, GameState::Starting { .. }));
}

#[test]
fn user1_cuts_for_deal() {
    let scenario = GameScenario::default().given_starting();
    let users = scenario.users();
    let host = users.user(Player::Player0);

    scenario
        .to_fixture()
        .when_ask_hosted(|reply_to| GameCommand::CutForDeal {
            user: host,
            reply_to,
        })
        .then_state(|actual| assert_matches!(actual, GameState::Starting { .. }));
}

#[test]
fn user_cuts_for_deal_twice() {
    let scenario = GameScenario::default().given_starting();
    let users = scenario.users();
    let host = users.user(Player::Player0);

    scenario
        .to_fixture()
        .given_event(GameEvent::CutForDealMade { user: host })
        .when_ask_hosted(|reply_to| GameCommand::CutForDeal {
            user: host,
            reply_to,
        })
        .then_reply(|actual| assert_matches!(actual, Err(GameError::DomainError(_))))
        .then_ok_without_events();
}

#[test]
fn user2_cuts_for_deal() {
    let scenario = GameScenario::default().given_starting();
    let users = scenario.users();
    let host = users.user(Player::Player0);
    let guest = users.user(Player::Player1);

    scenario
        .to_fixture()
        .given_event(GameEvent::CutForDealMade { user: host })
        .when_ask_hosted(|reply_to| GameCommand::CutForDeal {
            user: guest,
            reply_to,
        })
        .then_state(|actual| {
            assert_matches!(
                actual,
                GameState::Dealing { .. } | GameState::Starting { .. }
            )
        });
}

#[test]
fn hands_dealt_after_cut_made() {
    use crate::game::DeckSource;

    let scenario = GameScenario::default().given_dealing();
    let deck = ShuffledDeckSource::new().new_deck();

    scenario
        .to_fixture::<()>()
        .when_tell_hosted(GameCommand::DealHands { deck })
        .then_state(|actual| assert_matches!(actual, GameState::Discarding { .. }));
}

#[test]
fn user1_discards_to_crib() {
    let scenario = GameScenario::default().given_discarding();
    let users = scenario.users();
    let user = users.user(Player::Player0);
    let hand = scenario.hand(Player::Player0).to_vec();
    let discard = [hand[0], hand[1]];

    scenario
        .to_fixture()
        .when_ask_hosted(|reply_to| GameCommand::Discard {
            user,
            discard,
            reply_to,
        })
        .then_state(|actual| assert_matches!(actual, GameState::Discarding { .. }));
}

#[test]
fn user_discards_to_crib_twice() {
    let scenario = GameScenario::default().given_discarding();
    let users = scenario.users();
    let user = users.user(Player::Player0);
    let hand = scenario.hand(Player::Player0).to_vec();
    let discard = [hand[0], hand[1]];

    scenario
        .to_fixture()
        .given_event(GameEvent::DiscardMade { user, discard })
        .when_ask_hosted(|reply_to| GameCommand::Discard {
            user,
            discard,
            reply_to,
        })
        .then_reply(|actual| assert_matches!(actual, Err(GameError::DomainError(_))))
        .then_ok_without_events();
}

#[test]
fn user2_discards_to_crib() {
    let scenario = GameScenario::default().given_discarding();
    let users = scenario.users();

    let user0 = users.user(Player::Player0);
    let hand0 = scenario.hand(Player::Player0).to_vec();
    let discard0 = [hand0[0], hand0[1]];

    let user1 = users.user(Player::Player1);
    let hand1 = scenario.hand(Player::Player1).to_vec();
    let discard1 = [hand1[0], hand1[1]];

    scenario
        .to_fixture()
        .given_event(GameEvent::DiscardMade {
            user: user0,
            discard: discard0,
        })
        .when_ask_hosted(|reply_to| GameCommand::Discard {
            user: user1,
            discard: discard1,
            reply_to,
        })
        .then_state(|actual| assert_matches!(actual, GameState::Cutting { .. }));
}

#[test]
fn starter_card_is_cut() {
    let scenario = GameScenario::default().given_cutting();

    scenario
        .to_fixture::<()>()
        .when_tell_hosted(GameCommand::CutStarter)
        .then_state(|actual| assert_matches!(actual, GameState::Playing { .. }));
}

#[test]
fn user_plays_card() {
    let scenario = GameScenario::default().given_playing();
    let player = scenario.pone();
    let user = scenario.users().user(player);
    let hand = scenario.hand(player).to_vec();
    let card = hand[0];

    scenario
        .to_fixture()
        .when_ask_hosted(|reply_to| GameCommand::PlayCard {
            user,
            card,
            reply_to,
        })
        .then_state(|actual| assert_matches!(actual, GameState::Playing { .. }));
}

#[test]
fn user_go() {
    let scenario = GameScenario::default().given_go();
    let player = scenario.next_to_play();
    let user = scenario.users().user(player);

    scenario
        .to_fixture()
        .when_ask_hosted(|reply_to| GameCommand::Go { user, reply_to })
        .then_state(|actual| assert_matches!(actual, GameState::Playing { .. }));
}

#[test]
fn pone_is_scored() {
    let scenario = GameScenario::default().given_scoring_pone();

    scenario
        .to_fixture::<()>()
        .when_tell_hosted(GameCommand::ScorePone)
        .then_state(|actual| assert_matches!(actual, GameState::ScoringDealer { .. }));
}

#[test]
fn dealer_is_scored() {
    let scenario = GameScenario::default().given_scoring_dealer();

    scenario
        .to_fixture::<()>()
        .when_tell_hosted(GameCommand::ScoreDealer)
        .then_state(|actual| assert_matches!(actual, GameState::ScoringCrib { .. }));
}

#[test]
fn crib_is_scored() {
    let scenario = GameScenario::default().given_scoring_crib();

    scenario
        .to_fixture::<()>()
        .when_tell_hosted(GameCommand::ScoreCrib)
        .then_state(|actual| assert_matches!(actual, GameState::Dealing { .. }));
}

#[test]
fn game_is_won() {
    use strum::IntoEnumIterator;

    #[derive(Debug, PartialEq, Eq, Hash, strum::EnumIter)]
    enum ExpectedCommandTypes {
        CutStarter,
        Play,
        Go,
        ScorePone,
        ScoreDealer,
        ScoreCrib,
    }

    let mut expected_commands = ExpectedCommandTypes::iter().collect::<HashSet<_>>();

    let mut do_game = || {
        let (scenario, winning_command) = GameScenario::default().given_finished();

        let command_type = match winning_command {
            GameCommand::CutStarter => ExpectedCommandTypes::CutStarter,
            GameCommand::PlayCard { .. } => ExpectedCommandTypes::Play,
            GameCommand::Go { .. } => ExpectedCommandTypes::Go,
            GameCommand::ScorePone => ExpectedCommandTypes::ScorePone,
            GameCommand::ScoreDealer => ExpectedCommandTypes::ScoreDealer,
            GameCommand::ScoreCrib => ExpectedCommandTypes::ScoreCrib,
            other => panic!("unexpected 'winning' command {other:?}"),
        };

        expected_commands.remove(&command_type);

        let events = scenario.events();
        let events = &events[..events.len().saturating_sub(1)];

        let fixture = scenario.to_fixture_init::<()>().given(events);
        assert!(!matches!(fixture.state(), GameState::Finished { .. }));

        fixture
            .when_tell_hosted(winning_command)
            .then_state(|actual| assert_matches!(actual, GameState::Finished { .. }));

        expected_commands.is_empty()
    };

    assert!(
        (0..10000).any(|_| do_game()),
        "failed to test all finishing scenarios"
    );
}
