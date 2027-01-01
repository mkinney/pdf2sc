//! Of which words the unit of a sheet is taken (#46). Each word that names a unit, wherever it stands (`unit::units_of`), or only
//! those that are not the unit of an amount or of one thing. The second way is surer of itself, and a note that is broken over two
//! lines can mislead it in more ways than a list can hold. So it decides alone only on a sheet that names one unit. Where two are
//! named, whatever they are said of, the first way is taken with all its marks, and the second one can only add a question.
//! Provenance: original code (#46, #352).

use super::amounts::{is_cut_at_a_thing, is_of_amount, is_of_sheet};
use super::letters::{tidy, upper};
use super::pattern::patterns;
use super::unit::{IN, INCH, LONG_INCH, LONG_MM, MM, first, has, is_system, says, units_of};
use super::{Sizes, Unit};

/// Which words name the unit of the sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heard {
    /// Each that names one.
    Each,
    /// Not those at an amount: 0.005 MILLIMETERS, 25 POUND-INCHES.
    #[default]
    OfSheet,
}

patterns! {
    /// The names of units of length, in any meaning. One too many costs nothing here: then the sheet is read as if each word counts.
    ANY_MM = new(r"MILLI|METRIC|HYBRID|毫米|(?<![A-Z])(?:N[-. ]?|KG[-. ]?)?MM(?![A-Z])");
    /// IN with a word behind it is no unit, IN ACCORDANCE, but behind a number, another unit or a label it is: 2 IN DEEP, 25 LB IN.
    ANY_INCH = new(r#"INCH|HYBRID|ZOLL|英寸|\d ?"|(?<![A-Z])IN\.?(?= ?$| ?[^A-Z\d ])|(?:\d|[:=(]|[-./]|\b(?:LBF?S?|OZF?|SQ|CU|CUBIC|SQUARE|IN)) ?IN(?![A-Z])"#);
    ANY_FOOT = new(r"(?<![A-Z])(?:FEET|FOOT|FT)(?![A-Z])|\d ?'");
    ANY_METER = new(r"(?:^|[^A-Z])MET(?:ER|RE)S?(?![A-Z])|^\(?M\)?\.?$|[:=(] ?M\)?\.?$");
    ANY_OTHER = new(r"CENTIM|(?<![A-Z])CM(?![A-Z])|MICRON|MICROMET|[µμΜ]M(?![A-Z])|(?<![A-Z])(?:MILS|YARDS?)(?![A-Z])");
}

/// Do these texts name two units of length or more, each in any meaning: a note, an amount, a torque, a tolerance, a title?
pub fn names_two<'a>(texts: impl Iterator<Item = &'a str>) -> bool {
    let all = [&ANY_MM, &ANY_INCH, &ANY_FOOT, &ANY_METER, &ANY_OTHER];
    let mut found = [false; 5];
    for text in texts {
        let text = upper(&tidy(text));
        for (is, name) in found.iter_mut().zip(all) {
            *is = *is || name.is(&text);
        }
    }
    found.iter().filter(|is| **is).count() > 1
}

/// The only place where the two ways are compared, for a sheet that names two units. `each`: as read by each word, `own`: by those of
/// the sheet. The unit of `each` stays with its marks. When the other way does not take that unit, the sheet names both.
pub fn never_surer(each: Sizes, own: &Sizes) -> Sizes {
    if each.unit.is_none() || each.unit == own.unit {
        return each;
    }
    Sizes {
        units: vec![Unit::Mm, Unit::Inch],
        ..each
    }
}

fn long_words(unit: Unit) -> &'static [&'static str] {
    match unit {
        Unit::Mm => &LONG_MM,
        Unit::Inch => &LONG_INCH,
    }
}

/// Is the word for this unit there at all, also at an amount?
fn has_long(texts: &[String], unit: Unit) -> bool {
    has(texts, long_words(unit), |_, _| true)
}

/// Can each word that names this unit speak of one thing alone, as FILM THICKNESS IN MM and SCREW SIZES IN MM do?
fn is_weak(texts: &[String], unit: Unit) -> bool {
    let (words, is_said): (&[&str], bool) = match unit {
        Unit::Mm => (&MM, is_system(texts, "METRIC")),
        Unit::Inch => (&INCH, texts.iter().any(|t| is_in_of_sheet(t))),
    };
    let is_alone = |t: &String| words.contains(&t.trim_matches(['(', ')']));
    let is_named = |t: &str, at| is_of_sheet(t, at, false);
    let is_long = |t: &str, at| is_of_sheet(t, at, true);
    let is_bare = || texts.iter().any(is_alone) || has(texts, long_words(unit), is_long);
    !(is_said || has(texts, words, is_named) || (is_bare() && !is_cut_at_a_thing(texts)))
}

/// UNITS: IN, and not PIPE SIZES: IN.
fn is_in_of_sheet(text: &str) -> bool {
    let found = IN.find(text);
    let at = found.and_then(|f| Some(f.before().len() + f.all().rfind("IN")?));
    at.is_some_and(|at| is_of_sheet(text, (at, at + 2), false))
}

/// Does the only unit that the words name leave room for `other`, the one of the general tolerance? DIMENSIONS ARE IN INCHES
/// holds beside ±0.1 MM, and not beside the long word, ±0.1 MILLIMETERS.
pub fn gives_way(texts: &[String], named: Unit, other: Unit) -> bool {
    let texts: Vec<String> = texts.iter().map(|t| first(t)).collect();
    named != other && (has_long(&texts, other) || is_weak(&texts, named))
}

/// As `units_of`, without the words that are the unit of an amount.
fn units_of_sheet(texts: &[String]) -> Vec<Unit> {
    let texts: Vec<String> = texts.iter().map(|t| first(t)).collect();
    let is_free = |t: &str, at| !is_of_amount(t, at);
    let is_named = |unit: Unit| {
        let (words, is_said): (&[&str], bool) = match unit {
            Unit::Mm => (&MM, is_system(&texts, "METRIC")),
            Unit::Inch => (&INCH, texts.iter().any(|t| IN.is(t))),
        };
        is_said || says(&texts, words) || has(&texts, long_words(unit), is_free)
    };
    let named = [Unit::Mm, Unit::Inch].map(is_named);
    // HYBRID alone names both (`units_of`).
    if named == [false, false] && is_system(&texts, "HYBRID") {
        return vec![Unit::Mm, Unit::Inch];
    }
    // Beside a weak name, a word for the other unit counts at an amount too.
    let is_beside = |weak: bool, own: Unit, other: Unit| {
        weak && is_weak(&texts, own) && has_long(&texts, other)
    };
    let [mm, inch] = named;
    let is = [
        (mm || is_beside(inch, Unit::Inch, Unit::Mm), Unit::Mm),
        (inch || is_beside(mm, Unit::Mm, Unit::Inch), Unit::Inch),
    ];
    is.into_iter().filter(|b| b.0).map(|b| b.1).collect()
}

impl Heard {
    /// The units that the words of a drawing name: none, one, or both. `texts`: in capital letters.
    pub fn units_of(self, texts: &[String]) -> Vec<Unit> {
        match self {
            Self::Each => units_of(texts),
            Self::OfSheet => units_of_sheet(texts),
        }
    }

    /// One of so many numbers has to have the mark of a foot before a sheet is in feet (`unit::foreign_of`). One of many can be the
    /// minutes of an angle, or a slip of the pen; inches need a quarter of the sizes too (unit_signs.rs). On a picture it can be a
    /// speck as well.
    pub fn in_feet(self, is_picture: bool) -> usize {
        match (is_picture, self) {
            (true, _) => 3,
            (false, Self::OfSheet) => 4,
            (false, Self::Each) => usize::MAX,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Heard, Unit, names_two, upper};

    #[test]
    fn two_units_are_found_in_any_meaning() {
        for (a, b) in [
            ("PLATING THICKNESS 0.005", "MILLIMETERS."),
            ("DIMENSIONS ARE", "INCHES"),
            ("FOR SCREWS OF 6MM", "M6X1"),
            ("UNITS:", "METRIC"),
            ("SEE DETAIL IN VIEW B", "HOLES IN 2 PLACES"),
            ("IN ACCORDANCE WITH ISO 2768", "0.1 MM"),
            ("MATERIAL: MMA", "PIN 4, FINISH"),
        ] {
            assert!(!names_two([a, b].into_iter()), "{a}, {b}");
        }
        for inch in [
            "25 POUND-INCHES",
            "125 MICROINCHES",
            "DECIMAL INCH",
            "IN",
            "IN.",
            "(IN)",
            "UNITS: IN",
            "UNITS: IN | SHEET 1",
            "±0.005 IN",
            "±.005IN",
            "25 LB-IN",
            "25 LB IN MAX",
            "2 IN DEEP",
            "1/2\" PIPE",
            "DIMENSIONS ARE IN IN UNLESS NOTED",
        ] {
            for mm in [
                "SHIM 0.05 MM",
                "6MM",
                "5 N-MM",
                "MILLI-",
                "METRIC",
                "GRAM-MILLIMETERS",
                "(mm)",
            ] {
                assert!(names_two([inch, mm].into_iter()), "{inch}, {mm}");
            }
            for other in ["5'", "10 CM", "METERS", "UNITS: M", "50 µm"] {
                assert!(names_two([inch, other].into_iter()), "{inch}, {other}");
            }
        }
        assert!(names_two(["HYBRID"].into_iter()));
    }

    #[test]
    fn the_word_at_an_amount_is_heard_in_one_way_only() {
        let text = [upper("PLATING THICKNESS 0.005 MILLIMETERS")];
        assert_eq!(Heard::Each.units_of(&text), [Unit::Mm]);
        assert_eq!(Heard::OfSheet.units_of(&text), []);
    }
}
