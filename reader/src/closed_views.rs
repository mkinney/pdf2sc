//! Which closed shapes of a picture can be views, and which are as small as letters (#360): the second look at a picture (views_alone.rs)
//! goes by them.
//! Provenance: original code; plane geometry.

use crate::net_of_lines::{Bounds, Curve, NOTHING, Piece, wider};
use crate::scan::CAPITAL_HIGH;
use crate::shapes::{LETTER, Point, is_letter, line_up, sides};

/// The letters that name a section are larger than those of the sizes, up to so many times.
const NAME: f64 = 2.7;

fn holds(b: &Bounds, p: Point, by: f64) -> bool {
    (0..2).all(|k| b[k] - by < p[k] && p[k] < b[k + 2] + by)
}

pub fn within(a: &Bounds, b: &Bounds, by: f64) -> bool {
    holds(b, [a[0], a[1]], by) && holds(b, [a[2], a[3]], by)
}

/// A strip of straight edges is a thin plate from its side, also when it is as low as a letter.
fn is_strip(heap: &[&Piece], curves: &[Curve], long: f64) -> bool {
    let level = |p: &&Piece| match &curves[p.of] {
        Curve::Line([a, b]) => (a[0] - b[0]).abs() < 0.5 || (a[1] - b[1]).abs() < 0.5,
        Curve::Arc(_) => false,
    };
    long > LETTER * CAPITAL_HIGH && heap.len() >= 4 && heap.iter().all(level)
}

/// The boxes of the closed shapes that can be views, and the numbers of the heaps that are as small as letters.
pub fn views_and_letters(pieces: &[Piece], curves: &[Curve]) -> (Vec<Bounds>, Vec<usize>) {
    let mut numbers: Vec<usize> = pieces.iter().filter(|p| p.closes).map(|p| p.heap).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let of = |n: usize| -> Vec<&Piece> {
        let its = pieces.iter().filter(|p| p.closes && p.heap == n);
        its.collect()
    };
    let boxed = |n: usize| of(n).iter().map(|p| p.bounds).fold(NOTHING, wider);
    let is_small = |n: &usize| {
        let b = boxed(*n);
        is_letter(&b) && !is_strip(&of(*n), curves, sides(&b)[1])
    };
    let (small, large): (Vec<usize>, Vec<usize>) = numbers.into_iter().partition(is_small);
    let mut views: Vec<Bounds> = large.iter().map(|n| boxed(*n)).collect();
    // A hole in a view is as small as a letter, and so is the end of a pin in line with it.
    let (stays, letters): (Vec<usize>, Vec<usize>) = small.into_iter().partition(|n| {
        let b = boxed(*n);
        views.iter().any(|v| within(&b, v, 0.0) || line_up(&b, v))
    });
    // Where all is as small as a letter the views are too.
    if views.is_empty() {
        views.extend(letters.iter().map(|n| boxed(*n)));
        return (views, Vec::new());
    }
    // An outline with a gap in it closes nothing but its smallest corner: letters are small with all that hangs on them.
    let whole = |n: usize| {
        let its = pieces.iter().filter(|p| p.heap == n);
        its.map(|p| p.bounds).fold(NOTHING, wider)
    };
    let is_low = |n: &usize| sides(&whole(*n))[0] <= NAME * CAPITAL_HIGH;
    let letters = letters.into_iter().filter(is_low).collect();
    views.extend(stays.iter().map(|n| boxed(*n)));
    (views, letters)
}
