//! Of a sheet with mm and inches at its sizes: in which of the two was the part thought out? The other numbers were converted. The
//! first sign that gives an answer wins, and each later one that says the other unit is told.
//! Provenance: original code; the rule and what it was tried on stand in docs/decisions/201-ends-and-units.md (#301). The arithmetic is
//! that one inch is 25.4 mm.

use super::Unit;
use super::convert::{Two, Written};
use std::fmt;

/// So many sizes have to say it.
const BY_SUM: usize = 2;
const BY_ROUND: usize = 3;

/// What says which unit is the main one, in the order in which it counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// Sizes with one number only: in the other unit they would have none.
    OneNumber,
    /// 4.72 in is 119.89 mm and not 120.0, but 120 mm is 4.72 in.
    Sum,
    Round,
    Note,
    Title,
    Brackets,
    General,
    Limits,
    /// Nothing says it.
    First,
}

impl fmt::Display for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OneNumber => "the sizes with one number only",
            Self::Sum => "the sum, which fits one way only",
            Self::Round => "the round numbers",
            Self::Note => "a note",
            Self::Title => "the title block",
            Self::Brackets => "the brackets around the other numbers",
            Self::General => "the general tolerance",
            Self::Limits => "the tolerances at the sizes",
            Self::First => "the place of the numbers alone",
        })
    }
}

/// One size of the sheet in both units, as it is written there.
#[derive(Clone, Debug, PartialEq)]
pub struct Both {
    pub mm: String,
    pub inch: String,
    /// How far the two numbers are apart, in mm.
    pub apart: f64,
    /// What says that the unit that was taken is the main one, and what says the other one.
    pub by: Sign,
    pub against: Vec<Sign>,
    /// Some sizes are round in mm only, and others in inches only.
    pub mixed: bool,
}

/// One size with both of its numbers.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub two: Two,
    /// The unit of the number in brackets.
    pub in_brackets: Option<Unit>,
    /// The unit of the first number, from the left or from above.
    pub first: Unit,
    /// The unit of the only number that has a tolerance.
    pub limits: Option<Unit>,
}

/// All that a sheet says about it.
#[derive(Clone, Debug, Default)]
pub struct Said {
    pub pairs: Vec<Pair>,
    /// The units that sizes with one number name, and how many of these name none.
    pub alone: Vec<Unit>,
    pub nameless: usize,
    pub notes: Vec<Unit>,
    pub title: Vec<Unit>,
    pub general: Vec<Unit>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Main {
    pub unit: Unit,
    pub by: Sign,
    /// The signs that say the other unit.
    pub against: Vec<Sign>,
    /// Some sizes are round in mm only and others in inches only.
    pub mixed: bool,
}

impl Main {
    /// Does the sheet say it itself, and nothing else?
    pub fn is_said(&self, said: &Said) -> bool {
        let of = |units: &[Unit]| units == [self.unit];
        let by_brackets = bare(&said.pairs) == Some(self.unit);
        !self.is_doubtful() && (of(&said.notes) || of(&said.title) || by_brackets)
    }

    pub fn is_doubtful(&self) -> bool {
        self.mixed || self.by == Sign::First || !self.against.is_empty()
    }
}

pub fn other(unit: Unit) -> Unit {
    match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    }
}

const UNITS: [Unit; 2] = [Unit::Mm, Unit::Inch];

/// Is it a whole number of these steps?
fn is_step(value: f64, step: f64) -> bool {
    let n = value / step;
    (n - n.round()).abs() < 1e-6
}

/// mm: 30 and 12.5. Inches: a fraction, .125, .0625 or .063, and 1.350; of two decimals only .25, .50 and .75.
fn is_round(n: Written, unit: Unit) -> bool {
    if unit == Unit::Mm {
        return is_step(n.value, 0.5);
    }
    let sixteenth = (n.value - (n.value * 16.0).round() / 16.0).abs();
    if n.last == 0.0 || n.last > 0.005 {
        return sixteenth < 1e-9;
    }
    sixteenth <= n.last / 2.0 + 1e-9 || is_step(n.value, 0.05)
}

/// For how many sizes this is so in one unit only.
fn count(good: &[&Pair], is: impl Fn(&Two, Unit) -> bool) -> [usize; 2] {
    UNITS.map(|u| {
        let only = good
            .iter()
            .filter(|p| is(&p.two, u) && !is(&p.two, other(u)));
        only.count()
    })
}

/// The unit that enough sizes speak for: at least four times as many as for the other one, and half of all.
fn most(count: [usize; 2], fewest: usize, of: usize) -> Option<Unit> {
    let [mm, inch] = count;
    let is = |n: usize, no: usize| n >= fewest && n >= 4 * no && 2 * n >= of;
    match (is(mm, inch), is(inch, mm)) {
        (true, _) => Some(Unit::Mm),
        (_, true) => Some(Unit::Inch),
        _ => None,
    }
}

fn only(units: impl Iterator<Item = Unit>) -> Option<Unit> {
    let mut one = None;
    for unit in units {
        if one.is_some_and(|o| o != unit) {
            return None;
        }
        one = Some(unit);
    }
    one
}

/// The unit of the numbers without brackets, when the brackets hold the same one everywhere.
fn bare(pairs: &[Pair]) -> Option<Unit> {
    only(pairs.iter().filter_map(|p| p.in_brackets)).map(other)
}

/// A size with one number that names no unit is in that of the numbers without brackets. Where words name the other one, nobody
/// can say it.
fn alone(said: &Said) -> Option<Unit> {
    let words = only(said.notes.iter().chain(&said.title).copied());
    let nameless = bare(&said.pairs).filter(|u| words.is_none_or(|w| w == *u));
    let nameless = nameless.filter(|_| said.nameless > 0);
    only(said.alone.iter().copied().chain(nameless))
}

/// None: no size has two numbers that agree.
pub fn main_unit(said: &Said) -> Option<Main> {
    let good = said.pairs.iter();
    let good: Vec<&Pair> = good
        .filter(|p| UNITS.iter().any(|u| p.two.agrees(*u)))
        .collect();
    let first = good.first()?.first;
    let sums = count(&good, |two, unit| two.comes_from(unit));
    let rounds = count(&good, |two, unit| match unit {
        Unit::Mm => is_round(two.mm, unit),
        Unit::Inch => is_round(two.inch, unit),
    });
    let sum = most(sums, BY_SUM, 0).filter(|_| sums.contains(&0));
    let round = most(rounds, BY_ROUND, good.len());
    let mixed = round.is_none() && rounds.iter().all(|n| *n > 1);
    let limits = |u: &Unit| good.iter().any(|p| p.limits == Some(*u));
    // Words and tolerances can say both units. Then the first one counts, and the other one is against it.
    let one = |sign: Sign, unit: Option<Unit>| unit.map(|u| (sign, u)).into_iter().collect();
    let all = |sign: Sign, units: &[Unit]| units.iter().map(|u| (sign, *u)).collect();
    let signs: [Vec<(Sign, Unit)>; 8] = [
        one(Sign::OneNumber, alone(said)),
        one(Sign::Sum, sum),
        one(Sign::Round, round),
        all(Sign::Note, &said.notes),
        all(Sign::Title, &said.title),
        one(Sign::Brackets, bare(&said.pairs)),
        all(Sign::General, &said.general),
        all(
            Sign::Limits,
            &UNITS.into_iter().filter(limits).collect::<Vec<_>>(),
        ),
    ];
    let signs = signs.concat();
    let (by, unit) = signs.first().copied().unwrap_or((Sign::First, first));
    let mut against: Vec<Sign> = Vec::new();
    for (sign, u) in signs {
        if u != unit && !against.contains(&sign) {
            against.push(sign);
        }
    }
    Some(Main {
        unit,
        by,
        against,
        mixed,
    })
}

#[cfg(test)]
mod tests {
    use super::{Main, Pair, Said, Sign, Two, Unit, Written, main_unit};
    use Unit::{Inch, Mm};

    /// The mm first, in no brackets.
    fn pair(mm: &str, inch: &str) -> Pair {
        let of = |t| Written::of(t).expect("a number");
        Pair {
            two: Two::new(of(mm), Mm, of(inch)),
            in_brackets: None,
            first: Mm,
            limits: None,
        }
    }

    fn said(all: &[(&str, &str)]) -> Said {
        Said {
            pairs: all.iter().map(|(mm, inch)| pair(mm, inch)).collect(),
            ..Said::default()
        }
    }

    fn main(said: &Said) -> (Unit, Sign, Vec<Sign>) {
        let Main {
            unit, by, against, ..
        } = main_unit(said).expect("a unit");
        (unit, by, against)
    }

    /// Round in neither unit, and converted both ways.
    const ODD: [(&str, &str); 3] = [("113.36", "4.463"), ("70.18", "2.763"), ("9.83", ".387")];
    const ROUND_MM: [(&str, &str); 3] = [("120", "4.724"), ("70", "2.756"), ("12", ".472")];
    const ROUND_INCH: [(&str, &str); 3] =
        [("114.30", "4.500"), ("9.53", ".375"), ("22.23", ".875")];

    fn bracketed(mut said: Said, unit: Unit) -> Said {
        said.pairs
            .iter_mut()
            .for_each(|p| p.in_brackets = Some(unit));
        said
    }

    #[test]
    fn round_numbers_go_before_words_and_brackets() {
        for (numbers, unit) in [(ROUND_MM, Mm), (ROUND_INCH, Inch)] {
            assert_eq!(main(&said(&numbers)), (unit, Sign::Round, vec![]));
            let mut all = bracketed(said(&numbers), unit);
            all.notes = vec![super::other(unit)];
            let against = vec![Sign::Note, Sign::Brackets];
            assert_eq!(main(&all), (unit, Sign::Round, against));
        }
    }

    #[test]
    fn the_sum_goes_before_round_numbers() {
        // 4.72 in is 119.89 mm.
        let far = said(&[("120.0", "4.72"), ("70.0", "2.76"), ("12.0", ".47")]);
        assert_eq!(main(&far), (Mm, Sign::Sum, vec![]));
    }

    #[test]
    fn each_sign_counts_where_no_earlier_one_does() {
        let odd = said(&ODD);
        assert_eq!(main(&odd), (Mm, Sign::First, vec![]));
        assert!(main_unit(&odd).is_some_and(|m| m.is_doubtful()));
        let mut all = odd.clone();
        all.pairs[0].limits = Some(Inch);
        assert_eq!(main(&all), (Inch, Sign::Limits, vec![]));
        all.general = vec![Mm];
        assert_eq!(main(&all), (Mm, Sign::General, vec![Sign::Limits]));
        let mut all = bracketed(all, Mm);
        assert_eq!(main(&all), (Inch, Sign::Brackets, vec![Sign::General]));
        all.title = vec![Mm];
        let against = vec![Sign::Brackets, Sign::Limits];
        assert_eq!(main(&all), (Mm, Sign::Title, against.clone()));
        all.notes = vec![Mm];
        assert_eq!(main(&all), (Mm, Sign::Note, against));
        all.alone = vec![Inch];
        assert_eq!(main(&all).1, Sign::OneNumber);
    }

    /// Five sizes that have only one number, and no unit at it.
    #[test]
    fn a_size_with_one_number_is_in_the_unit_without_brackets() {
        let mut all = bracketed(said(&ODD), Mm);
        all.nameless = 5;
        assert_eq!(main(&all), (Inch, Sign::OneNumber, vec![]));
        // On a sheet whose words say mm it can as well be one of those.
        all.notes = vec![Mm];
        assert_eq!(main(&all), (Mm, Sign::Note, vec![Sign::Brackets]));
    }

    #[test]
    fn a_slip_says_no_unit() {
        assert_eq!(main_unit(&said(&[("118.36", "4.463")])), None);
        assert_eq!(main_unit(&Said::default()), None);
    }
}
