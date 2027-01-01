//! Rules engine for Amazonian partnership dominoes.
//!
//! `RULES.md` at the repository root is the specification; this crate is its
//! implementation. The crate has no dependencies and no I/O, and everything is
//! a deterministic function of a [`Ruleset`], a seed and the actions played.
//!
//! * [`Round`] is a small `Copy` value with no history, cheap enough to clone
//!   inside a tree search.
//! * [`Match`] plays rounds up to the target score and keeps the history.
//! * [`PlayerView`] is everything one player may legitimately know. Bots take a
//!   view, never a [`Round`] or a [`Match`].

mod board;
mod game;
mod notation;
mod rng;
mod round;
mod rules;
mod seat;
mod tile;
mod view;

pub use board::{Arm, Board, End};
pub use game::{Match, Status, Turn};
pub use notation::ReplayError;
pub use rng::Rng;
pub use round::{
    Action, IllegalAction, Opening, Phase, Reason, Round, RoundEnd, ScoreEvent, ScoreEvents,
};
pub use rules::{OpeningDouble, Ruleset, RulesetError};
pub use seat::{Seat, Team};
pub use tile::{Tile, TileSet};
pub use view::PlayerView;
