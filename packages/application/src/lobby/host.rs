use std::time::Duration;

use tellus::{
    ActorContext, ActorRef, ActorSystem, AskError, EventStore, Host, HostConfig, HostEnvelope,
    Persistence, ReplyTo, SnapshotStore,
};

use crate::{
    lobby::{LobbyCommand, LobbyEntity, LobbyError, LobbyId},
    user::UserId,
};

#[derive(Clone)]
pub struct LobbyHost {
    host: ActorRef<HostEnvelope<LobbyId, LobbyCommand>>,
}

impl LobbyHost {
    fn new(host: ActorRef<HostEnvelope<LobbyId, LobbyCommand>>) -> Self {
        Self { host }
    }

    pub fn start<E, S>(persistence: Persistence<E, S>, config: HostConfig) -> Self
    where
        E: EventStore + Send + Sync + 'static,
        S: SnapshotStore + Send + Sync + 'static,
    {
        let system = ActorSystem::new(Host::new(
            config,
            move |key: &LobbyId, ctx: &ActorContext<_>| {
                ctx.spawn_event_sourced(LobbyEntity::new(*key), persistence.clone())
            },
        ));

        let host = system.root().clone();

        // dropping the system stops no actor
        drop(system);

        Self::new(host)
    }

    pub async fn create(&self, host: UserId) -> Result<LobbyId, LobbyHostError> {
        let lobby_id = LobbyId::new();

        self.ask(lobby_id, |reply_to| LobbyCommand::Create { host, reply_to })
            .await?;

        Ok(lobby_id)
    }

    pub async fn join(&self, lobby_id: LobbyId, guest: UserId) -> Result<(), LobbyHostError> {
        self.ask(lobby_id, |reply_to| LobbyCommand::Join { guest, reply_to })
            .await
    }

    async fn ask<T>(
        &self,
        lobby_id: LobbyId,
        make_command: impl FnOnce(ReplyTo<Result<T, LobbyError>>) -> LobbyCommand,
    ) -> Result<T, LobbyHostError>
    where
        T: Send + 'static,
    {
        self.host
            .ask(Duration::from_secs(5), |reply_to| HostEnvelope {
                key: lobby_id,
                message: make_command(reply_to),
            })
            .await
            .map_err(LobbyHostError::Unavailable)?
            .map_err(LobbyHostError::Rejected)
    }
}

#[derive(Debug)]
pub enum LobbyHostError {
    Unavailable(AskError),
    Rejected(LobbyError),
}

#[cfg(test)]
#[coverage(off)]
mod tests;
