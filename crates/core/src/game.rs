use crate::{
    Action, IllegalAction, Opening, Phase, PlayerView, Rng, Round, RoundEnd, Ruleset, RulesetError,
    ScoreEvents, Seat, Team,
};

/// An action and who took it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Turn {
    /// The player.
    pub seat: Seat,
    /// What they did.
    pub action: Action,
}

/// Where a match stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// A round is being played.
    Playing,
    /// The round is over; call [`Match::next_round`].
    RoundOver,
    /// This partnership won.
    MatchOver(Team),
}

/// A match: rounds until a partnership wins at the target score.
///
/// The `n`-th deal depends only on the seed and `n`, never on how earlier rounds
/// went, so two sets of players can be compared on the same tiles.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Match {
    rules: Ruleset,
    seed: u64,
    before: [u32; 2],
    round: Round,
    rounds: Vec<Vec<Turn>>,
}

impl Match {
    /// Deals the first round.
    pub fn new(rules: Ruleset, seed: u64) -> Result<Match, RulesetError> {
        rules.validate()?;
        let hands = Round::deal(&rules, &mut Rng::stream(seed, 0));
        Ok(Match {
            rules,
            seed,
            before: [0; 2],
            round: Round::new(hands, Opening::DoubleSix),
            rounds: vec![Vec::new()],
        })
    }

    /// The rules in force.
    pub const fn rules(&self) -> &Ruleset {
        &self.rules
    }

    /// The seed every deal comes from.
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// The current round, hidden hands included.
    pub const fn round(&self) -> &Round {
        &self.round
    }

    /// Every turn of every round so far, the current one last.
    pub fn rounds(&self) -> &[Vec<Turn>] {
        &self.rounds
    }

    /// Match score by team index, the current round included.
    pub fn scores(&self) -> [u32; 2] {
        let points = self.round.points();
        [self.before[0] + points[0], self.before[1] + points[1]]
    }

    /// Where the match stands. The target is checked only between rounds; if
    /// both sides are past it the higher score wins, and a tie plays on.
    pub fn status(&self) -> Status {
        if !matches!(self.round.phase(), Phase::Finished(_)) {
            return Status::Playing;
        }
        let [a, b] = self.scores();
        if a == b || a.max(b) < u32::from(self.rules.target) {
            Status::RoundOver
        } else {
            Status::MatchOver(Team::ALL[usize::from(b > a)])
        }
    }

    /// Plays `action` for the player to move. On error nothing changes.
    pub fn apply(&mut self, action: Action) -> Result<ScoreEvents, IllegalAction> {
        let seat = self.round.turn();
        let events = self.round.apply(&self.rules, action)?;
        if let Some(turns) = self.rounds.last_mut() {
            turns.push(Turn { seat, action });
        }
        Ok(events)
    }

    /// Deals the next round. Fails with the current status unless it is
    /// [`Status::RoundOver`].
    pub fn next_round(&mut self) -> Result<(), Status> {
        let opening = match (self.status(), self.round.phase()) {
            (Status::RoundOver, Phase::Finished(RoundEnd::Out { seat, .. })) => {
                Opening::AnyDouble(seat)
            }
            (Status::RoundOver, _) => Opening::DoubleSix,
            (status, _) => return Err(status),
        };
        let mut rng = Rng::stream(self.seed, self.rounds.len() as u64);
        let hands = Round::deal(&self.rules, &mut rng);
        self.before = self.scores();
        self.round = Round::new(hands, opening);
        self.rounds.push(Vec::new());
        Ok(())
    }

    /// What `seat` may know right now.
    pub fn view(&self, seat: Seat) -> PlayerView<'_> {
        PlayerView {
            rules: &self.rules,
            seat,
            hand: self.round.hand(seat),
            hand_sizes: Seat::ALL.map(|s| self.round.hand(s).len() as u8),
            board: *self.round.board(),
            turn: self.round.turn(),
            phase: self.round.phase(),
            pending_passes: self.round.pending_passes(),
            scores: self.scores(),
            history: self.rounds.last().map_or(&[], Vec::as_slice),
        }
    }
}
