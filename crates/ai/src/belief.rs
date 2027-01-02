use std::ops::Range;

use am_domino_core::{Action, PlayerView, Rng, Seat, Tile, TileSet};

use crate::deals::Deals;
use crate::habits::{Habits, Move};
use crate::public::Public;

/// How the hidden tiles may be dealt, and how likely each deal is given what
/// everybody passed on and what they chose to play.
#[derive(Clone, Debug)]
pub(crate) struct Belief {
    /// Hands by seat, with chances that add up to one. Empty if no deal weighed
    /// could have led here, which takes a hand-made position.
    pub deals: Vec<([TileSet; 4], f64)>,
}

impl Belief {
    /// Weighs every possible deal, or `limit` random ones if there are more.
    pub fn new(view: &PlayerView<'_>, habits: &Habits, limit: u32, rng: &mut Rng) -> Self {
        let possible = Deals::new(view, &Public::now(view));
        let clues = Clues::new(view, habits);
        let count = possible.count();
        let mut deals: Vec<_> = (0..count.min(limit))
            .map(|i| if count > limit { rng.below(count as usize) as u32 } else { i })
            .map(|index| possible.nth(index))
            .map(|hands| (hands, clues.odds(&hands)))
            .collect();
        let total: f64 = deals.iter().map(|(_, odds)| odds).sum();
        deals.retain(|(_, odds)| *odds > 0.0);
        deals.iter_mut().for_each(|(_, odds)| *odds /= total);
        Belief { deals }
    }

    /// `size` hands in random order, each deal as often as its chance says.
    pub fn sample(&self, size: usize, rng: &mut Rng) -> Vec<[TileSet; 4]> {
        // Evenly spaced through the deals laid end to end, which leaves nothing
        // to luck but the order.
        let (mut sample, mut reached) = (Vec::with_capacity(size), 0.0);
        for (hands, chance) in &self.deals {
            reached += chance;
            while sample.len() < size && (sample.len() as f64 + 0.5) / (size as f64) < reached {
                sample.push(*hands);
            }
        }
        rng.shuffle(&mut sample);
        sample
    }
}

/// What the other players' choices say about their hands.
struct Clues {
    clues: Vec<Clue>,
    multipliers: [f64; 7],
    whims: f64,
    /// Doubles each seat has played, and how many in a hand mean a new deal.
    doubles: [usize; 4],
    reshuffle: usize,
}

/// One choice somebody made.
struct Clue {
    seat: Seat,
    /// What they have played since, this choice included.
    since: TileSet,
    /// What they might have played instead, in order of tile.
    moves: Vec<Move>,
    tiles: TileSet,
    /// Where each tile's moves start.
    starts: [usize; Tile::COUNT + 1],
    chosen: usize,
}

impl Clues {
    fn new(view: &PlayerView<'_>, habits: &Habits) -> Self {
        let mut public = Public::start(view);
        let (mut clues, mut doubles) = (Vec::new(), [0; 4]);
        for (i, turn) in view.history.iter().enumerate() {
            if let Some(tile) = played(turn.action) {
                doubles[turn.seat.index()] += usize::from(tile.is_double());
                // Opening with the 6-6 is usually an obligation, not a choice.
                let free = turn.action != Action::Open(Tile::DOUBLE_SIX);
                if turn.seat != view.seat && free {
                    clues.extend(Clue::new(view, habits, &public, i));
                }
            }
            public.see(turn.seat, turn.action);
        }
        Clues {
            clues,
            multipliers: habits.multipliers(),
            whims: habits.whims,
            doubles,
            reshuffle: usize::from(view.rules.reshuffle),
        }
    }

    /// Odds that hands like these would have been played the way they were.
    fn odds(&self, hands: &[TileSet; 4]) -> f64 {
        let redealt = hands.iter().zip(self.doubles).any(|(hand, played)| {
            hand.intersection(TileSet::DOUBLES).len() + played >= self.reshuffle
        });
        if redealt {
            return 0.0;
        }
        self.clues.iter().map(|clue| self.chance(clue, hands[clue.seat.index()])).product()
    }

    /// Chance that somebody left with `hand` would have made that choice.
    fn chance(&self, clue: &Clue, hand: TileSet) -> f64 {
        let hand = hand.union(clue.since);
        let odds = |what: &Move| {
            let mut rest = hand;
            rest.remove(what.tile);
            what.odds_with(rest, &self.multipliers)
        };
        let (mut all, mut count) = (0.0, 0);
        for tile in hand.intersection(clue.tiles).iter() {
            let moves = &clue.moves[clue.range(tile)];
            all += moves.iter().map(odds).sum::<f64>();
            count += moves.len();
        }
        (1.0 - self.whims) * odds(&clue.moves[clue.chosen]) / all + self.whims / count as f64
    }
}

impl Clue {
    /// What turn `index` says, `public` being what was known before it.
    fn new(view: &PlayerView<'_>, habits: &Habits, public: &Public, index: usize) -> Option<Clue> {
        let turn = view.history[index];
        let later = view.history[index..].iter().filter(|later| later.seat == turn.seat);
        let since: TileSet = later.filter_map(|later| played(later.action)).collect();
        // Only tiles they could have held then.
        let tiles = public
            .wanted()
            .intersection(view.unseen().union(since))
            .difference(public.lacking[turn.seat.index()]);
        let moves: Vec<_> = habits.moves(view.rules, public, turn.seat, tiles).collect();
        let chosen = moves.iter().position(|what| match (what.action, turn.action) {
            (Action::Play(a, x), Action::Play(b, y)) => a == b && public.board.same_play(x, y),
            (a, b) => a == b,
        })?;
        let mut starts = [0; Tile::COUNT + 1];
        for what in &moves {
            starts[what.tile.index() + 1] += 1;
        }
        for i in 1..starts.len() {
            starts[i] += starts[i - 1];
        }
        Some(Clue { seat: turn.seat, since, moves, tiles, starts, chosen })
    }

    fn range(&self, tile: Tile) -> Range<usize> {
        self.starts[tile.index()]..self.starts[tile.index() + 1]
    }
}

const fn played(action: Action) -> Option<Tile> {
    match action {
        Action::Open(tile) | Action::Play(tile, _) => Some(tile),
        Action::Pass => None,
    }
}
