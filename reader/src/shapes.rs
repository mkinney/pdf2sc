//! Lines and arcs from the paths of a page: a circle often comes as many short lines, or as curves.
//! Provenance: port of `web/page/content.js` (arcOf, flatsOf, cutAt, split, runs, filled) and of `circle` in
//! `web/page/geometry.js`, both of this repository.

pub use crate::flat_rounds::Flat;
use crate::flat_rounds::flat_round;
use crate::scan::CAPITAL_HIGH;
use crate::stairs;
use hayro_interpret::kurbo::{Affine, BezPath, PathEl};
use std::f64::consts::{PI, TAU};

pub type Point = [f64; 2];

/// Heights of a capital: what is not higher can be a letter, and a row of letters is not longer.
pub const LETTER: f64 = 1.35;
const ROW: f64 = 14.0;
/// Points: two views begin and end at one place.
const IN_LINE: f64 = 1.5;

/// The shorter and the longer side of a box.
pub fn sides(b: &[f64; 4]) -> [f64; 2] {
    let [w, h] = [b[2] - b[0], b[3] - b[1]];
    [w.min(h), w.max(h)]
}

/// Two boxes stand beside each other and begin and end at one place, as two views do.
pub fn line_up(a: &[f64; 4], b: &[f64; 4]) -> bool {
    let same = |k: usize| (a[k] - b[k]).abs() < IN_LINE && (a[k + 2] - b[k + 2]).abs() < IN_LINE;
    let beside = |k: usize| a[k + 2] < b[k] || b[k + 2] < a[k];
    (0..2).any(|k| same(k) && beside(1 - k))
}

/// As small as a letter, or as a row of letters.
pub fn is_letter(b: &[f64; 4]) -> bool {
    let [short, long] = sides(b);
    short <= LETTER * CAPITAL_HIGH && long <= ROW * CAPITAL_HIGH
}

#[derive(Clone, Debug)]
pub struct Arc {
    pub centre: Point,
    pub radius: f64,
    pub from: f64,
    pub sweep: f64,
    /// How far its farthest point is from this circle.
    pub off: f64,
    /// It is drawn a little flatter than round (flat_rounds.rs).
    pub flat: Option<Box<Flat>>,
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub lines: Vec<[Point; 2]>,
    pub arcs: Vec<Arc>,
}

/// A run of a path; `bent[i]`: the step from point i to i + 1 is a part of a curve.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub points: Vec<Point>,
    pub bent: Vec<bool>,
}

impl Run {
    /// About how many lines it counts for: a curve has eight steps.
    pub fn lines(&self) -> usize {
        let bent = self.bent.iter().filter(|b| **b).count();
        self.bent.len() - bent + bent.div_ceil(8)
    }
}

/// Not `hypot`: in WebAssembly that is worked out in many steps, and a sheet asks for millions of distances (#492).
pub fn distance(p: Point, q: Point) -> f64 {
    ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt()
}

pub(crate) fn circle(a: Point, b: Point, c: Point) -> Option<(Point, f64)> {
    let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
    let cross = 2.0 * (bx * cy - by * cx);
    let longest = distance(a, b).max(distance(b, c)).max(distance(a, c));
    if cross.abs() < 0.01 * longest * longest || cross == 0.0 {
        return None;
    }
    let (bb, cc) = (bx * bx + by * by, cx * cx + cy * cy);
    let (x, y) = ((cy * bb - by * cc) / cross, (bx * cc - cx * bb) / cross);
    Some(([a[0] + x, a[1] + y], x.hypot(y)))
}

/// The circle that fits a ring of places best, by least squares (Kasa). Each place of a coarse grid is a little off, and a circle
/// through three of them is farther off than all of them together (#201).
pub(crate) fn best_circle(ring: &[Point]) -> Option<(Point, f64)> {
    let n = ring.len() as f64;
    let mean = [0, 1].map(|k| ring.iter().map(|p| p[k]).sum::<f64>() / n);
    let (mut uu, mut vv, mut uv, mut uz, mut vz) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in ring {
        let (u, v) = (p[0] - mean[0], p[1] - mean[1]);
        let z = u * u + v * v;
        (uu, vv, uv) = (uu + u * u, vv + v * v, uv + u * v);
        (uz, vz) = (uz + u * z, vz + v * z);
    }
    let cross = 2.0 * (uu * vv - uv * uv);
    if cross <= 1e-9 {
        return None;
    }
    let (a, b) = ((uz * vv - vz * uv) / cross, (vz * uu - uz * uv) / cross);
    let radius = (a * a + b * b + (uu + vv) / n).sqrt();
    Some(([mean[0] + a, mean[1] + b], radius))
}

/// A ring of short strokes whose places are on a grid of up to 0.12: a closed one, or more than half of one, as around a thread.
fn ring_of(points: &[Point]) -> Option<Arc> {
    if !flats_of(points).is_empty() {
        return None;
    }
    let (centre, radius) = best_circle(&points[1..])?;
    let ring = arc_on(points, (centre, radius), 0.11_f64.min(0.03 * radius))?;
    // Less of a circle does not say well enough where its middle is.
    (ring.sweep > PI).then_some(ring)
}

fn arc_of(points: &[Point]) -> Option<Arc> {
    let (a, z) = (*points.first()?, *points.last()?);
    let middle = points[points.len() >> 1];
    let closed = distance(a, z) < 0.02 * distance(a, middle);
    let third = points.len() / 3;
    let (centre, radius) = if closed {
        circle(a, points[third], points[2 * third])?
    } else {
        circle(a, middle, z)?
    };
    if radius > 5000.0 {
        return None;
    }
    // A place with one digit after the point is up to 0.07 off, and so is the circle through three of them (#41).
    let off = 0.05_f64.max((0.02 * radius).min(0.15)).max(0.006 * radius);
    arc_on(points, (centre, radius), off)
}

/// The arc from the first to the last of these places, when each is so near to the circle and they go on in one direction.
pub(crate) fn arc_on(points: &[Point], (centre, radius): (Point, f64), off: f64) -> Option<Arc> {
    let (a, z) = (*points.first()?, *points.last()?);
    let farthest = points.iter().fold(0.0_f64, |most, p| {
        most.max((distance(*p, centre) - radius).abs())
    });
    if farthest > off {
        return None;
    }
    let mut sweep = 0.0;
    for pair in points.windows(2) {
        let u = [pair[0][0] - centre[0], pair[0][1] - centre[1]];
        let v = [pair[1][0] - centre[0], pair[1][1] - centre[1]];
        let step = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        if sweep != 0.0 && step * sweep < 0.0 {
            return None;
        }
        sweep += step;
    }
    if f64::abs(sweep) < 0.05 {
        return None;
    }
    let first = if sweep > 0.0 { a } else { z };
    Some(Arc {
        centre,
        radius,
        from: (first[1] - centre[1]).atan2(first[0] - centre[0]),
        sweep: f64::abs(sweep).min(TAU),
        off: farthest,
        flat: None,
    })
}

/// Which steps of a round of short strokes are much longer than the others: a flat (#45).
fn flats_of(points: &[Point]) -> Vec<usize> {
    let long: Vec<f64> = points.windows(2).map(|w| distance(w[0], w[1])).collect();
    let mut steps: Vec<f64> = long.iter().copied().filter(|l| *l > 0.0).collect();
    steps.sort_by(f64::total_cmp);
    let Some(middle) = steps.get(steps.len() >> 1) else {
        return Vec::new();
    };
    let most = 1.5 * middle + 0.2;
    (0..long.len()).filter(|i| long[*i] > most).collect()
}

fn cut_at(flats: &[usize], points: &[Point], out: &mut Found) {
    let mut from = 0;
    for i in flats.iter().copied().chain([points.len() - 1]) {
        let part = &points[from..=i];
        match (part.len() >= 5).then(|| arc_of(part)).flatten() {
            Some(arc) => out.arcs.push(arc),
            None => out.lines.extend(
                part.windows(2)
                    .filter(|w| distance(w[0], w[1]) > 0.01)
                    .map(|w| [w[0], w[1]]),
            ),
        }
        if i < points.len() - 1 {
            out.lines.push([points[i], points[i + 1]]);
        }
        from = i + 1;
    }
}

fn turn(points: &[Point], k: usize) -> f64 {
    let (a, b, c) = (points[k - 1], points[k], points[k + 1]);
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
    (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
}

/// Splits one run into straight lines and arcs. `stairs`: also those that are drawn as a staircase (`stairs.rs`).
pub fn split(run: &Run, stairs: bool, out: &mut Found) {
    let Run { points, bent } = run;
    if points.len() < 2 {
        return;
    }
    let last = points.len() - 1;
    // All of it first: with rounded places the short steps of one round do not turn evenly (#41).
    if points.len() >= 12
        && !bent.contains(&true)
        && let Some(all) = arc_of(points).or_else(|| ring_of(points))
    {
        let flats = flats_of(points);
        let Some(first) = flats.first() else {
            out.arcs.push(all);
            return;
        };
        // A closed one is turned so that it ends with a flat: then no piece of the round is cut at the first corner.
        let cut = first + 1;
        if distance(points[0], points[last]) <= 0.01 {
            let ring: Vec<Point> = points[cut..]
                .iter()
                .chain(&points[1..=cut])
                .copied()
                .collect();
            cut_at(&flats_of(&ring), &ring, out);
        } else {
            cut_at(&flats, points, out);
        }
        return;
    }
    if arc_of(points).is_none()
        && let Some(round) = flat_round(run)
    {
        out.arcs.push(round);
        return;
    }
    if stairs && stairs::split(run, out) {
        return;
    }
    let mut i = 0;
    while i < last {
        let mut j = i + 1;
        if bent[i] {
            while j < last && bent[j] {
                j += 1;
            }
        } else {
            // Short steps that all turn the same way by about the same angle.
            let mut way = 0.0;
            while j < last && !bent[j] {
                let t = turn(points, j);
                let (size, before) = (t.abs(), f64::abs(way));
                let other = t * way < 0.0 || size > 2.5 * before || size < 0.4 * before;
                if !(0.002..=0.6).contains(&size) || (way != 0.0 && other) {
                    break;
                }
                way = t;
                j += 1;
            }
        }
        let part = &points[i..=j];
        match (part.len() >= 5).then(|| arc_of(part)).flatten() {
            Some(arc) => out.arcs.push(arc),
            None if bent[i] || part.len() < 5 => cut_at(&[], part, out),
            None => cut_at(&flats_of(part), part, out),
        }
        i = j;
    }
}

/// A curve through these points of control becomes eight steps.
fn curve(now: &mut Run, more: &[Point]) {
    let mut control = vec![now.points.last().copied().unwrap_or([0.0, 0.0])];
    control.extend(more);
    for s in 1..=8 {
        let t = f64::from(s) / 8.0;
        let mut p = control.clone();
        while p.len() > 1 {
            p = p
                .windows(2)
                .map(|w| [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t))
                .collect();
        }
        now.points.push(p[0]);
        now.bent.push(true);
    }
}

/// The runs of a path as points on the page.
pub fn runs(path: &BezPath, transform: Affine) -> Vec<Run> {
    let mut out = Vec::new();
    let mut now = Run::default();
    let on = |p: hayro_interpret::kurbo::Point| {
        let q = transform * p;
        [q.x, q.y]
    };
    let start_at = |p: Point| Run {
        points: vec![p],
        bent: Vec::new(),
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                let before = std::mem::replace(&mut now, start_at(on(p)));
                if before.points.len() > 1 {
                    out.push(before);
                }
            }
            PathEl::LineTo(p) => {
                now.points.push(on(p));
                now.bent.push(false);
            }
            PathEl::QuadTo(a, b) => curve(&mut now, &[on(a), on(b)]),
            PathEl::CurveTo(a, b, c) => curve(&mut now, &[on(a), on(b), on(c)]),
            PathEl::ClosePath => {
                if now.points.len() > 1 {
                    let (start, end) = (now.points[0], now.points[now.points.len() - 1]);
                    // One line that is closed goes back over itself: it is that one line, not two (#301).
                    if distance(start, end) > 0.01 && now.points.len() > 2 {
                        now.points.push(start);
                        now.bent.push(false);
                    }
                    out.push(std::mem::replace(&mut now, start_at(start)));
                }
            }
        }
    }
    if now.points.len() > 1 {
        out.push(now);
    }
    out
}

/// A filled shape: a thin box is a line with a width, a shape of few corners is kept (an arrow head). Gives the box of one with more.
pub fn filled(
    run: &Run,
    lines: &mut Vec<([Point; 2], f64)>,
    fills: &mut Vec<Vec<Point>>,
) -> Option<[f64; 4]> {
    let mut corners: Vec<Point> = Vec::new();
    for (i, p) in run.points.iter().enumerate() {
        if i == 0 || distance(*p, run.points[i - 1]) > 0.02 {
            corners.push(*p);
        }
    }
    if corners.len() > 1 && distance(corners[0], corners[corners.len() - 1]) <= 0.02 {
        corners.pop();
    }
    if let [a, b, c, d] = corners[..] {
        let s = distance(a, b).max(distance(c, d));
        let t = distance(b, c).max(distance(d, a));
        if s.min(t) < 1.5 && s.max(t) > 6.0 * s.min(t) {
            let mid = |p: Point, q: Point| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            let line = if s > t {
                [mid(a, d), mid(b, c)]
            } else {
                [mid(a, b), mid(c, d)]
            };
            lines.push((line, s.min(t)));
            return None;
        }
    }
    if corners.len() > 60 {
        let ends = |k: usize| {
            let all = corners.iter().map(move |p| p[k]);
            let low = all.clone().fold(f64::MAX, f64::min);
            (low, all.fold(f64::MIN, f64::max))
        };
        let ((left, right), (top, bottom)) = (ends(0), ends(1));
        return Some([left, top, right, bottom]);
    }
    if corners.len() >= 3 {
        fills.push(corners);
    }
    None
}

/// The box of a shape that is no larger than a letter, 30 points.
pub fn small(run: &Run) -> Option<[f64; 4]> {
    let ends = |k: usize| {
        let all = run.points.iter().map(move |p| p[k]);
        (
            all.clone().fold(f64::INFINITY, f64::min),
            all.fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    (x1 - x0 <= 30.0 && y1 - y0 <= 30.0 && run.points.len() > 4).then_some([x0, y0, x1, y1])
}
