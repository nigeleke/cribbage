use cribbage_macros::IdV7;
use serde::{Deserialize, Serialize};
use tellus::ReplyTo;
use thiserror::Error;

use crate::{
    game::{GameId, Users},
    user::UserId,
};

/// Unique identity for a Game entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash, IdV7)]
pub struct GameSessionId(uuid::Uuid);

#[derive(Debug)]
pub enum GameSessionCommand {
    /// Create the session.
    Create {
        /// The users participating in the game.
        users: Users,

        /// The id of the GameEntity that this session is managing.
        game_id: GameId,

        /// Confirms the session is created.
        reply_to: ReplyTo<Result<GameSessionId, GameSessionError>>,
    },

    /// The 'acknowledgement' following CutForDeal
    AckCutForDeal {
        /// The user making the acknowledgement.
        user_id: UserId,

        /// Confirms the ack.
        reply_to: ReplyTo<Result<AckReply, GameSessionError>>,
    },

    /// The 'acknowledgement' following CutStarter
    AckStarterCut {
        /// The user making the acknowledgement.
        user_id: UserId,

        /// Confirms the ack.
        reply_to: ReplyTo<Result<AckReply, GameSessionError>>,
    },

    /// The 'acknowledgement' following ScorePone
    AckPoneScore {
        /// The user making the acknowledgement.
        user_id: UserId,

        /// Confirms the ack.
        reply_to: ReplyTo<Result<AckReply, GameSessionError>>,
    },

    /// The 'acknowledgement' following ScoreDealer
    AckDealerScore {
        /// The user making the acknowledgement.
        user_id: UserId,

        /// Confirms the ack.
        reply_to: ReplyTo<Result<AckReply, GameSessionError>>,
    },

    /// The 'acknowledgement' following ScoreScrib
    AckCribScore {
        /// The user making the acknowledgement.
        user_id: UserId,

        /// Confirms the ack.
        reply_to: ReplyTo<Result<AckReply, GameSessionError>>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum AckReply {
    Pending,
    Acknowledged,
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum GameSessionError {
    /// The user is not participating in the game.
    #[error("game-session-error.unknown-user")]
    UnknownUser(UserId),
}
