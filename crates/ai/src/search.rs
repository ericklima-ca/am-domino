use am_domino_core::{Action, Phase, PlayerView, Rng, Round, Ruleset, Tile, TileSet};

use crate::Bot;
use crate::belief::Belief;
use crate::habits::{Habits, Move};
use crate::public::Public;

/// How [`Search`] thinks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Rounds played out in its head for each decision. With too few, luck alone
    /// can hide the best move.
    pub playouts: u32,
    /// Most deals of the hidden tiles it weighs.
    pub deals: u32,
    /// How it takes everybody to choose, itself included.
    pub habits: Habits,
    /// How much its first instinct counts: the points, over all playouts, that
    /// make up for a move being e times less usual.
    pub instinct: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { playouts: 2000, deals: 1000, habits: Habits::default(), instinct: 200.0 }
    }
}

/// Imagines how the hidden tiles may be dealt, in proportion to how well each
/// deal explains what was passed on and played. It then tries its moves on the
/// same deals, playing each round to its end, and picks the one that earns its
/// partnership the most points.
///
/// In those rounds everybody goes by [`Habits`], so nobody acts on tiles they
/// couldn't know. Trying every move on the same deals cancels most of the luck:
/// it matched a search tree that was given four times as many playouts.
#[derive(Clone, Debug)]
pub struct Search {
    settings: Settings,
    seed: u64,
}

impl Search {
    /// A player whose thoughts follow from `seed`.
    pub const fn new(settings: Settings, seed: u64) -> Self {
        Search { settings, seed }
    }
}

impl Bot for Search {
    fn choose(&mut self, view: &PlayerView<'_>) -> Action {
        let Settings { playouts, deals, habits, instinct } = self.settings;
        let mut table = Table::new(view.rules, habits);
        let start = (view.imagine([view.hand; 4]), Public::now(view));
        match table.moves(&start.0, &start.1) {
            [] => return Action::Pass,
            [(only, _)] => return only.action,
            _ => {}
        }
        let usual: f64 = table.moves.iter().map(|(_, odds)| odds).sum();
        let mut moves: Vec<_> = table
            .moves
            .iter()
            .map(|(what, odds)| (what.action, instinct * (odds / usual).max(1e-3).ln()))
            .collect();

        // From the view alone, so that a match picked up again goes on the same.
        let [a, b] = view.scores.map(u64::from);
        let mut rng = Rng::stream(self.seed, a << 40 | b << 16 | view.history.len() as u64);
        let belief = Belief::new(view, &habits, deals, &mut rng);
        let sample = belief.sample(playouts as usize, &mut rng);
        let mut sample = sample.iter().cycle();

        // Each stage gives its share of the playouts to the better half so far.
        let stages = moves.len().next_power_of_two().trailing_zeros() as usize;
        let me = view.seat.team().index();
        for _ in 0..stages {
            for hands in sample.by_ref().take((playouts as usize / stages / moves.len()).max(1)) {
                // The same luck for every move, as well as the same deal.
                let luck = rng.next_u64();
                for (action, total) in &mut moves {
                    let (mut round, mut public) = (view.imagine(*hands), start.1);
                    play(&mut round, &mut public, view.rules, *action);
                    let points = table.finish(round, public, &mut Rng::new(luck));
                    *total += f64::from(points[me]) - f64::from(points[1 - me]);
                }
            }
            moves.sort_by(|a, b| b.1.total_cmp(&a.1));
            moves.truncate(moves.len().div_ceil(2));
        }
        moves[0].0
    }
}

/// Where rounds are played out.
struct Table<'a> {
    rules: &'a Ruleset,
    habits: Habits,
    multipliers: [f64; 7],
    /// What the player to move can do, and the odds that they would.
    moves: Vec<(Move, f64)>,
}

impl<'a> Table<'a> {
    fn new(rules: &'a Ruleset, habits: Habits) -> Self {
        Table { rules, habits, multipliers: habits.multipliers(), moves: Vec::with_capacity(16) }
    }

    /// Plays the round to its end and returns the points made on the way.
    fn finish(&mut self, mut round: Round, mut public: Public, rng: &mut Rng) -> [u32; 2] {
        while !matches!(round.phase(), Phase::Finished(_)) {
            let action = match self.moves(&round, &public) {
                [] => Action::Pass,
                [(only, _)] => only.action,
                moves => pick(rng, moves),
            };
            play(&mut round, &mut public, self.rules, action);
        }
        round.points()
    }

    fn moves(&mut self, round: &Round, public: &Public) -> &[(Move, f64)] {
        let (seat, hand) = (round.turn(), round.hand(round.turn()));
        let tiles = hand.intersection(match round.phase() {
            Phase::OpeningSix => TileSet::from_iter([Tile::DOUBLE_SIX]),
            _ => public.wanted(),
        });
        self.moves.clear();
        self.moves.extend(self.habits.moves(self.rules, public, seat, tiles).map(|what| {
            let mut rest = hand;
            rest.remove(what.tile);
            (what, what.odds_with(rest, &self.multipliers))
        }));
        &self.moves
    }
}

fn play(round: &mut Round, public: &mut Public, rules: &Ruleset, action: Action) {
    let seat = round.turn();
    round.apply(rules, action).expect("only legal moves are considered");
    public.follow(seat, action, *round.board());
}

/// Draws a move according to its odds.
fn pick(rng: &mut Rng, moves: &[(Move, f64)]) -> Action {
    let total: f64 = moves.iter().map(|(_, odds)| odds).sum();
    let mut point = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * total;
    for (what, odds) in moves {
        point -= odds;
        if point < 0.0 {
            return what.action;
        }
    }
    moves[0].0.action
}
