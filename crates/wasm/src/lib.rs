//! Browser bindings: one person in seat 0 against, and beside, three bots.
//!
//! Values cross as JSON; `web/src/lib/engine.ts` has the matching types. Tiles
//! and actions use the replay notation (`63`, `63l`, `x`). Other players' tiles
//! never leave this crate before the round is over.

use am_domino_ai::{Bot, BotKind};
use am_domino_core::{Action, Arm, Board, Match, Phase, Reason, RoundEnd, Ruleset, Seat, Status};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// The seat of the person playing.
pub const HUMAN: Seat = Seat::ALL[0];

/// Everything the page may show.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct State {
    status: &'static str,
    /// Winning team, once the match is over.
    winner: Option<usize>,
    /// Number of the round, from 1.
    round: usize,
    turn: usize,
    scores: [u32; 2],
    round_points: [u32; 2],
    hand: Vec<String>,
    hand_sizes: [usize; 4],
    opening: Option<String>,
    /// Tiles on each arm from the centre out, as `[inner, outer]` halves.
    arms: [Vec<[u8; 2]>; 4],
    /// The arm of each of those tiles, in the order they were played.
    order: Vec<usize>,
    /// Suits each arm accepts now.
    open: [Option<u8>; 4],
    count: u32,
    /// The person's legal actions, without duplicates of the same play.
    legal: Vec<String>,
    /// Every hand, only once the round is over.
    hands: Option<[Vec<String>; 4]>,
    end: Option<End>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase", tag = "kind")]
enum End {
    Out { seat: usize, double: bool },
    Blocked { winner: Option<usize> },
}

/// What one turn did.
#[derive(Serialize, Debug)]
struct Step {
    seat: usize,
    action: String,
    events: Vec<Event>,
}

#[derive(Serialize, Debug)]
struct Event {
    team: usize,
    points: u32,
    reason: &'static str,
}

/// A match in progress.
#[wasm_bindgen]
pub struct Game {
    game: Match,
    bots: [Box<dyn Bot>; 4],
}

#[wasm_bindgen]
impl Game {
    /// Starts a match.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64) -> Result<Game, JsError> {
        Ok(Self::with(Match::new(Ruleset::AMAZONAS, seed)?))
    }

    /// Picks up a match saved with [`replay`](Self::replay).
    pub fn resume(replay: &str) -> Result<Game, JsError> {
        Ok(Self::with(replay.parse()?))
    }

    /// The match so far, as text.
    pub fn replay(&self) -> String {
        self.game.to_string()
    }

    /// What the page may show, as JSON.
    pub fn state(&self) -> String {
        json(&self.snapshot())
    }

    /// Plays the person's turn; returns the step as JSON.
    pub fn play(&mut self, action: &str) -> Result<String, JsError> {
        let action = action.parse().map_err(|()| JsError::new("malformed action"))?;
        if self.game.round().turn() != HUMAN {
            return Err(JsError::new("it isn't the person's turn"));
        }
        Ok(json(&self.step(action)?))
    }

    /// Lets the bot whose turn it is play; returns the step as JSON.
    #[wasm_bindgen(js_name = botTurn)]
    pub fn bot_turn(&mut self) -> Result<String, JsError> {
        let seat = self.game.round().turn();
        if seat == HUMAN || self.game.status() != Status::Playing {
            return Err(JsError::new("it isn't a bot's turn"));
        }
        let action = self.bots[seat.index()].choose(&self.game.view(seat));
        Ok(json(&self.step(action)?))
    }

    /// Deals the next round.
    #[wasm_bindgen(js_name = nextRound)]
    pub fn next_round(&mut self) -> Result<(), JsError> {
        self.game.next_round().map_err(|_| JsError::new("the round isn't over"))
    }
}

impl Game {
    fn with(game: Match) -> Game {
        let seed = game.seed();
        Game { game, bots: Seat::ALL.map(|_| BotKind::Heuristic.build(seed)) }
    }

    fn step(&mut self, action: Action) -> Result<Step, am_domino_core::IllegalAction> {
        let seat = self.game.round().turn().index();
        let events = self.game.apply(action)?;
        let events = events.iter().map(|event| Event {
            team: event.team.index(),
            points: event.points,
            reason: reason(event.reason),
        });
        Ok(Step { seat, action: action.to_string(), events: events.collect() })
    }

    fn snapshot(&self) -> State {
        let round = self.game.round();
        let view = self.game.view(HUMAN);
        let (status, winner) = match self.game.status() {
            Status::Playing => ("playing", None),
            Status::RoundOver => ("roundOver", None),
            Status::MatchOver(team) => ("matchOver", Some(team.index())),
        };
        let end = match view.phase {
            Phase::Finished(RoundEnd::Out { seat, double }) => {
                Some(End::Out { seat: seat.index(), double })
            }
            Phase::Finished(RoundEnd::Blocked { winner }) => {
                Some(End::Blocked { winner: winner.map(|team| team.index()) })
            }
            _ => None,
        };
        let (arms, order) = arms(view.history.iter().map(|turn| turn.action));
        let names = |tiles: am_domino_core::TileSet| tiles.iter().map(|t| t.to_string()).collect();
        State {
            status,
            winner,
            round: self.game.rounds().len(),
            turn: view.turn.index(),
            scores: view.scores,
            round_points: round.points(),
            hand: names(view.hand),
            hand_sizes: view.hand_sizes.map(usize::from),
            opening: view.board.opening().map(|t| t.to_string()),
            arms,
            order,
            open: Arm::ALL.map(|arm| view.board.open_suit(arm)),
            count: view.board.count(),
            legal: distinct(&view.board, view.legal_actions()),
            hands: end.is_some().then(|| Seat::ALL.map(|seat| names(round.hand(seat)))),
            end,
        }
    }
}

/// The halves on each arm, in the order and direction they were laid, and the
/// arm each tile in turn went to.
fn arms(actions: impl Iterator<Item = Action>) -> ([Vec<[u8; 2]>; 4], Vec<usize>) {
    let mut board = Board::default();
    let mut arms: [Vec<[u8; 2]>; 4] = Default::default();
    let mut order = Vec::new();
    for action in actions {
        if let Action::Play(tile, arm) = action
            && let Some(inner) = board.open_suit(arm)
            && let Some(outer) = tile.other(inner)
        {
            arms[arm as usize].push([inner, outer]);
            order.push(arm as usize);
        }
        board = board.after(action).unwrap_or(board);
    }
    (arms, order)
}

/// Drops plays that only differ by an arm that makes no difference.
fn distinct(board: &Board, actions: impl Iterator<Item = Action>) -> Vec<String> {
    let mut kept: Vec<Action> = Vec::new();
    for action in actions {
        let same = |other: &Action| match (action, *other) {
            (Action::Play(a, x), Action::Play(b, y)) => a == b && board.same_play(x, y),
            _ => false,
        };
        if !kept.iter().any(same) {
            kept.push(action);
        }
    }
    kept.iter().map(Action::to_string).collect()
}

const fn reason(reason: Reason) -> &'static str {
    match reason {
        Reason::Ends => "ends",
        Reason::Pass => "pass",
        Reason::Galo => "galo",
        Reason::NoDouble => "noDouble",
        Reason::Out => "out",
        Reason::DoubleOut => "doubleOut",
        Reason::Blocked => "blocked",
    }
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("plain data always serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use am_domino_core::Tile;

    /// Plays whole matches the way the page does, checking every state shown.
    fn matches(seeds: std::ops::Range<u64>, mut check: impl FnMut(&Game, &State)) {
        for seed in seeds {
            let mut game = Game::with(Match::new(Ruleset::AMAZONAS, seed).unwrap());
            loop {
                let state = game.snapshot();
                check(&game, &state);
                match state.status {
                    "playing" if state.turn == HUMAN.index() => {
                        let choice = state.legal[seed as usize % state.legal.len()].parse();
                        game.step(choice.unwrap()).unwrap();
                    }
                    "playing" => drop(game.bot_turn()),
                    "roundOver" => drop(game.next_round()),
                    _ => break,
                }
            }
        }
    }

    #[test]
    fn hidden_tiles_stay_hidden_until_the_round_is_over() {
        matches(0..100, |game, state| {
            let over = state.status != "playing";
            assert_eq!(state.hands.is_some(), over);
            assert_eq!(state.end.is_some(), over);
            assert_eq!(state.hand.len(), state.hand_sizes[0]);
            if !over && state.turn != HUMAN.index() {
                assert!(state.legal.is_empty(), "the choices would give a hand away");
            }
            // Nothing else in the JSON may tell two deals apart: every tile named
            // is in the person's hand, on the table, or an action of theirs.
            let board = game.game.round().board();
            let hidden = game.game.view(HUMAN).unseen();
            let shown: Vec<Tile> = state
                .arms
                .iter()
                .flatten()
                .filter_map(|[a, b]| Tile::new(*a, *b))
                .chain(state.opening.iter().map(|t| t.parse().unwrap()))
                .collect();
            assert_eq!(shown.len(), board.played().len());
            assert!(shown.iter().all(|t| board.played().contains(*t) && !hidden.contains(*t)));
        });
    }

    #[test]
    fn arms_join_half_to_half() {
        matches(0..100, |_, state| {
            for (arm, open) in state.arms.iter().zip(state.open) {
                let Some(opening) = &state.opening else { continue };
                let mut joint = opening.as_bytes()[0] - b'0';
                for [inner, outer] in arm {
                    assert_eq!(*inner, joint);
                    joint = *outer;
                }
                assert!(open.is_none_or(|suit| suit == joint));
                assert!(arm.is_empty() || open.is_some());
            }
        });
    }

    #[test]
    fn equal_choices_are_offered_once() {
        let game = Game::with("am-domino 1\nrules target=200 multiple=5 pass=20 galo=50 no-double=20 double-out=20 reshuffle=5 opening-scores=no\nseed 42\n66".parse().unwrap());
        let board = game.game.round().board();
        let all = game.game.round().legal_actions().collect::<Vec<_>>();
        let kept = distinct(board, all.iter().copied());
        assert_eq!(kept.len() * 2, all.len(), "left and right are the same on a bare double");
        assert!(kept.iter().all(|action| action.ends_with('l')));
    }

    #[test]
    fn a_saved_match_resumes_where_it_was() {
        matches(0..20, |game, state| {
            let resumed = Game::with(game.replay().parse().unwrap());
            assert_eq!(json(&resumed.snapshot()), json(state));
        });
    }
}
