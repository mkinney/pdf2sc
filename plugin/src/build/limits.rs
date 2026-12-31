//! A size that is given as two limits (#376): CAD may draw it at the upper one, at the lower one, or at the plain size beside both.
//! So its line can speak against the scale of a view only when it is farther away than that. Which number the part has stays as it is.
//! Provenance: original code. The rule is in docs/decisions/201-assumed.md.

use super::given::pieces;
use crate::file::Dimension;
use crate::holds::role;

/// A share of the size: numbers that are farther apart are no two limits, as in the reader (reader/src/sizes/limits.rs).
const APART: f64 = 0.1;

/// The lower and the upper limit in mm: `35.80/35.60`, or a tolerance to one side, which is what the reader makes of two limits above
/// each other. A tolerance to both sides leaves the plain size between them, and that is the one that is drawn.
pub fn limits(d: &Dimension, factor: f64) -> Option<[f64; 2]> {
    let value = d.value.filter(|v| *v > 0.0 && role(d).is_none())?;
    let other = match d.tolerance {
        Some(t) if t.upper == 0.0 => value + t.lower,
        Some(t) if t.lower == 0.0 => value + t.upper,
        Some(_) => return None,
        None => behind(d.words.as_deref()?)?,
    };
    let apart = (value - other).abs();
    let both = [value.min(other) * factor, value.max(other) * factor];
    (apart > 0.0 && apart < APART * value).then_some(both)
}

/// The one number behind a slash among the words of a size, with a point: 5/8 is a fraction.
fn behind(words: &str) -> Option<f64> {
    let number = |w: &str| {
        let n = w.strip_prefix('/')?;
        let is_plain = n.contains('.') && n.chars().all(|c| c.is_ascii_digit() || c == '.');
        n.parse::<f64>().ok().filter(|_| is_plain)
    };
    let mut all = pieces(words).filter_map(number);
    all.next().filter(|_| all.next().is_none())
}

/// Whether a line that is so many mm long by the scale can be that of a size with these limits: it lies between them, or misses them
/// by no more than they are apart. `slip`: how far any line can be off.
pub fn can_be(both: [f64; 2], mm: f64, slip: f64) -> bool {
    let more = both[1] - both[0] + slip;
    (both[0] - more..=both[1] + more).contains(&mm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_may_miss_the_limits_by_as_much_as_they_are_apart() {
        for mm in [35.41, 35.6, 35.7, 35.8, 35.99] {
            assert!(can_be([35.6, 35.8], mm, 0.0), "{mm}");
        }
        assert!(!can_be([35.6, 35.8], 36.1, 0.0) && !can_be([35.6, 35.8], 35.3, 0.0));
        assert!(can_be([35.6, 35.8], 36.1, 0.15));
    }

    #[test]
    fn only_a_decimal_number_right_behind_a_slash_is_the_other_limit() {
        assert_eq!(behind("/35.60"), Some(35.6));
        assert_eq!(behind("THRU /.248"), Some(0.248));
        for words in ["", "35.60", "/8", "/A", "/1.2.3", "/35.60 /35.40", "/inf."] {
            assert_eq!(behind(words), None, "{words}");
        }
    }
}
