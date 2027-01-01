//! Threads that cannot be as they are written, where whole.rs does not judge them: M12 X 2 has more than the coarse pitch, and
//! no size has 1/2-10 UNC. The doubts are those of whole.rs. And how wide the hole of a thread can be (#534).
//! Provenance: original code (#311). The threads are those of `plugin/src/build/thread_table.rs`, of this repository, with their
//! public sources there; a test of the importer (pitches_tests.rs) holds the two tables against each other. That no pitch of a metric
//! thread is more than a quarter of its diameter: threads.rs. The core of a thread, 1.082532 pitches less than its outside, and the
//! outside of a numbered size, 0.060 in and 0.013 in more for each number: as that table has them, with its sources.

use super::Unit;
use super::odd::Odd;
use super::pattern::patterns;
use super::value::plain;

/// The outside of a metric thread and its pitches in mm, the coarse one first: no usual one is larger.
const METRICS: [(f64, &[f64]); 12] = [
    (1.6, &[0.35]),
    (2.0, &[0.4]),
    (2.5, &[0.45]),
    (3.0, &[0.5]),
    (4.0, &[0.7]),
    (5.0, &[0.8]),
    (6.0, &[1.0, 0.75]),
    (7.0, &[1.0, 0.75]),
    (8.0, &[1.25, 1.0]),
    (10.0, &[1.5, 1.25]),
    (12.0, &[1.75, 1.5]),
    (14.0, &[2.0, 1.5]),
];
/// An inch thread and its threads for an inch, the least first.
const INCHES: [(&str, &[u32]); 18] = [
    ("0", &[80]),
    ("2", &[56, 64]),
    ("4", &[40, 48]),
    ("5", &[40, 44]),
    ("6", &[32, 40]),
    ("8", &[32, 36]),
    ("10", &[24, 32]),
    ("12", &[24, 28]),
    ("1/4", &[20, 28]),
    ("5/16", &[18, 24]),
    ("3/8", &[16, 24]),
    ("7/16", &[14, 20]),
    ("1/2", &[13, 20]),
    ("9/16", &[12, 18]),
    ("5/8", &[11, 18]),
    ("3/4", &[10, 16]),
    ("7/8", &[9]),
    ("1", &[8]),
];
/// No size of that table has one of these numbers of threads for an inch.
const NEVER: [u32; 7] = [15, 17, 19, 21, 22, 23, 25];

/// Behind a number these say that it is a length or how many.
const NO_PITCH: &str = r"(?:MM|DEEP|DP|DEPTH|TIEF|LG|LONG|HOLES?|PLACES?|PL|PLCS?)\b";

patterns! {
    METRIC = new(r"^M ?(\d+(?:[.,]\d+)?) ?[X×-] ?(\d+(?:[.,]\d+)?)(?![\d.,/]| ?(?:DEEP|DP\b|DEPTH|TIEF|LG\b|LONG|HOLES?|PLACES?|PLCS?|[A-HX×]))");
    /// The first metric thread with a number behind a cross that is no depth, no length and no count, and an inch thread.
    OWN_METRIC = new(r#"(?<![A-Z\d.,/])M(\d+(?:[.,]\d+)?)(?![\d/])(?: ?[X×] ?(\d+(?:[.,]\d+)?|[.,]\d+)(?![\d/A-WYZ"]|[.,]\d| ?[X×](?! ?[\d.])| ?{NO_PITCH}))?"#);
    OWN_INCH = new(r#"(?<![A-Z\d.,/])(\d+/\d+|\d+)"? ?- ?(\d+)(?![\d/"]|[.,]\d| ?[X×]| ?{NO_PITCH})"#);
    INCH = new(r"^#?(\d+/\d+|\d+) ?- ?(\d+)(?![\d.,/])");
    /// These have other pitches.
    OTHER = new(r"NPT|NPS|BSP|PIPE|ACME|UNS|NS\b|BUTT");
}

/// `rest`: a thread without its count and without the words before it, in capital letters.
pub fn pitch(rest: &str) -> Option<Odd> {
    if let Some(m) = METRIC.find(rest) {
        let (wide, pitch) = (plain(&m.group(1)?)?, plain(&m.group(2)?)?);
        let known = METRICS.iter().find(|m| m.0 == wide);
        let most = known.map_or(wide / 4.0, |m| m.1[0]);
        return (pitch > most).then_some(Odd::NoPitch);
    }
    let m = INCH.find(rest).filter(|_| !OTHER.is(rest))?;
    let (wide, own) = (m.group(1)?, m.group(2)?);
    // 1 alone can be the number of a size as well.
    let mut known = INCHES.iter().filter(|i| i.0 != "1");
    let least = known.find(|i| i.0 == wide)?.1[0];
    let threads: u32 = own.parse().ok()?;
    (threads < least || NEVER.contains(&threads)).then_some(Odd::NoUsualPair)
}

/// Whether the note names a thread with a pitch that this size has. `M10-6H` has a class behind it, `M10X20` a depth or a length: any
/// number that is no pitch of the table leaves it open.
pub fn has_pitch(up: &str) -> bool {
    if let Some(m) = OWN_METRIC.find(up) {
        let number = |i: usize| plain(&m.group(i)?);
        let its = number(1).zip(number(2));
        return its.is_some_and(|(wide, own)| {
            let mut known = METRICS.iter();
            known.any(|(d, all)| *d == wide && all.contains(&own))
        });
    }
    OWN_INCH.all(up).iter().any(|m| {
        let own = m.group(1).zip(m.group(2).and_then(|n| n.parse().ok()));
        own.is_some_and(|(size, n)| INCHES.iter().any(|(s, all)| *s == size && all.contains(&n)))
    })
}

/// How wide a thread is.
pub struct Width {
    /// None: no table has this pitch for this size.
    core: Option<f64>,
    pub outside: f64,
    pub unit: Unit,
}

impl Width {
    fn of(outside: f64, pitch: Option<f64>, unit: Unit) -> Self {
        let core = pitch.map(|p| outside - 1.082532 * p);
        Self {
            core,
            outside,
            unit,
        }
    }

    /// Whether this thread can be cut into a hole of this size, which is in the unit of the thread.
    pub fn is_its_drill(&self, wide: f64) -> bool {
        self.core
            .is_some_and(|core| core <= wide && wide < self.outside)
    }
}

/// The outside of a size of `INCHES`, in inches.
fn outside(size: &str) -> Option<f64> {
    if let Some((a, b)) = size.split_once('/') {
        return Some(plain(a)? / plain(b)?);
    }
    let n = plain(size)?;
    Some(if size == "1" { 1.0 } else { 0.060 + 0.013 * n })
}

/// `up`: the note of a thread in capital letters. Of an inch thread only what the table has; the outside of a metric one is its name.
/// `M8` alone has the coarse pitch.
pub fn width(up: &str) -> Option<Width> {
    if OTHER.is(up) {
        return None;
    }
    if let Some(m) = OWN_METRIC.find(up) {
        let wide = plain(&m.group(1)?)?;
        // The pitch can stand behind a dash too: M8-1.25.
        let own = METRIC.find(&format!("{}{}", m.all(), m.after()));
        let own = own.and_then(|f| f.group(2)).or_else(|| m.group(2));
        let all = METRICS.iter().find(|k| k.0 == wide).map(|k| k.1);
        let pitch = match own {
            Some(own) => plain(&own).filter(|p| all.is_some_and(|all| all.contains(p))),
            None => all.map(|all| all[0]),
        };
        return Some(Width::of(wide, pitch, Unit::Mm));
    }
    OWN_INCH.all(up).iter().find_map(|m| {
        // 1 1/4-20 and 1-1/4-20 can be 1 1/4 inches.
        let before = m.before().to_string();
        let whole = before.trim_end_matches(' ');
        let is_part = whole.len() < before.len() && whole.ends_with(|c: char| c.is_ascii_digit());
        if is_part || whole.ends_with("1-") {
            return None;
        }
        let (size, n) = (m.group(1)?, m.group(2)?.parse::<u32>().ok()?);
        let known = INCHES
            .iter()
            .find(|(s, all)| *s == size && all.contains(&n))?;
        let pitch = Some(1.0 / f64::from(n));
        Some(Width::of(outside(known.0)?, pitch, Unit::Inch))
    })
}

#[cfg(test)]
mod tests {
    use super::{Unit, has_pitch, pitch, width};

    #[test]
    fn the_width_of_a_thread_is_that_of_its_table() {
        // One size that is a little less than its core, and its core.
        for (text, unit, less, core) in [
            ("2X M10X1.5 THRU", Unit::Mm, 8.376, 8.377),
            ("M10-6H", Unit::Mm, 8.376, 8.377),
            ("M10-1.25", Unit::Mm, 8.646, 8.647),
            ("M10X1.25-6H", Unit::Mm, 8.646, 8.647),
            ("M6 X 12 DEEP", Unit::Mm, 4.917, 4.918),
            ("2X 1/4-20 UNC", Unit::Inch, 0.1958, 0.1959),
            ("4-1/4-20", Unit::Inch, 0.1958, 0.1959),
            ("#10-32", Unit::Inch, 0.1561, 0.1562),
            ("1-8 UNC", Unit::Inch, 0.8646, 0.8647),
        ] {
            let its = width(text).expect(text);
            assert_eq!(its.unit, unit, "{text}");
            assert!(!its.is_its_drill(less) && its.is_its_drill(core), "{text}");
            assert!(!its.is_its_drill(its.outside), "{text}");
        }
        for text in ["M16X2", "M10X20", "M10-8.8"] {
            let its = width(text).expect(text);
            assert!(!its.is_its_drill(0.9 * its.outside), "{text}");
        }
        for text in ["1/4-18 NPT", "G 1/2", "1/4-18", "1 1/4-20", "1-1/4-20"] {
            assert!(width(text).is_none(), "{text}");
        }
    }

    #[test]
    fn only_a_pitch_that_the_size_has_is_one() {
        for text in [
            "M10X1.5-6H",
            "M10X1,5",
            "2X M8 \u{d7} 1.25 LH",
            "TAP M3X.5",
            "M8X1X20",
            "M12X1.5 - 4H5H",
            "1/4-20 UNC-2B",
            "1/4\"-20UNC",
            "4-1/4-20",
            "#10-32",
        ] {
            assert!(has_pitch(text), "{text}");
        }
        for text in [
            // A class, a hand, a depth, a length, a grade and how many.
            "M10-6H",
            "M10-6G",
            "M10-4H5H",
            "M10 LH",
            "M10-6HX1.5",
            "M10X20",
            "M14X2 DEEP",
            "M14X2MM",
            "M14X2 LG",
            "M10-8.8",
            "M14-2",
            "M14X2X",
            "M14X2,5",
            "M12,5X1.75",
            // The pitch of another size, and one that is in no table.
            "M10X1.75",
            "M16X2",
            "1/4-18",
            "M4-40",
            "1/4-20X2",
        ] {
            assert!(!has_pitch(text), "{text}");
        }
    }

    #[test]
    fn no_thread_has_a_pitch_larger_than_the_coarse_one() {
        let odd = [
            "M6 X 12",
            "M12 X 45",
            "M6X20",
            "M20X5.5",
            "1/4-19",
            "1/2-10 UNC",
        ];
        for text in odd {
            assert!(pitch(text).is_some(), "{text}");
        }
        for text in [
            "M6X1",
            "M8-1.25",
            "M6 X 12 DEEP",
            "M20X2.5",
            "M6-6H",
            "1/4-20",
            "1/4-32",
            "3/8-24 UNF",
            "1/4-18 NPT",
            "1/2-10 ACME",
            "1-8",
            "10-32",
            "M8X1.25X20",
        ] {
            assert!(pitch(text).is_none(), "{text}");
        }
    }
}
