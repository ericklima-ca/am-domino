//! Computer players.
//!
//! A [`Bot`] decides from a [`PlayerView`] alone, so it can't see other hands.
//! Bots are deterministic: the same seed and the same views give the same play.

mod greedy;
mod heuristic;
mod knowledge;
mod random;

use std::fmt;
use std::str::FromStr;

use am_domino_core::{Action, PlayerView};

pub use greedy::Greedy;
pub use heuristic::{Heuristic, Weights};
pub use knowledge::Knowledge;
pub use random::Random;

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
}

impl BotKind {
    /// Every kind, weakest first.
    pub const ALL: [BotKind; 3] = [BotKind::Random, BotKind::Greedy, BotKind::Heuristic];

    /// The name used on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            BotKind::Random => "random",
            BotKind::Greedy => "greedy",
            BotKind::Heuristic => "heuristic",
        }
    }

    /// A new player of this kind.
    pub fn build(self, seed: u64) -> Box<dyn Bot> {
        match self {
            BotKind::Random => Box::new(Random::new(seed)),
            BotKind::Greedy => Box::new(Greedy::new(seed)),
            BotKind::Heuristic => Box::new(Heuristic::default()),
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
