use std::fmt;
use std::str::FromStr;

const fn pip_table() -> [(u8, u8); Tile::COUNT] {
    let mut table = [(0, 0); Tile::COUNT];
    let (mut hi, mut index) = (0, 0);
    while hi <= Tile::MAX_SUIT {
        let mut lo = 0;
        while lo <= hi {
            table[index] = (hi, lo);
            index += 1;
            lo += 1;
        }
        hi += 1;
    }
    table
}

const fn suit_masks() -> [u32; 7] {
    let mut masks = [0; 7];
    let mut index = 0;
    while index < Tile::COUNT {
        let (hi, lo) = PIPS[index];
        masks[hi as usize] |= 1 << index;
        masks[lo as usize] |= 1 << index;
        index += 1;
    }
    masks
}

const fn double_mask() -> u32 {
    let (mut mask, mut index) = (0, 0);
    while index < Tile::COUNT {
        if PIPS[index].0 == PIPS[index].1 {
            mask |= 1 << index;
        }
        index += 1;
    }
    mask
}

const PIPS: [(u8, u8); Tile::COUNT] = pip_table();
const SUITS: [u32; 7] = suit_masks();

/// One of the 28 tiles of a double-six set.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile(u8);

impl Tile {
    /// Number of tiles in the set.
    pub const COUNT: usize = 28;
    /// Highest suit.
    pub const MAX_SUIT: u8 = 6;
    /// The 6-6, *carroça de sena*.
    pub const DOUBLE_SIX: Tile = Tile(27);

    /// The tile with these two halves, in either order; `None` above six.
    pub const fn new(a: u8, b: u8) -> Option<Tile> {
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        if hi > Self::MAX_SUIT {
            return None;
        }
        Some(Tile(hi * (hi + 1) / 2 + lo))
    }

    /// The higher half.
    pub const fn hi(self) -> u8 {
        PIPS[self.0 as usize].0
    }

    /// The lower half.
    pub const fn lo(self) -> u8 {
        PIPS[self.0 as usize].1
    }

    /// Its place among all tiles, from 0 to 27; the order has no meaning.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// Whether this is a double (*carroça*).
    pub const fn is_double(self) -> bool {
        self.hi() == self.lo()
    }

    /// Sum of both halves.
    pub const fn pips(self) -> u32 {
        self.hi() as u32 + self.lo() as u32
    }

    /// The half left exposed when `suit` is joined; `None` if it doesn't match.
    pub const fn other(self, suit: u8) -> Option<u8> {
        if self.hi() == suit {
            Some(self.lo())
        } else if self.lo() == suit {
            Some(self.hi())
        } else {
            None
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.hi(), self.lo())
    }
}

impl fmt::Debug for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.hi(), self.lo())
    }
}

impl FromStr for Tile {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        match s.as_bytes() {
            &[a @ b'0'..=b'6', b @ b'0'..=b'6'] => Tile::new(a - b'0', b - b'0').ok_or(()),
            _ => Err(()),
        }
    }
}

/// A set of tiles, stored as a 28-bit mask.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TileSet(u32);

impl TileSet {
    /// No tiles.
    pub const EMPTY: TileSet = TileSet(0);
    /// The whole double-six set.
    pub const FULL: TileSet = TileSet((1 << Tile::COUNT) - 1);
    /// The seven doubles.
    pub const DOUBLES: TileSet = TileSet(double_mask());

    /// The seven tiles showing `suit`. Panics above six.
    pub const fn of_suit(suit: u8) -> TileSet {
        TileSet(SUITS[suit as usize])
    }

    /// Whether `tile` is in the set.
    pub const fn contains(self, tile: Tile) -> bool {
        self.0 & (1 << tile.0) != 0
    }

    /// Adds `tile`.
    pub const fn insert(&mut self, tile: Tile) {
        self.0 |= 1 << tile.0;
    }

    /// Removes `tile`.
    pub const fn remove(&mut self, tile: Tile) {
        self.0 &= !(1 << tile.0);
    }

    /// Number of tiles.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether there are no tiles.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Tiles in both sets.
    pub const fn intersection(self, other: TileSet) -> TileSet {
        TileSet(self.0 & other.0)
    }

    /// Tiles in either set.
    pub const fn union(self, other: TileSet) -> TileSet {
        TileSet(self.0 | other.0)
    }

    /// Tiles in `self` but not in `other`.
    pub const fn difference(self, other: TileSet) -> TileSet {
        TileSet(self.0 & !other.0)
    }

    /// Sum of the pips on every tile.
    pub fn pips(self) -> u32 {
        self.iter().map(Tile::pips).sum()
    }

    /// The tiles, in ascending order.
    pub fn iter(self) -> impl Iterator<Item = Tile> {
        let mut rest = self.0;
        std::iter::from_fn(move || {
            (rest != 0).then(|| {
                let index = rest.trailing_zeros() as u8;
                rest &= rest - 1;
                Tile(index)
            })
        })
    }
}

impl FromIterator<Tile> for TileSet {
    fn from_iter<I: IntoIterator<Item = Tile>>(tiles: I) -> Self {
        let mut set = TileSet::EMPTY;
        tiles.into_iter().for_each(|tile| set.insert(tile));
        set
    }
}

impl fmt::Debug for TileSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_set_is_a_double_six_set() {
        assert_eq!(TileSet::FULL.len(), 28);
        assert_eq!(TileSet::FULL.pips(), 168);
        assert_eq!(TileSet::DOUBLES.len(), 7);
        for suit in 0..=6 {
            let tiles = TileSet::of_suit(suit);
            assert_eq!(tiles.len(), 7);
            assert!(tiles.iter().all(|t| t.other(suit).is_some()));
        }
    }

    #[test]
    fn halves_round_trip_through_construction_and_text() {
        for tile in TileSet::FULL.iter() {
            assert_eq!(Tile::new(tile.hi(), tile.lo()), Some(tile));
            assert_eq!(Tile::new(tile.lo(), tile.hi()), Some(tile));
            assert_eq!(tile.to_string().parse(), Ok(tile));
        }
        assert_eq!(Tile::new(6, 6), Some(Tile::DOUBLE_SIX));
        assert_eq!(Tile::new(7, 0), None);
        for bad in ["", "6", "67", "666", "6-6", "é"] {
            assert_eq!(bad.parse::<Tile>(), Err(()), "{bad:?}");
        }
    }
}
