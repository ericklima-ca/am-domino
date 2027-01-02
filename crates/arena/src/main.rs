//! Command-line tournaments; see `--help`.

use std::num::NonZeroUsize;
use std::time::Instant;

use am_domino_ai::BotKind;
use am_domino_arena::{Config, REASONS, Tally, run};
use am_domino_core::{Reason, Ruleset};
use clap::Parser;

/// Plays every pair of bots against each other. Each deal is played twice with
/// the teams swapped, and the same seed always gives the same results.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Bots to compare: random, greedy, heuristic, search
    #[arg(required = true, num_args = 2..)]
    bots: Vec<BotKind>,
    /// Pairs of matches for each comparison
    #[arg(short, long, default_value_t = 2000, value_parser = clap::value_parser!(u64).range(1..))]
    pairs: u64,
    /// First seed
    #[arg(short, long, default_value_t = 1)]
    seed: u64,
    /// Worker threads [default: one per core]
    #[arg(short, long)]
    threads: Option<NonZeroUsize>,
}

fn main() {
    let args = Args::parse();
    let threads = args.threads.or_else(|| std::thread::available_parallelism().ok());
    let config = Config {
        rules: Ruleset::AMAZONAS,
        seed: args.seed,
        pairs: args.pairs,
        threads: threads.map_or(1, NonZeroUsize::get),
    };
    for (i, a) in args.bots.iter().enumerate() {
        for b in &args.bots[i + 1..] {
            let start = Instant::now();
            let tally = run(&config, [&|seed| a.build(seed), &|seed| b.build(seed)]);
            report(&config, [a.name(), b.name()], &tally);
            // Kept off stdout so that the results can be compared byte for byte.
            eprintln!("  ({:.1} s)", start.elapsed().as_secs_f64());
        }
    }
}

fn report(config: &Config, [a, b]: [&str; 2], tally: &Tally) {
    let (low, high) = tally.interval();
    let percent = 100.0 / tally.rounds as f64;
    println!("\n{a} vs {b}: {} deals played both ways, from seed {}", config.pairs, config.seed);
    println!(
        "  {a} wins {:.1}% of matches (95% interval {:.1}% to {:.1}%)",
        100.0 * tally.win_rate(),
        100.0 * low,
        100.0 * high
    );
    println!(
        "  {:.1} rounds per match, {:.1}% blocked",
        tally.rounds as f64 / (2 * config.pairs) as f64,
        tally.blocked as f64 * percent
    );
    println!("  {:<20}{a:>10}{b:>10}", "points per round");
    let mut total = [0.0; 2];
    for reason in REASONS {
        let points = tally.points_per_round(reason);
        total = [total[0] + points[0], total[1] + points[1]];
        println!("  {:<20}{:>10.2}{:>10.2}", label(reason), points[0], points[1]);
    }
    println!("  {:<20}{:>10.2}{:>10.2}", "total", total[0], total[1]);
}

const fn label(reason: Reason) -> &'static str {
    match reason {
        Reason::Ends => "ends",
        Reason::Pass => "passes",
        Reason::Galo => "galo",
        Reason::NoDouble => "no double to open",
        Reason::Out => "going out",
        Reason::DoubleOut => "out with a double",
        Reason::Blocked => "blocked",
    }
}
