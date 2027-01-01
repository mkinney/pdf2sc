//! Which heights of letters are read on a picture, and in which order. Each height takes time of its own, and the plugin has 30 seconds:
//! on a crowded sheet some heights are left out, but never the most common one.
//! Provenance: original code.

use super::grey::Piece;
use super::spent::{Spent, too_much};
use super::words::words_of;

/// Pieces of letters: each one is looked at alone, and 34 000 took 22 of the 30 seconds that the plugin has.
pub const MOST_LETTERS: usize = 8000;

/// A height, and the next smaller one that is read after it: what can be a letter of that one is left for it.
pub type Pass = (f64, Option<f64>);

/// The largest letters first. What was left for a height that turned out to be none is read at last, with the most common height.
fn in_order(heights: &[f64], first: f64) -> Vec<Pass> {
    let mut order = heights.to_vec();
    order.sort_by(|a, b| b.total_cmp(a));
    let next = order.iter().skip(1).copied().map(Some).chain([None]);
    let mut out: Vec<Pass> = order.iter().copied().zip(next).collect();
    if order.last() != Some(&first) {
        out.push((first, None));
    }
    out
}

/// The heights that a plan leaves out: a size can be among their letters.
pub fn given_up(heights: &[f64], passes: &[Pass]) -> Vec<f64> {
    let is_read = |h: &f64| passes.iter().any(|(own, _)| own == h);
    heights.iter().copied().filter(|h| !is_read(h)).collect()
}

/// `heights`: the most common one first. `pieces`: those that can be letters of a height, when they can be told apart at all: to find
/// them is a pass over the picture, which takes `once`. `lines`: all pieces of lines, with those of the letters, so that a plan that
/// fits is not refused later on. `spent`: what was done before, also on the same picture when it was smaller.
pub fn plan(
    heights: &[f64],
    lines: usize,
    (spent, once): (&mut Spent, usize),
    pieces: impl Fn(f64) -> Option<Vec<Piece>>,
) -> Vec<Pass> {
    let Some(&first) = heights.first() else {
        return Vec::new();
    };
    let alone = in_order(&[first], first);
    // Each height is looked at here and read later, and the most common one can be read twice. The least common ones go before they
    // take time.
    let before = *spent;
    let with_room = |heights: &[f64], own: usize| {
        let is_full = |n: &usize| {
            let all = before.and(own).and_passes(2 * n, once);
            *n > 1 && too_much(lines, all)
        };
        let n = (1..=heights.len()).rev().find(|n| !is_full(n));
        n.unwrap_or(1)
    };
    let n = with_room(heights, 0);
    if n == 1 {
        return alone;
    }
    let Some(own) = pieces(first) else {
        return alone;
    };
    // The look that tells it is not counted then: no sheet is refused for it that can be read with one height.
    let n = with_room(&heights[..n], words_of(&own, first, None).taken.len());
    if n == 1 {
        return alone;
    }
    let others = heights[1..n].iter();
    let others = others.filter_map(|h| Some((*h, pieces(*h)?)));
    let mut seen: Vec<(f64, Vec<Piece>)> = [(first, own)].into_iter().chain(others).collect();
    *spent = before.and_passes(n, once);
    loop {
        let own: Vec<f64> = seen.iter().map(|(h, _)| *h).collect();
        let passes = in_order(&own, first);
        let count = |(cap, next): &Pass| {
            let list = seen.iter().find(|(h, _)| h == cap);
            list.map_or(0, |(_, list)| words_of(list, *cap, *next).taken.len())
        };
        let counts: Vec<usize> = passes.iter().map(count).collect();
        let all = spent.and(counts.iter().sum());
        let all = all.and_passes(passes.len() - 1, once);
        if own.len() == 1 || (all.letters <= MOST_LETTERS && !too_much(lines, all)) {
            return passes;
        }
        // The one that takes the longest goes. That is small print, or the dirt of the scan.
        let others = passes.iter().zip(&counts).filter(|((h, _), _)| *h != first);
        let longest = others.max_by_key(|(_, n)| **n).map(|((h, _), _)| *h);
        seen.retain(|(h, _)| Some(*h) != longest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many letters of this height, far from each other.
    fn letters(n: usize, high: usize) -> Vec<Piece> {
        let one = |i: usize| Piece {
            id: i as u16 + 1,
            x0: 4 * high * i,
            x1: 4 * high * i + high * 2 / 3,
            y0: 0,
            y1: high - 1,
            n: high * high / 4,
        };
        (0..n).map(one).collect()
    }

    fn of(counts: [usize; 3], work: [usize; 2]) -> Vec<Pass> {
        timed(counts, work, 0).0
    }

    /// The plan when one pass takes `once`, after how many looks, and what they took.
    fn timed(counts: [usize; 3], work: [usize; 2], once: usize) -> (Vec<Pass>, usize, usize) {
        let heights = [20.0, 40.0, 10.0];
        let looks = std::cell::Cell::new(0);
        let mut spent = Spent::default().and(work[1]);
        let passes = plan(&heights, work[0], (&mut spent, once), |cap| {
            looks.set(looks.get() + 1);
            let k = heights.iter().position(|h| *h == cap)?;
            Some(letters(counts[k], cap as usize))
        });
        (passes, looks.get(), spent.lines)
    }

    /// Three looks and three more passes at 1 000 each go on top of the lines, and of 12 for each letter.
    #[test]
    fn the_passes_over_the_picture_are_in_the_limit() {
        let seen = |counts, lines, once| {
            let (passes, looks, took) = timed(counts, [lines, 0], once);
            (passes.len(), looks, took)
        };
        let few = [100, 100, 100];
        assert_eq!(seen(few, 40_000, 1_000), (4, 3, 3_000));
        // It would fit with all heights if the passes took nothing.
        assert_eq!(seen(few, 47_500, 0), (4, 3, 0));
        assert_eq!(seen(few, 47_500, 1_000), (2, 2, 2_000));
        // With no room for a second height nobody looks for one: what fits alone is read as before.
        assert_eq!(seen(few, 52_000, 1_000), (1, 0, 0));
        assert_eq!(seen([900, 100, 100], 42_000, 1_000), (1, 1, 0));
        // A sheet that is not crowded has no such limit.
        assert_eq!(seen(few, 5_000, 9_000), (4, 3, 27_000));
    }

    #[test]
    fn a_plain_sheet_is_read_height_by_height() {
        let all = [
            (40.0, Some(20.0)),
            (20.0, Some(10.0)),
            (10.0, None),
            (20.0, None),
        ];
        assert_eq!(of([60, 20, 50], [5_000, 0]), all);
    }

    #[test]
    fn a_crowded_sheet_loses_the_height_that_takes_the_longest_and_keeps_the_most_common_one() {
        assert_eq!(
            of([900, 100, 3_000], [12_000, 0]),
            [(40.0, Some(20.0)), (20.0, None)]
        );
        assert_eq!(of([3_400, 900, 3_000], [12_000, 0]), [(20.0, None)]);
        // Even when that one alone is too much: it is refused when it is read.
        assert_eq!(of([9_000, 900, 900], [5_000, 0]), [(20.0, None)]);
        // What a first look took counts too.
        assert_eq!(of([900, 100, 300], [12_000, 0]).len(), 4);
        assert_eq!(of([900, 100, 300], [12_000, 2_500]).len(), 2);
        assert_eq!(of([900, 100, 300], [12_000, 2_600]), [(20.0, None)]);
    }
}
