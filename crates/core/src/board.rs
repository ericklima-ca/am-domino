use crate::{OpeningDouble, Tile, TileSet};

/// One of the four directions growing out of the opening double.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Arm {
    /// First main arm.
    Left,
    /// Second main arm.
    Right,
    /// First side arm; opens once both main arms have a tile.
    Up,
    /// Second side arm; opens once both main arms have a tile.
    Down,
}

impl Arm {
    /// All arms, main ones first.
    pub const ALL: [Arm; 4] = [Arm::Left, Arm::Right, Arm::Up, Arm::Down];

    /// Whether this is one of the two main arms.
    pub const fn is_main(self) -> bool {
        matches!(self, Arm::Left | Arm::Right)
    }
}

/// The exposed half of the last tile on an arm.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct End {
    /// Suit a tile must match to be played here.
    pub suit: u8,
    /// Whether the last tile is a double, which counts both halves.
    pub double: bool,
}

impl End {
    /// What this end adds to the count.
    pub const fn count(self) -> u32 {
        self.suit as u32 * if self.double { 2 } else { 1 }
    }
}

/// The layout: an opening double and up to four arms.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Board {
    opening: Option<Tile>,
    ends: [Option<End>; 4],
    played: TileSet,
}

impl Board {
    /// The opening double, once played.
    pub const fn opening(&self) -> Option<Tile> {
        self.opening
    }

    /// Every tile on the table.
    pub const fn played(&self) -> TileSet {
        self.played
    }

    /// The end of `arm`, if it has any tile beyond the opening double.
    pub const fn end(&self, arm: Arm) -> Option<End> {
        self.ends[arm as usize]
    }

    /// The suit `arm` accepts now, or `None` if nothing can be played there.
    pub fn open_suit(&self, arm: Arm) -> Option<u8> {
        let opening = self.opening?;
        match self.end(arm) {
            Some(end) => Some(end.suit),
            None if arm.is_main() || self.main_arms_covered() => Some(opening.hi()),
            None => None,
        }
    }

    /// Every tile that fits somewhere, played or not.
    pub fn fitting(&self) -> TileSet {
        Arm::ALL
            .into_iter()
            .filter_map(|arm| self.open_suit(arm))
            .fold(TileSet::EMPTY, |set, suit| set.union(TileSet::of_suit(suit)))
    }

    /// Whether `tile` can be joined to `arm`.
    pub fn accepts(&self, tile: Tile, arm: Arm) -> bool {
        self.open_suit(arm).is_some_and(|suit| tile.other(suit).is_some())
    }

    /// Sum of the exposed ends.
    pub fn count(&self, opening_double: OpeningDouble) -> u32 {
        let arms: u32 = self.ends.iter().flatten().map(|end| end.count()).sum();
        let opening = match self.opening {
            Some(tile) if !self.main_arms_covered() => match opening_double {
                OpeningDouble::Both => tile.pips(),
                OpeningDouble::Single => tile.pips() / 2,
                OpeningDouble::Nothing => 0,
            },
            _ => 0,
        };
        arms + opening
    }

    fn main_arms_covered(&self) -> bool {
        self.ends[0].is_some() && self.ends[1].is_some()
    }

    pub(crate) fn open(&mut self, tile: Tile) {
        debug_assert!(self.opening.is_none() && tile.is_double());
        self.opening = Some(tile);
        self.played.insert(tile);
    }

    /// Joins `tile` to `arm`; returns `false`, changing nothing, if it doesn't fit.
    pub(crate) fn join(&mut self, tile: Tile, arm: Arm) -> bool {
        let Some(suit) = self.open_suit(arm).and_then(|suit| tile.other(suit)) else {
            return false;
        };
        self.ends[arm as usize] = Some(End { suit, double: tile.is_double() });
        self.played.insert(tile);
        true
    }
}
