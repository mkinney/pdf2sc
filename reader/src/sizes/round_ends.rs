//! More dots at the ends of dimension lines than ends.rs finds (#558): those that are drawn with many curves, and those at the round
//! edge of a hole. A dot counts only with a line that aims at its middle and stops there or at its rim, and only where an extension
//! line, an edge or the round edge of something larger goes through that middle. An open circle is none of them (#559).
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::{Arrow, far_end};
use super::ends::{dot_of, is_crossed};
use super::geometry::{around, box_of, cross, dot, middle, minus, unit};
use super::ground::Ground;
use super::near::Near;
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// Does the round edge of something larger go through the middle, across this line? A dashed round is no edge.
fn is_on_round(ground: &Ground, tip: Point, way: Point, wide: f64) -> bool {
    let here = ground.arcs_in(around(tip, 0.6)).into_iter();
    here.into_iter().any(|(_, arc)| {
        let out = minus(tip, arc.centre);
        let on = (out[1].atan2(out[0]) - arc.from).rem_euclid(TAU);
        !arc.dash
            && arc.radius > wide
            && (distance(tip, arc.centre) - arc.radius).abs() < 0.6
            && on <= arc.sweep
            && dot(way, unit(out)).abs() > 0.3
    })
}

/// Does an extension line, an edge or the round edge of something larger go through this end of a line? `wide`: how far the end reaches.
pub(super) fn is_at_edge(ground: &Ground, tip: Point, way: Point, wide: f64) -> bool {
    is_on_round(ground, tip, way, wide) || is_crossed(ground, tip, way, wide)
}

/// Is it an open circle that is filled, mostly with white, or a ring that is drawn as two filled rounds? The page does not say which
/// color a shape has. So a round with an outline, or with another one about its middle, may be open.
pub(super) fn may_be_open(ground: &Ground, tip: Point, wide: f64) -> bool {
    let (here, near) = (around(tip, 0.5 * wide), 0.1 * wide + 0.1);
    let at_rim = |p: Point| (distance(p, tip) - 0.5 * wide).abs() < near;
    let is_arc = ground
        .arcs_in(here)
        .iter()
        .any(|(_, a)| distance(a.centre, tip) < near && a.radius < wide);
    let is_side = ground
        .lines_in(here)
        .iter()
        .any(|(_, [a, b])| at_rim(*a) && at_rim(*b) && distance(*a, *b) < 0.9 * wide);
    let fills = ground.shapes.within(here).into_iter();
    let blots = ground.blots.within(here).into_iter();
    let mut boxes = fills
        .map(|i| box_of(&ground.fills[i]))
        .chain(blots.map(|i| ground.blot(i)));
    is_arc
        || is_side
        || boxes.any(|[x0, y0, x1, y1]| {
            let (w, h) = (x1 - x0, y1 - y0);
            distance(middle([x0, y0], [x1, y1]), tip) < near
                && (w - h).abs() < 0.1 * w
                && (w - wide).abs() > 0.05
                && w < 2.0 * wide + 2.0
        })
}

/// A dot of many curves has too many corners to be kept among the filled shapes: it is a blot.
pub fn more_dots(ground: &Ground, ends: &Near<usize>) -> Vec<Arrow> {
    let mut out = Vec::new();
    let shapes = ground.fills.iter().chain(ground.blot_shapes());
    for (tip, wide) in shapes.filter_map(|s| dot_of(s)) {
        let before = out.len();
        for l in ends.within(around(tip, 0.6 * wide)) {
            let line = ground.lines[l].ends;
            let other = far_end(line, tip);
            let end = far_end(line, other);
            let way = unit(minus(tip, other));
            let aims = cross(unit(minus(end, other)), minus(tip, end)).abs() < 0.1 * wide + 0.1;
            // As much of it as the dot is wide stands out. A narrow place has no more.
            let is_long = distance(line[0], line[1]) > 1.5 * wide;
            if aims && is_long && is_at_edge(ground, tip, way, wide) {
                out.push(Arrow {
                    tip,
                    way,
                    long: wide,
                    slash: true,
                });
            }
        }
        if out.len() > before && may_be_open(ground, tip, wide) {
            out.truncate(before);
        }
    }
    out
}
