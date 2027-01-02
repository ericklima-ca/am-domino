use crate::round::legal_actions;
use crate::{Action, Board, Phase, Round, Ruleset, Seat, TileSet, Turn};

/// Everything one player may know: their own hand and what happened in public.
///
/// This is the only thing a bot receives, so it cannot look at other hands.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerView<'a> {
    /// The rules in force.
    pub rules: &'a Ruleset,
    /// Whose view this is.
    pub seat: Seat,
    /// The tiles they hold.
    pub hand: TileSet,
    /// How many tiles each seat holds.
    pub hand_sizes: [u8; 4],
    /// The layout.
    pub board: Board,
    /// Whose turn it is.
    pub turn: Seat,
    /// Stage of the round.
    pub phase: Phase,
    /// See [`Round::pending_passes`](crate::Round::pending_passes).
    pub pending_passes: u8,
    /// Match score by team index, this round included.
    pub scores: [u32; 2],
    /// Every turn of this round, oldest first.
    pub history: &'a [Turn],
}

impl PlayerView<'_> {
    /// The player's legal actions; empty when it isn't their turn.
    pub fn legal_actions(&self) -> impl Iterator<Item = Action> + use<> {
        (self.turn == self.seat)
            .then(|| legal_actions(self.hand, self.board, self.phase))
            .into_iter()
            .flatten()
    }

    /// The round as it would stand if these were everybody's hands, with no points
    /// scored yet. For thinking ahead; `hands` should agree with the view.
    pub const fn imagine(&self, hands: [TileSet; 4]) -> Round {
        Round::resume(hands, self.board, self.turn, self.phase, self.pending_passes)
    }

    /// Tiles neither in this player's hand nor on the table.
    pub const fn unseen(&self) -> TileSet {
        TileSet::FULL.difference(self.hand).difference(self.board.played())
    }
}
