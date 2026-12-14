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
    /// Creates a lobby host using the Tellus host actor.
    pub fn new(host: ActorRef<HostEnvelope<LobbyId, LobbyCommand>>) -> Self {
        Self { host }
    }

    pub fn start<E, S>(persistence: Persistence<E, S>, config: HostConfig) -> Self
    where
        E: EventStore + Send + Sync + 'static,
        S: SnapshotStore + Send + Sync + 'static,
    {
        println!("start 1");
        let system = ActorSystem::new(Host::new(
            config,
            move |key: &LobbyId, ctx: &ActorContext<_>| {
                ctx.spawn_event_sourced(LobbyEntity::new(*key), persistence.clone())
            },
        ));

        println!("start 2");
        let host = system.root().clone();
        println!("start 3");

        // dropping the system stops no actor
        drop(system);
        println!("start 4");

        Self { host }
    }

    pub async fn create(&self, host: UserId) -> Result<LobbyId, LobbyHostError> {
        let lobby_id = LobbyId::new();

        // Option A: entity replies with () and we already know the id
        self.send(lobby_id, |reply_to| LobbyCommand::Create {
            host,
            reply_to, // ReplyTo<Result<(), LobbyError>>
        })
        .await?;
        Ok(lobby_id)

        // Option B: entity replies with the LobbyId
        // self.send(lobby_id, |reply_to| LobbyCommand::Create {
        //     host,
        //     reply_to, // ReplyTo<Result<LobbyId, LobbyError>>
        // })
        // .await
    }

    pub async fn join(&self, lobby: LobbyId, guest: UserId) -> Result<(), LobbyHostError> {
        self.send(lobby, |reply_to| LobbyCommand::Join {
            guest,
            reply_to, // ReplyTo<Result<(), LobbyError>>
        })
        .await
    }

    async fn send<T>(
        &self,
        lobby: LobbyId,
        make_command: impl FnOnce(ReplyTo<Result<T, LobbyError>>) -> LobbyCommand,
    ) -> Result<T, LobbyHostError>
    where
        T: Send + 'static,
    {
        self.host
            .ask(Duration::from_secs(5), |reply_to| HostEnvelope {
                key: lobby,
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
