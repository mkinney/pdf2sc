//! Two signs that hang together and read as one: `2.` as a 2, `IN` as an N. The shape is that of the one sign, but it is wider than
//! the same sign elsewhere on the page. One hand and one typeface write a letter equally wide, in heights of its capital.
//! And one number that was read as two texts: `3` and `4` for 34. Provenance: original code.

use crate::doubt::{Doubt, named};
use crate::read::Found;
use pdf2sc_sheet::Slice;
use std::collections::BTreeMap;

/// A sign is too wide from this many times the usual width on.
const WIDER: f64 = 1.25;
/// So often a sign has to stand on the page, before its usual width is known.
const OFTEN: usize = 3;
/// Two texts are in one line when they share this part of a capital across it; less than the second number lies between
/// two digits of one number.
const SHARED: f64 = 0.5;
const APART: f64 = 0.62;
/// So far from a text that a line crossed a text of its line gets a mark too: a sign has room between them.
const CROSSED_APART: f64 = 0.9;
/// So far before a point a digit can stand from which it came apart: one digit more has room between them, and was lost.
const POINT_APART: f64 = 1.7;
/// A text lower than this part of a capital is a point.
const POINT: f64 = 0.35;
/// A digit with a short line in it is so many times as high as the text beside it; what is higher is an arrow with its line.
const HIGHER: [f64; 2] = [1.35, 2.5];

/// Marks each text with a sign that is wider than its like. `Found::wide` has the widths.
pub fn joined(texts: &mut [Found]) {
    let mut all: BTreeMap<char, Vec<f64>> = BTreeMap::new();
    for (letter, wide) in texts.iter().flat_map(|t| &t.wide) {
        all.entry(*letter).or_default().push(*wide);
    }
    let usual: BTreeMap<char, f64> = all
        .into_iter()
        .filter(|(_, some)| some.len() >= OFTEN)
        .map(|(letter, mut some)| {
            some.sort_by(f64::total_cmp);
            (letter, some[(some.len() - 1) / 2])
        })
        .collect();
    let too_wide =
        |(letter, wide): &(char, f64)| usual.get(letter).is_some_and(|u| *wide > WIDER * u);
    for text in texts.iter_mut().filter(|t| !t.named) {
        if text.wide.iter().any(too_wide) {
            text.claim.doubt(Slice::Letters, Doubt::Joined);
        }
    }
}

/// Two texts of one line, with a digit at the ends that face each other and less room between them than between two
/// words: one number can have come apart. `caps`: how high a capital of each text is.
pub fn cut(texts: &mut [Found], caps: &[f64]) {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let ends = |t: &Found| digit(t.claim.value().letters.chars().last());
    let begins = |t: &Found| digit(t.claim.value().letters.chars().next());
    let mut both = neighbours(texts, caps, APART, &ends, &begins);
    // A text that begins with a point behind a digit is the rest of its number, also with more room between them.
    let points = |t: &Found| t.claim.value().letters.starts_with(['.', ',']);
    both.extend(neighbours(texts, caps, POINT_APART, &ends, &points));
    // And what stands beside a text that a line crossed: the line can have parted them, or hidden what was between.
    let crossed = |t: &Found| named(&t.claim).any(|d| d == Doubt::Crossed);
    both.extend(neighbours(texts, caps, CROSSED_APART, &crossed, &|_| true));
    both.extend(neighbours(texts, caps, CROSSED_APART, &|_| true, &crossed));
    // And what stands beside one sign that is not sure and higher than a digit of that text: a digit with a short line in it.
    let doubted = |t: &Found| {
        let few = t.claim.value().letters.chars().count() == 1;
        few && !t.claim.doubts().is_empty()
    };
    let after = neighbours(texts, caps, APART, &doubted, &|_| true);
    let before = neighbours(texts, caps, APART, &|_| true, &doubted);
    let pairs = after.as_chunks().0.iter().copied();
    let pairs = pairs.chain(before.as_chunks().0.iter().map(|[a, b]| [*b, *a]));
    // Its own height, for a `-` alone can have that of a larger row.
    let higher = |[high, low]: &[usize; 2]| {
        let (_, across) = sides(&texts[*high]);
        (HIGHER[0] * caps[*low]..HIGHER[1] * caps[*low]).contains(&(across[1] - across[0]))
    };
    both.extend(pairs.filter(higher).flatten());
    both.sort_unstable();
    both.dedup();
    for i in both {
        texts[i].claim.doubt(Slice::Letters, Doubt::Beside);
    }
}

/// Where a text begins and ends along its row, and across it from head to foot.
fn sides(t: &Found) -> ([f64; 2], [f64; 2]) {
    let a = t.claim.value().area;
    match t.turned.abs() < 45.0 {
        true => ([a.left, a.right], [a.top, a.bottom]),
        false => ([-a.bottom, -a.top], [a.left, a.right]),
    }
}

/// The texts of one line of which one ends and the other begins behind it, at most `most` heights of a capital away.
/// `ends`, `begins`: which texts are asked.
fn neighbours(
    texts: &[Found],
    caps: &[f64],
    most: f64,
    ends: &dyn Fn(&Found) -> bool,
    begins: &dyn Fn(&Found) -> bool,
) -> Vec<usize> {
    let mut both: Vec<usize> = Vec::new();
    let read: Vec<usize> = (0..texts.len().min(caps.len()))
        .filter(|i| !texts[*i].named && caps[*i] > 0.0)
        .collect();
    let ends: Vec<usize> = read.iter().copied().filter(|i| ends(&texts[*i])).collect();
    let mut begins: Vec<usize> = read.into_iter().filter(|i| begins(&texts[*i])).collect();
    // In the order in which they begin, so that only those near the end of a text are looked at.
    let head = |i: usize| sides(&texts[i]).0[0];
    begins.sort_by(|a, b| head(*a).total_cmp(&head(*b)));
    for a in &ends {
        let end = sides(&texts[*a]).0[1];
        let from = begins.partition_point(|b| head(*b) < end - SHARED * caps[*a]);
        let near = begins[from..].iter();
        let near = near.take_while(|b| head(**b) < end + most * caps[*a]);
        for b in near.filter(|b| *b != a) {
            if (texts[*a].turned - texts[*b].turned).abs() > 10.0 {
                continue;
            }
            let ((along, across), (next, beside)) = (sides(&texts[*a]), sides(&texts[*b]));
            let cap = caps[*a].min(caps[*b]);
            // A point alone is lower than a capital.
            let low = (across[1] - across[0]).min(beside[1] - beside[0]);
            let low = if low < POINT * cap { low } else { cap };
            let shared = across[1].min(beside[1]) - across[0].max(beside[0]);
            let room = next[0] - along[1];
            if shared > SHARED * low && (-SHARED * cap..most * cap).contains(&room) {
                both.extend([*a, *b]);
            }
        }
    }
    both
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf2sc_sheet::{Area, Claim, Text};

    fn found(letters: &str, wide: &[f64]) -> Found {
        Found {
            claim: Claim::only(Text {
                letters: letters.to_string(),
                area: Area::of([0.0, 0.0, 1.0, 1.0]),
                alts: Vec::new(),
            }),
            turned: 0.0,
            named: false,
            unread: Vec::new(),
            wide: letters.chars().zip(wide.iter().copied()).collect(),
            pieces: Vec::new(),
            fractions: Vec::new(),
        }
    }

    #[test]
    fn a_number_that_came_apart_is_marked() {
        let at = |letters: &str, sides: [f64; 4]| {
            let mut one = found(letters, &[]);
            one.claim = Claim::only(Text {
                letters: letters.to_string(),
                area: Area::of(sides),
                alts: Vec::new(),
            });
            one
        };
        let mut texts = vec![
            at("4", [16.0, 10.0, 22.0, 20.0]),
            at("3", [10.0, 10.0, 15.5, 20.0]),
            at("8", [40.0, 10.0, 46.0, 20.0]),
            at("7", [10.0, 21.0, 16.0, 31.0]),
            at("THRU", [47.0, 10.0, 80.0, 20.0]),
        ];
        cut(&mut texts, &[10.0; 5]);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 1, 0, 0, 0]);
    }

    #[test]
    fn a_number_that_came_apart_at_its_point_is_marked_and_so_is_what_stands_at_a_high_sign_with_a_doubt()
     {
        let at = |letters: &str, sides: [f64; 4]| {
            let mut one = found(letters, &[]);
            one.claim = Claim::only(Text {
                letters: letters.to_string(),
                area: Area::of(sides),
                alts: Vec::new(),
            });
            one
        };
        let mut texts = vec![
            at("R3", [10.0, 10.0, 22.0, 20.0]),
            at(".", [29.0, 18.5, 30.5, 20.0]),
            at("90.", [10.0, 40.0, 26.0, 50.0]),
            at("k", [28.0, 35.0, 34.0, 55.0]),
            at("7", [60.0, 40.0, 66.0, 50.0]),
        ];
        texts[3].claim.doubt(Slice::Letters, Doubt::Unknown);
        cut(&mut texts, &[10.0, 10.0, 10.0, 20.0, 10.0]);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 1, 1, 2, 0]);
    }

    #[test]
    fn what_stands_beside_a_crossed_text_is_marked() {
        let at = |letters: &str, left: f64| {
            let mut one = found(letters, &[]);
            one.claim = Claim::only(Text {
                letters: letters.to_string(),
                area: Area::of([left, 10.0, left + 6.0, 20.0]),
                alts: Vec::new(),
            });
            one
        };
        let mut texts = vec![at("±", 10.0), at("X", 24.0), at("R", 50.0)];
        texts[0].claim.doubt(Slice::Letters, Doubt::Crossed);
        cut(&mut texts, &[10.0; 3]);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [2, 1, 0]);
    }

    #[test]
    fn a_sign_that_is_wider_than_its_like_can_be_two() {
        let mut texts = vec![
            found("2125", &[0.84, 0.3, 0.64, 0.62]),
            found("22", &[0.63, 0.65]),
            found("7", &[0.9]),
        ];
        joined(&mut texts);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 0, 0], "a 7 that stands alone has no like");
    }
}
