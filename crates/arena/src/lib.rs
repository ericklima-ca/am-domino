//! Plays bots against each other and measures who is stronger.
//!
//! Every seed is played twice with the teams swapped, so both bots get the same
//! tiles in the same seats and most of the luck cancels out. Results depend only
//! on the bots and the seeds, never on thread count or timing.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use am_domino_ai::Bot;
use am_domino_core::{Match, Phase, Reason, Rng, RoundEnd, Ruleset, Seat, Status, Team};

/// Makes a fresh player from a seed.
pub type Factory<'a> = &'a (dyn Fn(u64) -> Box<dyn Bot> + Sync);

/// What to play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// The rules.
    pub rules: Ruleset,
    /// The first seed.
    pub seed: u64,
    /// How many consecutive seeds to play, two matches each.
    pub pairs: u64,
    /// Worker threads.
    pub threads: usize,
}

/// Totals over all matches. Index 0 is the first bot, 1 the second.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    /// Pairs by how many of their two matches the first bot won.
    pub pairs: [u64; 3],
    /// Rounds played.
    pub rounds: u64,
    /// Rounds that ended blocked.
    pub blocked: u64,
    points: [[u64; REASONS.len()]; 2],
}

/// Every way to score, in reporting order.
pub const REASONS: [Reason; 7] = [
    Reason::Ends,
    Reason::Pass,
    Reason::Galo,
    Reason::NoDouble,
    Reason::Out,
    Reason::DoubleOut,
    Reason::Blocked,
];

impl Tally {
    /// Points per round each bot made for `reason`.
    pub fn points_per_round(&self, reason: Reason) -> [f64; 2] {
        let index = REASONS.iter().position(|r| *r == reason).unwrap_or_default();
        self.points.map(|points| points[index] as f64 / self.rounds as f64)
    }

    /// Share of matches the first bot won.
    pub fn win_rate(&self) -> f64 {
        let [_, one, two] = self.pairs;
        (one + 2 * two) as f64 / (2 * self.pairs.iter().sum::<u64>()) as f64
    }

    /// 95% confidence interval for [`win_rate`](Self::win_rate).
    ///
    /// The two matches of a pair share their tiles, so the independent samples
    /// are the pairs. One imaginary pair won and one lost are added, which keeps
    /// the interval honest when every pair went the same way.
    pub fn interval(&self) -> (f64, f64) {
        let [zero, one, two] = self.pairs.map(|n| n as f64);
        let (zero, two) = (zero + 1.0, two + 1.0);
        let n = zero + one + two;
        let mean = (one / 2.0 + two) / n;
        let square = (one / 4.0 + two) / n;
        let margin = 1.96 * ((square - mean * mean) / (n - 1.0)).sqrt();
        ((mean - margin).max(0.0), (mean + margin).min(1.0))
    }

    fn add(mut self, other: Tally) -> Tally {
        (0..3).for_each(|i| self.pairs[i] += other.pairs[i]);
        self.rounds += other.rounds;
        self.blocked += other.blocked;
        for (mine, theirs) in self.points.iter_mut().flatten().zip(other.points.iter().flatten()) {
            *mine += theirs;
        }
        self
    }

    /// Plays one match with `bots[0]` in the seats of `team`; returns whether it won.
    fn play(&mut self, rules: Ruleset, seed: u64, bots: [Factory; 2], team: Team) -> bool {
        let side = |t: Team| usize::from(t != team);
        // Seeded by seat, so that a bot facing itself mirrors both matches.
        let mut players = Seat::ALL.map(|seat| {
            bots[side(seat.team())](Rng::stream(!seed, seat.index() as u64).next_u64())
        });
        let mut game = Match::new(rules, seed).expect("the rules are valid");
        loop {
            match game.status() {
                Status::Playing => {
                    let seat = game.round().turn();
                    let action = players[seat.index()].choose(&game.view(seat));
                    let events = game.apply(action).unwrap_or_else(|e| panic!("{e}\n{game}"));
                    for event in events.iter() {
                        let index = REASONS.iter().position(|r| *r == event.reason);
                        self.points[side(event.team)][index.unwrap_or_default()] +=
                            u64::from(event.points);
                    }
                    if let Phase::Finished(end) = game.round().phase() {
                        self.rounds += 1;
                        self.blocked += u64::from(matches!(end, RoundEnd::Blocked { .. }));
                    }
                }
                Status::RoundOver => game.next_round().expect("the round is over"),
                Status::MatchOver(winner) => return winner == team,
            }
        }
    }
}

/// Plays `bots[0]` against `bots[1]`.
///
/// # Panics
///
/// If the rules are invalid or a bot chooses an illegal action.
pub fn run(config: &Config, bots: [Factory; 2]) -> Tally {
    let next = AtomicU64::new(0);
    let work = || {
        let mut tally = Tally::default();
        loop {
            let pair = next.fetch_add(1, Ordering::Relaxed);
            if pair >= config.pairs {
                return tally;
            }
            let seed = config.seed.wrapping_add(pair);
            let won = Team::ALL.map(|team| tally.play(config.rules, seed, bots, team));
            tally.pairs[won.into_iter().filter(|w| *w).count()] += 1;
        }
    };
    thread::scope(|scope| {
        let workers: Vec<_> = (0..config.threads.max(1)).map(|_| scope.spawn(work)).collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .fold(Tally::default(), Tally::add)
    })
}
