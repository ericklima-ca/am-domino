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
    /// For the chance that the next opponent, the partner and the last opponent,
    /// in that order, can't play on the new layout.
    pub passes: [f64; 3],
    /// Per point of the next opponent's best reply, by the chance they have one.
    pub reply: f64,
    /// By how many tiles left in hand fit the new layout.
    pub fitting: [f64; 7],
    /// For the share of the tiles left in hand that fit.
    pub ready: f64,
    /// For the share they hold of all the tiles that fit: the more of it, the more
    /// the table plays when it suits them.
    pub grip: f64,
    /// Per tile that fits and isn't theirs.
    pub loose: f64,
    /// Per point expected from ending the round with a table nobody can play on.
    pub shut: f64,
    /// For each time, up to two, that the next opponent and the partner had left open
    /// the suit that this move leaves open.
    pub leaves: [f64; 2],
    /// The same for the suit it closes, and the last opponent too.
    pub closes: [f64; 3],
    /// Share of moves made for some other reason, any as likely as another. Used
    /// only to judge what was played, so that no single move settles a hand.
    pub whims: f64,
}

/// Fitted by maximum likelihood to the decisions of [`Search`](crate::Search) in 720
/// matches against itself, when it still went by an earlier fit.
impl Default for Habits {
    fn default() -> Self {
        Habits {
            points: 0.198,
            double: 1.093,
            passes: [2.879, -2.247, 0.589],
            reply: -0.133,
            fitting: [-0.969, -0.559, -0.119, 0.178, 0.376, 0.535, 0.558],
            ready: -1.209,
            grip: 4.722,
            loose: -0.180,
            shut: 0.042,
            leaves: [-0.281, 0.141],
            closes: [0.188, -0.063, 0.322],
            whims: 0.1,
        }
    }
}

/// Something a player might do.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Move {
    pub tile: Tile,
    pub action: Action,
    /// What fits once it is played.
    pub fits: TileSet,
    /// Logarithm of its odds, before [`Scene::lure`] looks at the hand.
    sum: f64,
    /// What the next opponent could score with, and the most it would make.
    scoring: TileSet,
    best: u32,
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
        let [next, partner, last] = others(seat);
        let possible = public.possible(next);
        // Once or twice; more says little else.
        let times = |counts: &[[u8; 7]; 4], seat: Seat, suit: Option<u8>| {
            suit.map_or(0.0, |suit| f64::from(counts[seat.index()][usize::from(suit)].min(2)))
        };
        public.actions(tiles).map(move |(tile, action, after)| {
            let mut sum = self.points * f64::from(rules.ends_points(action, &after));
            if tile.is_double() {
                sum += self.double;
            }
            if let Action::Play(_, arm) = action {
                let (left, closed) = (after.open_suit(arm), public.board.open_suit(arm));
                for (who, weight) in [next, partner].into_iter().zip(self.leaves) {
                    sum += weight * times(&public.led, who, left);
                }
                for (who, weight) in [next, partner, last].into_iter().zip(self.closes) {
                    sum += weight * times(&public.led, who, closed);
                }
            }
            let mut replies = possible;
            replies.remove(tile);
            let (best, scoring) = reply(rules, &after, replies);
            let fits = after.fitting().difference(after.played());
            Move { tile, action, fits, sum, scoring, best }
        })
    }
}

/// Who probably holds what, as the player to move can tell from public play.
#[derive(Clone, Debug)]
pub(crate) struct Scene {
    /// Chance that the next opponent, the partner and the last opponent hold each
    /// tile, given that one of them does.
    holds: [[f32; 3]; Tile::COUNT],
    sizes: [u8; 3],
    unseen: TileSet,
}

/// What a player's past moves do to the odds that they hold a given tile: every time
/// they left one of its suits open, or played on it. Doubles go by other factors.
///
/// Fitted by maximum likelihood to who held what in 900 simulated matches. Someone
/// who plays on a suit has one tile of it less, and would rather have played the double.
const LED: [[f32; 8]; 2] = [powers(1.31), powers(1.49)];
const COVERED: [[f32; 8]; 2] = [powers(0.664), powers(0.387)];

const fn powers(factor: f32) -> [f32; 8] {
    let (mut powers, mut i) = ([1.0; 8], 1);
    while i < 8 {
        powers[i] = powers[i - 1] * factor;
        i += 1;
    }
    powers
}

impl Scene {
    pub fn new(public: &Public, seat: Seat) -> Self {
        let others = others(seat);
        let sizes = others.map(|s| public.sizes[s.index()]);
        let unseen = TileSet::FULL.difference(public.board.played());
        let possible = others.map(|s| public.possible(s));
        let leaning = others.map(|s| {
            let (led, covered) = (public.led[s.index()], public.covered[s.index()]);
            let times = |counts: [u8; 7], suit: usize| usize::from(counts[suit].min(7));
            [0, 1].map(|double| {
                std::array::from_fn::<f32, 7, _>(|suit| {
                    LED[double][times(led, suit)] * COVERED[double][times(covered, suit)]
                })
            })
        });
        let mut holds = [[0.0; 3]; Tile::COUNT];
        for tile in unseen.iter() {
            let (hi, lo) = (usize::from(tile.hi()), usize::from(tile.lo()));
            let odds = [0, 1, 2].map(|i| {
                let [single, double] = &leaning[i];
                let lean = if tile.is_double() { double[hi] } else { single[hi] * single[lo] };
                if possible[i].contains(tile) { f32::from(sizes[i]) * lean } else { 0.0 }
            });
            let total: f32 = odds.iter().sum();
            if total > 0.0 {
                holds[tile.index()] = odds.map(|odds| odds / total);
            }
        }
        Scene { holds, sizes, unseen }
    }

    /// How much a move tempts a player whose other tiles are `rest`, as the
    /// logarithm of its odds against their other moves.
    pub fn lure(&self, what: &Move, rest: TileSet, habits: &Habits) -> f64 {
        // Chance that each of the others lacks all of `wanted`.
        let lacks = |wanted: TileSet| {
            wanted.iter().fold([1.0; 3], |lacks: [f32; 3], tile| {
                let holds = self.holds[tile.index()];
                [0, 1, 2].map(|i| lacks[i] * (1.0 - holds[i]))
            })
        };
        let loose = what.fits.difference(rest);
        let mine = what.fits.len() - loose.len();
        let dry = f64::from(lacks(what.scoring.difference(rest))[0]);
        let mut sum = what.sum
            + habits.reply * f64::from(what.best) * (1.0 - dry)
            + habits.fitting[mine.min(6)]
            + habits.loose * loose.len() as f64;
        for (chance, weight) in lacks(loose).into_iter().zip(habits.passes) {
            sum += weight * f64::from(chance);
        }
        if !rest.is_empty() {
            sum += habits.ready * mine as f64 / rest.len() as f64;
            if what.fits.is_empty() {
                sum += habits.shut * self.shut(what.tile, rest);
            } else {
                sum += habits.grip * mine as f64 / what.fits.len() as f64;
            }
        }
        sum
    }

    /// Points to expect if the round ends with `played`: the partnership with fewer
    /// pips wins those of the other.
    fn shut(&self, played: Tile, rest: TileSet) -> f64 {
        let mut hidden = self.unseen.difference(rest);
        hidden.remove(played);
        let each = f64::from(hidden.pips()) / hidden.len().max(1) as f64;
        let [next, partner, last] = self.sizes.map(f64::from);
        let (ours, theirs) = (f64::from(rest.pips()) + each * partner, each * (next + last));
        if ours < theirs { theirs } else { -ours }
    }
}

/// The next opponent, the partner and the last opponent of `seat`.
const fn others(seat: Seat) -> [Seat; 3] {
    [seat.next(), seat.partner(), seat.after(3)]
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

/// e to the power of `x`, by plain arithmetic: unlike the standard function, it
/// gives the same answer to the last bit on every platform.
pub(crate) fn exp(x: f64) -> f64 {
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
