use std::collections::{HashMap, HashSet};

use cribbage_domain::prelude::Player;
use serde::{Deserialize, Serialize};
use tellus::{SchemaVersion, Versioned};

use crate::{
    game::{GameId, Users},
    user::UserId,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameSessionEvent {
    Created { users: Users, game_id: GameId },
    CutForDealAcked { user_id: UserId },
    StarterCutAcked { user_id: UserId },
    PoneScoreAcked { user_id: UserId },
    DealerScoreAcked { user_id: UserId },
    CribScoreAcked { user_id: UserId },
}

impl Versioned for GameSessionEvent {
    /// The identifier of the game-session-event schema.
    const MANIFEST: &'static str = "cribbage.game-session-event";
    /// The version of the game-session-event schema.
    const VERSION: SchemaVersion = SchemaVersion::new(1);
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameSessionState {
    #[default]
    PendingCreation,
    InProgress {
        game_id: GameId,
        users: Users,
        acks_for: HashMap<AckType, Acks>,
    },
}

impl GameSessionState {
    pub fn game_id(&self) -> Option<GameId> {
        match self {
            Self::PendingCreation => None,
            Self::InProgress { game_id, .. } => Some(*game_id),
        }
    }

    pub fn cut_for_deal_is_acked(&self) -> bool {
        self.is_acked(AckType::CutForDeal)
    }

    pub fn starter_cut_is_acked(&self) -> bool {
        self.is_acked(AckType::StarterCut)
    }

    pub fn pone_score_is_acked(&self) -> bool {
        self.is_acked(AckType::PoneScore)
    }

    pub fn dealer_score_is_acked(&self) -> bool {
        self.is_acked(AckType::DealerScore)
    }

    pub fn crib_score_is_acked(&self) -> bool {
        self.is_acked(AckType::CribScore)
    }

    fn is_acked(&self, ack_type: AckType) -> bool {
        match self {
            Self::PendingCreation => false,
            Self::InProgress {
                users, acks_for, ..
            } => acks_for.get(&ack_type).is_some_and(|acks| {
                acks.len() == 2
                    && acks.contains(&users.user(Player::Player0))
                    && acks.contains(&users.user(Player::Player1))
            }),
        }
    }
}

type Acks = HashSet<UserId>;

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AckType {
    CutForDeal,
    StarterCut,
    PoneScore,
    DealerScore,
    CribScore,
}

impl Versioned for GameSessionState {
    /// The identifier of the game-session-state schema.
    const MANIFEST: &'static str = "cribbage.game-session-state";
    /// The version of the game-session-state schema.
    const VERSION: SchemaVersion = SchemaVersion::new(1);
}
