//! Browser bindings: one person in seat 0 against, and beside, three bots.
//!
//! Values cross as JSON; `web/src/lib/engine.ts` has the matching types. Tiles
//! and actions use the replay notation (`63`, `63l`, `x`). Other players' tiles
//! never leave this crate before the round is over.

use am_domino_ai::BotKind;
use am_domino_core::{
    Action, Arm, Board, Match, Phase, Reason, RoundEnd, Ruleset, ScoreEvent, ScoreEvents, Seat,
    Status, Tile, TileSet,
};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// The seat of the person playing.
pub const HUMAN: Seat = Seat::ALL[0];

/// Everything the page may show.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct State {
    status: &'static str,
    /// Score that wins the match.
    target: u16,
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

/// A round as the people at the table saw it.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Played {
    plays: Vec<Play>,
    /// Match score after the last of them.
    scores: [u32; 2],
    /// The hands it began with, only once the round is over.
    hands: Option<[Vec<String>; 4]>,
    end: Option<End>,
}

#[derive(Serialize, Debug)]
struct Play {
    seat: usize,
    /// The half that was joined, then the exposed one; nothing for a pass.
    tile: Option<[u8; 2]>,
    /// The tile it was joined to, if another end showed the same number.
    on: Option<String>,
    /// Whether nothing else could be played. Only told once the round is over,
    /// because it says what the player didn't hold.
    forced: bool,
    events: Vec<Event>,
}

/// A match in progress.
#[wasm_bindgen]
pub struct Game(Match);

#[wasm_bindgen]
impl Game {
    /// Starts a match won at `target` points.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, target: u16) -> Result<Game, JsError> {
        Ok(Game(Match::new(Ruleset { target, ..Ruleset::AMAZONAS }, seed)?))
    }

    /// Picks up a match saved with [`replay`](Self::replay).
    pub fn resume(replay: &str) -> Result<Game, JsError> {
        Ok(Game(replay.parse()?))
    }

    /// The match so far, as text.
    pub fn replay(&self) -> String {
        self.0.to_string()
    }

    /// What the page may show, as JSON.
    pub fn state(&self) -> String {
        json(&self.snapshot())
    }

    /// Every round so far, play by play, as JSON.
    pub fn history(&self) -> String {
        json(&self.played())
    }

    /// Plays `action` for whoever's turn it is; returns the step as JSON.
    pub fn play(&mut self, action: &str) -> Result<String, JsError> {
        let action = action.parse().map_err(|()| JsError::new("malformed action"))?;
        Ok(json(&self.step(action)?))
    }

    /// What the bot called `name` would do in the place of whoever's turn it is.
    /// Changes nothing, and always gives the same answer for the same match.
    #[wasm_bindgen(js_name = botAction)]
    pub fn bot_action(&self, name: &str) -> Result<String, JsError> {
        if self.0.status() != Status::Playing {
            return Err(JsError::new("the round is over"));
        }
        let view = self.0.view(self.0.round().turn());
        let mut bot = name.parse::<BotKind>()?.build(self.0.seed());
        Ok(bot.choose(&view).to_string())
    }

    /// Deals the next round.
    #[wasm_bindgen(js_name = nextRound)]
    pub fn next_round(&mut self) -> Result<(), JsError> {
        self.0.next_round().map_err(|_| JsError::new("the round isn't over"))
    }
}

impl Game {
    fn step(&mut self, action: Action) -> Result<Step, am_domino_core::IllegalAction> {
        let seat = self.0.round().turn().index();
        let events = named(self.0.apply(action)?);
        Ok(Step { seat, action: action.to_string(), events })
    }

    fn played(&self) -> Vec<Played> {
        let mut game = Match::new(*self.0.rules(), self.0.seed()).expect("it began like this");
        let mut played = Vec::new();
        for (index, turns) in self.0.rounds().iter().enumerate() {
            if index > 0 {
                game.next_round().expect("every round but the last is over");
            }
            let hands = self.0.deals()[index];
            game.set_hands(hands).expect("these were dealt");
            let mut plays = Vec::new();
            // The newest tile of each arm, if it has one.
            let mut tips: [Option<Tile>; 4] = [None; 4];
            for turn in turns {
                let board = *game.round().board();
                let forced = distinct(&board, game.round().legal_actions()).len() == 1;
                let (tile, on) = match turn.action {
                    Action::Open(tile) => (Some([tile.hi(), tile.lo()]), None),
                    Action::Play(tile, arm) => {
                        let inner = board.open_suit(arm).expect("it was played there");
                        let outer = tile.other(inner).expect("it fitted there");
                        let tip = tips[arm as usize];
                        let twin = |other: &Arm| {
                            board.open_suit(*other) == Some(inner) && tips[*other as usize] != tip
                        };
                        let on = Arm::ALL.iter().any(twin).then(|| tip.or(board.opening()));
                        tips[arm as usize] = Some(tile);
                        (Some([inner, outer]), on.flatten().map(|tile| tile.to_string()))
                    }
                    Action::Pass => (None, None),
                };
                let events = named(game.apply(turn.action).expect("it was legal"));
                plays.push(Play { seat: turn.seat.index(), tile, on, forced, events });
            }
            let end = end(game.round().phase());
            if end.is_none() {
                plays.iter_mut().for_each(|play| play.forced = false);
            }
            let hands = end.is_some().then(|| hands.map(names));
            played.push(Played { plays, scores: game.scores(), hands, end });
        }
        played
    }

    fn snapshot(&self) -> State {
        let round = self.0.round();
        let view = self.0.view(HUMAN);
        let (status, winner) = match self.0.status() {
            Status::Playing => ("playing", None),
            Status::RoundOver => ("roundOver", None),
            Status::MatchOver(team) => ("matchOver", Some(team.index())),
        };
        let end = end(view.phase);
        let (arms, order) = arms(view.history.iter().map(|turn| turn.action));
        State {
            status,
            target: self.0.rules().target,
            winner,
            round: self.0.rounds().len(),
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

fn names(tiles: TileSet) -> Vec<String> {
    tiles.iter().map(|tile| tile.to_string()).collect()
}

fn named(events: ScoreEvents) -> Vec<Event> {
    let name = |event: ScoreEvent| Event {
        team: event.team.index(),
        points: event.points,
        reason: reason(event.reason),
    };
    events.iter().map(name).collect()
}

fn end(phase: Phase) -> Option<End> {
    match phase {
        Phase::Finished(RoundEnd::Out { seat, double }) => {
            Some(End::Out { seat: seat.index(), double })
        }
        Phase::Finished(RoundEnd::Blocked { winner }) => {
            Some(End::Blocked { winner: winner.map(|team| team.index()) })
        }
        _ => None,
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

    /// Plays whole matches the way the page does, checking every state shown.
    fn matches(seeds: std::ops::Range<u64>, mut check: impl FnMut(&Game, &State)) {
        for seed in seeds {
            let mut game = Game(Match::new(Ruleset::AMAZONAS, seed).unwrap());
            loop {
                let state = game.snapshot();
                check(&game, &state);
                match state.status {
                    "playing" if state.turn == HUMAN.index() => {
                        let choice = state.legal[seed as usize % state.legal.len()].parse();
                        game.step(choice.unwrap()).unwrap();
                    }
                    "playing" => {
                        let choice = game.bot_action("heuristic").unwrap();
                        game.step(choice.parse().unwrap()).unwrap();
                    }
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
            let board = game.0.round().board();
            let hidden = game.0.view(HUMAN).unseen();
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
        let game = Game("am-domino 1\nrules target=200 multiple=5 pass=20 galo=50 no-double=20 double-out=20 reshuffle=5 opening-scores=no\nseed 42\n66".parse().unwrap());
        let board = game.0.round().board();
        let all = game.0.round().legal_actions().collect::<Vec<_>>();
        let kept = distinct(board, all.iter().copied());
        assert_eq!(kept.len() * 2, all.len(), "left and right are the same on a bare double");
        assert!(kept.iter().all(|action| action.ends_with('l')));
    }

    /// From what the history says alone, each play can only have been one thing.
    #[test]
    fn the_history_tells_the_match_exactly() {
        matches(0..40, |game, state| {
            let history = game.played();
            assert_eq!(history.len(), state.round);
            assert_eq!(history.last().unwrap().scores, state.scores);
            let mut copy = Match::new(*game.0.rules(), game.0.seed()).unwrap();
            for (index, round) in history.iter().enumerate() {
                if index > 0 {
                    copy.next_round().unwrap();
                }
                for play in &round.plays {
                    assert_eq!(play.seat, copy.round().turn().index());
                    let turns = copy.rounds().last().unwrap();
                    let (arms, _) = arms(turns.iter().map(|turn| turn.action));
                    let board = *copy.round().board();
                    let fits = |action: &Action| match (*action, play.tile) {
                        (Action::Pass, None) => true,
                        (Action::Open(tile), Some([a, b])) => Tile::new(a, b) == Some(tile),
                        (Action::Play(tile, arm), Some([inner, outer])) => {
                            let tip = arms[arm as usize].last().map(|[a, b]| Tile::new(*a, *b));
                            let tip = tip.unwrap_or(board.opening()).unwrap().to_string();
                            Tile::new(inner, outer) == Some(tile)
                                && board.open_suit(arm) == Some(inner)
                                && play.on.as_ref().is_none_or(|on| *on == tip)
                        }
                        _ => false,
                    };
                    let options: Vec<Action> = copy.round().legal_actions().filter(fits).collect();
                    // Empty arms of the opening double are all alike.
                    let alike = |action: &Action| match action {
                        Action::Play(_, arm) => arms[*arm as usize].is_empty(),
                        _ => false,
                    };
                    assert!(options.len() == 1 || options.iter().all(alike), "{options:?}");
                    let real = game.0.rounds()[index][turns.len()].action;
                    assert!(options.contains(&real));
                    let points = named(copy.apply(real).unwrap());
                    assert_eq!(json(&points), json(&play.events));
                }
                assert_eq!(round.scores, copy.scores());
            }
        });
    }

    #[test]
    fn the_history_keeps_hands_hidden_until_the_round_is_over() {
        let mut told = 0;
        matches(0..40, |game, state| {
            let history = game.played();
            let (now, before) = history.split_last().unwrap();
            assert!(before.iter().all(|round| round.hands.is_some() && round.end.is_some()));
            assert_eq!(now.hands.is_some(), state.status != "playing");
            assert_eq!(now.end.is_some(), state.status != "playing");
            if state.status == "playing" {
                assert!(now.plays.iter().all(|play| !play.forced));
            } else {
                told += now.plays.iter().filter(|play| play.forced && play.tile.is_some()).count();
            }
        });
        assert!(told > 0);
    }

    #[test]
    fn the_match_goes_to_the_chosen_target() {
        for target in [50, 200, 400] {
            let mut game = Game::new(3, target).unwrap();
            while game.snapshot().status != "matchOver" {
                if game.snapshot().status == "roundOver" {
                    assert!(game.snapshot().scores.iter().all(|score| *score < u32::from(target)));
                    game.next_round().unwrap();
                }
                let action = game.bot_action("greedy").unwrap();
                game.step(action.parse().unwrap()).unwrap();
            }
            let resumed = Game::resume(&game.replay()).unwrap().snapshot();
            assert_eq!(resumed.target, target);
            assert!(resumed.scores.iter().any(|score| *score >= u32::from(target)));
        }
    }

    #[test]
    fn a_saved_match_resumes_where_it_was() {
        matches(0..20, |game, state| {
            let resumed = Game(game.replay().parse().unwrap());
            assert_eq!(json(&resumed.snapshot()), json(state));
        });
    }
}
