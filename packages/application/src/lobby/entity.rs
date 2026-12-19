use tellus::{
    ActorContext, Effect, EventSourced, Hosted, Incoming, PersistenceId, Unstashed, Untimed,
};

use crate::{
    game::GameId,
    lobby::{LobbyCommand, LobbyError, LobbyEvent, LobbyId, LobbyState},
};

/// Identifies a lobby.
pub struct LobbyEntity {
    id: LobbyId,
}

impl LobbyEntity {
    /// Creates a lobby with the specified identifier.
    pub fn new(id: LobbyId) -> Self {
        Self { id }
    }

    pub(crate) fn persistence_id(&self) -> PersistenceId {
        PersistenceId::new("lobby", self.id.to_string()).expect("valid persistence id required")
    }

    fn handle_command(
        &self,
        state: &LobbyState,
        command: LobbyCommand,
    ) -> Result<Effect<Self>, LobbyError> {
        let effect = match (command, state) {
            (LobbyCommand::Create { host, reply_to }, LobbyState::Unpaired) => {
                let id = self.id;
                Effect::persist(LobbyEvent::LobbyCreated { host })
                    .then(move |_| reply_to.reply(Ok(id)))
            }

            (LobbyCommand::Create { reply_to, .. }, _) => {
                Effect::none().then(|_| reply_to.reply(Err(LobbyError::LobbyExists)))
            }

            (LobbyCommand::Join { reply_to, .. }, LobbyState::Unpaired) => {
                Effect::none().then(|_| reply_to.reply(Err(LobbyError::LobbyEmpty)))
            }

            (LobbyCommand::Join { guest, reply_to }, LobbyState::WaitingForGuest { host, .. }) => {
                if guest == *host {
                    Effect::none().then(|_| reply_to.reply(Err(LobbyError::HostAlreadyJoined)))
                } else {
                    Effect::persist(LobbyEvent::GuestJoined { guest })
                        .then(move |_| reply_to.reply(Ok(())))
                }
            }

            (LobbyCommand::Join { reply_to, .. }, LobbyState::Paired { .. }) => {
                Effect::none().then(|_| reply_to.reply(Err(LobbyError::LobbyFull)))
            }
        };

        Ok(effect)
    }

    fn try_apply(state: LobbyState, event: LobbyEvent) -> Result<LobbyState, LobbyError> {
        match (state, event) {
            (LobbyState::Unpaired, LobbyEvent::LobbyCreated { host }) => {
                Ok(LobbyState::WaitingForGuest { host })
            }

            (LobbyState::WaitingForGuest { host }, LobbyEvent::GuestJoined { guest })
                if host != guest =>
            {
                let game = GameId::new();
                Ok(LobbyState::Paired { host, guest, game })
            }

            (LobbyState::WaitingForGuest { host }, LobbyEvent::GuestJoined { guest })
                if host == guest =>
            {
                Ok(LobbyState::WaitingForGuest { host })
            }

            (state, event) => {
                tracing::error!(
                    state = ?state,
                    event = ?event,
                    "LobbyEntity::try_apply: unhandled state/event"
                );

                panic!(
                    "LobbyEntity::try_apply unhandled state/event\n  state: {state:?}\n  {event:?}"
                );
            }
        }
    }
}

impl EventSourced for LobbyEntity {
    type Command = Hosted<LobbyCommand>;
    type Event = LobbyEvent;
    type Timers = Untimed;
    type Stash = Unstashed;
    type State = LobbyState;
    type Error = LobbyError;
    type Snapshot = LobbyState;

    fn persistence_id(&self) -> PersistenceId {
        self.persistence_id()
    }

    fn init(&self) -> Result<Self::State, LobbyError> {
        Ok(LobbyState::Unpaired)
    }

    fn init_from_snapshot(&self, snapshot: Self::Snapshot) -> Result<Self::State, Self::Error> {
        Ok(snapshot)
    }

    fn handle(
        &self,
        _context: &ActorContext<Self::Command>,
        incoming: Incoming<Self::Command>,
        state: &LobbyState,
    ) -> Result<Effect<Self>, LobbyError> {
        match incoming {
            Incoming::Message(Hosted::Message(command)) => self.handle_command(state, command),
            Incoming::Message(Hosted::Passivate) => Ok(Effect::stop()),
            Incoming::Terminated(_) => Ok(Effect::none()),
        }
    }

    fn apply(&self, state: LobbyState, event: LobbyEvent) -> LobbyState {
        match Self::try_apply(state, event.clone()) {
            Ok(state) => state,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    event = ?event,
                    "LobbyEntity::apply: failed to apply event"
                );
                panic!("LobbyEntity::apply: failed to apply event {event:?}");
            }
        }
    }
}

#[cfg(test)]
#[coverage(off)]
mod tests;
