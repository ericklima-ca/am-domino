use am_domino_core::{Action, Arm, Board, Ruleset, Seat, Tile, TileSet};

use crate::public::Public;

/// How players tend to choose. A move's odds grow with the exponential of a
/// weighted sum of what it does. This serves both ways round: to guess what
/// somebody will play from a hand, and to judge a hand by what was played.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Habits {
    /// Per point scored from the ends.
    pub points: f64,
    /// For playing a double.
    pub double: f64,
    /// Per pip unloaded.
    pub pips: f64,
    /// For the chance that the next opponent, the partner and the last opponent,
    /// in that order, can't play on the new layout.
    pub passes: [f64; 3],
    /// Per point of the next opponent's best reply, by the chance they have one.
    pub reply: f64,
    /// By how many tiles left in hand fit the new layout.
    pub fitting: [f64; 7],
    /// Share of moves made for some other reason, any as likely as another. Used
    /// only to judge what was played, so that no single move settles a hand.
    pub whims: f64,
}

/// Fitted by maximum likelihood to 35,000 decisions of [`Search`](crate::Search)
/// playing against itself, when it still went by habits fitted to
/// [`Heuristic`](crate::Heuristic).
impl Default for Habits {
    fn default() -> Self {
        Habits {
            points: 0.211,
            double: 1.464,
            pips: 0.006,
            passes: [4.573, -0.891, 2.785],
            reply: -0.185,
            fitting: [-2.784, -0.662, 0.168, 0.554, 0.840, 0.987, 0.897],
            whims: 0.1,
        }
    }
}

/// Something a player might do, valued apart from the rest of their hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Move {
    pub tile: Tile,
    pub action: Action,
    /// Odds against other moves, before [`odds_with`](Self::odds_with) looks at the hand.
    pub odds: f64,
    /// What fits once it is played.
    pub fits: TileSet,
}

impl Move {
    /// Odds for a player whose other tiles are `rest`, given [`Habits::multipliers`].
    pub fn odds_with(&self, rest: TileSet, multipliers: &[f64; 7]) -> f64 {
        self.odds * multipliers[rest.intersection(self.fits).len().min(6)]
    }
}

impl Habits {
    /// Every distinct thing `seat` might do with one of `tiles`.
    pub(crate) fn moves<'a>(
        &'a self,
        rules: &'a Ruleset,
        public: &'a Public,
        seat: Seat,
        tiles: TileSet,
    ) -> impl Iterator<Item = Move> + 'a {
        let others = [seat.next(), seat.partner(), seat.after(3)]
            .map(|s| (public.possible(s), &NONE[usize::from(public.sizes[s.index()])]));
        public.actions(tiles).map(move |(tile, action, after)| {
            let fits = after.fitting().difference(after.played());
            let mut sum = self.pips * f64::from(tile.pips())
                + self.points * f64::from(rules.ends_points(action, &after));
            if tile.is_double() {
                sum += self.double;
            }
            for ((mut possible, none), weight) in others.into_iter().zip(self.passes) {
                possible.remove(tile);
                let free = possible.difference(fits).len();
                sum += weight * f64::from(none[possible.len()][free]);
            }
            let (mut possible, none) = others[0];
            possible.remove(tile);
            let (best, scoring) = reply(rules, &after, possible);
            let free = possible.difference(scoring).len();
            let chance = 1.0 - f64::from(none[possible.len()][free]);
            sum += self.reply * f64::from(best) * chance;
            Move { tile, action, odds: exp(sum), fits }
        })
    }

    /// `fitting` as factors of the odds.
    pub(crate) fn multipliers(&self) -> [f64; 7] {
        self.fitting.map(exp)
    }
}

/// The tiles among `possible` that would score on `board`, and the most points
/// that any of them would make.
fn reply(rules: &Ruleset, board: &Board, possible: TileSet) -> (u32, TileSet) {
    let multiple = u32::from(rules.multiple);
    let count = board.count();
    let (mut best, mut scoring) = (0, TileSet::EMPTY);
    for arm in Arm::ALL {
        let Some(suit) = board.open_suit(arm) else { continue };
        let others = count - board.covered_by(arm);
        let mut consider = |half: u32, points: u32| {
            if let Some(tile) = Tile::new(suit, half as u8)
                && points > 0
                && possible.contains(tile)
            {
                best = best.max(points);
                scoring.insert(tile);
            }
        };
        // Halves that bring the count to a multiple. A double counts twice.
        let mut half = (multiple - others % multiple) % multiple;
        while half <= u32::from(Tile::MAX_SUIT) {
            if half != u32::from(suit) {
                consider(half, others + half);
            }
            half += multiple;
        }
        let double = others + 2 * u32::from(suit);
        if double.is_multiple_of(multiple) {
            consider(suit.into(), double);
        }
    }
    (best, scoring)
}

/// `NONE[drawn][total][free]`: chance that `drawn` of `total` tiles are all free.
static NONE: [[[f32; 29]; 29]; 8] = {
    let mut table = [[[0.0; 29]; 29]; 8];
    let mut total = 0;
    while total < 29 {
        let mut free = 0;
        while free <= total {
            let (mut drawn, mut chance) = (0, 1.0);
            while drawn < 8 {
                table[drawn][total][free] = chance as f32;
                chance = if free > drawn {
                    chance * (free - drawn) as f64 / (total - drawn) as f64
                } else {
                    0.0
                };
                drawn += 1;
            }
            free += 1;
        }
        total += 1;
    }
    table
};

/// e to the power of `x`, by plain arithmetic: unlike the standard function, it
/// gives the same answer to the last bit on every platform.
fn exp(x: f64) -> f64 {
    const TERMS: [f64; 9] = [
        1.0 / 362_880.0,
        1.0 / 40_320.0,
        1.0 / 5_040.0,
        1.0 / 720.0,
        1.0 / 120.0,
        1.0 / 24.0,
        1.0 / 6.0,
        0.5,
        1.0,
    ];
    let x = x.clamp(-700.0, 700.0);
    let doublings = (x * std::f64::consts::LOG2_E + 0.5).floor();
    let rest = x - doublings * std::f64::consts::LN_2;
    let series = TERMS.into_iter().fold(0.0, |sum, term| sum * rest + term) * rest + 1.0;
    series * f64::from_bits(((1023 + doublings as i64) as u64) << 52)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_agrees_with_the_standard_function() {
        for i in -3000..3000 {
            let x = f64::from(i) / 100.0;
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-10, "{x}");
        }
    }
}
