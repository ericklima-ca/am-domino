//! Text form of a match: a version, the rules, the seed, then one line of
//! actions per round. `NOTATION.md` describes it for people.
//!
//! ```text
//! am-domino 1
//! rules target=200 multiple=5 pass=20 …
//! seed 42
//! 66 63l x 62r 60u
//! ```
//!
//! An opening is a bare tile, a play adds the arm (`l`, `r`, `u`, `d`), and a
//! pass is `x`. The seed reproduces the deals. Hands that didn't come from it,
//! as at a real table, stand on a line of their own before the round's actions:
//! `hands`, then seven tiles for each seat in turn, with `/` between seats.

use std::fmt;
use std::str::FromStr;

use crate::{Action, Arm, Match, RulesetError, Status, TileSet};

const HEADER: &str = "am-domino 1";
const HANDS: &str = "hands ";

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Open(tile) => write!(f, "{tile}"),
            Action::Play(tile, Arm::Left) => write!(f, "{tile}l"),
            Action::Play(tile, Arm::Right) => write!(f, "{tile}r"),
            Action::Play(tile, Arm::Up) => write!(f, "{tile}u"),
            Action::Play(tile, Arm::Down) => write!(f, "{tile}d"),
            Action::Pass => f.write_str("x"),
        }
    }
}

impl FromStr for Action {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        if s == "x" {
            return Ok(Action::Pass);
        }
        let arm = match s.as_bytes().last() {
            Some(b'l') => Arm::Left,
            Some(b'r') => Arm::Right,
            Some(b'u') => Arm::Up,
            Some(b'd') => Arm::Down,
            _ => return s.parse().map(Action::Open),
        };
        s[..s.len() - 1].parse().map(|tile| Action::Play(tile, arm))
    }
}

/// Why a replay couldn't be read. Lines count from 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplayError {
    /// The first line isn't a version this crate reads.
    Version,
    /// The rules line is missing or unusable.
    Rules(RulesetError),
    /// The seed line is missing or malformed.
    Seed,
    /// A `hands` line is malformed, or holds hands that can't be dealt.
    Hands {
        /// The line.
        line: usize,
    },
    /// An action is malformed, or illegal in its position.
    Action {
        /// The line.
        line: usize,
        /// The position in the line, from 1.
        column: usize,
    },
    /// A round starts before the previous one ended, or after the match did.
    Round {
        /// The line.
        line: usize,
    },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version => f.write_str("not a version 1 replay"),
            Self::Rules(error) => write!(f, "rules: {error}"),
            Self::Seed => f.write_str("missing or malformed seed"),
            Self::Hands { line } => write!(f, "line {line}: these hands can't be dealt"),
            Self::Action { line, column } => {
                write!(f, "line {line}: action {column} is malformed or illegal")
            }
            Self::Round { line } => write!(f, "line {line}: no round can start here"),
        }
    }
}

impl std::error::Error for ReplayError {}

impl fmt::Display for Match {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{HEADER}\nrules {}\nseed {}", self.rules(), self.seed())?;
        for (index, (turns, hands)) in self.rounds().iter().zip(self.deals()).enumerate() {
            if *hands != Match::shuffled(self.rules(), self.seed(), index) {
                let tiles = |hand: &TileSet| {
                    hand.iter().map(|tile| tile.to_string()).collect::<Vec<_>>().join(" ")
                };
                writeln!(f, "{HANDS}{}", hands.each_ref().map(tiles).join(" / "))?;
            }
            for (i, turn) in turns.iter().enumerate() {
                write!(f, "{}{}", if i == 0 { "" } else { " " }, turn.action)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl FromStr for Match {
    type Err = ReplayError;

    /// Replays the whole match, checking that every action was legal.
    fn from_str(s: &str) -> Result<Self, ReplayError> {
        let mut lines = s.lines();
        if lines.next() != Some(HEADER) {
            return Err(ReplayError::Version);
        }
        let rules = lines
            .next()
            .and_then(|line| line.strip_prefix("rules "))
            .ok_or(RulesetError::Syntax)
            .and_then(str::parse)
            .map_err(ReplayError::Rules)?;
        let seed = lines
            .next()
            .and_then(|line| line.strip_prefix("seed ")?.parse().ok())
            .ok_or(ReplayError::Seed)?;
        let mut game = Match::new(rules, seed).map_err(ReplayError::Rules)?;
        // Whether the round at hand still waits for its line of actions.
        let mut dealt = true;
        for (i, text) in lines.enumerate() {
            let line = i + 4;
            if !dealt {
                game.next_round().map_err(|_: Status| ReplayError::Round { line })?;
            }
            dealt = false;
            if let Some(text) = text.strip_prefix(HANDS) {
                hands(text)
                    .and_then(|hands| game.set_hands(hands).ok())
                    .ok_or(ReplayError::Hands { line })?;
                dealt = true;
                continue;
            }
            for (j, word) in text.split_whitespace().enumerate() {
                word.parse()
                    .ok()
                    .and_then(|action| game.apply(action).ok())
                    .ok_or(ReplayError::Action { line, column: j + 1 })?;
            }
        }
        Ok(game)
    }
}

fn hands(text: &str) -> Option<[TileSet; 4]> {
    let hand = |tiles: &str| tiles.split_whitespace().map(|tile| tile.parse().ok()).collect();
    text.split('/').map(hand).collect::<Option<Vec<TileSet>>>()?.try_into().ok()
}
