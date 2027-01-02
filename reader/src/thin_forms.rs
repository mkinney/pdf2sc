//! What a sign of single strokes looks like, before anybody asks which letter it is (#492): one straight line, a closed line without a dent
//! as a hole or a slot has, or anything else; and whether it stands on a point.
//! Provenance: original code; plane geometry.

use crate::shape::area_of;
use crate::shapes::{Point, distance};

/// Points: strokes that are nearer touch. The places of a file are rounded.
pub(crate) const TOUCH: f64 = 0.15;
/// Of its length: a stroke that bends less is a straight one.
const STRAIGHT: f64 = 0.05;
/// A hole is not drawn with more strokes.
const MOST: usize = 80;
/// Of its height: so far apart are the places of one foot, and so steep are the strokes that leave a point.
const FOOT: f64 = 0.03;
const STEEP: f64 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// One straight line: a 1, a dash, or any short line of the part.
    Plain,
    /// One closed line without a dent: a 0, or a hole, also with its centre lines.
    Ring,
    Letter,
}

/// How far a place is from a line.
pub(crate) fn off(p: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x * x + y * y;
    let t = if long > 0.0 {
        (((p[0] - a[0]) * x + (p[1] - a[1]) * y) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    distance(p, [a[0] + t * x, a[1] + t * y])
}

pub(crate) fn side(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// Is this one straight line?
pub(crate) fn is_straight(points: &[Point]) -> bool {
    let Some((a, b)) = points.first().zip(points.last()) else {
        return true;
    };
    let long = distance(*a, *b);
    points.iter().all(|p| off(*p, *a, *b) <= STRAIGHT * long)
}

/// Is this one closed line without a dent: a round, or a box?
pub(crate) fn is_ring(points: &[Point]) -> bool {
    let ends = points.first().zip(points.last());
    if !ends.is_some_and(|(a, b)| distance(*a, *b) < TOUCH) {
        return false;
    }
    let turns = points.windows(3).map(|w| side(w[0], w[1], w[2]));
    let (left, right) = turns.fold((0.0_f64, 0.0_f64), |(l, r), t| (l.max(t), r.max(-t)));
    left.min(right) < 0.02 * left.max(right)
}

/// These strokes one behind the other, each beginning where the one before it ends. None: they are no such line.
fn chained(strokes: &[&[Point]]) -> Option<Vec<Point>> {
    let (first, rest) = strokes.split_first()?;
    let (mut out, mut rest) = (first.to_vec(), rest.to_vec());
    while !rest.is_empty() {
        let end = *out.last()?;
        let is_next = |p: Option<&Point>| p.is_some_and(|p| distance(*p, end) < TOUCH);
        let k = (rest.iter()).position(|s| is_next(s.first()) || is_next(s.last()))?;
        let mut next = rest.swap_remove(k).to_vec();
        if !is_next(next.first()) {
            next.reverse();
        }
        // The place where they meet is there once.
        out.extend(next.into_iter().skip(1));
    }
    Some(out)
}

/// Is it a level or an upright line through the middle of this box, and out of it on both sides, as the centre line of a hole?
fn is_centre_line(points: &[Point], around: &[f64; 4]) -> bool {
    let own = area_of(points.iter());
    is_straight(points)
        && (0..2).any(|k| {
            let other = 1 - k;
            let middle = (around[other] + around[other + 2]) / 2.0;
            let high = around[other + 2] - around[other];
            own[other + 2] - own[other] < TOUCH
                && (own[other] - middle).abs() < 0.1 * high
                && own[k] < around[k] - TOUCH
                && own[k + 2] > around[k + 2] + TOUCH
        })
}

/// What these strokes are, that touch each other.
pub(crate) fn kind(strokes: &[&[Point]]) -> Kind {
    if let [one] = strokes
        && is_straight(one)
    {
        return Kind::Plain;
    }
    if strokes.len() > MOST {
        return Kind::Letter;
    }
    let is_closed = |some: &[&[Point]]| chained(some).is_some_and(|all| is_ring(&all));
    if is_closed(strokes) {
        return Kind::Ring;
    }
    // A hole or a slot in the pen of its centre lines, which are longer than it is. Its own sides are not.
    let whole = area_of(strokes.iter().copied().flatten());
    let is_through = |l: &[Point]| {
        let own = area_of(l.iter());
        let reaches = |k: usize| own[k] - whole[k] < TOUCH && whole[k + 2] - own[k + 2] < TOUCH;
        is_straight(l) && (0..2).any(reaches)
    };
    let (lines, rest): (Vec<&[Point]>, Vec<&[Point]>) =
        strokes.iter().copied().partition(|s| is_through(s));
    let around = area_of(rest.iter().copied().flatten());
    if !rest.is_empty() && lines.iter().all(|l| is_centre_line(l, &around)) && is_closed(&rest) {
        return Kind::Ring;
    }
    Kind::Letter
}

/// Do these strokes meet in a point at their foot, as in a V, and not in a round or on a level line, as in a U? `back`: a place as it lies
/// in its row, along it and down.
pub(crate) fn is_pointed(strokes: &[&[Point]], back: impl Fn(&Point) -> Point) -> bool {
    let lines: Vec<Vec<Point>> = (strokes.iter())
        .map(|s| s.iter().map(&back).collect())
        .collect();
    let [_, head, _, foot] = area_of(lines.iter().flatten());
    let slip = FOOT * (foot - head);
    let is_low = |p: &Point| foot - p[1] < slip;
    let mut low = lines.iter().flatten().filter(|p| is_low(p)).map(|p| p[0]);
    let Some(at) = low.next() else { return false };
    if !low.all(|u| (u - at).abs() < 2.0 * slip) {
        return false;
    }
    let mut sides = [false; 2];
    for step in lines.iter().flat_map(|l| l.windows(2)) {
        let (from, to) = if is_low(&step[0]) {
            (step[0], step[1])
        } else {
            (step[1], step[0])
        };
        if !is_low(&from) || is_low(&to) {
            continue;
        }
        let (wide, high) = (to[0] - from[0], from[1] - to[1]);
        if high < STEEP * wide.abs() {
            return false;
        }
        if wide.abs() > slip {
            sides[usize::from(wide > 0.0)] = true;
        }
    }
    sides == [true; 2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// Half a round, from this half turn on.
    fn bow(x: f64, y: f64, r: f64, from: f64) -> Vec<Point> {
        let on = |n: u32| (from + f64::from(n) / 12.0) * PI;
        (0..=12)
            .map(|n| [x + r * on(n).cos(), y + r * on(n).sin()])
            .collect()
    }

    /// An upright slot of two lines and two arcs, in no order.
    fn slot() -> Vec<Vec<Point>> {
        vec![
            vec![[2.0, 0.0], [2.0, 5.0]],
            vec![[-2.0, 0.0], [-2.0, 5.0]],
            bow(0.0, 5.0, 2.0, 0.0),
            bow(0.0, 0.0, 2.0, 1.0),
        ]
    }

    fn of(all: &[Vec<Point>]) -> Kind {
        kind(&all.iter().map(Vec::as_slice).collect::<Vec<_>>())
    }

    #[test]
    fn a_closed_line_in_pieces_is_a_ring() {
        let mut all = slot();
        assert_eq!(of(&all), Kind::Ring);
        // With its centre lines in the same pen too.
        all.push(vec![[0.0, -4.0], [0.0, 9.0]]);
        all.push(vec![[-4.0, 2.5], [4.0, 2.5]]);
        assert_eq!(of(&all), Kind::Ring);
        assert_eq!(of(&slot()[..3]), Kind::Letter);
    }

    #[test]
    fn a_sign_with_a_ring_is_a_letter() {
        let round = [bow(0.0, 0.0, 3.0, 0.0), bow(0.0, 0.0, 3.0, 1.0)].concat();
        assert_eq!(of(std::slice::from_ref(&round)), Kind::Ring);
        let slash = vec![[-3.0, 4.0], [3.0, -4.0]];
        assert_eq!(of(&[round, slash]), Kind::Letter);
        // An 8 as on a display.
        let frame = [[0.0, 0.0], [4.0, 0.0], [4.0, 8.0], [0.0, 8.0], [0.0, 0.0]];
        let bar = vec![[0.0, 4.0], [4.0, 4.0]];
        assert_eq!(of(&[frame.to_vec(), bar]), Kind::Letter);
    }

    #[test]
    fn a_v_stands_on_a_point() {
        let is = |all: &[Point]| is_pointed(&[all], |p| *p);
        let upright = [[0.0, 0.0], [0.0, 6.0], [3.0, 9.0], [6.0, 6.0], [6.0, 0.0]];
        assert!(is(&upright));
        assert!(is(&[[0.0, 0.0], [2.0, 9.0], [4.0, 0.0]]));
        assert!(!is(&bow(0.0, 0.0, 4.0, 0.0)));
        // A U whose corners are cut off.
        let cut = [[0.0, 0.0], [0.0, 7.0], [2.0, 9.0], [4.0, 9.0], [6.0, 7.0]];
        assert!(!is(&cut));
        assert!(!is(&[[0.0, 0.0], [0.0, 9.0]]));
    }
}
