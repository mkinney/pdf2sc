//! Slanted lines and rounds that a file draws as a staircase (#89): its places lie on a coarse grid, as of 1/600 inch, and the
//! path goes from one to the next, level, upright or across, or in short strokes that are some steps of the grid long. Here such
//! a path becomes the straight lines and the rounds that it shows, each as long as all its places lie on it, to about one step
//! of the grid.
//! Provenance: port of `stairs.js`, now in `web/tests/old-reader`, of this repository.

use crate::shapes::{self, Arc, Found, Point, Run, best_circle, distance};
use std::f64::consts::TAU;

/// Points: a step across a grid of 1/300 inch.
const STEP: f64 = 0.35;
/// So many steps are a staircase.
const LEAST: usize = 12;
/// Points: a longer stroke is a side.
const LONG: f64 = 8.0;
/// Points: places on a finer grid are as good as exact.
const FINE: f64 = 0.08;
/// Points: the file rounds its numbers too.
const SLIP: f64 = 0.01;
/// Points, for level, upright and across.
const EXACT: f64 = 0.01;
/// Points: a smaller round is not told from a corner.
const SMALL: f64 = 1.5;
/// Strokes: a circle goes through any three places, so fewer are not told from corners.
const FEW: usize = 5;
/// Radians: strokes that turn by more, one with another, meet at corners, as in `shapes.rs`.
const CORNER: f64 = 0.6;

fn is_step(p: Point, q: Point) -> bool {
    let (a, b) = ((q[0] - p[0]).abs(), (q[1] - p[1]).abs());
    a.max(b) <= STEP && (a.min(b) < EXACT || (a - b).abs() < EXACT)
}

/// How far each stroke goes along x, and along y.
fn parts_of(points: &[Point]) -> impl Iterator<Item = f64> {
    points
        .windows(2)
        .flat_map(|w| [0, 1].map(|k| (w[1][k] - w[0][k]).abs()))
}

/// Is each of these, from the shortest to the longest, a whole number of steps? Each one says more exactly how wide a step is.
fn on_grid(parts: &[f64], mut grid: f64) -> Option<f64> {
    for v in parts {
        let n = (v / grid).round();
        if (v - n * grid).abs() > SLIP {
            return None;
        }
        grid = v / n;
    }
    Some(grid)
}

/// The grid that the places of short strokes lie on: along x and y each stroke is a whole number of its steps.
fn grid_of(points: &[Point]) -> Option<f64> {
    let mut parts: Vec<f64> = parts_of(points).filter(|v| *v > SLIP).collect();
    parts.sort_by(f64::total_cmp);
    let least = *parts.first()?;
    (1..)
        .map(|k| least / f64::from(k))
        .take_while(|grid| *grid >= FINE)
        .filter(|grid| *grid <= STEP)
        .find_map(|grid| on_grid(&parts, grid))
}

/// Where so many steps follow each other that are all like this, as the first and the last place.
fn rows(run: &Run, like: impl Fn(Point, Point) -> bool) -> Vec<(usize, usize)> {
    let (points, mut out, mut from) = (&run.points, Vec::new(), 0);
    for i in 0..points.len() {
        if i + 1 < points.len() && !run.bent[i] && like(points[i], points[i + 1]) {
            continue;
        }
        if i - from >= LEAST {
            out.push((from, i));
        }
        from = i + 1;
    }
    out
}

fn piece(run: &Run, from: usize, to: usize) -> Run {
    Run {
        points: run.points[from..=to].to_vec(),
        bent: run.bent[from..to].to_vec(),
    }
}

/// The rough parts of a run: short strokes on a grid that show a round, and staircases. Each: the first place, the last one, and
/// how wide a step of the grid is.
fn stairs_in(run: &Run) -> Vec<(usize, usize, f64)> {
    let mut out = Vec::new();
    for (from, to) in rows(run, |p, q| distance(p, q) <= LONG) {
        let some = piece(run, from, to);
        let stairs = rows(&some, is_step);
        if stairs.is_empty() {
            if let Some(grid) = grid_of(&some.points) {
                let mut found = Found::default();
                smooth(&some.points, grid, &mut found);
                if !found.arcs.is_empty() {
                    out.push((from, to, grid));
                }
            }
            continue;
        }
        out.extend(stairs.into_iter().map(|(a, b)| {
            let widest = parts_of(&some.points[a..=b]).fold(0.0, f64::max);
            (from + a, from + b, widest)
        }));
    }
    out
}

/// Splits a run that has rough parts: each of them by itself, and what is drawn before, between and behind them. `false`: it has
/// none, and nothing is done.
pub(crate) fn split(run: &Run, out: &mut Found) -> bool {
    let stairs = stairs_in(run);
    if stairs.is_empty() {
        return false;
    }
    let (last, mut at) = (run.points.len() - 1, 0);
    for (from, to, grid) in stairs.into_iter().chain([(last, last, 0.0)]) {
        if from > at {
            shapes::split(&piece(run, at, from), true, out);
        }
        if to > from {
            smooth(&run.points[from..=to], grid, out);
        }
        at = to;
    }
    true
}

/// How far a place is from the straight line through two others.
fn beside(p: Point, a: Point, z: Point) -> f64 {
    let long = distance(a, z);
    if long > 0.0 {
        ((z[0] - a[0]) * (p[1] - a[1]) - (z[1] - a[1]) * (p[0] - a[0])).abs() / long
    } else {
        distance(p, a)
    }
}

/// Do these places lie on the straight line from the first to the last one?
fn is_line(points: &[Point], off: f64) -> bool {
    let (a, z) = (points[0], points[points.len() - 1]);
    let long = distance(a, z);
    points.iter().all(|p| {
        beside(*p, a, z) <= off && distance(*p, a) <= long + off && distance(*p, z) <= long + off
    })
}

/// The round through these places. It never goes back by more than a step.
fn round_of(points: &[Point], off: f64) -> Option<Arc> {
    let (centre, radius) = best_circle(points)?;
    let farthest = points.iter().fold(0.0_f64, |most, p| {
        most.max((distance(*p, centre) - radius).abs())
    });
    if !(SMALL..5000.0).contains(&radius) || farthest > off {
        return None;
    }
    // A stroke that leaves its round by more than that is seen to be straight: the side of a polygon.
    let straight = |w: &[Point]| distance(w[0], w[1]).powi(2) > 8.0 * radius * off;
    if points.windows(2).any(straight) {
        return None;
    }
    let at = |p: Point| (p[1] - centre[1]).atan2(p[0] - centre[0]);
    let (mut turn, mut low, mut high, mut back) = (0.0_f64, 0.0_f64, 0.0_f64, [0.0_f64; 2]);
    for w in points.windows(2) {
        let (sin, cos) = (at(w[1]) - at(w[0])).sin_cos();
        turn += sin.atan2(cos);
        (low, high) = (low.min(turn), high.max(turn));
        back = [back[0].max(high - turn), back[1].max(turn - low)];
    }
    if back[usize::from(turn <= 0.0)] * radius > 2.0 * off {
        return None;
    }
    let first = if turn > 0.0 {
        points[0]
    } else {
        points[points.len() - 1]
    };
    Some(Arc {
        centre,
        radius,
        from: at(first),
        sweep: turn.abs().min(TAU),
        off: farthest,
        flat: None,
    })
}

/// Is this a round of enough strokes, or only a circle through a few corners?
fn is_round(arc: &Arc, points: &[Point]) -> bool {
    let long = |w: &&[Point]| distance(w[0], w[1]) > SLIP;
    let strokes = points.windows(2).filter(long).count();
    strokes >= FEW && arc.sweep <= CORNER * strokes as f64
}

/// The most places from the first one on for which this holds, at least two: always twice as many, then the halves between.
fn longest(points: &[Point], holds: impl Fn(&[Point]) -> bool) -> usize {
    let (mut good, mut bad) = (2, None);
    while good < points.len() && bad.is_none() {
        let next = points.len().min(good * 2);
        if holds(&points[..next]) {
            good = next;
        } else {
            bad = Some(next);
        }
    }
    while let Some(least) = bad.filter(|b| b - good > 1) {
        let next = (good + least) / 2;
        if holds(&points[..next]) {
            good = next;
        } else {
            bad = Some(next);
        }
    }
    good
}

/// The lines and rounds of one rough part. `grid`: how wide a step is.
fn smooth(points: &[Point], grid: f64, out: &mut Found) {
    let off = 1.1 * grid + 0.02;
    let mut pieces: Vec<(usize, usize, Option<Arc>)> = Vec::new();
    let mut from = 0;
    while from + 1 < points.len() {
        let rest = &points[from..];
        let line = longest(rest, |some| is_line(some, off));
        let most = longest(rest, |some| {
            is_line(some, off) || round_of(some, off).is_some()
        });
        // A line and the first steps of the round behind it also lie on a very large circle: then it is the line.
        let arc = ((line as f64) < 0.7 * most as f64)
            .then(|| round_of(&rest[..most], off))
            .flatten()
            .filter(|arc| is_round(arc, &rest[..most]));
        let to = from + if arc.is_some() { most } else { line } - 1;
        pieces.push((from, to, arc));
        from = to;
    }
    // A line runs a little into the round that it touches, and a round into its line: for a few steps the places lie on both.
    // The joint is taken in the middle of these.
    for i in 1..pieces.len() {
        let (before, next) = (&pieces[i - 1], &pieces[i]);
        if before.2.is_some() == next.2.is_some() {
            continue;
        }
        let (p, q) = (points[next.0], points[next.1]);
        let lies = |o: Point| match &next.2 {
            Some(arc) => (distance(o, arc.centre) - arc.radius).abs() <= off,
            None => distance(p, q) > 0.0 && beside(o, p, q) <= off,
        };
        let (start, at) = (before.0, before.1);
        let mut first = at;
        while first > start + 1 && lies(points[first - 1]) {
            first -= 1;
        }
        let joint = (first + at) / 2;
        pieces[i - 1].1 = joint;
        pieces[i].0 = joint;
    }
    for (from, to, arc) in pieces {
        if let Some(arc) = arc {
            out.arcs
                .push(round_of(&points[from..=to], off).unwrap_or(arc));
        } else if distance(points[from], points[to]) > 0.01 {
            out.lines.push([points[from], points[to]]);
        }
    }
}
