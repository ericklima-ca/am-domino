use am_domino_core::{PlayerView, Seat, Tile, TileSet};

use crate::public::Public;

/// Every way the tiles a player can't see may be spread over the other hands,
/// given the passes. Deals are numbered, so that one can be drawn at random or
/// all of them visited, each exactly as likely as the next.
#[derive(Clone, Debug)]
pub(crate) struct Deals {
    view: [TileSet; 4],
    others: [Seat; 3],
    /// Hidden tiles and which of `others` might hold them.
    tiles: Vec<(Tile, [bool; 3])>,
    sizes: [usize; 3],
    /// `ways[i][a][b]`: how many ways tiles `i..` can fill `a` places in the first
    /// hand, `b` in the second and the rest in the third.
    ways: Vec<[[u32; 8]; 8]>,
}

impl Deals {
    pub fn new(view: &PlayerView<'_>, public: &Public) -> Self {
        let others = [view.seat.next(), view.seat.partner(), view.seat.after(3)];
        let sizes = others.map(|seat| usize::from(view.hand_sizes[seat.index()]));
        let mut tiles: Vec<_> = view
            .unseen()
            .iter()
            .map(|tile| (tile, others.map(|s| !public.lacking[s.index()].contains(tile))))
            .collect();
        // Tiles with few possible holders first, which leaves fewer dead ends.
        tiles.sort_by_key(|(_, holders)| holders.iter().filter(|h| **h).count());

        let mut ways = vec![[[0; 8]; 8]; tiles.len() + 1];
        ways[tiles.len()][0][0] = 1;
        for (i, (_, holders)) in tiles.iter().enumerate().rev() {
            let left = tiles.len() - i;
            for a in 0..=sizes[0].min(left) {
                for b in 0..=sizes[1].min(left - a) {
                    let places = [a, b, left - a - b];
                    if places[2] <= sizes[2] {
                        ways[i][a][b] = (0..3)
                            .filter(|&who| holders[who] && places[who] > 0)
                            .map(|who| after(&ways[i + 1], places, who))
                            .sum();
                    }
                }
            }
        }
        let mut hands = [TileSet::EMPTY; 4];
        hands[view.seat.index()] = view.hand;
        Deals { view: hands, others, tiles, sizes, ways }
    }

    /// How many deals there are; at most 21! / 7!³, about 400 million.
    pub fn count(&self) -> u32 {
        self.ways[0][self.sizes[0]][self.sizes[1]]
    }

    /// Deal number `index`, by seat, the player's own hand included.
    ///
    /// # Panics
    ///
    /// If `index` is not below [`count`](Self::count).
    pub fn nth(&self, mut index: u32) -> [TileSet; 4] {
        assert!(index < self.count(), "there is no such deal");
        let (mut hands, mut places) = (self.view, self.sizes);
        for (i, (tile, holders)) in self.tiles.iter().enumerate() {
            for who in (0..3).filter(|&who| holders[who] && places[who] > 0) {
                let ways = after(&self.ways[i + 1], places, who);
                if index < ways {
                    hands[self.others[who].index()].insert(*tile);
                    places[who] -= 1;
                    break;
                }
                index -= ways;
            }
        }
        hands
    }
}

/// Ways to go on once hand `who` has taken one more tile.
fn after(ways: &[[u32; 8]; 8], mut places: [usize; 3], who: usize) -> u32 {
    places[who] -= 1;
    ways[places[0]][places[1]]
}
