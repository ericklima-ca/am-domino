use crate::{Action, Tile, TileSet};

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

    /// Sum of the exposed ends. The opening double counts both halves until both
    /// main arms are covered, and nothing after that.
    pub fn count(&self) -> u32 {
        let arms: u32 = self.ends.iter().flatten().map(|end| end.count()).sum();
        let opening = match self.opening {
            Some(tile) if !self.main_arms_covered() => tile.pips(),
            _ => 0,
        };
        arms + opening
    }

    /// How much of the count goes once a tile is joined to `arm`, before that
    /// tile adds its own.
    pub fn covered_by(&self, arm: Arm) -> u32 {
        match (self.end(arm), self.opening) {
            (Some(end), _) => end.count(),
            // The second main arm also retires the opening double.
            (None, Some(tile))
                if arm.is_main() && (self.ends[0].is_some() || self.ends[1].is_some()) =>
            {
                tile.pips()
            }
            _ => 0,
        }
    }

    /// The layout after `action`, or `None` if the tile can't go there. Checks
    /// only the layout, not whether anyone holds the tile or has to play it.
    pub fn after(&self, action: Action) -> Option<Board> {
        let mut board = *self;
        let fits = match action {
            Action::Open(tile) => {
                let fits = self.opening.is_none() && tile.is_double();
                if fits {
                    board.open(tile);
                }
                fits
            }
            Action::Play(tile, arm) => board.join(tile, arm),
            Action::Pass => true,
        };
        fits.then_some(board)
    }

    /// Whether joining a tile to `a` or to `b` is the same play in every way that
    /// matters for the rest of the round, so that only one need be considered.
    pub fn same_play(&self, a: Arm, b: Arm) -> bool {
        let role = |arm: Arm| {
            let end = self.end(arm);
            // Covering a main arm also retires the opening double's count.
            let covers = end.is_none() && !self.main_arms_covered();
            (self.open_suit(arm), end.map_or(0, End::count), covers)
        };
        role(a) == role(b)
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
