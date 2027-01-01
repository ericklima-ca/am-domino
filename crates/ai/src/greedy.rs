use am_domino_core::{Action, PlayerView, Rng};

use crate::Bot;
use crate::random::pick;

/// Takes the most points available right now and never looks further; ties are
/// broken at random. Beating it takes strategy rather than arithmetic.
pub struct Greedy(Rng);

impl Greedy {
    /// A player whose tie-breaks follow from `seed`.
    pub const fn new(seed: u64) -> Self {
        Greedy(Rng::new(seed))
    }
}

impl Bot for Greedy {
    fn choose(&mut self, view: &PlayerView<'_>) -> Action {
        let points = |action: &Action| {
            view.board.after(*action).map_or(0, |board| view.rules.ends_points(*action, &board))
        };
        let best = view.legal_actions().map(|a| points(&a)).max();
        pick(&mut self.0, view.legal_actions().filter(|a| Some(points(a)) == best))
    }
}
