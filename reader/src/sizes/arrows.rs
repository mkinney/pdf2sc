//! Arrows among the lines and filled shapes of a page: filled ones, open ones, and slashes. More ends are in ends.rs.
//! Provenance: port of `arrowsOf` and what it needs in `web/page/read-lines.js`, of this repository; the forms are common
//! practice.

mod on_the_way;

use super::ends::{beyond, dots, outlined, without};
use super::geometry::{
    along, around, back, box_of, cross, dot, grown, middle, minus, to_segment, unit,
};
use super::ground::{Ground, Shape};
use super::half_heads::halves;
use super::near::Near;
use super::round_ends::more_dots;
use super::wide_ends::wide_ends;
use crate::shapes::{Point, distance};
use on_the_way::on_the_way;
use std::f64::consts::FRAC_1_SQRT_2;

const MOST_ARROWS: usize = 3000;

/// `way` points out of the arrow over its tip.
#[derive(Clone, Copy, Debug)]
pub struct Arrow {
    pub tip: Point,
    pub way: Point,
    pub long: f64,
    pub slash: bool,
}

pub struct Arrows {
    pub all: Vec<Arrow>,
    pub tips: Near<usize>,
    /// The lines by their ends.
    pub ends: Near<usize>,
}

impl Arrows {
    /// The tip of each, and a place one point before it.
    pub fn before_tips(&self) -> Vec<[Point; 2]> {
        let one = |a: &Arrow| [a.tip, along(a.tip, a.way, 1.0)];
        self.all.iter().map(one).collect()
    }
}

/// The end of a line that is farther from this point.
pub fn far_end([a, b]: [Point; 2], p: Point) -> Point {
    if distance(a, p) < distance(b, p) {
        b
    } else {
        a
    }
}

/// The way of the line that runs into the back of a head, or through all of it.
pub fn line_of(ground: &Ground, a: &Arrow) -> Option<Point> {
    let foot = along(a.tip, a.way, -a.long);
    // Two corners, each up to 0.07 points off.
    let crooked = 0.02 + 0.15 / a.long;
    let mut best: Option<(f64, Point)> = None;
    for (_, line) in ground.lines_in(grown(box_of(&[a.tip, foot]), 0.5)) {
        let long = distance(line[0], line[1]);
        let u = unit(minus(line[1], line[0]));
        if long < 1.3 * a.long
            || best.is_some_and(|b| long <= b.0)
            || cross(a.way, u).abs() > crooked
            || cross(u, minus(a.tip, line[0])).abs() > 0.2
        {
            continue;
        }
        let s = line.map(|p| dot(a.way, minus(p, a.tip)));
        if s[0].min(s[1]) < -1.3 * a.long && s[0].max(s[1]) > -a.long - 1.0 {
            let same = dot(u, a.way) > 0.0;
            best = Some((long, if same { u } else { back(u) }));
        }
    }
    best.map(|b| b.1)
}

/// The round line of an angle that goes through the tip and the back of a head.
pub fn round_of(ground: &Ground, a: &Arrow) -> Option<usize> {
    let arcs = ground.arcs_in(around(a.tip, 0.5)).into_iter();
    arcs.filter(|(_, arc)| {
        let on = |s: f64| (distance(along(a.tip, a.way, -s), arc.centre) - arc.radius).abs() < 0.5;
        arc.radius >= 4.0
            && arc.sweep * arc.radius > 1.3 * a.long
            && arc.sweep < 6.2
            && on(0.0)
            && on(a.long)
    })
    .map(|(i, _)| i)
    .next()
}

/// Is there a line or a curve at the tip that is not the arrow's own? `own`: the round line that it stands on.
pub fn touched(ground: &Ground, a: &Arrow, own: Option<usize>) -> bool {
    let here = ground.near.within(around(a.tip, 1.2));
    here.into_iter().any(|shape| match shape {
        Shape::Arc(i) => {
            let arc = &ground.arcs[i];
            Some(i) != own && (distance(a.tip, arc.centre) - arc.radius).abs() < 1.2
        }
        Shape::Line(i) => {
            let line = ground.lines[i].ends;
            let long = distance(line[0], line[1]);
            let is_own = |end: Point| distance(end, a.tip) < 0.3 && long < 1.3 * a.long;
            long > 0.3 * a.long
                && cross(a.way, unit(minus(line[1], line[0]))).abs() > 0.3
                && to_segment(a.tip, line[0], line[1]) < 1.2
                && !line.iter().any(|end| is_own(*end))
        }
    })
}

/// A head that is short and wide looks like any small triangle: it counts only with a line that runs into the middle of its
/// back, and with something to touch at its tip (#40).
fn filled(ground: &Ground) -> Vec<Arrow> {
    let mut out = Vec::new();
    for f in ground.fills.iter().filter(|f| f.len() == 3 || f.len() == 4) {
        let mut best: Option<Arrow> = None;
        for i in 0..f.len() {
            let rest: Vec<Point> = (0..f.len()).filter(|k| *k != i).map(|k| f[k]).collect();
            let (a, b) = (rest[0], rest[rest.len() - 1]);
            let foot = middle(a, b);
            let (long, wide) = (distance(f[i], foot), distance(a, b));
            // Of four corners the last one is the notch at the back of the arrow, on its middle line.
            if (f.len() == 4 && to_segment(rest[1], f[i], foot) > 0.12 * long)
                || (distance(f[i], a) - distance(f[i], b)).abs() > 0.12 * long
                || !(1.5..=40.0).contains(&long)
                || long > 12.0 * wide
                || long < 0.4 * wide
                || best.is_some_and(|b| long <= b.long)
            {
                continue;
            }
            let head = Arrow {
                tip: f[i],
                way: unit(minus(f[i], foot)),
                long,
                slash: false,
            };
            let is_one = long >= 1.3 * wide || {
                let own = match line_of(ground, &head) {
                    Some(_) => Some(None),
                    None => round_of(ground, &head).map(Some),
                };
                let side = Arrow {
                    long: distance(f[i], a),
                    ..head
                };
                own.is_some_and(|own| touched(ground, &side, own))
            };
            if is_one {
                best = Some(head);
            }
        }
        // The line is much longer, so a corner that the file has rounded turns it less (#41).
        out.extend(best.map(|a| Arrow {
            way: line_of(ground, &a).unwrap_or(a.way),
            ..a
        }));
    }
    out
}

/// The end of a line or of an arc at which an arrow can stand, with how long that is.
pub(super) struct End {
    pub tip: Point,
    pub way: Point,
    pub long: f64,
    line: Option<usize>,
}

/// The ends of arcs that can be the round line of an angle. An arrow there is straight, so its way is the one a little before
/// the end.
pub(super) fn round_ends(ground: &Ground) -> Vec<End> {
    let mut out = Vec::new();
    for arc in &ground.arcs {
        let long = arc.sweep * arc.radius;
        if arc.sweep > 6.2 || arc.radius < 4.0 || long < 5.0 {
            continue;
        }
        let turn = (arc.sweep / 2.0).min(4.0 / arc.radius);
        for (i, tip) in arc.ends.into_iter().enumerate() {
            let at = (tip[1] - arc.centre[1]).atan2(tip[0] - arc.centre[0]);
            let a = if i == 0 { at + turn } else { at - turn };
            let way = [a.sin(), -a.cos()];
            out.push(End {
                tip,
                way: if i == 0 { way } else { back(way) },
                long,
                line: None,
            });
        }
    }
    out
}

/// The length of two short lines from the tip, one on each side of the way that comes in there.
fn legs(ground: &Ground, ends: &Near<usize>, end: &End, slip: f64) -> Option<f64> {
    let here = ends.within(around(end.tip, 0.4)).into_iter();
    let all: Vec<(f64, f64)> = here
        .filter(|l| Some(*l) != end.line)
        .filter_map(|l| {
            let p = far_end(ground.lines[l].ends, end.tip);
            let long = distance(p, end.tip);
            let u = unit(minus(end.tip, p));
            let side = cross(end.way, u);
            let is_leg = long > 1.2
                && long < 25.0
                && long < 0.9 * end.long + 3.0
                && dot(end.way, u) > 0.75
                && side.abs() > 0.08;
            is_leg.then_some((long, side))
        })
        .collect();
    let left = all.iter().find(|g| g.1 > 0.0)?;
    let other = all
        .iter()
        .any(|g| g.1 < 0.0 && (g.0 - left.0).abs() < 0.15 * left.0 && (g.1 + left.1).abs() < slip);
    other.then_some(left.0)
}

/// An open arrow: two short lines of the same length from the end of a longer line or of an arc.
fn open(ground: &Ground, ends: &Near<usize>, known: &Near<usize>) -> Vec<Arrow> {
    let round = round_ends(ground).into_iter().map(|e| (e, 0.25));
    let straight = ground.lines.iter().enumerate().flat_map(|(i, l)| {
        let [a, b] = l.ends;
        let long = distance(a, b);
        let both = if long < 5.0 {
            vec![]
        } else {
            vec![(a, b), (b, a)]
        };
        both.into_iter().map(move |(tip, other)| {
            let way = unit(minus(tip, other));
            let line = Some(i);
            (
                End {
                    tip,
                    way,
                    long,
                    line,
                },
                0.1,
            )
        })
    });
    round
        .chain(straight)
        .filter(|(end, _)| known.within(around(end.tip, 0.8)).is_empty())
        .filter_map(|(end, slip)| {
            let long = legs(ground, ends, &end, slip)?;
            Some(Arrow {
                tip: end.tip,
                way: end.way,
                long,
                slash: false,
            })
        })
        .collect()
}

/// Slashes: a short line at 45 degrees over the end of a longer one or of an arc.
fn slashes(ground: &Ground, ends: &Near<usize>) -> Vec<Arrow> {
    let round = round_ends(ground);
    let mut places = Near::new(&ground.work);
    for (i, e) in round.iter().enumerate() {
        places.at(i, e.tip);
    }
    let mut out = Vec::new();
    for (i, s) in ground.lines.iter().enumerate() {
        let long = distance(s.ends[0], s.ends[1]);
        if !(2.5..=16.0).contains(&long) {
            continue;
        }
        let tip = middle(s.ends[0], s.ends[1]);
        let way = unit(minus(s.ends[1], s.ends[0]));
        let slants = |on: Point, slip: f64| (dot(on, way).abs() - FRAC_1_SQRT_2).abs() < slip;
        let mut put = |way| {
            out.push(Arrow {
                tip,
                way,
                long,
                slash: true,
            });
        };
        for k in places.within(around(tip, 0.5)) {
            if round[k].long > long && slants(round[k].way, 0.25) {
                put(round[k].way);
            }
        }
        for k in ends.within(around(tip, 0.5)) {
            let line = ground.lines[k].ends;
            if k == i || distance(line[0], line[1]) < 1.2 * long {
                continue;
            }
            let other = far_end(line, tip);
            let end = if other == line[0] { line[1] } else { line[0] };
            let on = unit(minus(end, other));
            if distance(end, tip) < 0.5 && slants(on, 0.08) {
                put(on);
            }
        }
    }
    out
}

pub fn arrows_of(ground: &Ground) -> Arrows {
    let mut ends = Near::new(&ground.work);
    for (i, l) in ground.lines.iter().enumerate() {
        l.ends.iter().for_each(|p| ends.at(i, *p));
    }
    let mut all: Vec<Arrow> = Vec::new();
    let mut tips = Near::new(&ground.work);
    let mut keep = |list: Vec<Arrow>, tips: &mut Near<usize>| {
        for a in list {
            let twin = |b: &usize| dot(a.way, all[*b].way) > 0.98;
            if all.len() < MOST_ARROWS && !tips.within(around(a.tip, 0.4)).iter().any(twin) {
                tips.at(all.len(), a.tip);
                all.push(a);
            }
        }
    };
    // First: a square half looks like a whole head that lies a little askew.
    keep(halves(ground), &mut tips);
    keep(filled(ground), &mut tips);
    keep(outlined(ground, &ends), &mut tips);
    keep(open(ground, &ends, &tips), &mut tips);
    keep(beyond(ground, &ends, &tips), &mut tips);
    keep(slashes(ground, &ends), &mut tips);
    keep(dots(ground, &ends), &mut tips);
    keep(more_dots(ground, &ends), &mut tips);
    keep(wide_ends(ground, &ends, &tips), &mut tips);
    keep(without(ground), &mut tips);
    // Last, for an end that stands on a line across is none of this line.
    for a in on_the_way(ground, &ends, &all, &tips) {
        if all.len() < MOST_ARROWS {
            tips.at(all.len(), a.tip);
            all.push(a);
        }
    }
    Arrows { all, tips, ends }
}
