//! Fairness and reproducibility of the tournaments.

use am_domino_ai::{Bot, BotKind, Search, Settings};
use am_domino_arena::{Config, REASONS, Tally, run};
use am_domino_core::{Action, PlayerView, Ruleset};

fn play(a: BotKind, b: BotKind, pairs: u64, threads: usize) -> Tally {
    let config = Config { rules: Ruleset::AMAZONAS, seed: 1, pairs, threads };
    run(&config, [&|seed| a.build(seed), &|seed| b.build(seed)])
}

fn with_pairs(pairs: [u64; 3]) -> Tally {
    let mut tally = Tally::default();
    tally.pairs = pairs;
    tally
}

#[test]
fn results_do_not_depend_on_threads() {
    let one = play(BotKind::Greedy, BotKind::Heuristic, 200, 1);
    assert_eq!(one.pairs.iter().sum::<u64>(), 200);
    for threads in [2, 7] {
        assert_eq!(play(BotKind::Greedy, BotKind::Heuristic, 200, threads), one);
    }
}

#[test]
fn a_bot_exactly_ties_itself() {
    // Same deals and same seeds by seat: the swapped match is a mirror image.
    for kind in BotKind::ALL {
        let pairs = if kind == BotKind::Search { 4 } else { 200 };
        let tally = play(kind, kind, pairs, 2);
        assert_eq!(tally.pairs, [0, pairs, 0]);
        for reason in REASONS {
            let [a, b] = tally.points_per_round(reason);
            assert_eq!(a, b);
        }
    }
}

#[test]
fn naming_the_bots_the_other_way_round_mirrors_the_result() {
    let ab = play(BotKind::Random, BotKind::Heuristic, 200, 2);
    let ba = play(BotKind::Heuristic, BotKind::Random, 200, 2);
    let [zero, one, two] = ab.pairs;
    assert_eq!(ba.pairs, [two, one, zero]);
    assert_eq!((ab.rounds, ab.blocked), (ba.rounds, ba.blocked));
    for reason in REASONS {
        let [a, b] = ab.points_per_round(reason);
        assert_eq!(ba.points_per_round(reason), [b, a]);
    }
}

#[test]
fn each_bot_beats_the_one_below() {
    for pair in BotKind::ALL[..3].windows(2) {
        let tally = play(pair[1], pair[0], 1000, 4);
        assert!(tally.interval().0 > 0.65, "{pair:?}: {tally:?}");
    }
    // Even when it has to hurry, to keep this test short.
    let hurried = Settings { playouts: 200, deals: 300, ..Settings::default() };
    let config = Config { rules: Ruleset::AMAZONAS, seed: 1, pairs: 200, threads: 4 };
    let tally = run(
        &config,
        [&|seed| Box::new(Search::new(hurried, seed)), &|seed| BotKind::Heuristic.build(seed)],
    );
    assert!(tally.interval().0 > 0.6, "{tally:?}");
}

#[test]
fn win_rate_and_interval_count_pairs_not_matches() {
    let tally = with_pairs([10, 50, 40]);
    assert_eq!(tally.win_rate(), 0.65);
    // With the two imaginary pairs: 11, 50 and 41 of 102.
    let (low, high) = tally.interval();
    assert!((low - 0.583).abs() < 0.001 && (high - 0.711).abs() < 0.001, "{low} {high}");

    let sweep = with_pairs([0, 0, 20]).interval();
    assert!(sweep.0 < 0.9 && sweep.1 == 1.0, "a clean sweep isn't certainty: {sweep:?}");
}

#[test]
#[should_panic(expected = "illegal action")]
fn an_illegal_choice_stops_the_run() {
    struct AlwaysPass;
    impl Bot for AlwaysPass {
        fn choose(&mut self, _: &PlayerView<'_>) -> Action {
            Action::Pass
        }
    }
    let config = Config { rules: Ruleset::AMAZONAS, seed: 1, pairs: 1, threads: 1 };
    run(&config, [&|_| Box::new(AlwaysPass), &|_| Box::new(AlwaysPass)]);
}
