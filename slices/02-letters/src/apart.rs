//! Small pieces at the two numbers of a fraction with a level bar: a point, a comma or a stroke that is no part of a digit says
//! that the number is another one (`2.5` above a stroke and `64` below it), and then the numbers are no fraction.
//! Provenance: original code.

use crate::fraction::LIKE;
use crate::frame::Span;

/// A small mark stands at most so far before or behind its number, in heights of a digit: as far as at a row (`rows.rs`),
/// whose capitals are a little higher.
const BESIDE: f64 = 0.75;
/// The middle of a comma hangs at most so far below the feet of its number.
const BELOW: f64 = 0.15;

/// Whether `small` is a piece of its own at the number whose digits are these.
fn is_at(small: &Span, digits: &[Span]) -> bool {
    let all = digits.iter().fold(Span::NOTHING, |all, s| all.and(s));
    let high = digits.iter().map(Span::high).fold(0.0, f64::max);
    let middle = (small.v0 + small.v1) / 2.0;
    // What stands over the upper half of a digit, or within it, is a part of it: the hat of a 5. A point can stand below
    // the arm of a 7.
    let part = |s: &Span| small.shared(s)[0] > 0.5 * small.wide() && middle < (s.v0 + s.v1) / 2.0;
    small.high() < LIKE * high
        && small.wide() <= high
        && -small.shared(&all)[0] <= BESIDE * high
        && (all.v0..=all.v1 + BELOW * high).contains(&middle)
        && !digits.iter().any(part)
}

/// Whether one of the pieces that are left stands at one of the two numbers.
pub(crate) fn one_at(left: &[Span], numbers: [&[Span]; 2]) -> bool {
    let at = |small: &Span| numbers.iter().any(|digits| is_at(small, digits));
    left.iter().any(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(u0: f64, v0: f64, u1: f64, v1: f64) -> Span {
        Span { u0, u1, v0, v1 }
    }

    #[test]
    fn what_stands_at_a_number_and_is_no_part_of_it() {
        // Two digits above a bar that lies from 12 to 13, and two below it.
        let over = [at(0.0, 0.0, 6.0, 10.0), at(9.0, 0.0, 15.0, 10.0)];
        let under = [at(0.0, 15.0, 6.0, 25.0), at(9.0, 15.0, 15.0, 25.0)];
        let found = |small: Span| one_at(&[small], [&over, &under]);
        for (what, small) in [
            ("a point above the bar", at(7.0, 9.0, 8.0, 10.0)),
            ("a point below the arm of a 7", at(4.5, 9.0, 5.5, 10.0)),
            ("a comma below the bar", at(7.0, 24.0, 8.0, 27.0)),
            ("a point before the number", at(-3.0, 24.0, -2.0, 25.0)),
            ("a minus", at(-5.0, 4.5, -2.0, 5.5)),
        ] {
            assert!(found(small), "{what}");
        }
        for (what, small) in [
            ("the hat of a 5", at(10.0, 0.0, 15.0, 1.0)),
            ("the dash of `1-3/4`", at(-5.0, 12.0, -2.0, 13.0)),
            ("the whole number before it", at(-9.0, 6.0, -2.0, 19.0)),
            ("the point of another text", at(30.0, 9.0, 31.0, 10.0)),
        ] {
            assert!(!found(small), "{what}");
        }
    }
}
