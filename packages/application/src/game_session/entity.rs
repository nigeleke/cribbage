use std::collections::{HashMap, HashSet};

use cribbage_domain::constants::PLAYERS_PER_GAME;
use tellus::{Effect, EventSourced, Hosted, Incoming, PersistenceId, ReplyTo, Unstashed, Untimed};

use crate::{
    game::Users,
    game_session::{
        AckReply, GameSessionCommand, GameSessionError, GameSessionEvent, GameSessionId,
        GameSessionState, persisted::AcknowledgementType,
    },
    user::UserId,
};

pub struct GameSessionEntity {
    session_id: GameSessionId,
}

impl GameSessionEntity {
    pub fn new(session_id: GameSessionId) -> Self {
        Self { session_id }
    }

    fn handle_command(
        &self,
        state: &GameSessionState,
        command: GameSessionCommand,
    ) -> Result<Effect<Self>, GameSessionError> {
        let ack_reply = |acknowledged_by: Option<&HashSet<_>>, user_id| {
            let acknowledged_count = match acknowledged_by {
                Some(acks) if acks.contains(&user_id) => acks.len(),
                Some(acks) => acks.len() + 1,
                None => 1,
            };

            match acknowledged_count {
                PLAYERS_PER_GAME => AckReply::Acknowledged,
                _ => AckReply::Pending,
            }
        };

        let handle_ack = |ack_type,
                          users: &Users,
                          acks_for: &HashMap<_, _>,
                          user_id,
                          event,
                          reply_to: ReplyTo<_>| {
            match users.player(user_id) {
                Some(_) => {
                    let reply = ack_reply(acks_for.get(&ack_type), user_id);
                    Effect::persist(event).then(move |_| reply_to.reply(Ok(reply)))
                }
                None => {
                    let error = GameSessionError::UnknownUser(user_id);
                    Effect::none().then(move |_| reply_to.reply(Err(error)))
                }
            }
        };

        println!("GameSessionEntity::handle_command {command:?}");
        let effect = match (command, state) {
            (
                GameSessionCommand::Create {
                    users,
                    game_id,
                    reply_to,
                },
                GameSessionState::PendingCreation,
            ) => {
                let id = self.session_id;
                Effect::persist(GameSessionEvent::Created { users, game_id })
                    .then(move |_| reply_to.reply(Ok(id)))
            }

            (
                GameSessionCommand::AckCutForDeal { user_id, reply_to },
                GameSessionState::InProgress {
                    users, acks_for, ..
                },
            ) => handle_ack(
                AcknowledgementType::CutForDeal,
                users,
                acks_for,
                user_id,
                GameSessionEvent::CutForDealAcknowledged { user_id },
                reply_to,
            ),

            (
                GameSessionCommand::AckStarterCut { user_id, reply_to },
                GameSessionState::InProgress {
                    users, acks_for, ..
                },
            ) => handle_ack(
                AcknowledgementType::StarterCut,
                users,
                acks_for,
                user_id,
                GameSessionEvent::StarterCutAcknowledged { user_id },
                reply_to,
            ),

            (
                GameSessionCommand::AckPoneScore { user_id, reply_to },
                GameSessionState::InProgress {
                    users, acks_for, ..
                },
            ) => handle_ack(
                AcknowledgementType::PoneScore,
                users,
                acks_for,
                user_id,
                GameSessionEvent::PoneScoreAcknowledged { user_id },
                reply_to,
            ),

            (
                GameSessionCommand::AckDealerScore { user_id, reply_to },
                GameSessionState::InProgress {
                    users, acks_for, ..
                },
            ) => handle_ack(
                AcknowledgementType::DealerScore,
                users,
                acks_for,
                user_id,
                GameSessionEvent::DealerScoreAcknowledged { user_id },
                reply_to,
            ),

            (
                GameSessionCommand::AckCribScore { user_id, reply_to },
                GameSessionState::InProgress {
                    users, acks_for, ..
                },
            ) => handle_ack(
                AcknowledgementType::CribScore,
                users,
                acks_for,
                user_id,
                GameSessionEvent::CribScoreAcknowledged { user_id },
                reply_to,
            ),

            (_, _) => Effect::none(),
        };

        Ok(effect)
    }

    fn try_apply(
        state: GameSessionState,
        event: GameSessionEvent,
    ) -> Result<GameSessionState, GameSessionError> {
        let apply_ack =
            |game_id, users, mut acks_for: HashMap<_, HashSet<_>>, ack_type, user_id| {
                let _ = acks_for.entry(ack_type).or_default().insert(user_id);
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                }
            };

        match (state, event) {
            (GameSessionState::PendingCreation, GameSessionEvent::Created { users, game_id }) => {
                Ok(GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for: Default::default(),
                })
            }

            (
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                },
                GameSessionEvent::CutForDealAcknowledged { user_id },
            ) => Ok(apply_ack(
                game_id,
                users,
                acks_for,
                AcknowledgementType::CutForDeal,
                user_id,
            )),

            (
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                },
                GameSessionEvent::StarterCutAcknowledged { user_id },
            ) => Ok(apply_ack(
                game_id,
                users,
                acks_for,
                AcknowledgementType::StarterCut,
                user_id,
            )),

            (
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                },
                GameSessionEvent::PoneScoreAcknowledged { user_id },
            ) => Ok(apply_ack(
                game_id,
                users,
                acks_for,
                AcknowledgementType::PoneScore,
                user_id,
            )),

            (
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                },
                GameSessionEvent::DealerScoreAcknowledged { user_id },
            ) => Ok(apply_ack(
                game_id,
                users,
                acks_for,
                AcknowledgementType::DealerScore,
                user_id,
            )),

            (
                GameSessionState::InProgress {
                    game_id,
                    users,
                    acks_for,
                },
                GameSessionEvent::CribScoreAcknowledged { user_id },
            ) => Ok(apply_ack(
                game_id,
                users,
                acks_for,
                AcknowledgementType::CribScore,
                user_id,
            )),

            (state, event) => {
                tracing::error!(
                    state = ?state,
                    event = ?event,
                    "GameSessionEntity::try_apply: unhandled state/event"
                );

                panic!(
                    "GameSessionEntity::try_apply: unhandled state/event\n  state: {state:?}\n  event: {event:?}"
                );
            }
        }
    }
}

impl EventSourced for GameSessionEntity {
    type Command = Hosted<GameSessionCommand>;
    type Event = GameSessionEvent;
    type Timers = Untimed;
    type Stash = Unstashed;
    type State = GameSessionState;
    type Error = GameSessionError;
    type Snapshot = GameSessionState;

    fn persistence_id(&self) -> PersistenceId {
        PersistenceId::new("game-session", self.session_id.to_string())
            .expect("game-session id produces a valid persistence id")
    }

    fn init(&self) -> Result<Self::State, Self::Error> {
        Ok(GameSessionState::default())
    }

    fn init_from_snapshot(&self, snapshot: Self::Snapshot) -> Result<Self::State, Self::Error> {
        Ok(snapshot)
    }

    fn handle(
        &self,
        _context: &tellus::ActorContext<Self::Command, Self::Timers, Self::Stash>,
        incoming: tellus::Incoming<Self::Command>,
        state: &Self::State,
    ) -> Result<tellus::Effect<Self>, Self::Error> {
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
                    "GameSessionEntity::apply: failed to apply event"
                );
                panic!("GameSessionEntity::apply: failed to apply event {event:?}");
            }
        }
    }
}

#[cfg(test)]
#[coverage(off)]
mod tests;
