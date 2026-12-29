use std::time::Duration;

use tellus::{
    ActorContext, ActorRef, ActorSystem, AskError, EventStore, Host, HostConfig, HostEnvelope,
    Persistence, ReplyTo, SnapshotStore,
};

use crate::{
    game::{GameHost, GameId, Users},
    game_session::{
        AckReply, GameSessionCommand, GameSessionEntity, GameSessionError, GameSessionId,
    },
    user::UserId,
};

pub struct GameSessionHost {
    host: ActorRef<HostEnvelope<GameSessionId, GameSessionCommand>>,
    game_host: GameHost,
}

impl GameSessionHost {
    pub fn start<E, S>(
        persistence: Persistence<E, S>,
        config: HostConfig,
        game_host: GameHost,
    ) -> Self
    where
        E: EventStore,
        S: SnapshotStore,
    {
        let system = ActorSystem::new(Host::new(
            config,
            move |key: &GameSessionId, ctx: &ActorContext<_>| {
                ctx.spawn_event_sourced(GameSessionEntity::new(*key), persistence.clone())
            },
        ));

        let host = system.root().clone();
        drop(system);

        Self { host, game_host }
    }

    pub async fn create(
        &self,
        game_id: GameId,
        users: Users,
    ) -> Result<GameSessionId, GameSessionHostError> {
        let session_id = GameSessionId::new();

        self.ask(session_id, |reply_to| GameSessionCommand::Create {
            game_id,
            users,
            reply_to,
        })
        .await?;

        Ok(session_id)
    }

    pub async fn ack_cut_for_deal(
        &self,
        session_id: GameSessionId,
        user_id: UserId,
    ) -> Result<AckReply, GameSessionHostError> {
        self.ask(session_id, |reply_to| GameSessionCommand::AckCutForDeal {
            user_id,
            reply_to,
        })
        .await
    }

    pub async fn ack_starter_cut(
        &self,
        session_id: GameSessionId,
        user_id: UserId,
    ) -> Result<AckReply, GameSessionHostError> {
        self.ask(session_id, |reply_to| GameSessionCommand::AckStarterCut {
            user_id,
            reply_to,
        })
        .await
    }

    pub async fn ack_pone_score(
        &self,
        session_id: GameSessionId,
        user_id: UserId,
    ) -> Result<AckReply, GameSessionHostError> {
        self.ask(session_id, |reply_to| GameSessionCommand::AckPoneScore {
            user_id,
            reply_to,
        })
        .await
    }

    pub async fn ack_dealer_score(
        &self,
        session_id: GameSessionId,
        user_id: UserId,
    ) -> Result<AckReply, GameSessionHostError> {
        self.ask(session_id, |reply_to| GameSessionCommand::AckDealerScore {
            user_id,
            reply_to,
        })
        .await
    }

    pub async fn ack_crib_score(
        &self,
        session_id: GameSessionId,
        user_id: UserId,
    ) -> Result<AckReply, GameSessionHostError> {
        self.ask(session_id, |reply_to| GameSessionCommand::AckCribScore {
            user_id,
            reply_to,
        })
        .await
    }

    async fn ask<T>(
        &self,
        session_id: GameSessionId,
        make_command: impl FnOnce(ReplyTo<Result<T, GameSessionError>>) -> GameSessionCommand,
    ) -> Result<T, GameSessionHostError>
    where
        T: Send + 'static,
    {
        self.host
            .ask(Duration::from_secs(5), |reply_to| HostEnvelope {
                key: session_id,
                message: make_command(reply_to),
            })
            .await
            .map_err(GameSessionHostError::Unavailable)?
            .map_err(GameSessionHostError::Rejected)
    }
}

#[derive(Debug)]
pub enum GameSessionHostError {
    Unavailable(AskError),
    Rejected(GameSessionError),
}

#[cfg(test)]
#[coverage(off)]
mod tests;
