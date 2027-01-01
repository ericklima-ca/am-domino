use am_domino_core::{Action, PlayerView, Rng};

use crate::Bot;

/// Plays any legal action with equal chance: the floor every bot must clear.
pub struct Random(Rng);

impl Random {
    /// A player whose choices follow from `seed`.
    pub const fn new(seed: u64) -> Self {
        Random(Rng::new(seed))
    }
}

impl Bot for Random {
    fn choose(&mut self, view: &PlayerView<'_>) -> Action {
        pick(&mut self.0, view.legal_actions())
    }
}

/// A uniform choice among `actions`, which must not be empty.
pub(crate) fn pick(rng: &mut Rng, actions: impl Iterator<Item = Action>) -> Action {
    let actions: Vec<_> = actions.collect();
    actions[rng.below(actions.len())]
}
