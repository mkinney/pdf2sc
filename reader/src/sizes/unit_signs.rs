//! What speaks for mm or for inches on a sheet that does not name its unit: how its numbers and tolerances are written, its threads
//! and drills, a unit at a few of its sizes, and the scale at which its lines are drawn. One sign alone can mislead, and a wrong
//! unit makes a part 25.4 times too large or too small: so it is never more than a guess.
//! Provenance: original code; the signs are those of https://github.com/mkinney/pdf2sc/issues/187, and the rules are in
//! docs/decisions/187-unit-from-the-sheet.md.

use super::letters::{tidy, upper};
use super::pattern::{Pattern, patterns};
use super::reading::About;
use super::unit_scale::{is_clear, usual};
use super::unit_word::What;
use super::{Doubt, Kind, Sizes, State, Unit};
use crate::Page;

/// Lengths that have to say the same scale, when no title block names it.
const LENGTHS: usize = 3;
/// Examples in a sentence.
const SHOWN: usize = 3;

patterns! {
    /// .250, 1.375 and 3/8.
    AS_INCH = new(r"^(?:\.\d+|\d+\.\d{{3,4}}|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64))$");
    /// 1.375 is not among these: a program can write mm with three decimals too. Beside two of these it counts.
    INCH_ONLY = new(r"^(?:\.\d+|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64))$");
    COMMA = new(r"^\d+,\d{{1,2}}$");
    /// 12 and 130. Inches are seldom so large and without a part.
    WHOLE = new(r"^\d{{2,}}$");
    /// N: some fonts have the sign Ø at the letter n (words.rs), and here the texts are in capital letters.
    SIGN = new(r"^(?:[SØRN] ?)+");
    /// ±.005, +.010 and ±1/64. Of ±.5 nobody can tell, and ±.25° is an angle.
    INCH_LIMIT = new(r"(?:^|[ (/X])(?:± ?(?:\.\d{{2,5}}|1/(?:16|32|64|128))|[+-] ?\.\d{{2,5}})(?![\d°]| ?(?:°|DEG|MM))");
    MM_LIMIT = new(r"ISO ?(?:2768|13920)(?!\d)|± ?\d+,\d+(?! ?(?:°|DEG|IN))");
    INCH_THREAD = new(r"(?:^|[ X×])(?:#\d|\d+/\d+ ?- ?\d)|\bUN[CFS]?\b|\bUNEF\b|\bN[CF]\b");
    MM_THREAD = new(r"(?:^|[ X×])M\d");
    /// In the middle of a note only a thread with all of its name is one: 1/4-20 UNC and M6X1.
    INCH_IN_NOTE = new(r"(?:^|[ X×(])(?:#\d+|\d+/\d+|\d+) ?- ?\d+ ?(?:UN[CFS]?|UNEF|N[CF])\b");
    MM_IN_NOTE = new(r"(?:^|[ X×(])M\d+ ?[X×] ?\d");
    /// A drill with a number or a letter for its name.
    INCH_DRILL = new(r"(?:^|[ (])(?:(?:#|NO\.? ?)\d{{1,2}}|(?:LETTER|LTR\.?) [A-Z]) DRILL\b");
}

/// What speaks for one unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Side {
    /// Each as the end of a sentence.
    pub(super) signs: Vec<String>,
    /// How many kinds of signs that is. A weak sign is none, and a text that is a sign already is not another one.
    kinds: usize,
    /// What each of the signs is about.
    pub(super) about: Vec<What>,
}

/// What speaks for one unit and what for the other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitSigns {
    mm: Side,
    inch: Side,
    /// The scale of the title block and the lines fit each other in one unit only.
    pub(super) by_title: bool,
    /// The unit in which the numbers are written, and whether that is more than a weak sign.
    pub(super) numbers: Option<(Unit, bool)>,
    /// The same, when it is clear by itself.
    pub(super) written: Option<Unit>,
}

/// All signs together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Two kinds of signs or more, or the scale of the title block, and nothing against them.
    Likely(Unit),
    /// They say different things.
    Differ,
    /// Too few to be likely, but the way in which the numbers are written points clearly to one unit: that is a guess (#188).
    Written(Unit),
    TooFew,
}

fn word(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    }
}

/// `(".250", "1.375")`
fn shown(all: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for t in all.iter().map(|t| format!("\"{t}\"")) {
        if out.len() < SHOWN && !out.contains(&t) {
            out.push(t);
        }
    }
    format!("({})", out.join(", "))
}

pub(super) fn found(texts: &[String], is: &Pattern) -> Vec<String> {
    texts.iter().filter(|t| is.is(t)).cloned().collect()
}

/// Is one of these texts no sign yet? `used`: texts that are one. `numbers`: sizes that are one by how they are written.
fn is_new(texts: &[String], used: &[String], numbers: &[String]) -> bool {
    let has_number = |t: &str| {
        let mut words = t.split_whitespace().map(|w| SIGN.without(w));
        words.any(|w| numbers.contains(&w))
    };
    texts.iter().any(|t| !used.contains(t) && !has_number(t))
}

impl UnitSigns {
    /// `is_kind`: it counts as a kind of its own.
    fn add(&mut self, unit: Unit, what: What, text: String, is_kind: bool) {
        let side = match unit {
            Unit::Mm => &mut self.mm,
            Unit::Inch => &mut self.inch,
        };
        side.signs.push(text);
        side.about.push(what);
        side.kinds += usize::from(is_kind);
    }

    pub(super) fn side(&self, unit: Unit) -> &Side {
        match unit {
            Unit::Mm => &self.mm,
            Unit::Inch => &self.inch,
        }
    }

    pub fn says(&self) -> Says {
        let is_enough = |s: &Side| s.kinds > 1 || (s.kinds == 1 && self.by_title);
        match (self.mm.signs.is_empty(), self.inch.signs.is_empty()) {
            (false, false) => Says::Differ,
            (false, true) if is_enough(&self.mm) => Says::Likely(Unit::Mm),
            (true, false) if is_enough(&self.inch) => Says::Likely(Unit::Inch),
            _ => self.written.map_or(Says::TooFew, Says::Written),
        }
    }

    pub fn of(&self, unit: Unit) -> &[String] {
        &self.side(unit).signs
    }

    /// The same, but nothing when all of them are weak: a person who chose the other unit is not warned for these.
    pub fn strong(&self, unit: Unit) -> &[String] {
        match self.side(unit) {
            side if side.kinds > 0 => &side.signs,
            _ => &[],
        }
    }

    /// 4.00 says nothing, so a quarter of the sizes is enough for inches; for mm more than half. Of both, four times as many
    /// as are written in the other way. A sheet that has both ways, and neither of them so often, speaks for both.
    /// Gives the sizes that are a sign for mm, and those for inches.
    fn numbers(&mut self, sizes: &Sizes) -> [Vec<String>; 2] {
        let plain = sizes.sizes.iter().filter(|s| s.kind != Kind::Angle);
        let plain = plain.filter(|s| s.value.is_some());
        let texts: Vec<String> = plain.map(|s| SIGN.without(&tidy(&s.text))).collect();
        let inch = found(&texts, &AS_INCH);
        let mm = [found(&texts, &COMMA), found(&texts, &WHOLE)].concat();
        let are_inch = |n: usize| n > 1 && 4 * n >= texts.len().max(16 * mm.len());
        let as_many = 4 * inch.len();
        let are_mm = |n: usize| n > 2 && 2 * n > texts.len() && n >= as_many;
        let (as_inch, as_mm) = (are_inch(inch.len()), are_mm(mm.len()));
        let both = !inch.is_empty() && !mm.is_empty() && !as_inch && !as_mm;
        // A size that names its unit is a sign by that.
        let less = |n: usize| n.saturating_sub(sizes.marks.inch);
        let only = less(found(&texts, &INCH_ONLY).len());
        let is_strong = only > 1 && are_inch(less(inch.len()));
        let bare = mm.len().saturating_sub(sizes.marks.mm);
        let mut out = [Vec::new(), Vec::new()];
        if as_inch || both {
            let text = format!("numbers are written as inches are {}", shown(&inch));
            self.add(
                Unit::Inch,
                What::Numbers,
                text,
                is_strong || (both && only > 0),
            );
            self.numbers = Some((Unit::Inch, is_strong));
            out[1] = inch;
        }
        if as_mm || both {
            let text = format!("numbers are written as mm are {}", shown(&mm));
            self.add(
                Unit::Mm,
                What::Numbers,
                text,
                are_mm(bare) || (both && bare > 0),
            );
            self.numbers = Some((Unit::Mm, are_mm(bare)));
            out[0] = mm;
        }
        out
    }

    /// Tolerances and the unit at a number are one kind together: `±.005 IN` is both, and so is `4.00" ±.005`.
    fn limits(&mut self, unit: Unit, sizes: &Sizes, limits: &[String], numbers: &[String]) {
        let name = word(unit);
        let marks = match unit {
            Unit::Mm => sizes.marks.mm,
            Unit::Inch => sizes.marks.inch,
        };
        let is_general = sizes.general.unit == Some(unit);
        let at_sizes = match marks {
            1 => format!("1 size has {name} behind its number"),
            n => format!("{n} sizes have {name} behind their number"),
        };
        let mut is_kind = marks > 0 || is_general || is_new(limits, &[], numbers);
        for (is_there, what, text) in [
            (
                !limits.is_empty(),
                What::Limits,
                format!("tolerances of {name} {}", shown(limits)),
            ),
            (marks > 0, What::Marks, at_sizes),
            (
                is_general,
                What::Limits,
                format!("the general tolerance is in {name}"),
            ),
        ] {
            if is_there {
                self.add(unit, what, text, std::mem::take(&mut is_kind));
            }
        }
    }

    fn scale(&mut self, sizes: &Sizes) {
        let scale = &sizes.scale;
        if let (State::Unit, Some(unit)) = (scale.state, scale.unit) {
            self.by_title = true;
            let said = scale.said.as_deref().unwrap_or_default();
            let text = format!(
                "the scale {said} fits the lengths of the lines only in {}",
                word(unit)
            );
            self.add(unit, What::Lines, text, true);
            return;
        }
        // A sheet that was printed smaller has a scale that says nothing. The title block shows it, when it names one.
        let alone = scale.state == State::Lines && scale.unsure.is_empty();
        let Some(by) = scale
            .per_point
            .filter(|_| alone && scale.fit >= LENGTHS && 2 * scale.fit > scale.of)
        else {
            return;
        };
        let Some((unit, at)) = usual(by) else {
            return;
        };
        let text = format!(
            "the lines are drawn at a usual scale only in {} ({at})",
            word(unit)
        );
        self.add(unit, What::Lines, text, true);
    }
}

impl Page {
    /// For a drawing that does not name one unit. `sizes`: as they are read when nobody has chosen a unit. A choice hides signs.
    pub fn unit_signs(&self, sizes: &Sizes) -> UnitSigns {
        let mut out = UnitSigns::default();
        let [as_mm, as_inch] = out.numbers(sizes);
        let texts = self.texts.iter().map(|t| upper(&tidy(&t.text)));
        let texts: Vec<String> = texts.collect();
        // What can also be a range of numbers is no thread for sure.
        let threads = sizes.notes.iter().filter(|n| {
            n.about == About::Thread && !n.doubts.iter().any(|d| matches!(d, Doubt::Range(..)))
        });
        let threads: Vec<String> = threads.map(|n| upper(&tidy(&n.text))).collect();
        let tools = |own: &Pattern, in_note: &[&Pattern]| -> Vec<String> {
            let own = threads.iter().filter(|t| own.is(t));
            let more = texts.iter().filter(|t| in_note.iter().any(|p| p.is(t)));
            own.chain(more).cloned().collect()
        };
        let mm = tools(&MM_THREAD, &[&MM_IN_NOTE]);
        let inch = tools(&INCH_THREAD, &[&INCH_IN_NOTE, &INCH_DRILL]);
        let mm = (Unit::Mm, "threads of mm", mm, &*MM_LIMIT, as_mm);
        let what = "threads or drills of inches";
        let inch = (Unit::Inch, what, inch, &*INCH_LIMIT, as_inch);
        for (unit, what, all, limit, numbers) in [mm, inch] {
            let limits = found(&texts, limit);
            out.limits(unit, sizes, &limits, &numbers);
            if !all.is_empty() {
                let is_kind = is_new(&all, &limits, &numbers);
                let text = format!("{what} {}", shown(&all));
                out.add(unit, What::Bought, text, is_kind);
            }
        }
        // The paper of a picture has no known size, so its lines have no scale that could be a usual one.
        let is_picture = self.scanned;
        if !is_picture {
            out.scale(sizes);
        }
        let clear = |(unit, is_strong): &(Unit, bool)| match is_picture {
            true => *is_strong,
            false => is_clear(*unit, *is_strong, &sizes.scale),
        };
        out.written = out.numbers.filter(clear).map(|n| n.0);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;
    use super::{
        INCH_DRILL, INCH_IN_NOTE, INCH_LIMIT, INCH_THREAD, MM_IN_NOTE, MM_LIMIT, MM_THREAD,
    };
    use super::{Says, Unit, UnitSigns, What::Numbers, is_new};

    fn are(p: &Pattern, yes: &[&str], no: &[&str]) {
        for t in yes {
            assert!(p.is(t), "{t}");
        }
        for t in no {
            assert!(!p.is(t), "{t}");
        }
    }

    #[test]
    fn a_tolerance_can_tell_the_unit() {
        let yes = [".XXX ±.005", "±.01", "+.010", ".750 -.005", "± 1/64"];
        are(
            &INCH_LIMIT,
            &yes,
            &["±.5", "±.25°", "±0.005", "±.05 MM", "A-.250", "±.250 DEG"],
        );
        are(
            &MM_LIMIT,
            &["ISO 2768-MK", "±0,1"],
            &["ISO 27681", "±0.1", "±0,5°"],
        );
    }

    #[test]
    fn a_thread_or_a_drill_can_tell_the_unit() {
        let yes = ["1/4-20", "4X #10-32", "8-32 UNC", "1/2-13 NC"];
        are(&INCH_THREAD, &yes, &["M6", "M8X1.25", "G 1/2"]);
        are(&MM_THREAD, &["M6", "4X M8X1.25"], &["AM6", "1/4-20"]);
        let yes = ["THREADS 1/4-20 UNC", "TAP (#10-32 UNF)", "1-8 UNC"];
        are(
            &INCH_IN_NOTE,
            &yes,
            &["SHEET 1/4-20", "1-8", "DATE 1-20 UNKNOWN"],
        );
        are(
            &MM_IN_NOTE,
            &["TAP M6X1 THRU", "M8 X 1.25"],
            &["M6", "ROOM6X1"],
        );
        are(
            &INCH_DRILL,
            &["#7 DRILL", "NO. 7 DRILL THRU", "LETTER F DRILL"],
            &["2 DRILL", "7 DRILL", "CENTER DRILL #3"],
        );
    }

    #[test]
    fn one_sign_is_too_few_and_two_sides_are_none() {
        let signs = |mm: usize, inch: usize, weak: usize| {
            let mut out = UnitSigns::default();
            (0..mm).for_each(|_| out.add(Unit::Mm, Numbers, "x".into(), true));
            (0..inch).for_each(|_| out.add(Unit::Inch, Numbers, "x".into(), true));
            (0..weak).for_each(|_| out.add(Unit::Inch, Numbers, "x".into(), false));
            out
        };
        assert_eq!(signs(0, 0, 0).says(), Says::TooFew);
        assert_eq!(signs(1, 0, 0).says(), Says::TooFew);
        assert_eq!(signs(0, 2, 0).says(), Says::Likely(Unit::Inch));
        assert_eq!(signs(4, 1, 0).says(), Says::Differ);
        let by_title = UnitSigns {
            by_title: true,
            ..signs(1, 0, 0)
        };
        assert_eq!(by_title.says(), Says::Likely(Unit::Mm));
        // A weak one makes no unit likely, and is still against the other one.
        assert_eq!(signs(0, 1, 2).says(), Says::TooFew);
        assert_eq!(signs(4, 0, 1).says(), Says::Differ);
        assert!(signs(0, 0, 1).strong(Unit::Inch).is_empty());
    }

    #[test]
    fn a_text_is_one_sign() {
        let all = |t: &[&str]| t.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        let (at_size, numbers) = (all(&["2X Ø.250 ±.005"]), all(&[".250"]));
        assert!(!is_new(&at_size, &[], &numbers), "its number is one");
        assert!(!is_new(&at_size, &at_size, &[]), "it is one itself");
        assert!(is_new(&at_size, &[], &all(&[".25"])));
        let by_letter = all(&["4X N.250 ±.005 THRU"]);
        assert!(!is_new(&by_letter, &[], &numbers), "the letter n for Ø");
        let more = all(&["2X Ø.250 ±.005", ".XXX ±.005"]);
        assert!(is_new(&more, &[], &numbers));
    }
}
