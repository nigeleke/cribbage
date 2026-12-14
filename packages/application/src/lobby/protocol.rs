use cribbage_macros::IdV4;
use serde::{Deserialize, Serialize};
use tellus::ReplyTo;
use uuid::Uuid;

use crate::user::UserId;

/// Unique identity for a Lobby.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Hash, IdV4)]
pub struct LobbyId(Uuid);

/// A command to change the occupants of a lobby.
#[derive(Debug)]
pub enum LobbyCommand {
    /// Create a hosted session in an empty lobby.
    Create {
        /// The user hosting the session.
        host: UserId,

        /// Receives the result once the lobby has been created.
        reply_to: ReplyTo<Result<LobbyId, LobbyError>>,
    },

    /// Join a hosted session in a lobby with an available slot.
    Join {
        /// The user joining as the guest.
        guest: UserId,

        /// Receives the result once the lobby has been joined.
        reply_to: ReplyTo<Result<(), LobbyError>>,
    },
}

/// Errors that can occur when processing a lobby.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum LobbyError {
    /// The lobby is already created and hosted.
    #[error("lobby-error.lobby-exists")]
    LobbyExists,

    /// The guest is invalid. The only invalid guest is the host.
    #[error("lobby-error.host-already-joined")]
    HostAlreadyJoined,

    /// The lobby is full; joins are not permitted.
    #[error("lobby-error.lobby-full")]
    LobbyFull,

    /// The lobby is empty; joins are not permitted.
    #[error("lobby-error.lobby-empty")]
    LobbyEmpty,

    /// The event is not valid for the current lobby state.
    #[error("lobby-error.unhandled-event")]
    UnhandledEvent,
}
