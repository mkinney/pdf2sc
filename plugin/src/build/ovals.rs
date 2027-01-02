//! Circles of a part that is seen aslant (#201): each of them is an ellipse then, and all that lie in planes of one direction are
//! equally flat and lie the same way. Two such ones tell a picture of a round part from a view, which has circles there. Of a pin or a
//! disk only the near end is whole, and of the far one the part that the body does not hide. One alone can be an oval of the part.
//! Provenance: original code; plane geometry, the middle form of an ellipse by least squares.

use super::fine_steps::coarse;
use super::heaps::Heap;
use super::page::{Arc, Line, P, bounds, circle, dist};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// Points: two ends of a curve's steps are one place.
const JOINT: f64 = 0.1;
/// Points: so far a step may end beside the ellipse, and this share of its length more.
const BESIDE: (f64, f64) = (0.15, 0.005);
/// A whole curve has at least so many steps: the reader makes eight of each piece.
const STEPS: usize = 12;
/// The next step of a curve is not so many times as long as the one before.
const LONGER: f64 = 3.0;
/// Radians: a turn this small can be the rounding of the file.
const STRAIGHT: f64 = 0.01;
/// No part of a curve is followed farther than so many steps.
const MOST_STEPS: usize = 64;
/// So many steps are looked at in one shape. A chain that does not close is begun again at each of its steps, so a long one, or a file
/// made for it, would take minutes. A shape with more is no picture, and stays a question.
const WORK: usize = 500_000;

/// Of an ellipse that is not whole so much is seen, in radians: a little less than a quarter.
const SEEN: f64 = 1.5;
/// So many steps it has at least. Four corners of a plate can lie on one round when they are stretched, by chance.
const FAR_STEPS: usize = 6;
/// Points: a smaller curve fits a circle and an ellipse alike.
const LEAST: f64 = 5.0;

/// Points: middles that are less far apart are one. On a page that is looked at larger (small_sides.rs) they are further apart.
fn apart(shape: &Heap) -> f64 {
    (shape.size() / 75.0).max(1.0)
}

/// How flat it is, 1 for a circle, and the angle of its long way.
type Oval = (f64, f64);

pub fn seen_aslant(shape: &Heap) -> bool {
    let Some((mut steps, found)) = ovals(shape) else {
        return false;
    };
    let all: Vec<Oval> = found.iter().map(|(_, oval)| *oval).collect();
    let alike = |a: &Oval, b: &Oval| {
        let turn = (a.1 - b.1).rem_euclid(PI);
        (a.0 - b.0).abs() < 0.08 && turn.min(PI - turn) < 0.1
    };
    (0..all.len()).any(|i| all[..i].iter().any(|b| alike(&all[i], b)))
        || found
            .iter()
            .any(|one| goes_on_behind(&mut steps, one, apart(shape)))
}

/// Whether a part of another ellipse that is as flat and lies the same way is there, around another middle: the far end of a pin. When
/// the plane is stretched until the whole one is a circle, that part is a round too. A round on paper is none then.
fn goes_on_behind(steps: &mut Steps, (middle, (flat, turn)): &(P, Oval), least: f64) -> bool {
    let (c, s) = (turn.cos(), turn.sin());
    let stretched = |p: P| {
        let (x, y) = (p[0] - middle[0], p[1] - middle[1]);
        [x * c + y * s, (y * c - x * s) / flat]
    };
    // The round on which all these places lie.
    let on_one = |all: &[P]| -> Option<(P, f64)> {
        let (first, last) = (*all.first()?, *all.last()?);
        let (at, r) = circle(&[first, all[all.len() / 2], last])?;
        let slack = BESIDE.0 + BESIDE.1 * r;
        let on = all.iter().all(|p| (dist(*p, at) - r).abs() < slack);
        on.then_some((at, r))
    };
    // How far around it they go too, and the longest step of it.
    let round = |all: &[P]| -> Option<(P, f64, f64, f64)> {
        let (at, r) = on_one(all)?;
        let around = |w: &[P]| 2.0 * (dist(w[0], w[1]) / (2.0 * r)).min(1.0).asin();
        let each = || all.windows(2).map(around);
        Some((at, r, each().sum(), each().fold(0.0, f64::max)))
    };
    for i in 0..steps.all.len() {
        let (a, mut at) = steps.all[i];
        let (mut way, mut paper, mut plane) =
            (vec![i], vec![a, at], vec![stretched(a), stretched(at)]);
        while plane.len() <= MOST_STEPS {
            let Some(near) = steps.near(at) else {
                return false;
            };
            // The place stays in `plane` when it lies on the round of the others.
            let on = |k: &usize| {
                let (a, b) = steps.all[*k];
                let far = if dist(a, at) < JOINT { b } else { a };
                if way.contains(k) {
                    return None;
                }
                plane.push(stretched(far));
                if on_one(&plane).is_none() {
                    plane.pop();
                    return None;
                }
                Some((*k, far))
            };
            let Some((k, far)) = near.iter().find_map(on) else {
                break;
            };
            way.push(k);
            paper.push(far);
            at = far;
        }
        let Some((other, r, seen, longest)) = round(&plane) else {
            continue;
        };
        // As fine as a whole one: straight edges between a few corners are no curve.
        let is_curve = way.len() >= FAR_STEPS && longest <= TAU / STEPS as f64;
        if is_curve
            && seen > SEEN
            && r * flat > LEAST
            && other[0].hypot(other[1]) > least
            && round(&paper).is_none()
        {
            return true;
        }
    }
    false
}

/// The steps of the curves and the lines of a shape, each once, and which of them have an end near a place.
#[derive(Default)]
struct Steps {
    all: Vec<Line>,
    cells: HashMap<[i64; 2], Vec<usize>>,
    /// How many steps were looked at.
    looked: usize,
}

impl Steps {
    fn cell(p: P) -> [i64; 2] {
        p.map(|v| (v / JOINT).floor() as i64)
    }

    /// The steps with an end in the cells around this place, the first ones first. None when it was too much work.
    fn near(&mut self, p: P) -> Option<Vec<usize>> {
        let [x, y] = Steps::cell(p);
        let around = |v: i64| [v.saturating_sub(1), v, v.saturating_add(1)];
        let cells = around(x).into_iter();
        let cells = cells.flat_map(|x| around(y).map(|y| [x, y]));
        let mut out: Vec<usize> = Vec::new();
        self.looked += 1;
        for all in cells.filter_map(|c| self.cells.get(&c)) {
            self.looked += all.len();
            if self.looked > WORK {
                return None;
            }
            out.extend(all);
        }
        out.sort_unstable();
        out.dedup();
        Some(out)
    }

    fn new(shape: &Heap) -> Option<Self> {
        let mut out = Steps::default();
        let arcs = shape.arcs.iter().filter(|c| !c.whole());
        let lines = shape.lines.iter().copied();
        for l in coarse(lines.chain(arcs.flat_map(Arc::pieces)), shape.size()) {
            let same = |k: &Line| {
                dist(k.0, l.0) < JOINT && dist(k.1, l.1) < JOINT
                    || dist(k.0, l.1) < JOINT && dist(k.1, l.0) < JOINT
            };
            if dist(l.0, l.1) <= 1e-6 || out.near(l.0)?.iter().any(|k| same(&out.all[*k])) {
                continue;
            }
            for p in [l.0, l.1] {
                let cell = out.cells.entry(Steps::cell(p)).or_default();
                cell.push(out.all.len());
            }
            out.all.push(l);
        }
        Some(out)
    }
}

/// The whole ellipses of a shape. Those with one middle count once: they can be the two edges of one oval ring. None when it is too
/// much work to look for them. With the steps, for a second look.
fn ovals(shape: &Heap) -> Option<(Steps, Vec<(P, Oval)>)> {
    let mut steps = Steps::new(shape)?;
    let mut used = vec![false; steps.all.len()];
    let mut found: Vec<(P, Oval)> = Vec::new();
    for i in 0..used.len() {
        if used[i] {
            continue;
        }
        let way = around(&mut steps, &mut used, i)?;
        if !way.is_empty()
            && let Some((middle, oval)) = ellipse(&way)
            && !found.iter().any(|(m, _)| dist(*m, middle) < apart(shape))
        {
            found.push((middle, oval));
        }
    }
    Some((steps, found))
}

/// From this step on, each time to the one that turns least and to the same side, until it is back: where each step begins, and they
/// are used then. Empty when it does not come back, has a straight edge in it or too few steps, and None when it was too much work.
fn around(steps: &mut Steps, used: &mut [bool], first: usize) -> Option<Vec<P>> {
    let (start, mut at) = steps.all[first];
    let mut way = [at[0] - start[0], at[1] - start[1]];
    let (mut taken, mut out, mut side) = (vec![first], vec![start], 0.0);
    let mut edges = false;
    used[first] = true;
    while dist(at, start) > JOINT {
        let near = steps.near(at)?;
        let on = |k: usize| {
            let (a, b) = steps.all[k];
            let far = match (dist(a, at) < JOINT, dist(b, at) < JOINT) {
                (true, false) => b,
                (false, true) => a,
                _ => return None,
            };
            let next = [far[0] - at[0], far[1] - at[1]];
            let cross = way[0] * next[1] - way[1] * next[0];
            let turn = cross.atan2(way[0] * next[0] + way[1] * next[1]);
            (turn.abs() < 1.2 && (turn * side >= 0.0 || turn.abs() < STRAIGHT))
                .then_some((k, far, next, turn))
        };
        let next = near.into_iter().filter(|k| !used[*k]).filter_map(on);
        // The edge of a pin leaves the curve of its end without a turn. It is much longer than a step.
        let step = way[0].hypot(way[1]);
        let next = next.map(|(k, far, on, turn)| {
            let edge = on[0].hypot(on[1]) > LONGER * step;
            (k, far, on, turn, edge)
        });
        let next = next.min_by(|a, b| a.4.cmp(&b.4).then(a.3.abs().total_cmp(&b.3.abs())));
        let Some(next) = next else {
            out.clear();
            break;
        };
        taken.push(next.0);
        used[next.0] = true;
        out.push(at);
        (at, way) = (next.1, next.2);
        edges |= next.4;
        if next.3.abs() > STRAIGHT {
            side = next.3;
        }
    }
    if out.len() < STEPS || edges {
        taken.into_iter().for_each(|k| used[k] = false);
        out.clear();
    }
    Some(out)
}

/// The middle of the ellipse on which all these points lie, and its form. None for a circle, and for what is no ellipse.
fn ellipse(points: &[P]) -> Option<(P, Oval)> {
    let [x0, y0, x1, y1] = bounds(points);
    let middle = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let size = (x1 - x0).max(y1 - y0) / 2.0;
    // a x² + b x y + c y² = 1 about the middle.
    let row = |p: &P| {
        let (x, y) = ((p[0] - middle[0]) / size, (p[1] - middle[1]) / size);
        [x * x, x * y, y * y]
    };
    let rows: Vec<[f64; 3]> = points.iter().map(row).collect();
    let mut m = [[0.0; 4]; 3];
    for r in &rows {
        for i in 0..3 {
            (0..3).for_each(|k| m[i][k] += r[i] * r[k]);
            m[i][3] += r[i];
        }
    }
    let [a, b, c] = solved(m)?;
    // The two ways square to each other in which the form has no mixed part.
    let (half, by) = ((a + c) / 2.0, ((a - c) / 2.0).hypot(b / 2.0));
    let (long, short) = (size / (half - by).sqrt(), size / (half + by).sqrt());
    if !long.is_finite() || !short.is_finite() {
        return None;
    }
    let slack = BESIDE.0 + BESIDE.1 * long;
    let on = |r: &[f64; 3]| {
        let far = (a * r[0] + b * r[1] + c * r[2]).max(0.0).sqrt() - 1.0;
        far.abs() * short < slack
    };
    let flat = short / long;
    let turn = 0.5 * b.atan2(a - c) + PI / 2.0;
    // A circle on paper, or nearly one, or no more than a slit: nothing to tell.
    ((0.1..0.95).contains(&flat) && rows.iter().all(on)).then_some((middle, (flat, turn)))
}

/// Three equations with three unknowns.
fn solved(mut m: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    for i in 0..3 {
        let best = (i..3).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, best);
        if m[i][i].abs() < 1e-9 {
            return None;
        }
        let from = m[i];
        for (_, row) in m.iter_mut().enumerate().filter(|(k, _)| *k != i) {
            let by = row[i] / from[i];
            (0..4).for_each(|k| row[k] -= by * from[k]);
        }
    }
    Some([m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(c: P, long: f64, short: f64, turn: f64) -> Vec<P> {
        let at = |i: i32| {
            let t = f64::from(i) * PI / 16.0;
            let (x, y) = (long * t.cos(), short * t.sin());
            [
                c[0] + x * turn.cos() - y * turn.sin(),
                c[1] + x * turn.sin() + y * turn.cos(),
            ]
        };
        (0..32).map(at).collect()
    }

    #[test]
    fn an_ellipse_is_known_by_its_form_and_its_way() {
        for turn in [0.0, 0.4, 1.5, 2.6] {
            let (middle, (flat, way)) = ellipse(&steps([50.0, 60.0], 20.0, 12.0, turn)).unwrap();
            assert!(dist(middle, [50.0, 60.0]) < 0.5);
            assert!((flat - 0.6).abs() < 0.02, "{flat}");
            let off = (way - turn).rem_euclid(PI);
            assert!(off.min(PI - off) < 0.03, "{turn}: {way}");
        }
    }

    /// Quarter arcs, each 1 point wider than the one before, and two whole ellipses of one form.
    fn spiral(quarters: usize) -> Heap {
        let (mut c, mut arcs) = ([0.0, 0.0], Vec::new());
        for id in 0..quarters {
            let (from, radius) = (id as f64 * PI / 2.0, 10.0 + id as f64);
            arcs.push(Arc {
                centre: c,
                radius,
                from,
                sweep: PI / 2.0,
                id,
                other: None,
            });
            let end = from + PI / 2.0;
            c = [c[0] - end.cos(), c[1] - end.sin()];
        }
        let mut lines = Vec::new();
        for x in [2000.0, 2100.0] {
            let p = steps([x, 0.0], 20.0, 12.0, 0.4);
            lines.extend((0..32).map(|i| (p[i], p[(i + 1) % 32])));
        }
        Heap {
            bounds: [-1000.0, -1000.0, 3000.0, 1000.0],
            lines,
            arcs,
        }
    }

    /// Without a limit the long one takes some hours.
    #[test]
    fn a_long_spiral_ends_soon() {
        assert!(seen_aslant(&spiral(20)));
        assert!(ovals(&spiral(375)).is_none() && !seen_aslant(&spiral(375)));
    }

    #[test]
    fn many_lines_from_one_place_end_soon() {
        let mut fan = spiral(0);
        assert!(seen_aslant(&fan));
        let to = |i: u32| (f64::from(i) * 0.004).sin_cos();
        let far = (0..1500).map(|i| ([0.0, 0.0], [900.0 * to(i).0, 900.0 * to(i).1]));
        fan.lines.extend(far);
        assert!(ovals(&fan).is_none());
    }

    #[test]
    fn a_circle_and_a_slot_are_none() {
        assert!(ellipse(&steps([50.0, 60.0], 20.0, 20.0, 0.0)).is_none());
        // Two half circles of 8 with 24 between their middles.
        let slot = steps([0.0, 0.0], 8.0, 8.0, 0.0);
        let slot: Vec<P> = slot
            .iter()
            .map(|p| [p[0] + 12.0 * p[0].signum(), p[1]])
            .collect();
        assert!(ellipse(&slot).is_none());
    }
}
