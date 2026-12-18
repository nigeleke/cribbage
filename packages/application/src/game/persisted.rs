use cribbage_domain::prelude::{
    Card, Cutting, Dealing, Deck, Discard, Discarding, Finished, Game, Playing, ScoringCrib,
    ScoringDealer, ScoringPone, Starting,
};
use serde::{Deserialize, Serialize};
use tellus::{SchemaVersion, Versioned};

use crate::{game::Users, user::UserId};

/// An event recording a change in the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameEvent {
    /// Records the creation of a game.
    GameCreated {
        /// The users participating in the game.
        users: Users,
        /// The deck assigned for the cuts for deal.
        deck: Deck,
    },

    /// Records that a player cut for the deal.
    CutForDealMade {
        /// The user who cut the deck.
        user: UserId,
    },

    /// Records the dealing of the players' hands.
    HandsDealt {
        /// The deck used to deal the hands.
        deck: Deck,
    },

    /// Records the cards discarded by a player.
    DiscardMade {
        /// The user who discarded the cards.
        user: UserId,
        /// The two cards discarded by the user.
        discard: Discard,
    },

    /// Records the cutting of the starter card.
    StarterCut,

    /// Records a card played by a player.
    CardPlayed {
        /// The user who played the card.
        user: UserId,
        /// The card that was played.
        card: Card,
    },

    /// Records a player's declaration of go.
    GoMade {
        /// The user who declared go.
        user: UserId,
    },

    /// Records the scoring of the pone's hand.
    PoneScoreMade,

    /// Records the scoring of the dealer's hand.
    DealerScoreMade,

    /// Records the scoring of the crib.
    CribScoreMade,
}

impl Versioned for GameEvent {
    /// The identifier of the game-event schema.
    const MANIFEST: &'static str = "cribbage.game-event";
    /// The version of the game-event schema.
    const VERSION: SchemaVersion = SchemaVersion::new(1);
}

/// The current state of a cribbage game and its participating users.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    /// The game has not yet been created.
    #[default]
    PendingCreation,

    /// The game is awaiting the cut for the deal.
    Starting {
        /// The game in its starting phase.
        game: Game<Starting>,
        /// The users participating in the game.
        users: Users,
    },

    /// The cards are being dealt to the players.
    Dealing {
        /// The game in its dealing phase.
        game: Game<Dealing>,
        /// The users participating in the game.
        users: Users,
    },

    /// The players are discarding cards to form the crib.
    Discarding {
        /// The game in its discard phase.
        game: Game<Discarding>,
        /// The users participating in the game.
        users: Users,
    },

    /// The starter card is being cut.
    Cutting {
        /// The game in its starter-cut phase.
        game: Game<Cutting>,
        /// The users participating in the game.
        users: Users,
    },

    /// The players are playing cards.
    Playing {
        /// The game in its play phase.
        game: Game<Playing>,
        /// The users participating in the game.
        users: Users,
    },

    /// The pone's hand is being scored.
    ScoringPone {
        /// The game in its pone-scoring phase.
        game: Game<ScoringPone>,
        /// The users participating in the game.
        users: Users,
    },

    /// The dealer's hand is being scored.
    ScoringDealer {
        /// The game in its dealer-scoring phase.
        game: Game<ScoringDealer>,
        /// The users participating in the game.
        users: Users,
    },

    /// The crib is being scored.
    ScoringCrib {
        /// The game in its crib-scoring phase.
        game: Game<ScoringCrib>,
        /// The users participating in the game.
        users: Users,
    },

    /// The game has finished.
    Finished {
        /// The completed game.
        game: Game<Finished>,
        /// The users who participated in the game.
        users: Users,
    },
}

impl Versioned for GameState {
    /// The identifier of the game-state schema.
    const MANIFEST: &'static str = "cribbage.game-state";
    /// The version of the game-state schema.
    const VERSION: SchemaVersion = SchemaVersion::new(1);
}
