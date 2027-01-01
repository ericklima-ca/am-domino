use std::fmt;
use std::str::FromStr;

/// What the opening double adds to the count while one of its main sides is
/// still uncovered. Every other double at an end always counts both halves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OpeningDouble {
    /// Both halves: opening 5-5 scores 10.
    Both,
    /// One half: opening 5-5 scores 5.
    Single,
    /// Nothing: opening 5-5 doesn't score.
    Nothing,
}

/// The numbers that vary between tables and regions.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ruleset {
    /// Score that ends the match, checked when a round finishes.
    pub target: u16,
    /// The ends score when their sum is a positive multiple of this; leftover
    /// pips are rounded down to it.
    pub multiple: u16,
    /// Points to the opponents for each pass.
    pub pass: u16,
    /// Points when the other three players all pass (*galo*), replacing theirs.
    pub galo: u16,
    /// Points to the opponents when a player due to open holds no double.
    pub no_double: u16,
    /// Points for going out with a double, replacing the opponents' pips.
    pub double_out: u16,
    /// A deal giving any hand this many doubles is reshuffled.
    pub reshuffle: u16,
    /// How the opening double counts.
    pub opening_double: OpeningDouble,
}

impl Ruleset {
    /// The Amazonian rules described in `RULES.md`.
    pub const AMAZONAS: Ruleset = Ruleset {
        target: 200,
        multiple: 5,
        pass: 20,
        galo: 50,
        no_double: 20,
        double_out: 20,
        reshuffle: 5,
        opening_double: OpeningDouble::Single,
    };

    /// Checks that a match under these rules can be dealt and scored.
    pub fn validate(&self) -> Result<(), RulesetError> {
        if self.multiple == 0 {
            return Err(RulesetError::ZeroMultiple);
        }
        // Seven doubles over four hands always leave some hand with two.
        if self.reshuffle < 3 {
            return Err(RulesetError::ImpossibleDeal);
        }
        Ok(())
    }

    pub(crate) fn round_down(&self, pips: u32) -> u32 {
        pips - pips % u32::from(self.multiple)
    }
}

/// Why a [`Ruleset`] can't be used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RulesetError {
    /// `multiple` is zero.
    ZeroMultiple,
    /// `reshuffle` is so low that every deal would be reshuffled.
    ImpossibleDeal,
    /// The text form is malformed.
    Syntax,
}

impl fmt::Display for RulesetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroMultiple => "the scoring multiple must not be zero",
            Self::ImpossibleDeal => "reshuffling below three doubles rejects every deal",
            Self::Syntax => "malformed ruleset",
        })
    }
}

impl std::error::Error for RulesetError {}

impl fmt::Display for Ruleset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let opening = match self.opening_double {
            OpeningDouble::Both => "both",
            OpeningDouble::Single => "single",
            OpeningDouble::Nothing => "nothing",
        };
        write!(
            f,
            "target={} multiple={} pass={} galo={} no-double={} double-out={} reshuffle={} opening-double={opening}",
            self.target,
            self.multiple,
            self.pass,
            self.galo,
            self.no_double,
            self.double_out,
            self.reshuffle,
        )
    }
}

impl FromStr for Ruleset {
    type Err = RulesetError;

    fn from_str(s: &str) -> Result<Self, RulesetError> {
        let mut fields = s.split(' ');
        let mut field = |name: &str| {
            fields
                .next()
                .and_then(|f| f.strip_prefix(name)?.strip_prefix('='))
                .ok_or(RulesetError::Syntax)
        };
        let number = |text: &str| text.parse::<u16>().map_err(|_| RulesetError::Syntax);
        let rules = Ruleset {
            target: number(field("target")?)?,
            multiple: number(field("multiple")?)?,
            pass: number(field("pass")?)?,
            galo: number(field("galo")?)?,
            no_double: number(field("no-double")?)?,
            double_out: number(field("double-out")?)?,
            reshuffle: number(field("reshuffle")?)?,
            opening_double: match field("opening-double")? {
                "both" => OpeningDouble::Both,
                "single" => OpeningDouble::Single,
                "nothing" => OpeningDouble::Nothing,
                _ => return Err(RulesetError::Syntax),
            },
        };
        if fields.next().is_some() {
            return Err(RulesetError::Syntax);
        }
        rules.validate()?;
        Ok(rules)
    }
}
