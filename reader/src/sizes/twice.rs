//! One size that is written in two units: .313[7.95] or 2.00 (50.8).
//! Provenance: port of `second`, `rounded` and their patterns in `web/page/read-twice.js`, of this repository.

use super::Unit;
use super::convert::{Two, Written};
use super::doubt::Doubt;
use super::measure::{limits_form, size, unit_of};
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::run::Run;
use super::second::is_same_tolerance;
use super::value::{Tolerance, plain, tolerance};

const OWN: &str = r#"(?:mm|inch|in\.?|")?"#;

patterns! {
    /// Also with its own tolerance: 45 ±0.1 [1.772 ±.004] (#301).
    SQUARE = any_case(r"(?<=\d ?{OWN}) ?\[ ?[\d.,]+(?: ?{})? ?{OWN} ?\]", limits_form());
    INSIDE = any_case(r"^\[ ?(?<number>[\d.,]+)(?: ?(?<limits>[±+0-].*?))? ?{OWN} ?\]$");
    /// Round brackets say many things: they hold a second unit only when it is the same size, 2.00 (50.8).
    ROUND = any_case(r"(?<=\d ?{OWN}) ?\( ?([\d.,]+) ?{OWN} ?\)$");
    MAY_COUNT = new(r"^ ?\( ?\d+ ?\)$");
    /// The first number with its unit, and the one in brackets. Not with a tolerance: nobody knows which unit that has.
    TWICE = any_case(r#"(?<![\d.,/⁄'±+-] ?)(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|") ?([\[(]) ?(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|")? ?([\])])(?!.*[±+]|.*- ?[\d.,])"#);
}

/// The unit at a number wins over the one of the sheet (#125): of 0.63in [15.9mm] on a sheet in millimeters 15.9 is the size,
/// and the other one is told beside it.
pub fn in_unit(text: &str, unit: Option<Unit>) -> String {
    let Some(unit) = unit else {
        return text.to_string();
    };
    TWICE.replaced(text, |f| {
        let part = |i| f.group(i).unwrap_or_default();
        let (first, own, open, other, its, close) =
            (part(1), part(2), part(3), part(4), part(5), part(6));
        let is_other = match unit_of(&its) {
            Some(its) => its == unit,
            None => !may_count(&format!("{open}{other}{close}")),
        };
        if unit_of(&own) == Some(unit) || !is_other {
            return f.all();
        }
        let set = match unit {
            Unit::Mm => "mm",
            Unit::Inch => "in",
        };
        format!("{other} {set} {open}{first}{own}{close}")
    })
}

/// A whole number without a unit can be a count, 51 (2).
pub fn may_count(text: &str) -> bool {
    MAY_COUNT.is(text)
}

/// The text of a run without the numbers in square brackets that stand in it, and these.
pub fn square(text: &str) -> (String, Vec<String>) {
    let inside: Vec<String> = SQUARE.all(text).iter().map(Found::all).collect();
    (SQUARE.without(text), inside)
}

pub fn said(other: &str) -> String {
    format!("Beside it stands the same size in another unit: {other}.")
}

/// Do both units say the same tolerance, where the second one stands in the brackets with its own? Each number is rounded by
/// itself, and never by a third.
fn same_limits(own: Tolerance, other: Tolerance, times: f64, slip: f64) -> bool {
    let pairs = [(own.upper, other.upper), (own.lower, other.lower)];
    pairs.into_iter().all(|(a, b)| {
        let (a, b) = (a * times, b);
        (a - b).abs() <= slip.min(0.34 * a.abs().max(b.abs()) + 1e-9)
    })
}

/// Is it the same size, converted to the last digit that it shows? Then the two numbers say the unit of the first one, also when
/// it is not written. A tolerance in the brackets has to be the own one, converted.
pub fn second(read: &mut Reading, inside: &[String], unit: Option<Unit>) {
    let told: Vec<&str> = inside.iter().map(|s| s.trim()).collect();
    let told = told.join(" ");
    let limits = INSIDE.find(&told).and_then(|p| p.named("limits"));
    let is_one = inside.len() == 1 && read.value.is_some();
    let both = Written::of(&read.text).filter(|_| is_one);
    let both = both.zip(Written::of(&told));
    let ways = [Unit::Inch, Unit::Mm].map(|own| (own, both.map(|(a, b)| Two::new(a, own, b))));
    let own_limits = read.tolerance;
    let limits_agree = |unit: Unit| {
        let Some(text) = &limits else { return true };
        let last = Written::of(text).map_or(1.0, |w| w.last);
        let (times, slip) = match unit {
            Unit::Inch => (25.4, last),
            Unit::Mm => (1.0 / 25.4, 1.1 * last),
        };
        let both = own_limits.zip(tolerance(text, None));
        both.is_some_and(|(own, other)| same_limits(own, other, times, slip))
    };
    let same = ways.iter().find(|(own, two)| {
        read.unit.is_none_or(|unit| unit == *own)
            && two.is_some_and(|two| two.agrees(*own))
            && limits_agree(*own)
    });
    let Some((same, _)) = same.copied() else {
        let two = ways.iter().filter_map(|(_, two)| *two);
        let apart = two.map(|two| two.apart()).min_by(f64::total_cmp);
        let near = ways.iter().any(|(_, two)| two.is_some_and(|t| t.is_near()));
        read.word(told.clone());
        read.doubt(Doubt::NotTheSame {
            own: read.text.clone(),
            other: told,
            apart: apart.filter(|_| near),
        });
        return;
    };
    read.told.push(said(&told));
    let own = *read.unit.get_or_insert(same);
    if unit.is_some_and(|u| u != own) {
        read.doubt(Doubt::OtherUnit(own));
    }
}

/// What two numbers say that stand for one size.
pub struct Same {
    /// The unit of the first one.
    pub first: Unit,
    pub agrees: bool,
    /// In mm.
    pub apart: f64,
}

/// Is one of the two the other one, rounded, or cut off at a decimal? Nobody cuts off a whole millimeter: 6 [.272] are two sizes.
fn is_rounded(two: &Two) -> bool {
    let is = |written: Written, whole: f64| {
        let off = written.value - whole;
        off.abs() <= written.last / 2.0 + 1e-9
            || (written.last < 1.0 && off < 0.0 && -off < written.last)
    };
    is(two.mm, 25.4 * two.inch.value) || is(two.inch, two.mm.value / 25.4)
}

/// In which unit is the first one of two numbers, and are they the same size? By the names of their units, else by the sum, also with
/// a slip in one of them. None: they are no pair.
pub fn same(a: &str, b: &str, [first, second]: [Option<Unit>; 2]) -> Option<Same> {
    let (a, b) = (Written::of(a)?, Written::of(b)?);
    let ways = [Unit::Inch, Unit::Mm].into_iter().filter(|own| {
        first.is_none_or(|unit| unit == *own) && second.is_none_or(|unit| unit != *own)
    });
    let all = ways.filter_map(|own| {
        let two = Two::new(a, own, b);
        let agrees = (two.agrees(Unit::Mm) || two.agrees(Unit::Inch)) && is_rounded(&two);
        let (apart, part) = (two.apart(), two.apart() / two.mm.value);
        let same = Same {
            first: own,
            agrees,
            apart,
        };
        (agrees || two.is_near()).then_some((!agrees, part, same))
    });
    let best = all.min_by(|x, y| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)));
    best.map(|b| b.2)
}

impl Same {
    /// Do the limits of both say the same? `is_first`: `mine` stands at the first number.
    pub fn same_limits(&self, mine: &str, its: &str, is_first: bool) -> bool {
        let last = Written::of(its).map_or(1.0, |w| w.last);
        let (times, slip) = match is_first == (self.first == Unit::Inch) {
            true => (25.4, last),
            false => (1.0 / 25.4, 1.1 * last),
        };
        let both = tolerance(mine, None).zip(tolerance(its, None));
        both.is_some_and(|(mine, its)| same_limits(mine, its, times, slip))
    }
}

/// The same for the number that `dual.rs` took out of the text. Its limits are compared, and never taken: they were converted too.
pub fn beside(read: &mut Reading, r: &Run, other: &str, unit: Option<Unit>) {
    second(read, &[other.to_string()], unit);
    let own = Run::plain(other.trim_matches(['[', ']', '(', ')', ' ']));
    let limits = size(&own, &own.text, None).and_then(|o| o.tolerance);
    let (mine, its) = ((read.tolerance, r), (limits, &own));
    let is_same = match unit.or(read.unit) {
        Some(Unit::Inch) => is_same_tolerance(its, mine),
        _ => is_same_tolerance(mine, its),
    };
    if !is_same || (limits.is_some() && read.tolerance.is_none()) {
        read.doubt(Doubt::OtherSays(other.into()));
    }
}

pub fn rounded(r: &Run, text: &str, unit: Option<Unit>) -> Option<Reading> {
    let found = ROUND.find(text).filter(|f| !may_count(&f.all()))?;
    let mut read = size(r, &found.before(), unit)?;
    let by = plain(&found.group(1)?)? / read.value?;
    let same = |n: f64| (by / n - 1.0).abs() <= 0.01;
    (same(25.4) || same(1.0 / 25.4)).then(|| {
        second(&mut read, &[found.all()], unit);
        read
    })
}
