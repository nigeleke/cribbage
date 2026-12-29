use std::{sync::LazyLock, time::Duration};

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
    pub fn start<E, S>(persistence: Persistence<E, S>, config: HostConfig) -> Self
    where
        E: EventStore,
        S: SnapshotStore,
    {
        let system = ActorSystem::new(Host::new(
            config,
            move |key: &GameId, ctx: &ActorContext<_>| {
                let name = generate_game_name();
                ctx.spawn_event_sourced(GameEntity::new(*key, &name), persistence.clone())
            },
        ));

        let host = system.root().clone();

        // dropping the system stops no actor
        drop(system);

        Self { host }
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

const ANIMALS_TXT: &str = include_str!("../../data/animals.txt");
static ANIMALS: LazyLock<Vec<&'static str>> = LazyLock::new(|| ANIMALS_TXT.lines().collect());

const ADJECTIVES_TXT: &str = include_str!("../../data/adjectives.txt");
static ADJECTIVES: LazyLock<Vec<&'static str>> = LazyLock::new(|| ADJECTIVES_TXT.lines().collect());

fn generate_game_name() -> String {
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
