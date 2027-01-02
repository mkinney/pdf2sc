//! What stands at the two numbers of a fraction with a level bar and is none of their digits. One digit more, a point, a comma or a
//! stroke says that the number is another one (`2.5` above a stroke and `64` below it): then the two are no fraction. A dash at
//! the height of the bar and a comma at the feet of the row belong to the row (`1-3/4`, `3/4, DRILL`): then they are one, with a
//! doubt where the piece stands near a number. Two strokes high behind the fraction are its inch sign.
//! Provenance: original code.

use crate::fraction::LIKE;
use crate::frame::Span;
use crate::rows::tight;

/// A small mark stands at most so far before or behind its number, in heights of a digit: as far as at a row (`rows.rs`),
/// whose capitals are a little higher.
const BESIDE: f64 = 0.75;
/// The middle of a comma hangs at most so far below the feet of its number, and a dash at the bar reaches so far up or down.
const BELOW: f64 = 0.15;
/// A dash is at least this many times as long as thick.
const DASH: f64 = 1.5;
/// A mark of the row stands before or behind the whole fraction, and reaches at most this part of a digit into its box.
const INTO_BOX: f64 = 0.05;
/// The feet of the row are at most this part of a digit below the heads of the number under the bar: its own feet are at 1.
const ROW_FEET: f64 = 0.6;
/// Each stroke of an inch sign has between these parts of the height of a digit, and the sign stands at most so far above the
/// digits and behind them, in their heights.
const STROKE: [f64; 2] = [0.15, 0.65];
const FLAT_STROKE: f64 = 1.3;
const ABOVE: f64 = 1.1;
const BEHIND: f64 = 0.9;
const INTO: f64 = 0.3;
/// A point is lower than this part of a digit.
const POINT: f64 = 0.3;

/// What the small pieces at a fraction say about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Marks {
    /// There is none.
    Nothing,
    /// One belongs to the row, by its place, but stands near a number too.
    OfRow,
    /// One belongs to a number, or its place does not say to what: the two numbers are no fraction.
    OfNumber,
}

fn whole(digits: &[Span]) -> Span {
    digits.iter().fold(Span::NOTHING, |all, s| all.and(s))
}

fn high(digits: &[Span]) -> f64 {
    digits.iter().map(Span::high).fold(0.0, f64::max)
}

/// Whether `small` is a piece of its own at the number whose digits are these.
fn is_at(small: &Span, digits: &[Span]) -> bool {
    let (all, high) = (whole(digits), high(digits));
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

/// Whether the place of `small` is one of the row: before or behind the whole fraction, a dash at the height of the bar, or a
/// point or comma at the feet of the row, which lie at the upper half of the number below the bar.
fn is_of_row(small: &Span, [over, under]: [&[Span]; 2], bar: &Span) -> bool {
    let (above, below) = (whole(over), whole(under));
    let all = above.and(&below).and(bar);
    let high = high(over).max(high(under));
    let middle = (small.v0 + small.v1) / 2.0;
    let outside = small.shared(&all)[0] <= INTO_BOX * high;
    let between = above.v1 - BELOW * high..=below.v0 + BELOW * high;
    let at_bar = between.contains(&middle);
    let at_feet = small.v0 >= bar.v1 && middle <= below.v0 + ROW_FEET * high;
    outside
        && match small.wide() >= DASH * small.high() {
            true => at_bar,
            false => at_feet,
        }
}

/// To what the pieces that are left belong at the fraction of these two numbers.
pub(crate) fn marks(left: &[(usize, Span)], numbers: [&[Span]; 2], bar: &Span) -> Marks {
    let near = |small: &Span| numbers.iter().any(|digits| is_at(small, digits));
    let small = left.iter().map(|(_, s)| s).filter(|s| near(s));
    small.fold(Marks::Nothing, |out, s| match is_of_row(s, numbers, bar) {
        true if out == Marks::Nothing => Marks::OfRow,
        true => out,
        false => Marks::OfNumber,
    })
}

/// The pieces that stand beside a digit of the two numbers as the next digit of a number does (`rows.rs`), on their side of the
/// bar: a whole number before the fraction and a word behind it stand across the height of the bar.
pub(crate) fn more(left: &[(usize, Span)], numbers: [&[Span]; 2], bar: &Span) -> Vec<usize> {
    let middle = (bar.v0 + bar.v1) / 2.0;
    let across = |s: &Span| s.v0 < middle && s.v1 > middle;
    let digits = numbers.iter().copied().flatten();
    let all = left.iter().filter(|(_, s)| !across(s));
    let all = all.filter(|(_, s)| digits.clone().any(|d| tight(s, d).is_some()));
    all.map(|(piece, _)| *piece).collect()
}

/// A piece too small for two strokes that stands at the feet of the number: a point.
fn is_point(s: &Span, head: &Span, high: f64) -> bool {
    s.high() < POINT * high && s.v1 > head.v1 - POINT * high
}

/// The two strokes of an inch sign among the pieces that are left: beside each other, high behind the number above the bar
/// (`head`). `high`: how high the digits are.
pub(crate) fn inch(mut free: Vec<(usize, Span)>, head: &Span, bar: &Span, high: f64) -> Vec<usize> {
    let end = head.u1.max(bar.u1);
    free.retain(|(_, s)| {
        (STROKE[0] * high..=STROKE[1] * high).contains(&s.high())
            && s.wide() <= FLAT_STROKE * s.high()
            && s.u0 >= head.u1 - INTO * high
            && s.u0 <= end + BEHIND * high
            && s.v0 >= head.v0 - ABOVE * high
            && s.v1 <= bar.v0
    });
    free.sort_by(|a, b| a.1.u0.total_cmp(&b.1.u0));
    match free.as_slice() {
        [(a, one), (b, two)] => {
            let [along, down] = one.shared(two);
            let (low, large) = (one.high().min(two.high()), one.high().max(two.high()));
            let pair = -along <= large && down >= 0.5 * low && low >= 0.5 * large;
            if pair { vec![*a, *b] } else { Vec::new() }
        }
        // Two strokes whose ink hangs together. A point at the feet of the number is as wide as high too, and smaller.
        [(both, s)] if s.wide() > 0.6 * s.high() && !is_point(s, head, high) => vec![*both],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(u0: f64, v0: f64, u1: f64, v1: f64) -> Span {
        Span { u0, u1, v0, v1 }
    }

    #[test]
    fn to_what_a_small_piece_belongs() {
        // Two digits above a bar that lies from 12 to 13, and two below it.
        let over = [at(0.0, 0.0, 6.0, 10.0), at(9.0, 0.0, 15.0, 10.0)];
        let under = [at(0.0, 15.0, 6.0, 25.0), at(9.0, 15.0, 15.0, 25.0)];
        let bar = at(-1.0, 12.0, 16.0, 13.0);
        let found = |small: Span| marks(&[(0, small)], [&over, &under], &bar);
        for (what, small) in [
            ("a point above the bar", at(7.0, 9.0, 8.0, 10.0)),
            ("a point below the arm of a 7", at(4.5, 9.0, 5.5, 10.0)),
            ("a comma below the bar", at(7.0, 24.0, 8.0, 27.0)),
            ("a point before the number", at(-3.0, 24.0, -2.0, 25.0)),
            ("a minus", at(-5.0, 4.5, -2.0, 5.5)),
            ("a minus below the bar", at(-5.0, 19.5, -2.0, 20.5)),
            ("a comma behind the upper one", at(16.5, 9.0, 17.5, 12.5)),
            ("a point within the lower one", at(7.0, 18.0, 8.0, 19.0)),
        ] {
            assert_eq!(found(small), Marks::OfNumber, "{what}");
        }
        for (what, small) in [
            ("a dash close below the feet", at(-5.0, 11.0, -2.0, 12.0)),
            ("the comma of the row", at(17.0, 17.0, 18.0, 20.0)),
            ("a point of the row before it", at(-4.0, 17.5, -3.0, 18.5)),
        ] {
            assert_eq!(found(small), Marks::OfRow, "{what}");
        }
        for (what, small) in [
            ("the hat of a 5", at(10.0, 0.0, 15.0, 1.0)),
            ("the dash of `1-3/4`", at(-5.0, 12.0, -2.0, 13.0)),
            ("the whole number before it", at(-9.0, 6.0, -2.0, 19.0)),
            ("the point of another text", at(30.0, 9.0, 31.0, 10.0)),
        ] {
            assert_eq!(found(small), Marks::Nothing, "{what}");
        }
    }

    #[test]
    fn a_digit_more_is_told_from_a_whole_number_before_the_fraction() {
        let over = [at(0.0, 0.0, 6.0, 10.0)];
        let under = [at(0.0, 15.0, 6.0, 25.0)];
        let bar = at(-1.0, 12.0, 7.0, 13.0);
        let found = |s: Span| !more(&[(0, s)], [&over, &under], &bar).is_empty();
        assert!(found(at(8.5, 0.0, 14.5, 10.0)) && found(at(-8.0, 15.0, -4.0, 25.0)));
        assert!(!found(at(-8.0, 7.5, -2.0, 17.5)), "the 1 of `1 3/4`");
        assert!(!found(at(-9.0, -1.0, -2.0, 15.0)), "a high one by hand");
        assert!(!found(at(30.0, 0.0, 36.0, 10.0)), "another text");
    }
}
