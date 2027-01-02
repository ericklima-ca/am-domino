//! Checks the fast calculations against slow, obvious ones.

use std::collections::HashSet;

use am_domino_core::{
    Action, Arm, Match, Opening, Phase, PlayerView, Rng, Round, Ruleset, Seat, Status, Tile,
    TileSet, Turn,
};

use crate::BotKind;
use crate::belief::Belief;
use crate::deals::Deals;
use crate::habits::Habits;
use crate::public::Public;

const RULES: Ruleset = Ruleset::AMAZONAS;

/// Shows `check` every position of some matches between a mix of bots.
fn positions(seeds: u64, mut check: impl FnMut(&Match, &PlayerView<'_>)) {
    for seed in 0..seeds {
        let mut game = Match::new(RULES, seed).unwrap();
        let mut bots = [0, 1, 2, 1].map(|i| BotKind::ALL[i].build(seed));
        loop {
            match game.status() {
                Status::Playing => {
                    let seat = game.round().turn();
                    check(&game, &game.view(seat));
                    let action = bots[seat.index()].choose(&game.view(seat));
                    game.apply(action).unwrap();
                }
                Status::RoundOver => game.next_round().unwrap(),
                Status::MatchOver(_) => break,
            }
        }
    }
}

fn others(seat: Seat) -> [Seat; 3] {
    [seat.next(), seat.partner(), seat.after(3)]
}

/// The possible deals, by trying every holder for every tile.
fn by_hand(view: &PlayerView<'_>, public: &Public) -> HashSet<[TileSet; 4]> {
    let mut start = [TileSet::EMPTY; 4];
    start[view.seat.index()] = view.hand;
    let mut deals = HashSet::from([start]);
    for tile in view.unseen().iter() {
        let mut more = HashSet::new();
        for hands in &deals {
            for seat in others(view.seat).map(Seat::index) {
                let full = hands[seat].len() == usize::from(view.hand_sizes[seat]);
                if !full && !public.lacking[seat].contains(tile) {
                    let mut hands = *hands;
                    hands[seat].insert(tile);
                    more.insert(hands);
                }
            }
        }
        deals = more;
    }
    deals
}

#[test]
fn every_possible_deal_is_counted_exactly_once() {
    let (mut checked, mut largest) = (0, 0);
    positions(40, |_, view| {
        if view.unseen().len() <= 9 {
            let public = Public::now(view);
            let deals = Deals::new(view, &public);
            let all: HashSet<_> = (0..deals.count()).map(|i| deals.nth(i)).collect();
            assert_eq!(all.len(), deals.count() as usize, "a deal came up twice");
            assert_eq!(all, by_hand(view, &public));
            (checked, largest) = (checked + 1, largest.max(all.len()));
        }
    });
    assert!(checked > 100 && largest > 500, "{checked} {largest}");
}

#[test]
fn a_fresh_deal_has_every_way_to_split_the_tiles() {
    let game = Match::new(RULES, 1).unwrap();
    let view = game.view(Seat::ALL[0]);
    let deals = Deals::new(&view, &Public::now(&view));
    assert_eq!(deals.count(), 399_072_960); // 21! / 7!³
    for index in [0, 1, deals.count() / 2, deals.count() - 1] {
        let hands = deals.nth(index);
        assert!(hands.iter().all(|hand| hand.len() == 7));
        assert_eq!(hands.into_iter().fold(TileSet::EMPTY, TileSet::union), TileSet::FULL);
    }
}

#[test]
fn what_a_move_does_matches_trying_every_reply() {
    // One consideration at a time, so that the odds give it away.
    let none = Habits {
        points: 0.0,
        double: 0.0,
        pips: 0.0,
        passes: [0.0; 3],
        reply: 0.0,
        fitting: [0.0; 7],
        whims: 0.0,
    };
    let mut checked = 0;
    positions(30, |_, view| {
        let (public, next) = (Public::now(view), view.seat.next());
        let size = usize::from(view.hand_sizes[next.index()]);
        let tiles = view.hand.intersection(public.wanted());
        let (reply, first) =
            (Habits { reply: 0.1, ..none }, Habits { passes: [1.0, 0.0, 0.0], ..none });
        let replies = reply.moves(&RULES, &public, view.seat, tiles);
        for (reply, first) in replies.zip(first.moves(&RULES, &public, view.seat, tiles)) {
            let board = view.board.after(reply.action).unwrap();
            let mut possible = public.possible(next);
            possible.remove(reply.tile);
            let points = |tile: Tile| {
                let plays = Arm::ALL.map(|arm| Action::Play(tile, arm));
                let points = plays.map(|p| board.after(p).map_or(0, |b| RULES.ends_points(p, &b)));
                points.into_iter().max().unwrap_or(0)
            };
            let scoring = possible.iter().filter(|tile| points(*tile) > 0).count();
            let best = possible.iter().map(points).max().unwrap_or(0);
            let chance = |wanted| 1.0 - none_of(size, possible.len(), wanted);
            close(reply.odds.ln() / 0.1, f64::from(best) * chance(scoring));

            let fitting = possible.intersection(board.fitting()).len();
            close(first.odds.ln(), 1.0 - chance(fitting));
            assert_eq!(reply.fits, board.fitting().difference(board.played()));
            checked += 1;
        }
    });
    assert!(checked > 2000, "{checked}");
}

/// Chance that `drawn` of `total` tiles include none of `wanted`.
fn none_of(drawn: usize, total: usize, wanted: usize) -> f64 {
    (0..drawn).map(|i| (total - wanted).saturating_sub(i) as f64 / (total - i) as f64).product()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} {b}");
}

#[test]
fn distinct_actions_are_the_legal_ones_without_twins() {
    positions(30, |_, view| {
        let public = Public::now(view);
        let wanted = match view.phase {
            Phase::OpeningSix => return,
            _ => view.hand.intersection(public.wanted()),
        };
        let distinct: Vec<_> = public.actions(wanted).map(|(_, action, _)| action).collect();
        let same = |a: Action, b: Action| match (a, b) {
            (Action::Play(s, x), Action::Play(t, y)) => s == t && view.board.same_play(x, y),
            _ => a == b,
        };
        for legal in view.legal_actions().filter(|a| *a != Action::Pass) {
            assert_eq!(distinct.iter().filter(|a| same(**a, legal)).count(), 1);
        }
        assert!(distinct.iter().all(|a| view.legal_actions().any(|legal| legal == *a)));
    });
}

#[test]
fn chances_follow_bayes_rule() {
    let habits = Habits::default();
    let mut checked = 0;
    positions(12, |_, view| {
        if view.unseen().len() > 8 || view.history.is_empty() {
            return;
        }
        let belief = Belief::new(view, &habits, u32::MAX, &mut Rng::new(1));
        // The chance of the whole round so far, one turn at a time, had the
        // others been dealt these hands and everybody kept to their habits.
        let explain = |hands: &[TileSet; 4]| -> f64 {
            let mut hands = *hands;
            for turn in view.history {
                if let Action::Open(tile) | Action::Play(tile, _) = turn.action {
                    hands[turn.seat.index()].insert(tile);
                }
            }
            if hands.iter().any(|h| h.intersection(TileSet::DOUBLES).len() >= 5) {
                return 0.0;
            }
            let (mut public, mut chance) = (Public::start(view), 1.0);
            for Turn { seat, action } in view.history {
                let hand = &mut hands[seat.index()];
                let can = hand.intersection(public.wanted());
                if let Action::Open(tile) | Action::Play(tile, _) = *action {
                    if *seat != view.seat && *action != Action::Open(Tile::DOUBLE_SIX) {
                        let multipliers = habits.multipliers();
                        let odds: Vec<_> = habits
                            .moves(&RULES, &public, *seat, can)
                            .map(|what| {
                                let mut rest = *hand;
                                rest.remove(what.tile);
                                let same = match (what.action, *action) {
                                    (Action::Play(a, x), Action::Play(b, y)) => {
                                        a == b && public.board.same_play(x, y)
                                    }
                                    (a, b) => a == b,
                                };
                                (same, what.odds_with(rest, &multipliers))
                            })
                            .collect();
                        let chosen: Vec<_> = odds.iter().filter(|o| o.0).collect();
                        assert_eq!(chosen.len(), 1);
                        let all: f64 = odds.iter().map(|o| o.1).sum();
                        chance *= 0.9 * chosen[0].1 / all + 0.1 / odds.len() as f64;
                    }
                    hand.remove(tile);
                } else if !can.is_empty() {
                    return 0.0;
                }
                public.see(*seat, *action);
            }
            chance
        };
        let expected: Vec<_> =
            by_hand(view, &Public::now(view)).into_iter().map(|d| (d, explain(&d))).collect();
        let total: f64 = expected.iter().map(|(_, odds)| odds).sum();
        for (hands, odds) in expected {
            let found = belief.deals.iter().find(|(d, _)| *d == hands).map_or(0.0, |(_, c)| *c);
            assert!((found - odds / total).abs() < 1e-9, "{found} {}", odds / total);
        }
        checked += 1;
    });
    assert!(checked > 20, "{checked}");
}

#[test]
fn the_real_hands_are_never_ruled_out() {
    positions(60, |game, view| {
        let belief = Belief::new(view, &Habits::default(), 2000, &mut Rng::new(1));
        let total: f64 = belief.deals.iter().map(|(_, chance)| chance).sum();
        assert!((total - 1.0).abs() < 1e-9);
        if Deals::new(view, &Public::now(view)).count() <= 2000 {
            let real = Seat::ALL.map(|seat| game.round().hand(seat));
            assert!(belief.deals.iter().any(|(hands, _)| *hands == real), "{game}");
        }
    });
}

#[test]
fn samples_keep_to_the_chances() {
    let hands = |i: u8| [TileSet::from_iter([Tile::new(i, 0).unwrap()]); 4];
    let belief = Belief { deals: vec![(hands(0), 0.5), (hands(1), 0.3), (hands(2), 0.2)] };
    let sample = belief.sample(1000, &mut Rng::new(3));
    let count = |i| sample.iter().filter(|s| **s == hands(i)).count();
    assert_eq!([count(0), count(1), count(2)], [500, 300, 200]);
    assert_ne!(sample[..500], vec![hands(0); 500], "the order is random");
    assert!(Belief { deals: vec![] }.sample(10, &mut Rng::new(3)).is_empty());
}

#[test]
fn plays_give_hands_away() {
    // Seat 1 could have scored 15 with the 6-3 but joined the 6-1 instead.
    let tiles = |text: &str| text.split(' ').map(|t| t.parse().unwrap()).collect::<TileSet>();
    let hands = [
        "66 55 44 20 10 00 43",
        "61 41 31 11 51 42 32",
        "65 50 40 30 21 22 33",
        "63 62 60 64 52 53 54",
    ]
    .map(tiles);
    let mut round = Round::new(hands, Opening::AnyDouble(Seat::ALL[0]));
    let mut history = Vec::new();
    for word in ["66", "61l"] {
        let action = word.parse().unwrap();
        history.push(Turn { seat: round.turn(), action });
        round.apply(&RULES, action).unwrap();
    }
    let view = PlayerView {
        rules: &RULES,
        seat: Seat::ALL[0],
        hand: round.hand(Seat::ALL[0]),
        hand_sizes: Seat::ALL.map(|s| round.hand(s).len() as u8),
        board: *round.board(),
        turn: round.turn(),
        phase: round.phase(),
        pending_passes: 0,
        scores: [0; 2],
        history: &history,
    };
    let belief = Belief::new(&view, &Habits::default(), 20_000, &mut Rng::new(5));
    let chance = |tile: &str| -> f64 {
        let holds = |hands: &[TileSet; 4]| hands[1].contains(tile.parse().unwrap());
        belief.deals.iter().filter(|(hands, _)| holds(hands)).map(|(_, c)| c).sum()
    };
    // They probably lack the 6-3, and hold more ones than other tiles.
    assert!(chance("63") < 0.7 * chance("54"), "{} {}", chance("63"), chance("54"));
    assert!(chance("21") > 1.05 * chance("54"), "{} {}", chance("21"), chance("54"));
}
