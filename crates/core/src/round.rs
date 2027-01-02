use std::fmt;

use crate::{Arm, Board, Rng, Ruleset, Seat, Team, Tile, TileSet};

/// Something a player does on their turn.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    /// Start the round with a double.
    Open(Tile),
    /// Join a tile to an arm.
    Play(Tile, Arm),
    /// Give up the turn. Legal only when nothing can be played.
    Pass,
}

/// Who starts a round, and with what.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Opening {
    /// Whoever holds the 6-6 starts with it.
    DoubleSix,
    /// This seat starts with any double; without one, the turn moves on.
    AnyDouble(Seat),
}

/// How a round ended.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RoundEnd {
    /// A player ran out of tiles (*batida*).
    Out {
        /// The player who went out.
        seat: Seat,
        /// Whether the last tile was a double.
        double: bool,
    },
    /// Nobody can play (*jogo fechado*).
    Blocked {
        /// The partnership holding fewer pips, or `None` on a tie.
        winner: Option<Team>,
    },
}

/// Stage of a round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase {
    /// Waiting for the 6-6.
    OpeningSix,
    /// Waiting for any double.
    OpeningDouble,
    /// Tiles are being joined.
    Playing,
    /// The round is over.
    Finished(RoundEnd),
}

/// Why points were awarded.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Reason {
    /// The ends summed to a multiple of five.
    Ends,
    /// An opponent passed.
    Pass,
    /// The other three players passed.
    Galo,
    /// An opponent had to open and held no double.
    NoDouble,
    /// Went out; the opponents' pips.
    Out,
    /// Went out with a double.
    DoubleOut,
    /// Won a blocked round; the opponents' pips.
    Blocked,
}

/// Points awarded to a partnership.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScoreEvent {
    /// Who scored.
    pub team: Team,
    /// How much; never zero.
    pub points: u32,
    /// What for.
    pub reason: Reason,
}

/// Everything scored by one action, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScoreEvents([Option<ScoreEvent>; 4]);

impl ScoreEvents {
    /// The events, in order.
    pub fn iter(&self) -> impl Iterator<Item = ScoreEvent> + '_ {
        self.0.iter().flatten().copied()
    }
}

/// The action isn't allowed in this position.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IllegalAction(pub Action);

impl fmt::Display for IllegalAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "illegal action: {:?}", self.0)
    }
}

impl std::error::Error for IllegalAction {}

/// The tiles in `hand` that may be played now.
pub(crate) fn playable(hand: TileSet, board: &Board, phase: Phase) -> TileSet {
    hand.intersection(match phase {
        Phase::OpeningSix => TileSet::from_iter([Tile::DOUBLE_SIX]),
        Phase::OpeningDouble => TileSet::DOUBLES,
        Phase::Playing => board.fitting(),
        Phase::Finished(_) => TileSet::EMPTY,
    })
}

/// Every legal action for the player to move, holding `hand`.
pub(crate) fn legal_actions(
    hand: TileSet,
    board: Board,
    phase: Phase,
) -> impl Iterator<Item = Action> {
    let playable = playable(hand, &board, phase);
    let must_pass = playable.is_empty() && !matches!(phase, Phase::Finished(_));
    playable
        .iter()
        .flat_map(move |tile| {
            if phase == Phase::Playing {
                Arm::ALL.map(|arm| board.accepts(tile, arm).then_some(Action::Play(tile, arm)))
            } else {
                [Some(Action::Open(tile)), None, None, None]
            }
        })
        .flatten()
        .chain(must_pass.then_some(Action::Pass))
}

/// Full state of one round, hidden hands included.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Round {
    hands: [TileSet; 4],
    board: Board,
    turn: Seat,
    phase: Phase,
    passes: u8,
    points: [u32; 2],
}

impl Round {
    /// Deals seven tiles each, reshuffling while any hand has too many doubles.
    ///
    /// `rules` must be [valid](Ruleset::validate); otherwise this may not return.
    pub fn deal(rules: &Ruleset, rng: &mut Rng) -> [TileSet; 4] {
        let mut tiles: Vec<Tile> = TileSet::FULL.iter().collect();
        loop {
            rng.shuffle(&mut tiles);
            let mut dealt = tiles.chunks(7).map(|hand| hand.iter().copied().collect());
            let hands: [TileSet; 4] = std::array::from_fn(|_| dealt.next().unwrap_or_default());
            let limit = usize::from(rules.reshuffle);
            if hands.iter().all(|h| h.intersection(TileSet::DOUBLES).len() < limit) {
                return hands;
            }
        }
    }

    /// Starts a round from these hands, which need not be full: smaller ones are
    /// handy for puzzles and endgame tests.
    ///
    /// # Panics
    ///
    /// If nobody holds a tile that could open the round.
    pub fn new(hands: [TileSet; 4], opening: Opening) -> Round {
        let holds = |set: TileSet| move |s: &Seat| !hands[s.index()].intersection(set).is_empty();
        let (turn, phase) = match opening {
            Opening::DoubleSix => {
                let six = TileSet::from_iter([Tile::DOUBLE_SIX]);
                let holder = Seat::ALL.into_iter().find(holds(six));
                (holder.expect("somebody holds the 6-6"), Phase::OpeningSix)
            }
            Opening::AnyDouble(seat) => {
                assert!(Seat::ALL.iter().any(holds(TileSet::DOUBLES)), "somebody holds a double");
                (seat, Phase::OpeningDouble)
            }
        };
        Round { hands, board: Board::default(), turn, phase, passes: 0, points: [0; 2] }
    }

    /// A round under way, with no points scored yet.
    pub(crate) const fn resume(
        hands: [TileSet; 4],
        board: Board,
        turn: Seat,
        phase: Phase,
        passes: u8,
    ) -> Round {
        Round { hands, board, turn, phase, passes, points: [0; 2] }
    }

    /// The tiles `seat` holds.
    pub const fn hand(&self, seat: Seat) -> TileSet {
        self.hands[seat.index()]
    }

    /// The layout.
    pub const fn board(&self) -> &Board {
        &self.board
    }

    /// Whose turn it is. Meaningless once the round is finished.
    pub const fn turn(&self) -> Seat {
        self.turn
    }

    /// Stage of the round.
    pub const fn phase(&self) -> Phase {
        self.phase
    }

    /// Passes since the last tile whose points aren't awarded yet, 0 to 2.
    ///
    /// They are settled by the next tile, or replaced by a galo on the third.
    pub const fn pending_passes(&self) -> u8 {
        self.passes
    }

    /// Points scored this round, by team index.
    pub const fn points(&self) -> [u32; 2] {
        self.points
    }

    /// Every legal action for the player to move; empty once finished.
    pub fn legal_actions(&self) -> impl Iterator<Item = Action> + use<> {
        legal_actions(self.hand(self.turn), self.board, self.phase)
    }

    /// Plays `action` for the player to move. On error nothing changes.
    pub fn apply(&mut self, rules: &Ruleset, action: Action) -> Result<ScoreEvents, IllegalAction> {
        let playable = playable(self.hand(self.turn), &self.board, self.phase);
        let mut events = Scorer::default();
        let tile = match (action, self.phase) {
            (_, Phase::Finished(_)) => return Err(IllegalAction(action)),
            (Action::Pass, _) if playable.is_empty() => {
                self.pass(rules, &mut events);
                return Ok(self.award(events));
            }
            (Action::Open(tile), Phase::OpeningSix | Phase::OpeningDouble)
                if playable.contains(tile) =>
            {
                self.board.open(tile);
                self.phase = Phase::Playing;
                tile
            }
            (Action::Play(tile, arm), Phase::Playing)
                if playable.contains(tile) && self.board.join(tile, arm) =>
            {
                tile
            }
            _ => return Err(IllegalAction(action)),
        };

        for back in (1..=self.passes).rev() {
            events.add(self.turn.after(4 - back).team().opponent(), rules.pass, Reason::Pass);
        }
        self.passes = 0;
        self.hands[self.turn.index()].remove(tile);

        let team = self.turn.team();
        events.add(team, rules.ends_points(action, &self.board), Reason::Ends);
        if self.hand(self.turn).is_empty() {
            let double = tile.is_double();
            if double {
                events.add(team, rules.double_out, Reason::DoubleOut);
            } else {
                let pips = rules.round_down(self.team_pips(team.opponent()));
                events.add(team, pips, Reason::Out);
            }
            self.phase = Phase::Finished(RoundEnd::Out { seat: self.turn, double });
        } else if self.is_blocked() {
            let [a, b] = Team::ALL.map(|team| self.team_pips(team));
            let winner = match a.cmp(&b) {
                std::cmp::Ordering::Less => Some(Team::ALL[0]),
                std::cmp::Ordering::Greater => Some(Team::ALL[1]),
                std::cmp::Ordering::Equal => None,
            };
            if let Some(team) = winner {
                events.add(team, rules.round_down(a.max(b)), Reason::Blocked);
            }
            self.phase = Phase::Finished(RoundEnd::Blocked { winner });
        } else {
            self.turn = self.turn.next();
        }
        Ok(self.award(events))
    }

    fn pass(&mut self, rules: &Ruleset, events: &mut Scorer) {
        let opponents = self.turn.team().opponent();
        self.turn = self.turn.next();
        if self.phase != Phase::Playing {
            events.add(opponents, rules.no_double, Reason::NoDouble);
        } else if self.passes < 2 {
            self.passes += 1;
        } else {
            // Third pass in a row: the turn is back with whoever played last,
            // who can play, or the round would already have ended as blocked.
            self.passes = 0;
            events.add(self.turn.team(), rules.galo, Reason::Galo);
        }
    }

    fn award(&mut self, events: Scorer) -> ScoreEvents {
        for event in events.events.iter() {
            self.points[event.team.index()] += event.points;
        }
        events.events
    }

    fn team_pips(&self, team: Team) -> u32 {
        team.seats().into_iter().map(|seat| self.hand(seat).pips()).sum()
    }

    fn is_blocked(&self) -> bool {
        let held = self.hands.into_iter().fold(TileSet::EMPTY, TileSet::union);
        held.intersection(self.board.fitting()).is_empty()
    }
}

/// Collects events; one action causes at most two passes, one count and one end.
#[derive(Default)]
struct Scorer {
    events: ScoreEvents,
    len: usize,
}

impl Scorer {
    fn add(&mut self, team: Team, points: impl Into<u32>, reason: Reason) {
        let points = points.into();
        if points > 0 {
            self.events.0[self.len] = Some(ScoreEvent { team, points, reason });
            self.len += 1;
        }
    }
}
