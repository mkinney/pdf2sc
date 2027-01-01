//! What the signs of a row mean together: which of them are no part of it, two strokes that are one inch sign, and an O that is a 0.
//! Provenance: original code, out of text.rs.

use super::net::NONE;
use super::text::{LEAST, SURE, Sign};

fn is_mark(c: char) -> bool {
    ".,±Ø°+-/x×".contains(c)
}

/// What no sign explains, at the ends of a row and apart from it, is no part of it: an arrow or the end of a line.
pub(super) fn trim(signs: &mut Vec<Sign>, cap: f64) {
    let gap = |a: &Sign, b: &Sign| b.span.u0 as f64 - a.span.u1 as f64;
    let is_none = |s: &Sign| s.c == NONE || s.sure < LEAST;
    while let [a, b, ..] = signs.as_slice()
        && is_none(a)
        && gap(a, b) > 0.2 * cap
    {
        signs.remove(0);
    }
    while let [.., a, b] = signs.as_slice()
        && is_none(b)
        && gap(a, b) > 0.2 * cap
    {
        signs.pop();
    }
}

/// Two strokes beside each other are one inch sign.
pub(super) fn inches(signs: &mut Vec<Sign>, cap: f64) {
    let mut k = 0;
    while k + 1 < signs.len() {
        let near = (signs[k + 1].span.u0 as f64 - signs[k].span.u1 as f64) < 0.35 * cap;
        if near && signs[k].c == '\'' && signs[k + 1].c == '\'' {
            let second = signs.remove(k + 1);
            let first = &mut signs[k];
            first.c = '"';
            first.sure = first.sure.min(second.sure);
            first.span = first.span.and(&second.span);
            first.ids.extend(second.ids);
        }
        k += 1;
    }
}

/// An O beside digits is a 0, and a stroke beside them a 1; beside letters they are letters.
pub(super) fn meant(signs: &mut [Sign]) {
    // Once from the left and once from the right: in 100 the last 0 stands beside a 0 that stands beside a 1.
    for turn in 0..2 * signs.len() {
        let k = if turn < signs.len() {
            turn
        } else {
            2 * signs.len() - 1 - turn
        };
        let near = |n: Option<usize>| n.and_then(|n| signs.get(n)).map(|s| s.c);
        let sides = [near(k.checked_sub(1)), near(Some(k + 1))];
        let digit = |c: &char| c.is_ascii_digit() || is_mark(*c) && *c != 'x';
        let letter = |c: &char| c.is_alphabetic() && !matches!(c, 'x' | 'X' | 'Ø' | 'R' | 'M');
        let numbers = sides.iter().flatten().filter(|c| digit(c)).count();
        let letters = sides.iter().flatten().filter(|c| letter(c)).count();
        let c = signs[k].c;
        signs[k].c = match c {
            '0' | 'O' | 'o' if numbers > 0 && letters == 0 => '0',
            '0' if letters > 0 && numbers == 0 => 'O',
            '1' | '|' | 'I' if numbers > 0 && letters == 0 => {
                // One plain stroke can be the end of a line as well.
                if c != '1' {
                    signs[k].sure = signs[k].sure.min(SURE - 0.01);
                }
                '1'
            }
            '|' if letters > 0 => 'I',
            c => c,
        };
    }
}
