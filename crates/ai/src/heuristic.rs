use am_domino_core::{Action, Arm, Board, PlayerView, TileSet};

use crate::{Bot, Knowledge};

/// How much [`Heuristic`] cares about each consideration. Every term is in
/// points, so a weight of one takes it at face value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Weights {
    /// Points the next opponent is expected to score in reply.
    pub reply: f64,
    /// Expected points from passes: opponents' for, partner's against.
    pub passes: f64,
    /// Points lost if nothing left in hand fits the new layout.
    pub stuck: f64,
    /// Value of unloading a double, which fits only one suit.
    pub double: f64,
}

impl Default for Weights {
    fn default() -> Self {
        Weights { reply: 1.0, passes: 2.0, stuck: 0.5, double: 8.0 }
    }
}

/// Weighs each move by what it scores, what it lets the next opponent score,
/// whom it is likely to make pass, and what it leaves in hand.
///
/// It looks one reply ahead using only what passes have proved. It doesn't
/// search, doesn't read meaning into moves, and ignores the match score.
#[derive(Clone, Default, Debug)]
pub struct Heuristic {
    weights: Weights,
}

impl Heuristic {
    /// A player with its own priorities.
    pub const fn new(weights: Weights) -> Self {
        Heuristic { weights }
    }

    fn value(&self, view: &PlayerView<'_>, knowledge: &Knowledge, action: Action) -> f64 {
        let (Action::Open(tile) | Action::Play(tile, _), Some(board)) =
            (action, view.board.after(action))
        else {
            return 0.0;
        };
        let (rules, weights) = (view.rules, &self.weights);
        let (left, partner, right) = (view.seat.next(), view.seat.partner(), view.seat.after(3));
        let scored = f64::from(rules.ends_points(action, &board));
        let their_pips = knowledge.expected_pips(left) + knowledge.expected_pips(right);
        let mut hand = view.hand;
        hand.remove(tile);

        if hand.is_empty() {
            return scored + if tile.is_double() { rules.double_out.into() } else { their_pips };
        }
        if board.fitting().difference(board.played()).is_empty() {
            let our_pips = f64::from(hand.pips()) + knowledge.expected_pips(partner);
            let win = (0.5 + (their_pips - our_pips) / 40.0).clamp(0.0, 1.0);
            return scored + win * their_pips - (1.0 - win) * our_pips;
        }

        // The others' chances are judged on this layout, though it will have
        // changed a little by the time partner and the last opponent play.
        let [p_left, p_partner, p_right] =
            [left, partner, right].map(|seat| knowledge.chance_of_none(seat, board.fitting()));
        let pass = f64::from(rules.pass);
        let galo = f64::from(rules.galo) - pass;
        let passes = pass * (p_left - p_partner + p_right) + galo * p_left * p_partner * p_right;
        let stuck = if hand.intersection(board.fitting()).is_empty() { pass } else { 0.0 };
        let double = if tile.is_double() { weights.double } else { 0.0 };

        scored - weights.reply * expected_reply(view, knowledge, &board) + weights.passes * passes
            - weights.stuck * stuck
            + double
    }
}

impl Bot for Heuristic {
    fn choose(&mut self, view: &PlayerView<'_>) -> Action {
        let knowledge = Knowledge::new(view);
        let mut best = (f64::NEG_INFINITY, Action::Pass);
        for action in view.legal_actions() {
            let value = self.value(view, &knowledge, action);
            if value > best.0 {
                best = (value, action);
            }
        }
        best.1
    }
}

/// Average points for the next opponent's best-scoring reply on `board`.
fn expected_reply(view: &PlayerView<'_>, knowledge: &Knowledge, board: &Board) -> f64 {
    let next = view.seat.next();
    let mut replies: Vec<_> = knowledge
        .possible(next)
        .intersection(board.fitting())
        .iter()
        .filter_map(|tile| {
            let points = Arm::ALL.into_iter().filter_map(|arm| {
                let action = Action::Play(tile, arm);
                Some(view.rules.ends_points(action, &board.after(action)?))
            });
            points.max().filter(|points| *points > 0).map(|points| (points, tile))
        })
        .collect();
    replies.sort_by(|a, b| b.cmp(a));

    // They make the n-th best reply when they hold it and none of the better ones.
    let (mut better, mut chance, mut expected) = (TileSet::EMPTY, 1.0, 0.0);
    for (points, tile) in replies {
        better.insert(tile);
        let none = knowledge.chance_of_none(next, better);
        expected += f64::from(points) * (chance - none);
        chance = none;
    }
    expected
}
