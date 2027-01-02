//! Computer players.
//!
//! A [`Bot`] decides from a [`PlayerView`] alone, so it can't see other hands.
//! Bots are deterministic: the same seed and the same views give the same play.
//!
//! [`Search`], the strongest, reads the table in three steps. It counts every way
//! the hidden tiles may be dealt, given who passed on what. It weighs each deal
//! by how likely players with those hands were to play as they did ([`Habits`]).
//! Then it plays out rounds from the likely deals to compare its moves.

mod belief;
mod deals;
mod greedy;
mod habits;
mod heuristic;
mod knowledge;
mod public;
mod random;
mod search;
#[cfg(test)]
mod tests;

use std::fmt;
use std::str::FromStr;

use am_domino_core::{Action, PlayerView};

pub use greedy::Greedy;
pub use habits::Habits;
pub use heuristic::{Heuristic, Weights};
pub use knowledge::Knowledge;
pub use random::Random;
pub use search::{Search, Settings};

/// A computer player.
pub trait Bot {
    /// Picks one of the view's legal actions. Called only on the bot's turn.
    fn choose(&mut self, view: &PlayerView<'_>) -> Action;
}

/// The bots that can be picked by name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BotKind {
    /// [`Random`]
    Random,
    /// [`Greedy`]
    Greedy,
    /// [`Heuristic`]
    Heuristic,
    /// [`Search`]
    Search,
}

impl BotKind {
    /// Every kind, weakest first.
    pub const ALL: [BotKind; 4] =
        [BotKind::Random, BotKind::Greedy, BotKind::Heuristic, BotKind::Search];

    /// The name used on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            BotKind::Random => "random",
            BotKind::Greedy => "greedy",
            BotKind::Heuristic => "heuristic",
            BotKind::Search => "search",
        }
    }

    /// A new player of this kind.
    pub fn build(self, seed: u64) -> Box<dyn Bot> {
        match self {
            BotKind::Random => Box::new(Random::new(seed)),
            BotKind::Greedy => Box::new(Greedy::new(seed)),
            BotKind::Heuristic => Box::new(Heuristic::default()),
            BotKind::Search => Box::new(Search::new(Settings::default(), seed)),
        }
    }
}

/// No bot has this name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnknownBot(String);

impl fmt::Display for UnknownBot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = BotKind::ALL.map(BotKind::name).join(", ");
        write!(f, "no bot is called {:?}; choose from {names}", self.0)
    }
}

impl std::error::Error for UnknownBot {}

impl FromStr for BotKind {
    type Err = UnknownBot;

    fn from_str(s: &str) -> Result<Self, UnknownBot> {
        BotKind::ALL.into_iter().find(|k| k.name() == s).ok_or_else(|| UnknownBot(s.to_owned()))
    }
}
