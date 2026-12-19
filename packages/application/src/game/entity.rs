use std::sync::LazyLock;

use cribbage_domain::prelude::{
    CutForDealOutcome, CutStarterOutcome, DealOutcome, DiscardOutcome, Game as DomainGame,
    GoOutcome, PlayOutcome, ScoreCribOutcome, ScoreDealerOutcome, ScorePoneOutcome,
};
use tellus::{
    ActorContext, Effect, EventSourced, Hosted, Incoming, PersistenceId, Unstashed, Untimed,
};

use crate::game::{GameCommand, GameError, GameEvent, GameId, GameState};

/// Identifies a cribbage game.
pub struct GameEntity {
    id: GameId,
    name: String,
}

impl GameEntity {
    /// Creates a game with the specified identifier.
    pub fn new(id: GameId) -> Self {
        let name = ganerate_game_name();
        Self { id, name }
    }

    /// Return the generated nick-name.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn persistence_id(&self) -> PersistenceId {
        PersistenceId::new("game", self.id.to_string())
            .expect("game id produces a valid persistence id")
    }

    fn handle_command(
        &self,
        state: &GameState,
        command: GameCommand,
    ) -> Result<Effect<Self>, GameError> {
        println!("GameEntity::handle_command {command:?}");
        let effect = match (command, state) {
            (
                GameCommand::CreateGame {
                    users,
                    deck,
                    reply_to,
                },
                GameState::PendingCreation,
            ) => {
                let id = self.id;
                Effect::persist(GameEvent::GameCreated { users, deck })
                    .then(move |_| reply_to.reply(Ok(id)))
            }

            (GameCommand::CutForDeal { user, reply_to }, GameState::Starting { game, users }) => {
                match users
                    .player(user)
                    .ok_or(GameError::UnknownUser(user))
                    .and_then(|player| game.validate_cut_for_deal(player).map_err(GameError::from))
                {
                    Ok(_) => Effect::persist(GameEvent::CutForDealMade { user })
                        .then(move |_| reply_to.reply(Ok(()))),
                    Err(error) => Effect::none().then(move |_| reply_to.reply(Err(error))),
                }
            }

            (GameCommand::DealHands { deck }, GameState::Dealing { game, .. }) => {
                match game.validate_deal(&deck) {
                    Ok(_) => Effect::persist(GameEvent::HandsDealt { deck }),
                    Err(_) => Effect::none(),
                }
            }

            (
                GameCommand::Discard {
                    user,
                    discard,
                    reply_to,
                },
                GameState::Discarding { game, users },
            ) => match users
                .player(user)
                .ok_or(GameError::UnknownUser(user))
                .and_then(|player| {
                    game.validate_discard(player, discard)
                        .map_err(GameError::from)
                }) {
                Ok(_) => Effect::persist(GameEvent::DiscardMade { user, discard })
                    .then(move |_| reply_to.reply(Ok(()))),
                Err(error) => Effect::none().then(move |_| reply_to.reply(Err(error))),
            },

            (GameCommand::CutStarter, GameState::Cutting { game, .. }) => {
                match game.validate_cut_starter() {
                    Ok(_) => Effect::persist(GameEvent::StarterCut),
                    Err(_) => Effect::none(),
                }
            }

            (
                GameCommand::PlayCard {
                    user,
                    card,
                    reply_to,
                },
                GameState::Playing { game, users },
            ) => match users
                .player(user)
                .ok_or(GameError::UnknownUser(user))
                .and_then(|player| game.validate_play(player, card).map_err(GameError::from))
            {
                Ok(_) => Effect::persist(GameEvent::CardPlayed { user, card })
                    .then(move |_| reply_to.reply(Ok(()))),
                Err(error) => Effect::none().then(move |_| reply_to.reply(Err(error))),
            },

            (GameCommand::Go { user, reply_to }, GameState::Playing { game, users }) => match users
                .player(user)
                .ok_or(GameError::UnknownUser(user))
                .and_then(|player| game.validate_go(player).map_err(GameError::from))
            {
                Ok(_) => Effect::persist(GameEvent::GoMade { user })
                    .then(move |_| reply_to.reply(Ok(()))),
                Err(error) => Effect::none().then(move |_| reply_to.reply(Err(error))),
            },

            (GameCommand::ScorePone, GameState::ScoringPone { .. }) => {
                Effect::persist(GameEvent::PoneScoreMade)
            }

            (GameCommand::ScoreDealer, GameState::ScoringDealer { .. }) => {
                Effect::persist(GameEvent::DealerScoreMade)
            }

            (GameCommand::ScoreCrib, GameState::ScoringCrib { .. }) => {
                Effect::persist(GameEvent::CribScoreMade)
            }

            (_, _) => Effect::none(),
        };

        Ok(effect)
    }

    fn try_apply(state: GameState, event: GameEvent) -> Result<GameState, GameError> {
        match (state, event) {
            (GameState::PendingCreation, GameEvent::GameCreated { users, deck }) => {
                let game = DomainGame::new(deck);
                Ok(GameState::Starting { game, users })
            }

            (GameState::Starting { game, users }, GameEvent::CutForDealMade { user }) => {
                let player = users.player(user).ok_or(GameError::UnknownUser(user))?;
                match game.cut_for_deal(player) {
                    Ok(CutForDealOutcome::Dealing(_, game)) => {
                        Ok(GameState::Dealing { game, users })
                    }
                    Ok(CutForDealOutcome::Starting(_, game)) => {
                        Ok(GameState::Starting { game, users })
                    }
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (GameState::Dealing { game, users }, GameEvent::HandsDealt { deck, .. }) => {
                match game.deal(deck) {
                    Ok(DealOutcome::Discarding(game)) => Ok(GameState::Discarding { game, users }),
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (GameState::Discarding { game, users }, GameEvent::DiscardMade { user, discard }) => {
                let player = users.player(user).ok_or(GameError::UnknownUser(user))?;
                match game.discard(player, discard) {
                    Ok(DiscardOutcome::Discarding(game)) => {
                        Ok(GameState::Discarding { game, users })
                    }
                    Ok(DiscardOutcome::Cutting(game)) => Ok(GameState::Cutting { game, users }),
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (GameState::Cutting { game, users }, GameEvent::StarterCut) => match game.cut_starter()
            {
                Ok(CutStarterOutcome::Playing(game)) => Ok(GameState::Playing { game, users }),
                Ok(CutStarterOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                Err(e) => Err(GameError::DomainError(e)),
            },

            (GameState::Playing { game, users }, GameEvent::CardPlayed { user, card }) => {
                let player = users.player(user).ok_or(GameError::UnknownUser(user))?;
                match game.play(player, card) {
                    Ok(PlayOutcome::Playing(game)) => Ok(GameState::Playing { game, users }),
                    Ok(PlayOutcome::Scoring(game)) => Ok(GameState::ScoringPone { game, users }),
                    Ok(PlayOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (GameState::Playing { game, users }, GameEvent::GoMade { user }) => {
                let player = users.player(user).ok_or(GameError::UnknownUser(user))?;
                match game.go(player) {
                    Ok(GoOutcome::Playing(game)) => Ok(GameState::Playing { game, users }),
                    Ok(GoOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (GameState::ScoringPone { game, users }, GameEvent::PoneScoreMade) => match game
                .score_pone()
            {
                Ok(ScorePoneOutcome::Scoring(game)) => Ok(GameState::ScoringDealer { game, users }),
                Ok(ScorePoneOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                Err(e) => Err(GameError::DomainError(e)),
            },

            (GameState::ScoringDealer { game, users }, GameEvent::DealerScoreMade) => match game
                .score_dealer()
            {
                Ok(ScoreDealerOutcome::Scoring(game)) => Ok(GameState::ScoringCrib { game, users }),
                Ok(ScoreDealerOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                Err(e) => Err(GameError::DomainError(e)),
            },

            (GameState::ScoringCrib { game, users }, GameEvent::CribScoreMade) => {
                match game.score_crib() {
                    Ok(ScoreCribOutcome::Dealing(game)) => Ok(GameState::Dealing { game, users }),
                    Ok(ScoreCribOutcome::Finished(game)) => Ok(GameState::Finished { game, users }),
                    Err(e) => Err(GameError::DomainError(e)),
                }
            }

            (state, event) => {
                tracing::error!(
                    state = ?state,
                    event = ?event,
                    "GameEntity::try_apply: unhandled state/event"
                );

                panic!(
                    "GameEntity::try_apply: unhandled state/event\n  state: {state:?}\n  event: {event:?}"
                );
            }
        }
    }
}

impl EventSourced for GameEntity {
    type Command = Hosted<GameCommand>;
    type Event = GameEvent;
    type Timers = Untimed;
    type Stash = Unstashed;
    type State = GameState;
    type Error = GameError;
    type Snapshot = GameState;

    fn persistence_id(&self) -> PersistenceId {
        self.persistence_id()
    }

    fn init(&self) -> Result<Self::State, Self::Error> {
        Ok(GameState::PendingCreation)
    }

    fn init_from_snapshot(&self, snapshot: Self::Snapshot) -> Result<Self::State, Self::Error> {
        Ok(snapshot)
    }

    fn handle(
        &self,
        _context: &ActorContext<Self::Command>,
        incoming: Incoming<Self::Command>,
        state: &Self::State,
    ) -> Result<Effect<Self>, Self::Error> {
        match incoming {
            Incoming::Message(Hosted::Message(command)) => self.handle_command(state, command),
            Incoming::Message(Hosted::Passivate) => Ok(Effect::stop()),
            Incoming::Terminated(_) => Ok(Effect::none()),
        }
    }

    fn apply(&self, state: Self::State, event: Self::Event) -> Self::State {
        match Self::try_apply(state, event.clone()) {
            Ok(state) => state,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    event = ?event,
                    "GameEntity::apply: failed to apply event"
                );
                panic!("GameEntity::apply: failed to apply event {event:?}");
            }
        }
    }
}

const ANIMALS_TXT: &str = include_str!("../../data/animals.txt");
static ANIMALS: LazyLock<Vec<&'static str>> = LazyLock::new(|| ANIMALS_TXT.lines().collect());

const ADJECTIVES_TXT: &str = include_str!("../../data/adjectives.txt");
static ADJECTIVES: LazyLock<Vec<&'static str>> = LazyLock::new(|| ADJECTIVES_TXT.lines().collect());

fn ganerate_game_name() -> String {
    format!(
        "{} {} {}",
        ADJECTIVES[fastrand::usize(..ADJECTIVES.len())],
        ADJECTIVES[fastrand::usize(..ADJECTIVES.len())],
        ANIMALS[fastrand::usize(..ANIMALS.len())]
    )
}

#[cfg(test)]
#[coverage(off)]
mod tests;
