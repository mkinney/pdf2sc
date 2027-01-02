//! Can a sign of single strokes be a window of the part (#492, the review)? The edges around a hole of any form leave no end open: a keyhole,
//! a cross, a slot. A 2 or an E has open ends, and is a letter. An 8 has none, and only its use as a size tells it from a window.
//! Provenance: original code; plane geometry.

use crate::shape::area_of;
use crate::shapes::{Point, distance};
use crate::thin_forms::{TOUCH, is_straight, off};

/// Of its height: so far apart are two ends that were meant to meet. No letter is open by so little.
const MEET: f64 = 0.04;
/// Of its length: so flat is a level stroke.
const FLAT: f64 = 0.02;
/// More strokes than a letter has.
const MOST: usize = 200;

/// Is this a centre line of the others: a level or an upright line that goes out of their box?
fn goes_out(strokes: &[&[Point]], n: usize, slip: f64) -> bool {
    let own = area_of(strokes[n].iter());
    let others = strokes.iter().enumerate().filter(|(i, _)| *i != n);
    let rest = area_of(others.flat_map(|(_, s)| s.iter()));
    is_straight(strokes[n])
        && (0..2).any(|k| {
            let is_along = own[3 - k] - own[1 - k] <= FLAT * (own[k + 2] - own[k]);
            is_along && (own[k] < rest[k] - slip || own[k + 2] > rest[k + 2] + slip)
        })
}

/// Do these strokes, which touch each other, leave no end open, without their centre lines? A dash and a centre mark have nothing else: they
/// say nothing for a letter either.
pub(crate) fn can_be_window(strokes: &[&[Point]]) -> bool {
    if strokes.len() > MOST || matches!(strokes, [one] if is_straight(one)) {
        return true;
    }
    let [x0, y0, x1, y1] = area_of(strokes.iter().copied().flatten());
    let slip = TOUCH.max(MEET * (x1 - x0).max(y1 - y0));
    let edges: Vec<&[Point]> = (0..strokes.len())
        .filter(|n| strokes.len() == 1 || !goes_out(strokes, *n, slip))
        .map(|n| strokes[n])
        .collect();
    let does_meet = |p: Point, n: usize, is_first: bool| {
        edges.iter().enumerate().any(|(i, other)| {
            if i != n {
                return other.windows(2).any(|q| off(p, q[0], q[1]) < slip);
            }
            // Its other end, or a place of it that lies behind a way that is longer than the gap.
            let mut way = 0.0;
            let mut step = |q: &[Point]| {
                let is_behind = way > 3.0 * slip;
                way += distance(q[0], q[1]);
                is_behind && off(p, q[0], q[1]) < slip
            };
            let mut back: Vec<Point> = other.to_vec();
            if !is_first {
                back.reverse();
            }
            back.windows(2).any(&mut step)
        })
    };
    edges.iter().enumerate().all(|(n, edge)| {
        let ends = [(edge.first(), true), (edge.last(), false)];
        (ends.iter()).all(|(p, is_first)| p.is_none_or(|p| does_meet(*p, n, *is_first)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(strokes: &[&[Point]]) -> bool {
        can_be_window(strokes)
    }

    const KEYHOLE: [Point; 9] = [
        [3.0, 4.0],
        [1.0, 3.0],
        [1.0, 1.0],
        [3.0, 0.0],
        [6.0, 1.0],
        [6.0, 3.0],
        [4.0, 4.0],
        [4.0, 10.0],
        [3.0, 10.0],
    ];

    #[test]
    fn a_window_leaves_no_end_open() {
        let (round, foot) = KEYHOLE.split_at(7);
        let foot = [&round[6..], foot, &round[..1]].concat();
        assert!(is(&[round, &foot]));
        assert!(!is(&[&KEYHOLE]));
        // With centre lines by the same pen.
        let (level, upright) = ([[-1.0, 2.0], [8.0, 2.0]], [[3.5, -2.0], [3.5, 12.0]]);
        assert!(is(&[round, &foot, &level, &upright]));
        assert!(is(&[&level, &upright]));
        assert!(is(&[&level]));
    }

    #[test]
    fn a_letter_has_open_ends() {
        let two = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 8.0], [4.0, 8.0]];
        assert!(!is(&[&two]));
        let (back, bar) = (
            [[4.0, 0.0], [0.0, 0.0], [0.0, 8.0], [4.0, 8.0]],
            [[0.0, 4.0], [3.0, 4.0]],
        );
        assert!(!is(&[&back, &bar]));
        // A 6 whose round is closed, and an 8.
        let six = [
            [4.0, 0.0],
            [0.0, 2.0],
            [0.0, 8.0],
            [4.0, 8.0],
            [4.0, 4.0],
            [0.0, 4.0],
        ];
        assert!(!is(&[&six]));
        let ring = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0], [0.0, 0.0]];
        let low = ring.map(|[x, y]| [x, y + 4.0]);
        assert!(is(&[&ring, &low]));
    }
}
