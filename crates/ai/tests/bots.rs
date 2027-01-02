//! The bots, and what they deduce from public play.

use am_domino_ai::{Bot, BotKind, Greedy, Heuristic, Knowledge, Search, Settings, Weights};
use am_domino_core::{
    Action, Match, Opening, Phase, PlayerView, Round, Ruleset, Seat, Status, TileSet, Turn,
};

const RULES: Ruleset = Ruleset::AMAZONAS;
const ME: Seat = Seat::ALL[0];

fn tiles(text: &str) -> TileSet {
    text.split_whitespace().map(|t| t.parse().unwrap()).collect()
}

fn action(text: &str) -> Action {
    text.parse().unwrap()
}

/// Plays `actions` from a hand-made deal; seat 0 opens.
fn position(hands: [&str; 4], actions: &str) -> (Round, Vec<Turn>) {
    let mut round = Round::new(hands.map(tiles), Opening::AnyDouble(ME));
    let mut history = Vec::new();
    for word in actions.split_whitespace() {
        history.push(Turn { seat: round.turn(), action: action(word) });
        round.apply(&RULES, action(word)).unwrap();
    }
    (round, history)
}

fn view<'a>((round, history): &'a (Round, Vec<Turn>), seat: Seat) -> PlayerView<'a> {
    PlayerView {
        rules: &RULES,
        seat,
        hand: round.hand(seat),
        hand_sizes: Seat::ALL.map(|s| round.hand(s).len() as u8),
        board: *round.board(),
        turn: round.turn(),
        phase: round.phase(),
        pending_passes: round.pending_passes(),
        scores: round.points(),
        history,
    }
}

#[test]
fn what_a_player_might_hold_always_includes_what_they_do_hold() {
    let mut narrowed = 0;
    for seed in 0..300 {
        let mut game = Match::new(RULES, seed).unwrap();
        // A different bot in every seat, so that play is varied.
        let mut bots = [0, 1, 2, 0].map(|i| BotKind::ALL[i].build(seed));
        loop {
            match game.status() {
                Status::Playing => {
                    for seat in Seat::ALL {
                        let view = game.view(seat);
                        let knowledge = Knowledge::new(&view);
                        assert_eq!(knowledge.possible(seat), view.hand);
                        for other in Seat::ALL {
                            let possible = knowledge.possible(other);
                            let real = game.round().hand(other);
                            assert!(real.difference(possible).is_empty(), "{game}");
                            narrowed += u32::from(other != seat && possible != view.unseen());
                        }
                    }
                    let seat = game.round().turn();
                    let choice = bots[seat.index()].choose(&game.view(seat));
                    game.apply(choice).expect("bots only play legal actions");
                }
                Status::RoundOver => game.next_round().unwrap(),
                Status::MatchOver(_) => break,
            }
        }
    }
    assert!(narrowed > 0);
}

#[test]
fn a_pass_rules_out_every_suit_that_was_open() {
    let position = position(["66 00", "11 21", "63 22", "44 41"], "66 x 63l");
    let knowledge = Knowledge::new(&view(&position, ME));
    let passed = knowledge.possible(Seat::ALL[1]);
    assert!(passed.intersection(TileSet::of_suit(6)).is_empty());
    // Threes were opened only after the pass, so they stay possible.
    assert!(passed.contains("31".parse().unwrap()));
    assert!(knowledge.possible(Seat::ALL[2]).contains("64".parse().unwrap()));
}

#[test]
fn failing_to_open_rules_out_every_double() {
    let position = position(["54 53", "66 65", "43 42", "33 32"], "x");
    let knowledge = Knowledge::new(&view(&position, Seat::ALL[1]));
    assert!(knowledge.possible(ME).intersection(TileSet::DOUBLES).is_empty());
}

#[test]
fn chances_match_counting_every_hand() {
    let position = position(["66 00", "11 21 31", "63 22", "44 41"], "66 x 63l");
    let knowledge = Knowledge::new(&view(&position, ME));
    let seat = Seat::ALL[1];
    let possible: Vec<_> = knowledge.possible(seat).iter().collect();
    for wanted in ["", "31", "11 22 33", "31 32 33 30 51"].map(tiles) {
        let (mut none, mut all) = (0, 0);
        for (i, a) in possible.iter().enumerate() {
            for (j, b) in possible.iter().enumerate().skip(i + 1) {
                for c in &possible[j + 1..] {
                    all += 1;
                    none += u32::from(![a, b, c].iter().any(|t| wanted.contains(**t)));
                }
            }
        }
        let expected = f64::from(none) / f64::from(all);
        assert!((knowledge.chance_of_none(seat, wanted) - expected).abs() < 1e-12);
    }
    assert_eq!(knowledge.chance_of_none(seat, TileSet::FULL), 0.0);
}

#[test]
fn greedy_takes_the_most_points_on_offer() {
    // 6-3 makes 15; 6-5 makes 17; 6-1 makes 13.
    let position = position(["66 00", "63 65 61", "22 11", "44 41"], "66");
    for seed in 0..20 {
        // Both main arms are still free, and joining either is the same play.
        let choice = Greedy::new(seed).choose(&view(&position, Seat::ALL[1]));
        assert!([action("63l"), action("63r")].contains(&choice), "{choice}");
    }
}

#[test]
fn good_bots_make_the_next_opponent_pass_when_nobody_scores() {
    // Seat 1 has shown no sixes. Joining 6-1 to the one leaves only sixes open.
    let hands = ["66 61 21 55", "55 44 40", "63 22 20", "31 33 30"];
    let position = position(hands, "66 x 63l 31l");
    let view = view(&position, ME);
    assert!(view.legal_actions().count() > 2);
    for kind in [BotKind::Heuristic, BotKind::Search] {
        assert_eq!(kind.build(1).choose(&view), action("61l"), "{kind:?}");
    }
}

#[test]
fn heuristic_does_not_shut_out_its_partner() {
    // The same choice, but now it's the partner who has shown no sixes.
    let hands = ["66 61 21 55", "63 44 40 54 65 41", "22 20 42", "31 33 30 53 52 43"];
    let position = position(hands, "66 63l x 31l");
    let view = view(&position, ME);
    assert!(view.legal_actions().any(|a| a == action("61l")));
    assert_ne!(Heuristic::default().choose(&view), action("61l"));
}

#[test]
fn heuristic_avoids_openings_that_hand_over_points() {
    // Only 6-3 scores on 6-6, and it's in hand; 3-1 would score on 1-1.
    let position = position(["66 63 11", "31 40 50", "22 20 30", "44 41 54"], "");
    let only_reply = Weights { reply: 1.0, passes: 0.0, stuck: 0.0, double: 0.0 };
    assert_eq!(Heuristic::new(only_reply).choose(&view(&position, ME)), action("66"));
}

#[test]
fn bots_pass_when_they_must() {
    let position = position(["66 00", "11 21", "63 22", "44 41"], "66");
    assert_eq!(position.0.phase(), Phase::Playing);
    for kind in BotKind::ALL {
        assert_eq!(kind.build(1).choose(&view(&position, Seat::ALL[1])), Action::Pass);
    }
}

#[test]
fn bots_are_found_by_name() {
    for kind in BotKind::ALL {
        assert_eq!(kind.name().parse(), Ok(kind));
    }
    let error = "galo".parse::<BotKind>().unwrap_err().to_string();
    assert_eq!(error, "no bot is called \"galo\"; choose from random, greedy, heuristic, search");
}

#[test]
fn search_depends_only_on_what_it_sees() {
    // So a match picked up again goes on just as it would have.
    let mut game = Match::new(RULES, 5).unwrap();
    let settings = Settings { playouts: 60, deals: 60, ..Settings::default() };
    let mut one = Search::new(settings, 9);
    let mut choices = 0;
    while game.status() == Status::Playing {
        let view = game.view(game.round().turn());
        let choice = one.choose(&view);
        assert!(view.legal_actions().any(|legal| legal == choice));
        assert_eq!(Search::new(settings, 9).choose(&view), choice);
        choices += usize::from(view.legal_actions().count() > 1);
        game.apply(choice).unwrap();
    }
    assert!(choices > 5);
}

/// Two moments of a match reported as odd, where the bots mistook luck for a good
/// move. In the second they also missed that whoever shuts the table probably holds
/// the tile that opens it. The code of the match is cut short at each.
#[test]
fn mistakes_from_a_real_match_are_not_made_again() {
    let first = "66 60l 30l 65r 62u 50r 53l 52l 00r 61d";
    let whole = "66 60l 30l 65r 62u 50r 53l 52l 00r 61d 51d 54d 44d 43d 22l 10r 42l 63d 40l 41r 20l 32l 21u 11u 33l";
    let second = "66 60l 63r 62u 22u 32r 40l 42u 21r 11r 10r 64l 30r 41u 33r";
    for (played, better, why) in [
        (first.to_owned(), "21d", "the 5-1 cost about ten points"),
        // Only the 6-5 and the 5-1 would fit afterwards, so nearly everybody passes.
        (format!("{whole}\n{second}"), "31r", "shutting the table beats fifteen points now"),
    ] {
        let code = format!("am-domino 1\nrules {RULES}\nseed 3267795996790827459\n{played}\n");
        let game: Match = code.parse().unwrap();
        let view = game.view(game.round().turn());
        let found = (0..40)
            .map(|seed| BotKind::Search.build(seed).choose(&view))
            .filter(|chosen| *chosen == action(better))
            .count();
        assert!(found >= 39, "{why}, but {better} was found {found} times in 40");
    }
}
