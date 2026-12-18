use std::time::Duration;

use tellus::{
    ActorContext, ActorRef, ActorSystem, AskError, EventStore, Host, HostConfig, HostEnvelope,
    Persistence, ReplyTo, SnapshotStore,
};

use crate::{
    game::{DeckSource, GameCommand, GameEntity, GameError, GameId, Users},
    user::UserId,
};

#[derive(Clone)]
pub struct GameHost {
    host: ActorRef<HostEnvelope<GameId, GameCommand>>,
}

impl GameHost {
    fn new(host: ActorRef<HostEnvelope<GameId, GameCommand>>) -> Self {
        Self { host }
    }

    pub fn start<E, S>(persistence: Persistence<E, S>, config: HostConfig) -> Self
    where
        E: EventStore + Send + Sync + 'static,
        S: SnapshotStore + Send + Sync + 'static,
    {
        let system = ActorSystem::new(Host::new(
            config,
            move |key: &GameId, ctx: &ActorContext<_>| {
                ctx.spawn_event_sourced(GameEntity::new(*key), persistence.clone())
            },
        ));

        let host = system.root().clone();

        // Dropping the system stops no actor.
        drop(system);

        Self::new(host)
    }

    /// Creates a game for the specified users.
    pub async fn create(
        &self,
        users: Users,
        deck_source: impl DeckSource,
    ) -> Result<GameId, GameHostError> {
        let game_id = GameId::new();
        let deck = deck_source.new_deck();

        self.ask(game_id, |reply_to| GameCommand::CreateGame {
            users,
            deck,
            reply_to,
        })
        .await?;

        Ok(game_id)
    }

    pub async fn cut_for_deal(&self, game: GameId, user: UserId) -> Result<(), GameHostError> {
        self.ask(game, |reply_to| GameCommand::CutForDeal { user, reply_to })
            .await
    }

    // pub async fn deal_hands(
    //     &self,
    //     game: GameId,
    //     deck: cribbage_domain::prelude::Deck,
    // ) -> Result<(), GameHostError> {
    //     self.tell(game, GameCommand::DealHands { deck }).await
    // }

    pub async fn discard(
        &self,
        game: GameId,
        user: UserId,
        discard: cribbage_domain::prelude::Discard,
    ) -> Result<(), GameHostError> {
        self.ask(game, |reply_to| GameCommand::Discard {
            user,
            discard,
            reply_to,
        })
        .await
    }

    // pub async fn cut_starter(&self, game: GameId) -> Result<(), GameHostError> {
    //     self.tell(game, GameCommand::CutStarter).await
    // }

    pub async fn play_card(
        &self,
        game: GameId,
        user: UserId,
        card: cribbage_domain::prelude::Card,
    ) -> Result<(), GameHostError> {
        self.ask(game, |reply_to| GameCommand::PlayCard {
            user,
            card,
            reply_to,
        })
        .await
    }

    pub async fn go(&self, game: GameId, user: UserId) -> Result<(), GameHostError> {
        self.ask(game, |reply_to| GameCommand::Go { user, reply_to })
            .await
    }

    //     pub async fn score_pone(&self, game: GameId) -> Result<(), GameHostError> {
    //         self.tell(game, GameCommand::ScorePone).await
    //     }
    //
    //     pub async fn score_dealer(&self, game: GameId) -> Result<(), GameHostError> {
    //         self.tell(game, GameCommand::ScoreDealer).await
    //     }
    //
    //     pub async fn score_crib(&self, game: GameId) -> Result<(), GameHostError> {
    //         self.tell(game, GameCommand::ScoreCrib).await
    //     }

    //     async fn tell(&self, lobby: GameId, command: GameCommand) -> Result<(), GameError>k {
    //         self.host.tell(HostEnvelope {
    //             key: lobby,
    //             message: command,
    //         });
    //
    //         Ok(())
    //     }

    async fn ask<T>(
        &self,
        game_id: GameId,
        make_command: impl FnOnce(ReplyTo<Result<T, GameError>>) -> GameCommand,
    ) -> Result<T, GameHostError>
    where
        T: Send + 'static,
    {
        self.host
            .ask(Duration::from_secs(5), |reply_to| HostEnvelope {
                key: game_id,
                message: make_command(reply_to),
            })
            .await
            .map_err(GameHostError::Unavailable)?
            .map_err(GameHostError::Rejected)
    }
}

#[derive(Debug)]
pub enum GameHostError {
    Unavailable(AskError),
    Rejected(GameError),
}

#[cfg(test)]
#[coverage(off)]
mod tests;
