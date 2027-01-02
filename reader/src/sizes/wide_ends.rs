//! Wide ends of dimension lines: a thick slash that is a filled bar, in one piece or as two triangles (#577), and an open arrow whose two
//! strokes stand at about 90 degrees (#578). Each can be a piece of anything: a chamfer, a corner, a break line, a hatch. So it counts only
//! as a dot does, at the end of a line and where an extension line, an edge or the round edge of something larger goes through its
//! point, and the two strokes of an arrow end free. When one is refused, the one that it would make a size with is too: else a
//! number would reach over it to the length of two sizes.
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::{Arrow, far_end, round_ends};
use super::geometry::{around, back, cross, dot, middle, minus, to_segment, unit};
use super::ground::Ground;
use super::near::{Near, Work};
use super::pairs::drawn;
use super::round_ends::is_at_edge;
use crate::shapes::{Point, distance};
use std::f64::consts::FRAC_1_SQRT_2;

/// Points: how long a slash is, and each stroke of an arrow.
const SLASH: [f64; 2] = [2.5, 16.0];
const STROKE: [f64; 2] = [1.2, 25.0];
/// A bar is at least so many times as long as it is wide.
const NARROW: f64 = 4.0;
/// The cosine of the angle between the two strokes: 93 to 81 degrees. Two that stand closer are an arrow of arrows.rs.
const WIDE: [f64; 2] = [-0.052, 0.15];
/// Points: two corners at one place.
const SAME: f64 = 0.05;
/// More than this are a pattern.
const MOST: usize = 3000;

#[derive(Clone, Copy)]
enum Form {
    /// The way along the bar.
    Slash(Point),
    /// The way out over the tip, between the two strokes, and whether both end free.
    Open(Point, bool),
}

/// What can be a wide end, wherever it stands.
struct Shape {
    tip: Point,
    long: f64,
    form: Form,
}

impl Shape {
    /// Does it stand on a line that comes in along `way` as an end does? `slip`: how far it may be aslant.
    fn fits(&self, way: Point, slip: f64) -> bool {
        match self.form {
            Form::Slash(on) => (dot(on, way).abs() - FRAC_1_SQRT_2).abs() < slip,
            Form::Open(out, _) => dot(out, way) > 0.0 && cross(out, way).abs() < slip,
        }
    }
}

/// The bar with these corners, one after the other around it: a parallelogram that is long and narrow.
fn bar([a, b, c, d]: [Point; 4]) -> Option<Shape> {
    let (s, t) = (distance(a, b), distance(b, c));
    if distance(middle(a, c), middle(b, d)) > SAME || s.max(t) < NARROW * s.min(t) {
        return None;
    }
    let (p, q) = if s > t {
        (middle(a, d), middle(b, c))
    } else {
        (middle(a, b), middle(c, d))
    };
    let long = distance(p, q);
    (SLASH[0]..=SLASH[1]).contains(&long).then(|| Shape {
        tip: middle(p, q),
        long,
        form: Form::Slash(unit(minus(q, p))),
    })
}

/// The corner of a triangle across from each of its sides, and that side.
fn sides([a, b, c]: [Point; 3]) -> [(Point, [Point; 2]); 3] {
    [(a, [b, c]), (b, [c, a]), (c, [a, b])]
}

/// The filled bars of the page.
fn bars(ground: &Ground, work: &Work) -> Vec<Shape> {
    let mut out = Vec::new();
    // The triangles so far, by the middles of their sides.
    let mut by_side: Near<(usize, usize)> = Near::new(work);
    for (i, f) in ground.fills.iter().enumerate() {
        if out.len() > MOST {
            break;
        }
        if let [a, b, c, d] = f[..] {
            out.extend(bar([a, b, c, d]));
        }
        let [a, b, c] = f[..] else { continue };
        for (k, (corner, [p, q])) in sides([a, b, c]).into_iter().enumerate() {
            let at = middle(p, q);
            for (j, side) in by_side.within(around(at, SAME)) {
                let [u, v, w] = ground.fills[j][..] else {
                    continue;
                };
                let (other, [r, s]) = sides([u, v, w])[side];
                let same = |r, s| distance(p, r) < SAME && distance(q, s) < SAME;
                if i != j && (same(r, s) || same(s, r)) {
                    out.extend(bar([p, corner, q, other]));
                }
            }
            by_side.at((i, k), at);
        }
    }
    out
}

/// Does this end of a stroke touch no other line?
fn is_free(ground: &Ground, stroke: usize, p: Point) -> bool {
    let here = ground.lines_in(around(p, 0.3));
    !here
        .into_iter()
        .any(|(l, [a, b])| l != stroke && to_segment(p, a, b) < 0.3)
}

/// Each two strokes of the same length that meet in one point, about at a right angle.
fn open(ground: &Ground, work: &Work) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut by_end: Near<(usize, usize)> = Near::new(work);
    for (i, line) in ground.lines.iter().enumerate() {
        let long = distance(line.ends[0], line.ends[1]);
        if !(STROKE[0]..STROKE[1]).contains(&long) {
            continue;
        }
        for (k, tip) in line.ends.into_iter().enumerate() {
            let far = line.ends[1 - k];
            let u = unit(minus(tip, far));
            for (j, m) in by_end.within(around(tip, 0.4)) {
                let (end, other) = (ground.lines[j].ends[m], ground.lines[j].ends[1 - m]);
                let v = unit(minus(end, other));
                if i != j
                    && out.len() <= MOST
                    && (distance(end, other) - long).abs() < 0.15 * long
                    && (WIDE[0]..WIDE[1]).contains(&dot(u, v))
                {
                    let is_arrow = is_free(ground, i, far) && is_free(ground, j, other);
                    let out_over = unit([u[0] + v[0], u[1] + v[1]]);
                    out.push(Shape {
                        tip,
                        long,
                        form: Form::Open(out_over, is_arrow),
                    });
                }
            }
            by_end.at((i, k), tip);
        }
    }
    out
}

/// One of these shapes at the end of a line, or of the round line of an angle.
struct Place {
    arrow: Arrow,
    /// The middle and the radius of the round line of an angle.
    round: Option<(Point, f64)>,
    /// The line does not end here.
    goes_on: bool,
    is_end: bool,
}

fn places(ground: &Ground, ends: &Near<usize>, shapes: &[Shape]) -> Vec<Place> {
    let round = round_ends(ground);
    let mut rounds = Near::new(&ground.work);
    for (i, e) in round.iter().enumerate() {
        rounds.at(i, e.tip);
    }
    let mut out = Vec::new();
    for s in shapes {
        let mut put = |way, round| {
            let (is_slash, is_free) = match s.form {
                Form::Slash(_) => (true, true),
                Form::Open(_, is_free) => (false, is_free),
            };
            // How far it reaches along its line, or to each side of it.
            let reach = s.long * if is_slash { 0.5 } else { FRAC_1_SQRT_2 };
            out.push(Place {
                arrow: Arrow {
                    tip: s.tip,
                    way,
                    long: s.long,
                    slash: is_slash,
                },
                round,
                goes_on: false,
                is_end: is_free && is_at_edge(ground, s.tip, way, reach),
            });
        };
        for k in rounds.within(around(s.tip, 0.5)) {
            if round[k].long > s.long && s.fits(round[k].way, 0.2) {
                let arcs = ground.arcs_in(around(s.tip, 0.6)).into_iter();
                let mut own = arcs.filter(|(_, a)| a.ends.contains(&round[k].tip));
                put(round[k].way, own.next().map(|(_, a)| (a.centre, a.radius)));
            }
        }
        for k in ends.within(around(s.tip, 0.5)) {
            let line = ground.lines[k].ends;
            let other = far_end(line, s.tip);
            let way = unit(minus(far_end(line, other), other));
            if distance(line[0], line[1]) > 1.2 * s.long && s.fits(way, 0.08) {
                put(way, None);
            }
        }
        // In the middle of a line that goes on it is no end, and the ends of that line do not belong to one size.
        for (_, [a, b]) in ground.lines_in(around(s.tip, 0.3)) {
            let way = unit(minus(b, a));
            let goes_on = to_segment(s.tip, a, b) < 0.3
                && distance(a, s.tip).min(distance(b, s.tip)) > 0.5
                && distance(a, b) > 1.2 * s.long;
            if goes_on && (s.fits(way, 0.08) || s.fits(back(way), 0.08)) {
                out.push(Place {
                    arrow: Arrow {
                        tip: s.tip,
                        way,
                        long: s.long,
                        slash: true,
                    },
                    round: None,
                    goes_on: true,
                    is_end: false,
                });
            }
        }
    }
    out
}

/// Would a size reach from `a` to `b`, as far as their ways say, or past `b` when a line goes on there? Gives how far that is. A slash
/// has no size over its tip.
fn reach(a: &Place, b: &Place) -> Option<f64> {
    if let (Some((c, r)), Some((d, s))) = (a.round, b.round) {
        return (distance(c, d) < 1.0 && (r - s).abs() < 1.0).then_some(0.0);
    }
    let way = a.arrow.way;
    let to = minus(b.arrow.tip, a.arrow.tip);
    let on = dot(way, to);
    let is_row = a.round.is_none() && b.round.is_none() && cross(way, to).abs() < 1.5;
    let faces = match b.goes_on {
        true => cross(way, b.arrow.way).abs() < 0.1,
        false => dot(way, b.arrow.way) < -0.99,
    };
    let is_there = on < -0.5 || (on > 0.5 && !a.arrow.slash);
    (is_row && faces && is_there).then_some(on)
}

/// One that is refused takes those with it that would make a size with it: the next one on its line, also over the gap for a number,
/// and all on the round line of an angle.
///
/// Over its tip only an arrow from outside has a size: one whose own line does not lead to another, whole or with one gap.
fn refuse_rows(ground: &Ground, all: &mut [Place]) {
    let mut left: Vec<usize> = (0..all.len()).filter(|i| !all[*i].is_end).collect();
    if left.is_empty() {
        return;
    }
    // How far the nearest one is, along its line and over its tip.
    let nearest = |a: &Place| {
        let ways = all.iter().filter_map(|b| reach(a, b));
        let [back_to, over] = ways.fold([f64::NEG_INFINITY, f64::INFINITY], |[l, r], on| {
            if on < 0.0 {
                [l.max(on), r]
            } else {
                [l, r.min(on)]
            }
        });
        let way = back(a.arrow.way);
        let leads = back_to.is_finite()
            && (1..=2).contains(&drawn(ground, a.arrow.tip, way, 0.0, -back_to).len());
        [back_to - 0.5, if leads { 0.0 } else { over + 0.5 }]
    };
    let near: Vec<[f64; 2]> = all.iter().map(nearest).collect();
    while let Some(k) = left.pop() {
        for i in 0..all.len() {
            let is_next = |on: f64| (near[i][0]..=near[i][1]).contains(&on);
            if all[i].is_end && reach(&all[i], &all[k]).is_some_and(is_next) {
                all[i].is_end = false;
                left.push(i);
            }
        }
    }
}

/// Each place with the form of a wide end, also where it is none: its point, its length, the way of its form, and whether that is a slash.
/// Nothing when a page has too many to look at.
pub(super) fn wide_forms(ground: &Ground) -> Option<Vec<(Point, f64, Point, bool)>> {
    let mut out = Vec::new();
    for find in [bars, open] {
        let work = Work::default();
        let found = find(ground, &work);
        if work.is_too_much() || found.len() > MOST {
            return None;
        }
        out.extend(found.into_iter().map(|s| match s.form {
            Form::Slash(on) => (s.tip, s.long, on, true),
            Form::Open(way, _) => (s.tip, s.long, way, false),
        }));
    }
    Some(out)
}

/// `known`: the tips of all other arrows.
pub fn wide_ends(ground: &Ground, ends: &Near<usize>, known: &Near<usize>) -> Vec<Arrow> {
    // A budget of its own for each: a page with a crowd of strokes or triangles keeps its other sizes.
    let mut shapes = Vec::new();
    for find in [bars, open] {
        let work = Work::default();
        let found = find(ground, &work);
        if !work.is_too_much() && found.len() <= MOST {
            shapes.extend(found);
        }
    }
    shapes.retain(|s| known.within(around(s.tip, 0.4)).is_empty());
    let mut all = places(ground, ends, &shapes);
    if all.len() > MOST {
        return Vec::new();
    }
    refuse_rows(ground, &mut all);
    let good = all.into_iter().filter(|p| p.is_end);
    good.map(|p| p.arrow).collect()
}
