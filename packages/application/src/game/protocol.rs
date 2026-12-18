use cribbage_domain::prelude::{Card, Deck, Discard, Player};
use cribbage_macros::IdV7;
use serde::{Deserialize, Serialize};
use tellus::ReplyTo;

use crate::user::UserId;

/// Unique identity for a Game entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash, IdV7)]
pub struct GameId(uuid::Uuid);

/// A command representing an action requested on a game.
#[derive(Debug)]
pub enum GameCommand {
    /// Create a game with the specified users and deck.
    CreateGame {
        /// The users participating in the game.
        users: Users,
        /// The deck used for the cuts for dealer.
        deck: Deck,
        /// Receives the result once the game has been created.
        reply_to: ReplyTo<Result<GameId, GameError>>,
    },

    /// Record that a player has cut for the deal.
    CutForDeal {
        /// The user cutting the deck.
        user: UserId,
        /// Confirms the cut for deal.
        reply_to: ReplyTo<Result<(), GameError>>,
    },

    /// Deal the cards to the players using the specified deck.
    DealHands {
        /// The deck from which the cards are dealt.
        deck: Deck,
    },

    /// Record the cards discarded by a player.
    Discard {
        /// The user discarding the cards.
        user: UserId,
        /// The two cards discarded by the user.
        discard: Discard,
        /// Confirms the discard.
        reply_to: ReplyTo<Result<(), GameError>>,
    },

    /// Cut the starter card.
    CutStarter,

    /// Play a card from a player's hand.
    PlayCard {
        /// The user playing the card.
        user: UserId,
        /// The card being played.
        card: Card,
        /// Confirms the play card.
        reply_to: ReplyTo<Result<(), GameError>>,
    },

    /// Declare that a player cannot play a card.
    Go {
        /// The user declaring go.
        user: UserId,
        /// Confirms the go.
        reply_to: ReplyTo<Result<(), GameError>>,
    },

    /// Score the pone's hand.
    ScorePone,

    /// Score the dealer's hand.
    ScoreDealer,

    /// Score the crib.
    ScoreCrib,
}

/// Errors that can occur while processing a cribbage game.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GameError {
    /// The user is not participating in the game.
    #[error("game-error.unknown-user")]
    UnknownUser(UserId),

    /// Persisted game data could not be decoded.
    #[error("game-error.decode-error")]
    DecodeError,

    /// The event cannot be applied in the current game state.
    #[error("game-error.unhandled-event")]
    UnhandledEvent,

    /// An error reported by the cribbage domain.
    #[error("game-error.{0}")]
    DomainError(#[from] cribbage_domain::prelude::DomainError),
}

/// Provides a new deck of cards for each round of a game.
pub trait DeckSource: Send + Sync {
    /// Creates a new deck of cards.
    fn new_deck(&self) -> Deck;
}

/// The two users participating in a cribbage game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Users {
    host: UserId,
    guest: UserId,
}

impl Users {
    /// Creates a game with the specified host and guest.
    pub fn new(host: UserId, guest: UserId) -> Self {
        Self { host, guest }
    }

    /// Returns the player associated with a user, or `None` if the user is not in the game.
    pub fn player(&self, user: UserId) -> Option<Player> {
        match user {
            user if user == self.host => Some(Player::Player0),
            user if user == self.guest => Some(Player::Player1),
            _ => None,
        }
    }

    /// Returns the user associated with a player.
    pub fn user(&self, player: Player) -> UserId {
        match player {
            Player::Player0 => self.host,
            Player::Player1 => self.guest,
        }
    }
}
