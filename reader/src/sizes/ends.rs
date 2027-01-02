//! Other ends of dimension lines than a filled arrow and a slash (#201): a head that is drawn as an outline, a V that opens away
//! from the line, and a dot. Each counts only with its line, and with another line that goes through its tip. More dots: round_ends.rs.
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::{Arrow, far_end, line_of};
use super::geometry::{around, back, box_of, cross, dot, middle, minus, to_segment, unit};
use super::ground::Ground;
use super::near::Near;
use crate::shapes::{Point, distance};

/// Points: the shortest head, and the smallest and the largest dot.
const LEAST: f64 = 1.0;
const DOT: [f64; 2] = [0.8, 6.0];

/// Does a line that is longer than the end go through its tip, across the dimension line?
pub(super) fn is_crossed(ground: &Ground, tip: Point, way: Point, long: f64) -> bool {
    let here = ground.lines_in(around(tip, 0.6)).into_iter();
    here.into_iter().any(|(_, [a, b])| {
        distance(a, b) > 1.5 * long
            && cross(way, unit(minus(b, a))).abs() > 0.3
            && to_segment(tip, a, b) < 0.6
    })
}

/// Three strokes that close a triangle. The line ends at the middle of its back, or goes on to the tip.
pub fn outlined(ground: &Ground, ends: &Near<usize>) -> Vec<Arrow> {
    let from = |p: Point, not: usize| {
        let here = ends.within(around(p, 0.15)).into_iter();
        here.filter(move |l| *l != not)
            .map(move |l| far_end(ground.lines[l].ends, p))
    };
    let mut out = Vec::new();
    for (i, base) in ground.lines.iter().enumerate() {
        let [a, b] = base.ends;
        let (wide, foot) = (distance(a, b), middle(a, b));
        if !(0.3..=27.0).contains(&wide) {
            continue;
        }
        for tip in from(a, i) {
            let long = distance(tip, foot);
            let sides = [distance(tip, a), distance(tip, b)];
            if !(LEAST.max(wide)..=(12.0 * wide).min(40.0)).contains(&long)
                || (sides[0] - sides[1]).abs() > 0.12 * long
                || !from(b, i).any(|p| distance(p, tip) < 0.15)
            {
                continue;
            }
            let head = Arrow {
                tip,
                way: unit(minus(tip, foot)),
                long,
                slash: false,
            };
            if let Some(way) = line_of(ground, &head)
                && is_crossed(ground, tip, way, long)
            {
                out.push(Arrow { way, ..head });
            }
        }
    }
    out
}

/// Two short lines of the same length that go on from the end of a line, one to each side. As with a slash, nothing says that a
/// number could stand on their side.
pub fn beyond(ground: &Ground, ends: &Near<usize>, known: &Near<usize>) -> Vec<Arrow> {
    let mut out = Vec::new();
    for (i, line) in ground.lines.iter().enumerate() {
        let [a, b] = line.ends;
        let long = distance(a, b);
        if long < 5.0 {
            continue;
        }
        for (tip, other) in [(a, b), (b, a)] {
            let way = unit(minus(tip, other));
            let here = ends.within(around(tip, 0.4)).into_iter();
            let legs: Vec<(f64, f64)> = here
                .filter(|l| *l != i)
                .filter_map(|l| {
                    let leg = minus(far_end(ground.lines[l].ends, tip), tip);
                    let (far, u) = (leg[0].hypot(leg[1]), unit(leg));
                    let side = cross(way, u);
                    let is_leg = far > 1.2
                        && far < (0.5 * long).min(25.0)
                        && dot(way, u) > 0.75
                        && side.abs() > 0.08;
                    is_leg.then_some((far, side))
                })
                .collect();
            let [one, two] = legs[..] else { continue };
            if one.1 * two.1 < 0.0
                && (one.0 - two.0).abs() < 0.15 * one.0
                && (one.1 + two.1).abs() < 0.1
                && known.within(around(tip, 0.8)).is_empty()
                && is_crossed(ground, tip, way, one.0)
            {
                out.push(Arrow {
                    tip,
                    way,
                    long: one.0,
                    slash: true,
                });
            }
        }
    }
    out
}

/// The middle of a small filled round, and how wide it is.
pub(super) fn dot_of(fill: &[Point]) -> Option<(Point, f64)> {
    let [x0, y0, x1, y1] = box_of(fill);
    let (wide, high) = (x1 - x0, y1 - y0);
    let centre = middle([x0, y0], [x1, y1]);
    let is_round = |p: &Point| (2.0 * distance(*p, centre) / wide - 1.0).abs() < 0.12;
    (fill.len() >= 8
        && (DOT[0]..=DOT[1]).contains(&wide)
        && (wide - high).abs() < 0.1 * wide
        && fill.iter().all(is_round))
    .then_some((centre, wide))
}

/// A small filled round at the end of a line, or where two of them meet.
pub fn dots(ground: &Ground, ends: &Near<usize>) -> Vec<Arrow> {
    let mut out = Vec::new();
    for (tip, wide) in ground.fills.iter().filter_map(|f| dot_of(f)) {
        for l in ends.within(around(tip, 0.6 * wide)) {
            let line = ground.lines[l].ends;
            let other = far_end(line, tip);
            let way = back(unit(minus(other, tip)));
            let is_on = to_segment(tip, line[0], line[1]) < 0.1 * wide + 0.1
                || cross(way, minus(line[0], tip)).abs() < 0.1 * wide;
            // It begins in the middle of the dot: as much of it as the dot is wide stands out. A narrow place has no more.
            let is_long = distance(line[0], line[1]) > 1.5 * wide;
            if is_on && is_long && is_crossed(ground, tip, way, wide) {
                out.push(Arrow {
                    tip,
                    way,
                    long: wide,
                    slash: true,
                });
            }
        }
    }
    out
}

/// Where a line ends without any arrow: only a picture says so (pictured.rs), and the size has a doubt for it.
pub fn without(ground: &Ground) -> Vec<Arrow> {
    let both = ground.bare.iter().flat_map(|[a, b]| [[*a, *b], [*b, *a]]);
    both.map(|[tip, other]| Arrow {
        tip,
        way: unit(minus(tip, other)),
        long: LEAST,
        slash: true,
    })
    .collect()
}
