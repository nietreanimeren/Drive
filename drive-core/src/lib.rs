//! drive-core: the UI-agnostic heart of Drive.
//!
//! Both frontends (GTK `drive` and terminal `drive-tui`) talk to the player
//! through the same small API:
//!
//! - send a [`Command`] to [`Player::handle`]
//! - read a [`PlayerState`] snapshot via [`Player::state`]
//!
//! Nothing in this crate may depend on gtk, ratatui, or any other UI toolkit.

pub mod library;
pub mod player;
pub mod queue;

pub use library::Track;
pub use player::{Command, PlaybackStatus, Player, PlayerState};
pub use queue::Queue;
