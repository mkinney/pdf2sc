//! The symbol for the projection on a sheet (#201): a cone without its tip, seen from the side, and beside it the two circles
//! that it has from one end.
//! Provenance: original code; plane geometry. Both circles are drawn as seen, so the eye stands at the narrow end, because
//! from the wide one nobody sees the small circle. When the circles stand on the side of the narrow end, a view stands on the
//! side that it is seen from, and that is the third angle. When they stand on the other side it is the first.
//!
//! A hole with a chamfer or a countersink has the same circles, and its section the same cone, but there the eye looks into
//! the wide end: read as a symbol it says the wrong way. So `symbol_alone` asks for all that sets a symbol apart from the views
//! of a part, and what is not sure is no symbol.

use super::symbol_alone::Shape;
use super::symbol_limits::Limits;
use super::symbol_pic as pic;
use crate::Page;
use crate::shapes::{Point, distance};

pub(super) use pic::is_narrow_arc;

/// Points: the larger circle of a symbol is no smaller and no larger.
pub(super) const RADII: [f64; 2] = [2.0, 30.0];
/// The cone is no farther away and no longer than so many radii of the larger circle.
pub(super) const FAR: f64 = 12.0;
/// So much of a circle, in radians, is there when it comes in pieces.
pub(super) const MOST: f64 = 5.0;
/// Lines that are compared each with each: more pieces than this in the place of one cone, or of its small circle, are not joined.
pub(super) const CROWD: usize = 200;
/// Each pair of ends, or of sides, is looked up in all lines of the page: with more of them in one place there is no cone.
pub(super) const ENDS: usize = 40;

#[derive(Clone, Copy)]
pub(super) struct Circle {
    pub(super) centre: Point,
    pub(super) radius: f64,
    pub(super) sweep: f64,
}

pub(super) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

/// The circles that are drawn as seen, also those in pieces.
fn circles(page: &Page, limits: Limits) -> Vec<Circle> {
    let mut out: Vec<Circle> = Vec::new();
    // What each of them covers: a piece that was traced twice counts once.
    let mut parts: Vec<Vec<(f64, f64)>> = Vec::new();
    for (a, _) in page.arcs.iter().filter(|(_, pen)| pen.dash == "none") {
        if !(0.2 * RADII[0]..RADII[1]).contains(&a.radius) {
            continue;
        }
        let slip = limits.slip(a.radius);
        let piece = (a.from, a.from + a.sweep);
        let same =
            |c: &Circle| distance(c.centre, a.centre) < slip && (c.radius - a.radius).abs() < slip;
        match out.iter().position(same) {
            Some(i) => {
                parts[i].push(piece);
                let known = &mut out[i];
                let w = known.sweep + a.sweep;
                if limits.traced && w > 0.0 {
                    known.centre =
                        [0, 1].map(|k| (known.centre[k] * known.sweep + a.centre[k] * a.sweep) / w);
                    known.radius = (known.radius * known.sweep + a.radius * a.sweep) / w;
                }
                known.sweep = w;
            }
            None => {
                parts.push(vec![piece]);
                out.push(Circle {
                    centre: a.centre,
                    radius: a.radius,
                    sweep: a.sweep,
                });
            }
        }
    }
    for (c, own) in out.iter_mut().zip(&parts) {
        c.sweep = pic::covered(own);
    }
    out.retain(|c| c.sweep > MOST);
    out
}

/// Checks both slanted sides of a cone `(n, w)`, returning possibly extrapolated wide corners on pictures.
fn match_sides(page: &Page, n: [Point; 2], w: [Point; 2], limits: Limits) -> Option<[Point; 2]> {
    if !limits.traced {
        let has = |a: Point, b: Point| {
            let near = |p: Point, q: Point| distance(p, q) < limits.corner;
            let is = |p: Point, q: Point| near(p, a) && near(q, b);
            page.lines
                .iter()
                .any(|([p, q], _)| is(*p, *q) || is(*q, *p))
        };
        return (has(n[0], w[0]) && has(n[1], w[1])).then_some(w);
    }
    let w0 = pic::traced_side(page, n[0], w[0], w, limits)?;
    let w1 = pic::traced_side(page, n[1], w[1], w, limits)?;
    Some([w0, w1])
}

/// The cones beside one pair of circles. `k`: the paper's way from the circles to the cone.
fn beside(page: &Page, centre: Point, radii: [f64; 2], k: usize, limits: Limits) -> Vec<Shape> {
    let (along, across) = limits.frame(k);
    let u = |p: Point| dot(sub(p, centre), along);
    let v = |p: Point| dot(sub(p, centre), across);
    let long = |[p, q]: &[Point; 2]| (v(*p) - v(*q)).abs();
    let up = |[p, q]: [Point; 2]| if v(p) < v(q) { [p, q] } else { [q, p] };
    let mut raw: Vec<[Point; 2]> = page
        .lines
        .iter()
        .filter_map(|(line, pen)| {
            if limits.traced && pen.as_ref().is_some_and(|p| p.dash != "none") {
                return None;
            }
            let [p, q] = *line;
            let len = long(line);
            let du = (u(p) - u(q)).abs();
            let flat = du < limits.pos + limits.turn * len;
            let away = ((u(p) + u(q)) / 2.0).abs();
            (flat && (radii[1]..FAR * radii[1]).contains(&away)).then(|| up(*line))
        })
        .collect();
    // An end comes in two halves on a picture, and in a PDF when one half of the cone was drawn and mirrored at its centre line: there
    // the halves meet. Only what lies on the way of the cone can be one. In a crowd none are joined, and whole ends still count.
    let on_way = |l: &&[Point; 2]| l.iter().all(|p| v(*p).abs() < 1.3 * radii[1]);
    let mut halves: Vec<[Point; 2]> = raw.iter().filter(on_way).copied().collect();
    if halves.len() > CROWD {
        halves.clear();
    }
    for (i, a) in halves.iter().enumerate() {
        for b in &halves[i + 1..] {
            let ua = (u(a[0]) + u(a[1])) / 2.0;
            let ub = (u(b[0]) + u(b[1])) / 2.0;
            let apart = v(a[0]).max(v(b[0])) - v(a[1]).min(v(b[1]));
            if (ua - ub).abs() < limits.pos && (limits.traced || apart < limits.pos) {
                let lo = if v(a[0]) < v(b[0]) { a[0] } else { b[0] };
                let hi = if v(a[1]) > v(b[1]) { a[1] } else { b[1] };
                if (v(hi) - v(lo)) > long(a).max(long(b)) + 0.3 {
                    raw.push([lo, hi]);
                }
            }
        }
    }
    let ends = |radius: f64| -> Vec<[Point; 2]> {
        raw.iter()
            .copied()
            .filter(|line| {
                let middle = (v(line[0]) + v(line[1])) / 2.0;
                middle.abs() < limits.pos + 0.05 * radii[1]
                    && (long(line) - 2.0 * radius).abs() < limits.pos + limits.wide * 2.0 * radius
            })
            .collect()
    };
    let (narrow, wide) = (ends(radii[0]), ends(radii[1]));
    let mut out = Vec::new();
    if narrow.len().max(wide.len()) > ENDS {
        return out;
    }
    for w in &wide {
        let mut matched = false;
        for n in &narrow {
            let [near, far] = [n, w].map(|end| (u(end[0]) + u(end[1])) / 2.0);
            let length = (near - far).abs();
            let cone = near * far > 0.0 && length > 1.0 && long(n) < 0.95 * long(w);
            let slender = length > limits.slender * (long(w) - long(n)) / 2.0;
            if cone
                && slender
                && let Some(w_ext) = match_sides(page, *n, *w, limits)
            {
                let wide_span = long(&w_ext);
                let wide_mid = (v(w_ext[0]) + v(w_ext[1])) / 2.0;
                if wide_mid.abs() < limits.pos + 0.05 * radii[1]
                    && (wide_span - 2.0 * radii[1]).abs()
                        < limits.pos + limits.wide * 2.0 * radii[1]
                {
                    out.push(Shape {
                        centre,
                        radii,
                        along,
                        across,
                        ends: [*n, w_ext],
                        limits,
                    });
                    matched = true;
                }
            }
        }
        if !matched
            && let Some(n) = pic::tiny_narrow(page, centre, radii, *w, (along, across), limits)
        {
            out.push(Shape {
                centre,
                radii,
                along,
                across,
                ends: [n, *w],
                limits,
            });
        }
    }
    out
}

/// All that is drawn like a symbol within these limits, also when it can be a view of a part.
fn shapes(page: &Page, limits: Limits) -> Vec<Shape> {
    let circles = circles(page, limits);
    let mut out = Vec::new();
    for large in circles.iter().filter(|c| c.radius >= RADII[0]) {
        let within = |c: &&Circle| {
            let share = c.radius / large.radius;
            distance(c.centre, large.centre) < limits.pos + 0.02 * large.radius
                && (0.2..0.9).contains(&share)
        };
        let mut inner: Vec<Circle> = circles.iter().filter(within).copied().collect();
        if inner.is_empty()
            && limits.traced
            && let Some(small) = pic::chord_circle(page, large, limits)
        {
            inner.push(small);
        }
        for small in inner {
            if [&small, large]
                .into_iter()
                .any(|c| pic::is_dashed(page, c, limits))
            {
                continue;
            }
            for k in 0..2 {
                let radii = [small.radius, large.radius];
                out.extend(beside(page, large.centre, radii, k, limits));
            }
        }
    }
    out
}

/// All symbols of the page.
pub(super) fn symbols(page: &Page) -> Vec<Shape> {
    let mut all = shapes(page, Limits::of(page));
    all.retain(|s| s.alone(page));
    all
}

/// `third` or `first`, when all symbols of the page say the same.
pub fn symbol(page: &Page) -> Option<&'static str> {
    let said: Vec<_> = symbols(page).iter().map(Shape::says).collect();
    let first = said.first().copied()?;
    said.iter().all(|s| *s == first).then_some(first)
}

/// Whether something on the page is drawn like the symbol for the first angle, also when it is not one for sure (`alone`): its cell
/// touches it, something is in line with it, or it is drawn too badly for an answer (`Limits::loose`). That is enough for a doubt,
/// and never for an answer. Two symbols for the third angle in one row are a doubt too, for the circles of the one and the cone of
/// the other are drawn like one for the first.
pub(super) fn is_like_first(page: &Page) -> bool {
    let limits = Limits::of(page);
    let is_there = |limits| shapes(page, limits).iter().any(|s| s.says() == "first");
    is_there(limits) || is_there(limits.loose())
}

#[cfg(test)]
#[path = "symbol_tests.rs"]
mod tests;
