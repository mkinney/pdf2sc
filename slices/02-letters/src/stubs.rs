//! What is left of a line of the drawing beside a text: the stub of a leader, the head of an arrow, a tick. In a picture
//! it is ink out of which a line was taken; in a page of strokes a line runs through it. It is no sign.
//! Provenance: original code.

use crate::frame::Span;
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::small;

/// One of these alone is no text: ink of a line, and a bar, slim, or a small mark. Ink of a line that is as wide as
/// it is high stays: it can be a number that hangs together with its dimension line. And two bars side by side
/// stay: an 11 with a line through it.
pub fn all_stubs(signs: &[Sign], slim: &[bool], torn: &[bool]) -> bool {
    let stub = |((sign, slim), torn): ((&Sign, &bool), &bool)| {
        *torn && (sign.bare || *slim || small(sign.letter))
    };
    signs.len() == 1 && signs.iter().zip(slim).zip(torn).all(stub)
}

/// A sign as high as this part of a capital is no stub, and up to so many capitals: what a line crossed can be a digit.
const HIGH: [f64; 2] = [0.75, 1.35];
/// A digit stands at most this far from the next one, in heights of a capital; one that cannot be read stands nearer,
/// as the head of an arrow is as high and stands farther away.
const NEXT: f64 = 0.62;
pub const UNKNOWN_NEXT: f64 = 0.3;

/// Is it as high as a digit?
pub fn as_high(span: &Span, cap: f64) -> bool {
    (HIGH[0]..=HIGH[1]).contains(&(span.high() / cap))
}

/// Which signs of a row are as high as a digit and stand where one does: what a line crossed there is a sign, also when it
/// cannot be read. Without it `10` would be a 0 (#530).
pub fn as_digits(signs: &[Sign], spans: &[Span], cap: f64) -> Vec<bool> {
    let gap = |i: usize, j: Option<usize>| {
        let other = j.and_then(|j| spans.get(j));
        other.map_or(f64::MAX, |o| -spans[i].shared(o)[0])
    };
    let fits = |(i, sign): (usize, &Sign)| {
        let next = gap(i, i.checked_sub(1)).min(gap(i, Some(i + 1)));
        let most = if sign.letter == NONE {
            UNKNOWN_NEXT
        } else {
            NEXT
        };
        as_high(&spans[i], cap) && next <= most * cap
    };
    signs.iter().enumerate().map(fits).collect()
}

/// How many signs at the head and at the end of a row are ink of a line and not sure, and no `digits`.
pub fn at_ends(signs: &[Sign], torn: &[bool], digits: &[bool]) -> (usize, usize) {
    let stub = |((sign, torn), digit): &((&Sign, &bool), &bool)| {
        **torn && !**digit && (sign.bare || !sign.sure || sign.letter == NONE)
    };
    let all = signs.iter().zip(torn).zip(digits);
    let first = all.clone().take_while(stub).count();
    let last = all.rev().take_while(stub).count();
    (first, last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(letter: char, sure: bool, bare: bool) -> Sign {
        Sign {
            letter,
            alts: Vec::new(),
            sure,
            open: false,
            bare,
            nothing: false,
        }
    }

    #[test]
    fn stubs_at_the_ends_are_counted_and_a_sign_in_the_middle_stays() {
        let row = [
            sign('-', false, true),
            sign('4', true, false),
            sign('1', true, true),
            sign('4', true, false),
            sign(NONE, false, false),
        ];
        let none = [false; 5];
        assert_eq!(at_ends(&row, &[true; 5], &none), (1, 1));
        assert_eq!(at_ends(&row, &none, &none), (0, 0), "no line, no stub");
        assert_eq!(
            at_ends(&row[1..4], &[true; 3], &none[..3]),
            (0, 0),
            "sure signs stay"
        );
    }

    #[test]
    fn a_digit_that_a_line_crossed_is_no_stub_and_the_head_of_an_arrow_is_one() {
        let at = |u0: f64, wide: f64, v0: f64| Span {
            u0,
            u1: u0 + wide,
            v0,
            v1: 10.0,
        };
        let (one, lost) = (sign('1', true, true), sign(NONE, false, false));
        let row = [lost.clone(), one, sign('4', true, false), lost];
        // the head of an arrow, a 1 and a 4, and a digit that lost a part
        let spans = [
            at(-14.0, 8.0, 0.0),
            at(0.0, 1.0, 0.0),
            at(4.0, 6.0, 0.0),
            at(12.0, 6.0, 0.0),
        ];
        let digits = as_digits(&row, &spans, 10.0);
        assert_eq!(digits, [false, true, true, true]);
        assert_eq!(at_ends(&row, &[true; 4], &digits), (1, 0));
        let low = [at(0.0, 5.0, 9.0), at(6.0, 6.0, 0.0)];
        let dash = [sign('-', false, true), sign('4', true, false)];
        assert_eq!(as_digits(&dash, &low, 10.0), [false, true]);
    }

    #[test]
    fn a_row_of_stubs_is_no_text_and_a_number_on_a_line_is_one() {
        let head = [sign(NONE, false, false)];
        assert!(all_stubs(&head, &[true], &[true]), "the head of an arrow");
        assert!(
            !all_stubs(&head, &[false], &[true]),
            "two digits that touch"
        );
        assert!(!all_stubs(&head, &[true], &[false]), "not at a line");
        assert!(all_stubs(&[sign('-', true, true)], &[false], &[true]));
        assert!(!all_stubs(&[], &[], &[]));
        let eleven = [sign('1', true, true), sign('1', true, true)];
        assert!(
            !all_stubs(&eleven, &[true; 2], &[true; 2]),
            "an 11 on a line"
        );
    }
}
