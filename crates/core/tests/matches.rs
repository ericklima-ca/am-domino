//! Random matches, checked against a scorer written independently of the engine.

use am_domino_core::{
    Action, Arm, Board, InvalidHands, Match, Phase, ReplayError, Rng, RoundEnd, Ruleset, Seat,
    Status, Team, Tile, TileSet, Turn,
};

const MATCHES: u64 = 2_000;

fn all_actions() -> impl Iterator<Item = Action> {
    TileSet::FULL
        .iter()
        .flat_map(|t| Arm::ALL.map(|arm| Action::Play(t, arm)).into_iter().chain([Action::Open(t)]))
        .chain([Action::Pass])
}

/// Plays a random match, calling `each` before every action and after the last.
fn random_match(rules: Ruleset, seed: u64, mut each: impl FnMut(&Match)) -> Match {
    let mut game = Match::new(rules, seed).unwrap();
    let mut rng = Rng::new(!seed);
    loop {
        each(&game);
        match game.status() {
            Status::Playing => {
                let legal: Vec<_> = game.round().legal_actions().collect();
                game.apply(legal[rng.below(legal.len())]).unwrap();
            }
            Status::RoundOver => game.next_round().unwrap(),
            Status::MatchOver(_) => return game,
        }
    }
}

/// Scores a round from its deal and its turns, keeping the whole layout as
/// lists of halves. Deliberately naive, and shares no logic with the engine.
fn naive_points(mut hands: [Vec<(u8, u8)>; 4], turns: &[Turn], opening_scores: bool) -> [u32; 2] {
    let halves = |t: Tile| (t.hi(), t.lo());
    let mut points = [0u32; 2];
    let mut opening = None;
    let mut arms: [Vec<(u8, u8)>; 4] = Default::default();
    let mut i = 0;
    while i < turns.len() {
        let Turn { seat, action } = turns[i];
        let team = seat.index() % 2;
        let run = turns[i..].iter().take_while(|t| t.action == Action::Pass).count();
        if run > 0 {
            if opening.is_none() {
                (0..run).for_each(|k| points[(team + k + 1) % 2] += 20);
            } else if run == 3 {
                points[(team + 1) % 2] += 50;
            } else {
                assert!(run < 3);
                (0..run).for_each(|k| points[(team + k + 1) % 2] += 20);
            }
            i += run;
            // A galo may be followed by another tile and another run.
            continue;
        }
        let tile = match action {
            Action::Open(t) => {
                opening = Some(t.hi());
                halves(t)
            }
            Action::Play(t, arm) => {
                let arm = &mut arms[Arm::ALL.iter().position(|a| *a == arm).unwrap()];
                let joint = arm.last().map_or(opening.unwrap(), |last| last.1);
                let (a, b) = halves(t);
                assert!(a == joint || b == joint, "{t:?} doesn't join {joint}");
                arm.push(if a == joint { (a, b) } else { (b, a) });
                halves(t)
            }
            Action::Pass => unreachable!(),
        };
        let hand = &mut hands[seat.index()];
        hand.remove(hand.iter().position(|t| *t == tile).expect("played from hand"));

        let mut count = 0;
        for arm in &arms {
            if let Some(&(a, b)) = arm.last() {
                count += u32::from(if a == b { a + b } else { b });
            }
        }
        if arms[0].is_empty() || arms[1].is_empty() {
            count += u32::from(opening.unwrap()) * 2;
        }
        let is_opening = arms.iter().all(Vec::is_empty);
        if count % 5 == 0 && (opening_scores || !is_opening) {
            points[team] += count;
        }

        let pips = |team: usize| -> u32 {
            [team, team + 2].iter().flat_map(|s| &hands[*s]).map(|t| u32::from(t.0 + t.1)).sum()
        };
        if hands[seat.index()].is_empty() {
            points[team] += if tile.0 == tile.1 { 20 } else { pips(1 - team) / 5 * 5 };
            assert_eq!(i + 1, turns.len());
        } else if i + 1 == turns.len() {
            let (a, b) = (pips(0), pips(1));
            if a != b {
                points[usize::from(b < a)] += a.max(b) / 5 * 5;
            }
        }
        i += 1;
    }
    points
}

#[test]
fn random_matches_obey_the_rules_and_the_naive_scorer_agrees() {
    let (mut rounds, mut blocked, mut galos, mut passed_target) = (0u32, 0, 0, 0);
    for seed in 0..MATCHES {
        let opening_scores = seed % 2 == 0;
        let rules = Ruleset { opening_scores, ..Ruleset::AMAZONAS };
        let mut deal = [TileSet::EMPTY; 4];
        let mut before = [0; 2];
        let mut total = [0; 2];
        let game = random_match(rules, seed, |game| {
            let round = game.round();
            let turns = game.rounds().last().unwrap();
            if turns.is_empty() {
                deal = Seat::ALL.map(|s| round.hand(s));
                before = game.scores();
                assert_eq!(before, total, "earlier rounds carry over");
                assert!(deal.iter().all(|h| h.len() == 7));
                assert!(deal.iter().all(|h| h.intersection(TileSet::DOUBLES).len() < 5));
            }

            // Every tile is in exactly one place.
            let held: usize = Seat::ALL.iter().map(|s| round.hand(*s).len()).sum();
            let everywhere =
                Seat::ALL.iter().fold(round.board().played(), |set, s| set.union(round.hand(*s)));
            assert_eq!(held + round.board().played().len(), 28);
            assert_eq!(everywhere, TileSet::FULL);

            // Scores move in fives, which keeps the match state space small.
            assert!(game.scores().iter().all(|s| s % 5 == 0));

            // The blocked test needs no hidden knowledge: all 28 tiles are dealt.
            let fitting = round.board().fitting();
            let publicly_blocked = fitting.difference(round.board().played()).is_empty();
            if let Phase::Finished(end) = round.phase() {
                rounds += 1;
                let hands = deal.map(|h| h.iter().map(|t| (t.hi(), t.lo())).collect());
                let points = naive_points(hands, turns, opening_scores);
                assert_eq!(round.points(), points, "{game}");
                total = [total[0] + points[0], total[1] + points[1]];
                assert_eq!(game.scores(), total);
                if let RoundEnd::Blocked { .. } = end {
                    blocked += 1;
                    assert!(publicly_blocked);
                }
            } else if !round.board().played().is_empty() {
                assert!(!publicly_blocked);
                passed_target += u32::from(game.scores().iter().any(|s| *s >= 200));
            }
            let passes = turns.iter().rev().take_while(|t| t.action == Action::Pass).count();
            if passes == 3 && round.phase() == Phase::Playing {
                galos += 1;
                assert_eq!(round.turn(), turns[turns.len() - 4].seat);
                assert!(round.legal_actions().all(|a| a != Action::Pass));
            }
        });

        let [a, b] = game.scores();
        assert!(a.max(b) >= 200 && a != b);
        assert_eq!(game.status(), Status::MatchOver(Team::ALL[usize::from(b > a)]));
        assert!(before.iter().all(|s| *s < 200) || before[0] == before[1]);
    }
    println!("{rounds} rounds, {blocked} blocked, {galos} galos");
    assert!(rounds > 0 && blocked > 0 && galos > 0 && passed_target > 0);
}

#[test]
fn exactly_the_listed_actions_are_accepted() {
    for seed in 0..50 {
        random_match(Ruleset::AMAZONAS, seed, |game| {
            let legal: Vec<_> = game.round().legal_actions().collect();
            assert_eq!(legal.is_empty(), game.status() != Status::Playing);
            for action in all_actions() {
                let mut round = *game.round();
                let accepted = round.apply(game.rules(), action).is_ok();
                assert_eq!(accepted, legal.contains(&action), "{action:?}");
                assert_eq!(accepted, round != *game.round());
            }
        });
    }
}

#[test]
fn arms_called_the_same_play_lead_to_the_same_choices() {
    // What can follow: the count now, and every count each next tile can make.
    let outlook = |board: &Board| {
        let mut next: Vec<_> = TileSet::FULL
            .difference(board.played())
            .iter()
            .flat_map(|t| Arm::ALL.map(|arm| (t, Action::Play(t, arm))))
            .filter_map(|(t, action)| Some((t, board.after(action)?)))
            .map(|(t, after)| (t, after.count(), after.fitting().iter().collect::<Vec<_>>()))
            .collect();
        next.sort();
        next.dedup();
        (board.count(), next)
    };
    let (mut same, mut different) = (0, 0);
    for seed in 0..40 {
        random_match(Ruleset::AMAZONAS, seed, |game| {
            let board = game.round().board();
            for (i, a) in Arm::ALL.into_iter().enumerate() {
                for b in Arm::ALL.into_iter().skip(i + 1) {
                    for tile in TileSet::FULL.difference(board.played()).iter() {
                        let after = [a, b].map(|arm| board.after(Action::Play(tile, arm)));
                        let [Some(x), Some(y)] = after else { continue };
                        if board.same_play(a, b) {
                            same += 1;
                            assert_eq!(outlook(&x), outlook(&y), "{game}{tile:?} {a:?} {b:?}");
                        } else {
                            different += u32::from(outlook(&x) != outlook(&y));
                        }
                    }
                }
            }
        });
    }
    assert!(same > 0 && different > 0);
}

#[test]
fn a_view_lumps_the_other_hands_together_as_unseen() {
    random_match(Ruleset::AMAZONAS, 7, |game| {
        for seat in Seat::ALL {
            let view = game.view(seat);
            let others = Seat::ALL
                .into_iter()
                .filter(|s| *s != seat)
                .fold(TileSet::EMPTY, |set, s| set.union(game.round().hand(s)));
            assert_eq!(view.unseen(), others);
            let legal: Vec<_> = view.legal_actions().collect();
            if seat == game.round().turn() {
                assert_eq!(legal, game.round().legal_actions().collect::<Vec<_>>());
            } else {
                assert!(legal.is_empty());
            }
        }
    });
}

#[test]
fn the_next_opener_follows_from_how_the_round_ended() {
    let mut ends = [0; 2];
    for seed in 0..200 {
        let mut last = None;
        random_match(Ruleset::AMAZONAS, seed, |game| {
            let round = game.round();
            if game.rounds().last().unwrap().is_empty() {
                match last {
                    Some(RoundEnd::Out { seat, .. }) => {
                        ends[0] += 1;
                        assert_eq!((round.turn(), round.phase()), (seat, Phase::OpeningDouble));
                    }
                    _ => {
                        ends[1] += 1;
                        assert_eq!(round.phase(), Phase::OpeningSix);
                        assert!(round.hand(round.turn()).contains(Tile::DOUBLE_SIX));
                    }
                }
            }
            if let Phase::Finished(end) = round.phase() {
                last = Some(end);
            }
        });
    }
    assert!(ends[0] > 0 && ends[1] > 200, "{ends:?}");
}

#[test]
fn a_tie_past_the_target_plays_another_round() {
    let rules = Ruleset { target: 50, ..Ruleset::AMAZONAS };
    let mut ties = 0;
    for seed in 0..MATCHES {
        random_match(rules, seed, |game| {
            let [a, b] = game.scores();
            if matches!(game.round().phase(), Phase::Finished(_)) && a == b && a >= 50 {
                ties += 1;
                assert_eq!(game.status(), Status::RoundOver);
            }
        });
    }
    assert!(ties > 0);
}

#[test]
fn deals_do_not_depend_on_how_earlier_rounds_went() {
    let hands = |game: &Match| Seat::ALL.map(|s| game.round().hand(s));
    let mut first = Vec::new();
    random_match(Ruleset::AMAZONAS, 3, |game| {
        if game.rounds().last().unwrap().is_empty() {
            first.push(hands(game));
        }
    });
    // Always playing the first legal action takes a different path.
    let mut game = Match::new(Ruleset::AMAZONAS, 3).unwrap();
    for deal in first.iter().take(2) {
        assert_eq!(hands(&game), *deal);
        while let Some(action) = { game.round().legal_actions().next() } {
            game.apply(action).unwrap();
        }
        game.next_round().unwrap();
    }
}

#[test]
fn replays_round_trip() {
    for seed in 0..200 {
        let game = random_match(Ruleset::AMAZONAS, seed, |_| {});
        assert_eq!(game.to_string().parse(), Ok(game));
    }
    // Also in the middle of a round, and before anything is played.
    let game = Match::new(Ruleset::AMAZONAS, 9).unwrap();
    assert_eq!(game.to_string().parse(), Ok(game));
}

/// What somebody would write down at a real table: who held what, and the plays.
#[test]
fn rounds_with_real_tiles_can_be_recorded() {
    for seed in 0..100 {
        let game = random_match(Ruleset::AMAZONAS, seed, |_| {});
        let text = game.to_string();
        assert!(!text.contains("hands"), "the seed says it all");

        // The same match, had the tiles come from hands and not from the seed.
        let mut lines = text.lines();
        let mut written: Vec<String> = lines.by_ref().take(2).map(str::to_owned).collect();
        lines.next();
        written.push(format!("seed {}", seed + 1000));
        for (actions, hands) in lines.zip(game.deals()) {
            let hands = hands.map(|h| h.iter().map(|t| t.to_string()).collect::<Vec<_>>());
            written.push(format!("hands {}", hands.map(|h| h.join(" ")).join(" / ")));
            written.push(actions.to_owned());
        }
        let written = written.join("\n") + "\n";
        let recorded: Match = written.parse().unwrap();
        assert_eq!(recorded.rounds(), game.rounds());
        assert_eq!(recorded.deals(), game.deals());
        assert_eq!(recorded.scores(), game.scores());
        assert_eq!(recorded.status(), game.status());
        assert_eq!(recorded.to_string(), written);
    }
}

#[test]
fn impossible_hands_are_refused() {
    let hands =
        "66 65 64 63 62 61 60 / 55 54 53 52 51 50 44 / 43 42 41 40 33 32 31 / 30 22 21 20 11 10 00";
    let record = |hands: &str, actions: &str| {
        format!("am-domino 1\nrules {}\nseed 0\nhands {hands}\n{actions}", Ruleset::AMAZONAS)
            .parse::<Match>()
    };
    let refused = Err(ReplayError::Hands { line: 4 });
    let game = record(hands, "66 55").unwrap_err();
    assert_eq!(game, ReplayError::Action { line: 5, column: 2 }, "the 5-5 doesn't fit the 6-6");
    assert_eq!(record(hands, "66").unwrap().round().turn(), Seat::ALL[1]);
    assert_eq!(record(&hands.replace("00", "66"), ""), refused, "a tile twice");
    assert_eq!(record(&hands.replace(" 00", ""), ""), refused, "a tile short");
    assert_eq!(record(&hands.replace("60 / 55", "60 55 /"), ""), refused, "eight and six");
    assert_eq!(record(&hands.replace("00", "07"), ""), refused, "no such tile");
    assert_eq!(record(&hands.replacen(" /", "", 1), ""), refused, "three hands");
    let doubles =
        "66 55 44 33 22 61 60 / 65 54 53 52 51 50 64 / 43 42 41 40 63 32 31 / 30 62 21 20 11 10 00";
    assert_eq!(record(doubles, ""), refused, "five doubles are reshuffled");

    let mut begun = record(hands, "66").unwrap();
    let deal = begun.deals()[0];
    assert_eq!(begun.set_hands(deal), Err(InvalidHands), "the round has begun");
}

#[test]
fn broken_replays_are_refused() {
    let text = random_match(Ruleset::AMAZONAS, 1, |_| {}).to_string();
    let parse = |text: &str| text.parse::<Match>().unwrap_err();
    let lines = text.lines().count();

    assert_eq!(parse(""), ReplayError::Version);
    assert_eq!(parse(&text.replace("am-domino 1", "am-domino 2")), ReplayError::Version);
    assert!(matches!(parse(&text.replace("multiple=5", "multiple=0")), ReplayError::Rules(_)));
    assert!(matches!(parse(&text.replace("reshuffle=5", "reshuffle=2")), ReplayError::Rules(_)));
    assert_eq!(parse(&text.replace("seed 1", "seed one")), ReplayError::Seed);
    assert_eq!(parse(&text.replace("\n66 ", "\nx ")), ReplayError::Action { line: 4, column: 1 });
    assert_eq!(parse(&text.replace("\n66 ", "\né ")), ReplayError::Action { line: 4, column: 1 });
    assert_eq!(parse(&format!("{text}66\n")), ReplayError::Round { line: lines + 1 });
}

/// Saved replays and benchmarks rely on these exact tiles; see [`Rng`].
#[test]
fn a_seed_always_means_the_same_deal() {
    let game = Match::new(Ruleset::AMAZONAS, 42).unwrap();
    let deal = Seat::ALL
        .map(|s| game.round().hand(s).iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" "));
    let expected = [
        "00 20 21 22 44 60 66",
        "10 30 31 41 52 62 65",
        "32 40 42 43 53 54 64",
        "11 33 50 51 55 61 63",
    ];
    assert_eq!(deal, expected);
}

#[test]
fn what_a_tile_covers_leaves_the_count() {
    for seed in 0..200 {
        random_match(Ruleset::AMAZONAS, seed, |game| {
            let board = game.round().board();
            for tile in TileSet::FULL.difference(board.played()).iter() {
                for arm in Arm::ALL {
                    if let Some(after) = board.after(Action::Play(tile, arm)) {
                        let added = after.end(arm).unwrap().count();
                        assert_eq!(after.count(), board.count() - board.covered_by(arm) + added);
                    }
                }
            }
        });
    }
}

#[test]
fn imagining_the_real_hands_gives_the_real_round_from_here() {
    for seed in 0..200 {
        random_match(Ruleset::AMAZONAS, seed, |game| {
            let (real, rules) = (game.round(), game.rules());
            let mut imagined =
                game.view(real.turn()).imagine(Seat::ALL.map(|seat| real.hand(seat)));
            assert_eq!(imagined.points(), [0, 0]);
            assert!(imagined.legal_actions().eq(real.legal_actions()));
            if let Some(action) = real.legal_actions().last() {
                let mut real = *real;
                assert_eq!(imagined.apply(rules, action), real.apply(rules, action));
                assert_eq!((imagined.phase(), imagined.turn()), (real.phase(), real.turn()));
            }
        });
    }
}

#[test]
fn the_examples_in_the_documentation_are_valid() {
    let text = include_str!("../../../NOTATION.md");
    let examples = text.split("```\n").filter(|block| block.starts_with("am-domino 1"));
    let matches: Vec<Match> = examples.map(|example| example.parse().unwrap()).collect();
    let [seeded, recorded] = matches.as_slice() else { panic!("two examples") };
    assert_eq!(seeded.scores(), [40, 100]);
    assert_eq!(recorded.deals()[0], seeded.deals()[0]);
    assert_eq!(recorded.rounds()[0], seeded.rounds()[0][..5]);
}
