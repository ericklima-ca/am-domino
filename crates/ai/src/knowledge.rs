use am_domino_core::{Action, Board, PlayerView, Seat, TileSet};

/// What one player can deduce about every hand from public play.
///
/// Nobody draws tiles, so a pass is permanent proof: that player holds nothing
/// that fitted then, now or later in the round.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Knowledge {
    possible: [TileSet; 4],
    sizes: [u8; 4],
}

impl Knowledge {
    /// Reads the round's history as `view.seat` saw it.
    pub fn new(view: &PlayerView<'_>) -> Self {
        let mut board = Board::default();
        let mut excluded = [TileSet::EMPTY; 4];
        for turn in view.history {
            if turn.action == Action::Pass {
                let lacking = match board.opening() {
                    Some(_) => board.fitting(),
                    None => TileSet::DOUBLES,
                };
                let excluded = &mut excluded[turn.seat.index()];
                *excluded = excluded.union(lacking);
            } else if let Some(after) = board.after(turn.action) {
                board = after;
            }
        }
        let possible = Seat::ALL.map(|seat| {
            if seat == view.seat {
                view.hand
            } else {
                view.unseen().difference(excluded[seat.index()])
            }
        });
        Knowledge { possible, sizes: view.hand_sizes }
    }

    /// The tiles `seat` might hold. Contains their real hand.
    pub const fn possible(&self, seat: Seat) -> TileSet {
        self.possible[seat.index()]
    }

    /// Chance that `seat` holds none of `tiles`, if their hand were drawn evenly
    /// from what they might hold. Ignores what the other hands must contain.
    pub fn chance_of_none(&self, seat: Seat, tiles: TileSet) -> f64 {
        let possible = self.possible(seat);
        let total = possible.len();
        let free = possible.difference(tiles).len();
        (0..usize::from(self.sizes[seat.index()]))
            .map(|drawn| free.saturating_sub(drawn) as f64 / total.saturating_sub(drawn) as f64)
            .product()
    }

    /// Average pips in `seat`'s hand, on the same assumption.
    pub fn expected_pips(&self, seat: Seat) -> f64 {
        let possible = self.possible(seat);
        let size = f64::from(self.sizes[seat.index()]);
        if possible.is_empty() {
            return 0.0;
        }
        f64::from(possible.pips()) * size / possible.len() as f64
    }
}
