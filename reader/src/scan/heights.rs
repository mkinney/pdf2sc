//! How high the letters of a picture are. A sheet can have several heights: its sizes, its small print, its title.
//! Provenance: the most common height is a port of `web/page/scan-words.js`, of this repository; the others are original code.

use super::grey::Piece;

/// Pixels: letters below the first one cannot be read, and larger ones than the second are none.
const LEAST: usize = 7;
const MOST: usize = 390;
/// Letters that are up to so many times higher or lower are read together with these.
pub const APART: f64 = 1.4;
/// Pieces: fewer are no height of their own, but lines or a letter or two.
const FEW: usize = 4;
/// More heights than this are not looked for.
const HEIGHTS: usize = 4;

/// The heights of the capital letters and digits, in pixels: the most common one among the pieces that can be letters comes first.
/// The others can be those of the corners and small holes of the part as well: only reading tells.
pub fn heights(list: &[Piece]) -> Vec<f64> {
    let mut seen = [0_usize; MOST + 10];
    for p in list {
        let (w, h) = (p.wide(), p.high());
        let (long, short) = (w.max(h), w.min(h));
        let share = p.n as f64 / (w * h) as f64;
        let slim = (short as f64) < 0.12 * long as f64 || short as f64 > 0.95 * long as f64;
        if (LEAST..MOST).contains(&long) && !slim && (0.08..=0.8).contains(&share) {
            seen[long] += 1;
        }
    }
    let mut out: Vec<f64> = Vec::new();
    while out.len() < HEIGHTS {
        let least = if out.is_empty() { 3 } else { FEW };
        let Some(height) = most_common(&seen, least) else {
            break;
        };
        out.push(height);
        let near = (height / APART).ceil() as usize..=(height * APART) as usize;
        seen.iter_mut()
            .enumerate()
            .filter(|(v, _)| near.contains(v))
            .for_each(|(_, n)| *n = 0);
    }
    out
}

fn most_common(seen: &[usize], least: usize) -> Option<f64> {
    let count = |v: usize| {
        let r = ((v as f64 * 0.06).round() as usize).max(1);
        seen[v - r..=(v + r).min(MOST)].iter().sum::<usize>()
    };
    // Of two that are as common the smaller one.
    let best = (LEAST..MOST).rev().max_by_key(|v| count(*v))?;
    // The middle of those that are as common: more letters are a little lower than higher.
    let last = (best..MOST).take_while(|v| count(*v) == count(best)).last();
    let middle = (best + last.unwrap_or(best)) / 2;
    (count(best) >= least).then_some(middle as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(n: usize, high: usize) -> impl Iterator<Item = Piece> {
        (0..n).map(move |_| Piece {
            x1: high * 2 / 3,
            y1: high - 1,
            n: high * high / 4,
            ..Piece::default()
        })
    }

    #[test]
    fn small_print_and_sizes_have_a_height_each() {
        let all: Vec<Piece> = letters(400, 10).chain(letters(24, 24)).collect();
        assert_eq!(heights(&all), [10.0, 24.0]);
        assert!(heights(&[]).is_empty());
    }

    #[test]
    fn two_pieces_are_no_height_and_small_letters_go_with_the_capitals() {
        let all = letters(40, 20).chain(letters(2, 60)).chain(letters(20, 15));
        assert_eq!(heights(&all.collect::<Vec<_>>()), [20.0]);
    }
}
