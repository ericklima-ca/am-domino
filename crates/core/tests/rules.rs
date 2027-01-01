//! One scenario per rule in `RULES.md`, on small hand-made deals.

use am_domino_core::{
    Action, Arm, Opening, OpeningDouble, Phase, Reason, Round, RoundEnd, Ruleset, ScoreEvent, Seat,
    Team, TileSet,
};

const RULES: Ruleset = Ruleset::AMAZONAS;
const US: Team = Team::ALL[0];
const THEM: Team = Team::ALL[1];

fn hands(text: [&str; 4]) -> [TileSet; 4] {
    text.map(|hand| hand.split_whitespace().map(|t| t.parse().unwrap()).collect())
}

fn round(text: [&str; 4]) -> Round {
    Round::new(hands(text), Opening::AnyDouble(Seat::ALL[0]))
}

/// Plays every action and returns what the last one scored.
fn play(round: &mut Round, rules: &Ruleset, actions: &str) -> Vec<(Team, u32, Reason)> {
    let mut last = Vec::new();
    for word in actions.split_whitespace() {
        let events = round.apply(rules, word.parse().unwrap());
        last = events
            .unwrap_or_else(|e| panic!("{word}: {e}"))
            .iter()
            .map(|ScoreEvent { team, points, reason }| (team, points, reason))
            .collect();
    }
    last
}

#[test]
fn first_round_opens_with_the_double_six() {
    let deal = hands(["55 54", "44 43", "66 65 11", "33 32"]);
    let round = Round::new(deal, Opening::DoubleSix);
    assert_eq!(round.turn(), Seat::ALL[2]);
    let legal: Vec<_> = round.legal_actions().collect();
    assert_eq!(legal, ["66".parse().unwrap()]);
}

#[test]
fn later_rounds_open_with_any_double_and_only_a_double() {
    let round = round(["55 22 54", "44 43", "66 65", "33 32"]);
    let legal: Vec<_> = round.legal_actions().collect();
    assert_eq!(legal, ["22", "55"].map(|t| t.parse::<Action>().unwrap()));
}

#[test]
fn an_opener_without_doubles_gives_20_and_the_turn_moves_on() {
    let mut round = round(["54 53", "43 42", "66 65", "33 32"]);
    assert_eq!(play(&mut round, &RULES, "x"), [(THEM, 20, Reason::NoDouble)]);
    assert_eq!(round.phase(), Phase::OpeningDouble);
    assert_eq!(play(&mut round, &RULES, "x"), [(US, 20, Reason::NoDouble)]);
    assert_eq!(play(&mut round, &RULES, "66"), []);
    assert_eq!(round.points(), [20, 20]);
}

#[test]
fn side_arms_open_once_both_main_arms_are_covered() {
    let mut round = round(["66 61 00", "63 11", "31 22", "62 44"]);
    play(&mut round, &RULES, "66 63l 31l");
    let board = *round.board();
    assert_eq!(board.open_suit(Arm::Left), Some(1));
    assert_eq!(board.open_suit(Arm::Right), Some(6));
    assert_eq!(board.open_suit(Arm::Up), None, "two tiles on one arm aren't enough");
    let before = round;
    assert!(round.apply(&RULES, "62u".parse().unwrap()).is_err());
    assert_eq!(round, before, "a rejected action changes nothing");

    play(&mut round, &RULES, "62r");
    assert_eq!(round.board().open_suit(Arm::Up), Some(6));
    assert_eq!(round.board().open_suit(Arm::Down), Some(6));
    play(&mut round, &RULES, "61u");
    assert_eq!(round.board().open_suit(Arm::Up), Some(1));
}

#[test]
fn the_opening_double_counts_as_the_ruleset_says_until_covered() {
    // Counts after 6-6, then 6-3 on one side, then 6-2 on the other.
    for (opening_double, counts) in [
        (OpeningDouble::Single, [6, 9, 5]),
        (OpeningDouble::Both, [12, 15, 5]),
        (OpeningDouble::Nothing, [0, 3, 5]),
    ] {
        let mut round = round(["66 00", "63 11", "62 22", "44 41"]);
        for (action, count) in ["66", "63l", "62r"].into_iter().zip(counts) {
            play(&mut round, &RULES, action);
            assert_eq!(round.board().count(opening_double), count, "{opening_double:?} {action}");
        }
    }
}

#[test]
fn opening_with_the_double_five_scores_as_the_ruleset_says() {
    for (opening_double, scored) in [
        (OpeningDouble::Single, vec![(US, 5, Reason::Ends)]),
        (OpeningDouble::Both, vec![(US, 10, Reason::Ends)]),
        (OpeningDouble::Nothing, vec![]),
    ] {
        let rules = Ruleset { opening_double, ..RULES };
        let mut round = round(["55 00", "53 11", "52 22", "44 41"]);
        assert_eq!(play(&mut round, &rules, "55"), scored);
    }
}

#[test]
fn other_doubles_count_both_halves_and_uncovered_sides_count_nothing() {
    let mut round = round(["66 44 00", "64 11", "62 22", "61 33"]);
    play(&mut round, &RULES, "66 64l 62r 61u");
    assert_eq!(round.board().count(RULES.opening_double), 4 + 2 + 1);
    // 4-4 on the left: 8 + 2 + 1.
    play(&mut round, &RULES, "44l");
    assert_eq!(round.board().count(RULES.opening_double), 11);
}

#[test]
fn blank_ends_do_not_score() {
    let mut round = round(["00 65", "01 11", "02 22", "03 33"]);
    assert_eq!(play(&mut round, &RULES, "00"), []);
}

#[test]
fn passing_is_only_legal_when_nothing_fits() {
    let mut round = round(["66 00", "63 11", "62 22", "44 41"]);
    assert!(round.apply(&RULES, Action::Pass).is_err());
    play(&mut round, &RULES, "66");
    assert!(round.apply(&RULES, Action::Pass).is_err());
}

#[test]
fn each_pass_gives_20_to_the_other_side() {
    // One pass: seat 1 passes, seat 2 plays. 3 + 6 = 9 doesn't score.
    let mut one = round(["66 00", "11 21", "63 22", "62 41"]);
    assert_eq!(play(&mut one, &RULES, "66 x"), []);
    assert_eq!(one.pending_passes(), 1);
    assert_eq!(play(&mut one, &RULES, "63l"), [(US, 20, Reason::Pass)]);
    assert_eq!(one.pending_passes(), 0);

    // Two passes, one by each side, cancel out.
    let mut two = round(["66 00", "11 21", "22 42", "63 41"]);
    let scored = play(&mut two, &RULES, "66 x x 63l");
    assert_eq!(scored, [(US, 20, Reason::Pass), (THEM, 20, Reason::Pass)]);
}

#[test]
fn a_galo_gives_50_in_place_of_the_passes_and_play_returns_to_its_author() {
    let mut round = round(["66 63 00", "11 31", "22 42", "44 41"]);
    assert_eq!(play(&mut round, &RULES, "66 x x x"), [(US, 50, Reason::Galo)]);
    assert_eq!(round.points(), [50, 0]);
    assert_eq!(round.turn(), Seat::ALL[0]);
    assert_eq!(play(&mut round, &RULES, "63l"), [], "the passes aren't paid again");
}

#[test]
fn going_out_wins_the_opponents_pips_rounded_down() {
    // Opponents keep 6-5 5-4 and 5-5 4-3: 20 + 17 = 37. Ends: 3 + 6 = 9.
    let mut round = round(["66 63", "65 54 62", "11 10", "55 43"]);
    let scored = play(&mut round, &RULES, "66 62l x x 63r");
    assert_eq!(
        scored,
        [
            (THEM, 20, Reason::Pass),
            (US, 20, Reason::Pass),
            (US, 5, Reason::Ends),
            (US, 35, Reason::Out)
        ]
    );
    let end = RoundEnd::Out { seat: Seat::ALL[0], double: false };
    assert_eq!(round.phase(), Phase::Finished(end));
    assert_eq!(round.legal_actions().count(), 0);
    assert!(round.apply(&RULES, Action::Pass).is_err());
}

#[test]
fn going_out_with_a_double_gives_20_instead_of_the_pips() {
    let mut round = round(["66 44", "64 65", "62 11", "61 55"]);
    // Ends after 4-4: 8 + 2 + 1 = 11, so only the double scores.
    let scored = play(&mut round, &RULES, "66 64l 62r 61u 44l");
    assert_eq!(scored, [(US, 20, Reason::DoubleOut)]);
    let end = RoundEnd::Out { seat: Seat::ALL[0], double: true };
    assert_eq!(round.phase(), Phase::Finished(end));
}

#[test]
fn going_out_with_a_double_still_counts_the_ends() {
    let mut round = round(["66 44", "64 65", "62 11", "51 55"]);
    // Seat 3 passes; 4-4 leaves 8 + 2 = 10.
    let scored = play(&mut round, &RULES, "66 64l 62r x 44l");
    assert_eq!(
        scored,
        [(US, 20, Reason::Pass), (US, 10, Reason::Ends), (US, 20, Reason::DoubleOut)]
    );
}

#[test]
fn a_blocked_round_goes_to_the_lighter_side() {
    // Sixes and ones are open and nobody holds either. US keep 5 + 6 = 11 pips,
    // THEM 18 + 13 = 31.
    let mut round = round(["66 32", "61 55 44", "22 20", "33 43"]);
    assert_eq!(play(&mut round, &RULES, "66 61l"), [(US, 30, Reason::Blocked)]);
    assert_eq!(round.phase(), Phase::Finished(RoundEnd::Blocked { winner: Some(US) }));
}

#[test]
fn a_tied_blocked_round_scores_nothing() {
    let mut round = round(["66 32", "61 50", "22 20", "33 00"]);
    // US hold 5 + 6, THEM 5 + 6.
    assert_eq!(play(&mut round, &RULES, "66 61l"), []);
    assert_eq!(round.phase(), Phase::Finished(RoundEnd::Blocked { winner: None }));
    assert_eq!(round.points(), [0, 0]);
}
