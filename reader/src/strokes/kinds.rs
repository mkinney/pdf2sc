//! What repeats in a row of strokes: dashes of one length, or long and short ones in turn.
//! Provenance: original code; the usual forms of hidden lines and centre lines.

use crate::scan::CAPITAL_HIGH;

/// So many strokes at least: two gaps of one width are the least that repeats.
pub const LEAST: usize = 3;
/// Points: no dash is longer, but for the lines of a centre mark. And so much of them is the widest gap between dashes of one length.
const LONGEST: f64 = 7.0 * CAPITAL_HIGH;
const WIDE: f64 = 1.4 * CAPITAL_HIGH;
/// Two lengths are one when they differ by no more than this share and so many points.
const UNEVEN: [f64; 2] = [0.1, 0.15];
/// A gap to a dash, from and to.
const GAP: [f64; 2] = [0.15, 1.5];
/// The first and the last dash, when the program makes them fit the line: from half of the others to a quarter more.
pub const FITTED: [f64; 2] = [0.5, 1.25];
/// So many times as long as a short stroke a long one is at least (as OUTER in plugin/src/build/dashes.rs).
pub const LONG: f64 = 1.75;

pub struct Row {
    /// How long its strokes are, in their order.
    pub long: Vec<f64>,
    pub gap: f64,
    /// Its short stroke is one of the cross in the middle of a circle.
    pub is_mark: bool,
}

pub fn is_even(a: f64, usual: f64) -> bool {
    (a - usual).abs() <= UNEVEN[0] * usual + UNEVEN[1]
}

/// "dash" or "chain", or none: nothing repeats.
pub fn kind(row: &Row) -> Option<&'static str> {
    let [first, inner @ .., last] = &row.long[..] else {
        return None;
    };
    let low = inner.iter().copied().fold(f64::INFINITY, f64::min);
    let high = inner.iter().copied().fold(0.0, f64::max);
    let ends = [*first, *last];
    if row.long.len() < LEAST || low < UNEVEN[1] {
        return None;
    }
    // The lines of a centre mark are as long as its circle asks, on both sides alike.
    if row.is_mark && row.long.len() == LEAST {
        let is_whole = is_even(*first, *last) && *first > low && row.gap < 2.0 * low;
        return is_whole.then_some("chain");
    }
    let fits = |long: f64, widest: f64| {
        row.gap > GAP[0] * long && row.gap < GAP[1] * long && row.gap < widest && long < LONGEST
    };
    let is_fitted = |end: &f64| *end <= FITTED[1] * high || is_even(*end, FITTED[1] * high);
    if is_even(low, high) && ends.iter().all(is_fitted) {
        // One dash between two stubs can be the long one of a centre line. Beside another one of its length it is none.
        let is_sure = inner.len() > 1
            || ends.iter().all(|end| *end >= FITTED[0] * high)
            || ends.iter().any(|end| is_even(*end, high));
        return (is_sure && fits(high, WIDE)).then_some("dash");
    }
    // Two long ones at least, and as many short ones between each two: one, or two as in a phantom line.
    let is_long = |long: &f64| *long > LONG * low;
    let most = row.long.iter().copied().fold(0.0, f64::max);
    let places: Vec<usize> = (0..row.long.len())
        .filter(|i| is_long(&row.long[*i]))
        .collect();
    let steps: Vec<usize> = places.windows(2).map(|p| p[1] - p[0]).collect();
    let step = *steps.first()?;
    let inner_fit = inner
        .iter()
        .all(|long| is_even(*long, low) || is_long(long) && is_even(*long, high));
    let has_inner = inner.iter().any(is_long);
    // Of three strokes only the long ones can repeat.
    let ends_fit = if has_inner {
        ends.iter().all(is_fitted)
    } else {
        is_even(*first, *last)
    };
    let out = [places[0], row.long.len() - 1 - places[places.len() - 1]];
    let repeats = (2..=3).contains(&step)
        && steps.iter().all(|s| *s == step)
        && out.iter().all(|beyond| *beyond < step);
    let fits = fits(most, f64::INFINITY);
    (repeats && inner_fit && ends_fit && fits).then_some("chain")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(long: &[f64], gap: f64) -> Option<&'static str> {
        let (long, is_mark) = (long.to_vec(), false);
        kind(&Row { long, gap, is_mark })
    }

    #[test]
    fn dashes_of_one_length_repeat() {
        // As Autodesk Fusion and CADCraft write them: the ends are fitted to the line.
        assert_eq!(of(&[5.8, 6.8, 6.8, 6.8, 5.8], 3.4), Some("dash"));
        assert_eq!(of(&[7.87, 6.3, 6.3, 6.3, 6.3, 7.87], 3.15), Some("dash"));
        assert_eq!(of(&[4.0, 4.0, 4.0, 0.3], 2.0), Some("dash"));
        assert_eq!(of(&[3.4, 6.8, 3.5], 3.4), Some("dash"));
        assert_eq!(of(&[6.0, 6.0, 0.7], 3.0), Some("dash"));
        for none in [
            &[6.0, 6.0][..],
            &[6.0, 9.0, 7.0, 6.0],
            &[1.0, 6.0, 1.0],
            &[60.0, 60.0, 60.0],
            &[9.0, 6.0, 9.0],
        ] {
            assert_eq!(of(none, 3.0), None, "{none:?}");
        }
        assert_eq!(of(&[6.0, 6.0, 6.0, 6.0], 10.0), None);
        assert_eq!(of(&[20.0, 20.0, 20.0, 20.0], 1.0), None);
    }

    #[test]
    fn long_and_short_strokes_in_turn_are_a_centre_line() {
        assert_eq!(of(&[27.4, 6.3, 27.4], 6.3), Some("chain"));
        assert_eq!(of(&[10.0, 2.0, 10.0, 2.0, 7.0], 2.0), Some("chain"));
        assert_eq!(
            of(&[12.0, 3.0, 3.0, 12.0, 3.0, 3.0, 7.0], 3.0),
            Some("chain")
        );
        for none in [
            &[12.0, 3.0, 3.0, 3.0, 12.0][..],
            &[12.0, 3.0, 12.0, 3.0, 3.0, 12.0],
            &[12.0, 3.0, 7.0, 3.0, 12.0],
            &[80.0, 6.0, 80.0],
            &[9.0, 4.0, 7.5],
        ] {
            assert_eq!(of(none, 3.0), None, "{none:?}");
        }
    }

    #[test]
    fn the_lines_of_a_centre_mark_are_as_long_as_its_circle_asks() {
        let mark = |is_mark: bool| {
            let long = vec![80.0, 6.0, 80.0];
            let gap = 3.0;
            kind(&Row { long, gap, is_mark })
        };
        assert_eq!([mark(true), mark(false)], [Some("chain"), None]);
    }
}
