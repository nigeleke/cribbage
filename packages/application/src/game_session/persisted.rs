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
    CutForDealAcknowledged { user_id: UserId },
    StarterCutAcknowledged { user_id: UserId },
    PoneScoreAcknowledged { user_id: UserId },
    DealerScoreAcknowledged { user_id: UserId },
    CribScoreAcknowledged { user_id: UserId },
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
        acks_for: HashMap<AcknowledgementType, Acknowledgements>,
    },
}

impl GameSessionState {
    pub fn game_id(&self) -> Option<GameId> {
        match self {
            Self::PendingCreation => None,
            Self::InProgress { game_id, .. } => Some(*game_id),
        }
    }

    pub fn cut_for_deal_is_acknowledged(&self) -> bool {
        self.is_acknowledged(AcknowledgementType::CutForDeal)
    }

    pub fn starter_cut_is_acknowledged(&self) -> bool {
        self.is_acknowledged(AcknowledgementType::StarterCut)
    }

    pub fn pone_score_is_acknowledged(&self) -> bool {
        self.is_acknowledged(AcknowledgementType::PoneScore)
    }

    pub fn dealer_score_is_acknowledged(&self) -> bool {
        self.is_acknowledged(AcknowledgementType::DealerScore)
    }

    pub fn crib_score_is_acknowledged(&self) -> bool {
        self.is_acknowledged(AcknowledgementType::CribScore)
    }

    fn is_acknowledged(&self, ack_type: AcknowledgementType) -> bool {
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

type Acknowledgements = HashSet<UserId>;

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AcknowledgementType {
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
