//! What the signs of one row mean beside each other: an O beside digits is a 0, two strokes are an inch sign, and what stands at the ends of
//! a row and is no sign is no part of it.
//! Provenance: original code, most of it moved out of text.rs.

use super::net::NONE;
use super::signs::{Known, Span};
use super::text::{LEAST, SURE, Sign};

/// Of a capital: a digit behind a point stands nearer than this, also where each letter has the same room.
const BEHIND_POINT: f64 = 0.9;

fn is_mark(c: char) -> bool {
    ".,±Ø°+-/x×".contains(c)
}

/// What no sign explains, at the ends of a row and apart from it, is no part of it: an arrow or the end of a line.
pub(super) fn trim(signs: &mut Vec<Sign>, cap: f64, known: Option<&Known>) {
    let gap = |a: &Sign, b: &Sign| b.span.u0 as f64 - a.span.u1 as f64;
    // A letter that nobody can read is still one: 41 without its 4 is another number.
    let is_letter = |s: &Sign| known.is_some_and(|k| s.ids.iter().any(|id| k.letters.contains(id)));
    let is_none = |s: &Sign| (s.c == NONE || s.sure < LEAST) && !is_letter(s);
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

/// Is each sign of this row for sure no line and no hole?
pub(super) fn are_letters(signs: &[Sign], known: &Known) -> bool {
    (signs.iter().flat_map(|s| &s.ids)).any(|id| known.letters.contains(id))
        && signs
            .iter()
            .all(|s| s.ids.iter().all(|id| known.letters.contains(id)) || ".,-".contains(s.c))
}

/// 11 in a plain font is two strokes.
pub(super) fn bars(signs: &mut [Sign]) {
    // One alone can be a dash as well.
    if signs.len() > 1 && signs.iter().all(|s| "|1".contains(s.c)) {
        for s in signs.iter_mut().filter(|s| s.c == '|') {
            s.c = '1';
            s.sure = s.sure.min(SURE - 0.01);
        }
    }
}

/// The words that stand behind a size: how they begin. A narrow font leaves so small a blank before them that it is not seen.
const NOTES: [&str; 14] = [
    "THR", "TYP", "MAX", "MIN", "REF", "DEEP", "HOLE", "PL", "BC", "TAP", "REAM", "EQ", "ALL", "OF",
];

/// Puts the blank back between a number and the word behind it, and around the OF of `1 OF 1`.
pub fn spaced(text: &str) -> String {
    let all: Vec<char> = text.chars().collect();
    let digit = |k: usize| all.get(k).is_some_and(char::is_ascii_digit);
    // 1 OF 2: the O beside a digit was taken for a 0.
    if let [a, '0' | 'O', 'F', b] = all[..]
        && a.is_ascii_digit()
        && b.is_ascii_digit()
    {
        return format!("{a} OF {b}");
    }
    let mut out = String::new();
    for (k, c) in all.iter().enumerate() {
        let is_word = |w: &&str| {
            w.chars()
                .enumerate()
                .all(|(n, c)| all.get(k + n) == Some(&c))
        };
        if k > 0 && digit(k - 1) && NOTES.iter().any(is_word) {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

/// Before the Ø of a hole no letter stands: a U is the sign of a counterbore there, and a V that of a countersink.
pub(super) fn hole_signs(signs: &mut [Sign]) {
    for k in 1..signs.len() {
        if signs[k].c == 'Ø' {
            signs[k - 1].c = match signs[k - 1].c {
                'u' | 'U' => '⌴',
                'v' | 'V' => '⌵',
                c => c,
            };
        }
    }
}

/// 06 is no number: a 0 at its start whose stroke goes out of the row is an Ø.
pub(super) fn diameters(signs: &mut [Sign], cap: f64) {
    for k in 0..signs.len() {
        let is_digit = |k: usize| signs.get(k).is_some_and(|s| s.c.is_ascii_digit());
        let is_first = k == 0 || signs[k - 1].c.is_alphabetic() || {
            signs[k].span.u0 as f64 - signs[k - 1].span.u1 as f64 > 0.45 * cap
        };
        if "0Oo".contains(signs[k].c)
            && is_first
            && is_digit(k + 1)
            && signs[k].span.high() as f64 > 1.03 * signs[k + 1].span.high() as f64
        {
            signs[k].c = 'Ø';
            signs[k].other = Some('0');
            signs[k].sure = signs[k].sure.min(SURE - 0.01);
        }
    }
}

/// A small shape at the foot of its row is a point, and no letter that the net could know better.
pub fn is_point(span: Span, [head, foot]: [f64; 2]) -> bool {
    let cap = foot - head;
    let (wide, high) = (span.wide() as f64 / cap, span.high() as f64 / cap);
    let off = (foot - 1.0 - span.v1 as f64).abs() / cap;
    wide < 0.3 && high < 0.3 && off < 0.08 && (0.6..1.6).contains(&(wide / high))
}

/// Is this digit lower than the one before it? Then it is the next text, a tolerance say, and not of the same number.
pub(super) fn is_lower(signs: &[Sign], k: usize) -> bool {
    let digit = |k: usize| signs.get(k).filter(|s| s.c.is_ascii_digit());
    let before = k.checked_sub(1).and_then(digit);
    let high = |s: &Sign| s.span.high() as f64;
    digit(k)
        .zip(before)
        .is_some_and(|(s, b)| high(s) < 0.87 * high(b))
}

/// Is the gap before this sign one around the point of a number? A font in which each letter has the same room leaves much beside a
/// point. As much before it as behind it is no space.
pub(super) fn is_point_of_number(signs: &[Sign], k: usize, cap: f64) -> bool {
    let gap = |k: usize| match signs.get(k.wrapping_sub(1)..=k) {
        Some([a, b]) => b.span.u0 as f64 - a.span.u1 as f64 - 1.0,
        _ => f64::MAX,
    };
    let is_digit = |k: usize| signs.get(k).is_some_and(|s| s.c.is_ascii_digit());
    let is_point = |k: usize| signs.get(k).is_some_and(|s| ".,".contains(s.c));
    let behind = |k: usize| is_digit(k) && gap(k) < BEHIND_POINT * cap;
    if is_point(k) {
        let before = k.checked_sub(1).is_some_and(is_digit);
        return before && behind(k + 1) && gap(k) < 1.5 * gap(k + 1) + 0.1 * cap;
    }
    k.checked_sub(1).is_some_and(is_point) && behind(k)
}

#[cfg(test)]
mod tests {
    use super::spaced;

    #[test]
    fn a_lost_blank_comes_back_before_a_word_only() {
        assert_eq!(spaced("Ø9THRU ALL"), "Ø9 THRU ALL");
        assert_eq!(spaced("Ø68BC"), "Ø68 BC");
        assert_eq!(spaced("10F1"), "1 OF 1");
        for same in ["M10X1", "2X Ø8.5 THRU", "C1804", "10", "H7", "10F12"] {
            assert_eq!(spaced(same), same);
        }
    }
}
