//! Circles, and the lines that lead from them to a text.
//! Provenance: port of `leaderOf`, `circlesOf`, `circleAt`, `onArc` and `onCircle` in `web/page/read-lines.js`, of this
//! repository. That the tip says which round is meant, whatever the slant of its line, is original code (#501).

use super::arrows::{Arrow, far_end, round_of};
use super::geometry::{along, around, back, cross, dot, minus, to_segment, unit};
use super::ground::{Ground, Ink};
use super::near::Near;
use super::pairs::drawn;
use crate::shapes::{Point, distance};
use std::collections::HashSet;
use std::f64::consts::TAU;

/// Arcs with the same middle and radius, whole or in parts.
pub struct Circle {
    pub centre: Point,
    pub radius: f64,
    pub sweep: f64,
    pub dash: bool,
    pub arcs: Vec<usize>,
}

/// `not`: arcs that are left out.
pub fn circles_of(ground: &Ground, not: &HashSet<usize>) -> Vec<Circle> {
    let mut near = Near::new(&ground.work);
    let mut out: Vec<Circle> = Vec::new();
    let arcs = ground.arcs.iter().enumerate();
    for (i, a) in arcs.filter(|(i, _)| !not.contains(i)) {
        let here = near.within(around(a.centre, 0.4)).into_iter();
        let same = here
            .into_iter()
            .find(|c: &usize| (out[*c].radius - a.radius).abs() < 0.3 && out[*c].dash == a.dash);
        if let Some(c) = same {
            out[c].sweep = (out[c].sweep + a.sweep).min(TAU);
            out[c].arcs.push(i);
            continue;
        }
        near.at(out.len(), a.centre);
        out.push(Circle {
            centre: a.centre,
            radius: a.radius,
            sweep: a.sweep,
            dash: a.dash,
            arcs: vec![i],
        });
    }
    out
}

/// So near to each other two rounds are one line on paper.
fn is_same(a: &Circle, b: &Circle) -> bool {
    distance(a.centre, b.centre) < 0.4 && (a.radius - b.radius).abs() < 0.3
}

/// An arc may be continued by a thin line for its arrow, so a tip up to a third beyond its ends counts.
fn on_arc(ground: &Ground, tip: Point, c: &Circle) -> bool {
    c.sweep > 4.0
        || c.arcs.iter().any(|i| {
            let a = &ground.arcs[*i];
            let at = (tip[1] - c.centre[1]).atan2(tip[0] - c.centre[0]);
            let on = (at - a.from).rem_euclid(TAU);
            on < a.sweep * 1.34 || on > TAU - a.sweep * 0.34
        })
}

/// The sine of the angle between a leader and the way to the middle of the circle: up to here, 30 degrees, it points at the circle,
/// whatever else is at its tip and whatever its words say.
const ASKEW: f64 = 0.5;
/// The same: from here on, 76 degrees, the line runs along the edge of the circle and does not point at it.
const ALONG: f64 = 0.97;
/// Points: so near to an edge a tip touches it.
const TOUCH: f64 = 0.3;

/// What has to say that a circle is meant, besides the tip at it. assign.rs asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// A Ø or R, or a number that fits: a slanted leader to a round also has notes, such as SEE NOTE 4.
    Sign,
    /// A number that fits this circle and no other one at the tip: the tip touches something else that can be meant.
    Number,
}

/// A circle at the tip of an arrow.
pub struct Touched {
    pub circle: usize,
    pub needs: Needs,
}

/// The circles that an arrow can mean: those at its tip, from whatever side it comes (#501). Where there is more than one, the
/// angle decides when the arrow aims at the middle of one that it touches.
pub fn circles_at(ground: &Ground, arrow: &Arrow, circles: &[Circle]) -> Vec<Touched> {
    let off = |i: usize| (distance(arrow.tip, circles[i].centre) - circles[i].radius).abs();
    let aimed = aimed_at(ground, arrow, circles);
    if let Some(circle) = aimed.filter(|i| off(*i) < TOUCH) {
        return vec![Touched {
            circle,
            needs: Needs::Nothing,
        }];
    }
    let slip = |c: &Circle| cross(arrow.way, unit(minus(arrow.tip, c.centre))).abs();
    // An arrow of an angle stands on its own round line.
    let own = round_of(ground, arrow);
    let touches = |i: &usize| {
        let c = &circles[*i];
        let is_own = own.is_some_and(|own| c.arcs.contains(&own));
        let most = if arrow.slash { ASKEW } else { ALONG };
        let points = slip(c) < most && !is_own && on_arc(ground, arrow.tip, c);
        c.radius >= 0.8 && off(*i) < TOUCH && points
    };
    let mut all: Vec<usize> = (0..circles.len()).filter(touches).collect();
    all.extend(aimed);
    // A round that is drawn twice, as a hole and the dashed edge of the same hole below it, is one: the full line stands for both.
    all.sort_by_key(|i| circles[*i].dash);
    let mut once: Vec<usize> = Vec::new();
    for i in all {
        if !once.iter().any(|o| is_same(&circles[*o], &circles[i])) {
            once.push(i);
        }
    }
    let mut all = once;
    // The middle of a bite is meant when the tip touches no round, and can be meant beside one that the arrow does not point at.
    let is_clear = matches!(all[..], [one] if Some(one) == aimed || slip(&circles[one]) < ASKEW);
    let bite = in_the_middle(ground, arrow, circles).filter(|i| !is_clear && !all.contains(i));
    if let Some(circle) = bite.filter(|_| all.is_empty()) {
        return vec![Touched {
            circle,
            needs: Needs::Nothing,
        }];
    }
    all.extend(bite);
    let needs = match all[..] {
        [one] if Some(one) == aimed || slip(&circles[one]) < ASKEW => Needs::Nothing,
        [_] if !is_at_edge(ground, arrow) => Needs::Sign,
        _ => Needs::Number,
    };
    let touched = |circle| Touched { circle, needs };
    all.into_iter().map(touched).collect()
}

/// Is there a straight edge at the tip, which the arrow can mean as well? Its own line and the legs of its head are none, and a
/// centre line is none.
fn is_at_edge(ground: &Ground, arrow: &Arrow) -> bool {
    let here = ground.lines_in(around(arrow.tip, TOUCH)).into_iter();
    here.into_iter().any(|(i, [a, b])| {
        let begins = distance(a, arrow.tip).min(distance(b, arrow.tip)) < TOUCH;
        let is_leg = begins && distance(a, b) < 1.3 * arrow.long;
        to_segment(arrow.tip, a, b) < TOUCH
            && cross(arrow.way, unit(minus(b, a))).abs() > 0.1
            && ground.lines[i].ink != Ink::Chain
            && !is_leg
    })
}

/// The circle that an arrow points at, straight to or from its middle.
fn aimed_at(ground: &Ground, arrow: &Arrow, circles: &[Circle]) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for (i, c) in circles.iter().enumerate() {
        let off = (distance(arrow.tip, c.centre) - c.radius).abs();
        if off > (0.02 * c.radius).max(0.8) || c.radius < 0.8 {
            continue;
        }
        let slip = cross(arrow.way, unit(minus(arrow.tip, c.centre))).abs();
        let score = off + 5.0 * slip;
        if slip < 0.12 && best.is_none_or(|b| score < b.0) && on_arc(ground, arrow.tip, c) {
            best = Some((score, i));
        }
    }
    best.map(|b| b.1)
}

/// A bite at a rim has its middle beside the part, where a middle mark stands, and a leader can end there: it means the only arc
/// about that place (#475). A person sets it by eye, and a short arc says little about its middle: up to a tenth of its radius off.
fn in_the_middle(ground: &Ground, arrow: &Arrow, circles: &[Circle]) -> Option<usize> {
    let about = |c: &&Circle| {
        !c.dash && c.radius >= 0.8 && distance(arrow.tip, c.centre) < (0.1 * c.radius).max(0.5)
    };
    let mut all = circles.iter().enumerate().filter(|(_, c)| about(c));
    let (first, c) = all.next()?;
    let is = all.next().is_none() && c.sweep < 4.0 && is_bite(ground, c, circles);
    is.then_some(first)
}

/// Whether an arc ends at a larger round on both sides, as a bite does at its rim. A round corner ends at straight edges.
fn is_bite(ground: &Ground, c: &Circle, circles: &[Circle]) -> bool {
    let ends = |i: &usize| {
        let a = &ground.arcs[*i];
        [a.from, a.from + a.sweep].map(|at| {
            let (sin, cos) = at.sin_cos();
            [a.centre[0] + a.radius * cos, a.centre[1] + a.radius * sin]
        })
    };
    let ends: Vec<Point> = c.arcs.iter().flat_map(ends).collect();
    circles.iter().any(|rim| {
        let on = |p: &&Point| (distance(**p, rim.centre) - rim.radius).abs() < 0.8;
        !rim.dash && rim.radius > c.radius && ends.iter().filter(on).count() >= 2
    })
}

/// The lines from an arrow to its words: the one behind it, and the one that goes on over its tip, as from the middle of a
/// round over the arrow to the number.
pub fn leaders_of(ground: &Ground, ends: &Near<usize>, arrow: &Arrow) -> Vec<Vec<Point>> {
    let behind = leader_of(ground, ends, arrow, false);
    let over = over_tip(ground, ends, arrow);
    behind.into_iter().chain(over).collect()
}

/// The line that goes on over the tip of an arrow.
pub fn over_tip(ground: &Ground, ends: &Near<usize>, arrow: &Arrow) -> Option<Vec<Point>> {
    let over = Arrow {
        way: back(arrow.way),
        long: 0.0,
        ..*arrow
    };
    leader_of(ground, ends, &over, true)
}

/// The cosine of the angle by which the line of a round may bend where it leaves the round: 30 degrees. An edge that begins at the
/// end of an arc runs along the arc there, and is far from this.
const BENT: f64 = 0.866;

/// The line inside a round aims at the middle of a level text, and the piece outside runs from the rim to the side of that text,
/// so they meet at the tip with a small bend (#583). Only when one line goes on there.
fn bent_at_rim(
    ground: &Ground,
    ends: &Near<usize>,
    tip: Point,
    way: Point,
) -> Option<(usize, Point)> {
    let here = ends.within(around(tip, 0.6)).into_iter();
    let mut on = here
        .map(|l| (l, far_end(ground.lines[l].ends, tip)))
        .filter(|(_, p)| distance(*p, tip) > 1.0 && dot(way, unit(minus(*p, tip))) > BENT);
    let only = on.next()?;
    on.next().is_none().then_some(only)
}

/// Points from the tip to the free end, at most five.
fn leader_of(ground: &Ground, ends: &Near<usize>, a: &Arrow, over: bool) -> Option<Vec<Point>> {
    let mut path = vec![a.tip];
    let way = back(a.way);
    let far = drawn(ground, a.tip, way, -0.5, 1500.0)
        .into_iter()
        .find(|[u, v]| *u < a.long + 1.5 && *v > a.long + 0.5);
    let mut gone = HashSet::new();
    match far {
        Some([_, v]) => path.push(along(a.tip, way, v)),
        None if over => {
            let (line, end) = bent_at_rim(ground, ends, a.tip, way)?;
            gone.insert(line);
            path.push(end);
        }
        None => {
            // An arrow that does not lie exactly on its line.
            let here = ends.within(around(a.tip, 1.0)).into_iter();
            let (line, end) = here
                .map(|l| (l, far_end(ground.lines[l].ends, a.tip)))
                .find(|(_, p)| {
                    distance(*p, a.tip) > 1.3 * a.long && dot(way, unit(minus(*p, a.tip))) > 0.94
                })?;
            gone.insert(line);
            path.push(end);
        }
    }
    for _ in 0..3 {
        let (last, before) = (path[path.len() - 1], path[path.len() - 2]);
        let way = unit(minus(last, before));
        let mut next = Vec::new();
        for l in ends.within(around(last, 0.6)) {
            if !gone.insert(l) {
                continue;
            }
            let p = far_end(ground.lines[l].ends, last);
            let on = unit(minus(p, last));
            if distance(p, last) > 1.0 && dot(way, on) > -0.8 && cross(way, on).abs() > 0.02 {
                next.push(p);
            }
        }
        let [one] = next[..] else { break };
        path.push(one);
    }
    Some(path)
}

/// Radians.
const SAME: f64 = 1e-3;

/// Three points on a circle that are on the page, the first one near `at`; those of an arc on the arc.
pub fn on_circle(ground: &Ground, c: &Circle, at: Point) -> Vec<Point> {
    let point = |a: f64| {
        [
            c.centre[0] + c.radius * a.cos(),
            c.centre[1] + c.radius * a.sin(),
        ]
    };
    let arcs = c.arcs.iter().map(|i| &ground.arcs[*i]);
    if c.sweep < 6.0
        // Of two that are as long, but for the rounding in the file, the first one.
        && let Some(longest) = arcs.reduce(|a, b| if b.sweep > a.sweep + SAME { b } else { a })
    {
        return [0.0, 0.5, 1.0]
            .map(|t| point(longest.from + t * longest.sweep))
            .to_vec();
    }
    let first = (at[1] - c.centre[1]).atan2(at[0] - c.centre[0]);
    let fine: Vec<Point> = (0..36)
        .map(|i| point(first + f64::from(i) * TAU / 36.0))
        .filter(|p| ground.is_on(*p))
        .collect();
    if fine.len() < 3 {
        return Vec::new();
    }
    [0, fine.len() / 3, 2 * fine.len() / 3]
        .map(|i| fine[i])
        .to_vec()
}
