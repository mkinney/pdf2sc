//! The places of a sketch under its rules (#359): which rules say something new, and where the places lie when all of them hold.
//! SolidCraft solves the sketch by itself; this decides before, so that it never gets a rule too many.
//! Provenance: original code; schoolbook linear algebra (rows made square to each other one by one, and Newton's steps).

use crate::build::page::{P, dist};
use std::cell::Cell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

/// A row that lies in the others but for so little says nothing new.
const NEW: f64 = 1e-3;
/// mm or radians: a rule holds.
const HOLDS: f64 = 1e-9;
/// mm: the step to measure how a rule changes with a place.
const STEP: f64 = 1e-4;
const ROUNDS: usize = 40;

/// By the numbers of its places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Line(usize, usize),
    Circle(usize),
    /// Its middle and its ends, counter-clockwise.
    Arc(usize, usize, usize),
}

/// By the numbers of places and curves. The first number of `Level`, `Hold` and `Along` is the axis, 0 for x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// Two places have the same x, or the same y.
    Level(usize, usize, usize),
    /// A place lies on a curve.
    On(usize, usize),
    /// Two curves touch at the place where both end.
    Touch(usize, usize, usize),
    /// Two rounds are equally wide.
    Equal(usize, usize),
    Parallel(usize, usize),
    /// Both ends of an arc are equally far from its middle.
    Closed(usize),
    /// A place stays where it is along one axis.
    Hold(usize, usize),
    /// From the first place to the second one along an axis.
    Along(usize, usize, usize),
    Far(usize, usize),
    /// From a place to a line.
    Apart(usize, usize),
    /// The radius of a round, or its diameter.
    Wide(usize, bool),
    /// From the first line counter-clockwise to the second one; or, turned, to the way back along it.
    Turn(usize, usize, bool),
}

#[derive(Clone, Default, Debug)]
pub struct Shape {
    pub spots: Vec<P>,
    pub curves: Vec<Curve>,
    /// One for each curve; only that of a circle counts.
    pub radii: Vec<f64>,
}

impl Shape {
    /// Where a line begins, and its way with the length 1.
    pub fn way(&self, line: usize) -> Option<(P, P)> {
        let Some(&Curve::Line(a, b)) = self.curves.get(line) else {
            return None;
        };
        let (a, b) = (self.spots[a], self.spots[b]);
        let long = dist(a, b);
        (long > 0.0).then(|| (a, [(b[0] - a[0]) / long, (b[1] - a[1]) / long]))
    }

    /// The middle and the radius of a round.
    pub fn round(&self, curve: usize) -> Option<(usize, f64)> {
        match *self.curves.get(curve)? {
            Curve::Line(..) => None,
            Curve::Circle(c) => Some((c, self.radii[curve])),
            Curve::Arc(c, a, _) => Some((c, dist(self.spots[c], self.spots[a]))),
        }
    }

    /// How far a place is from a line, with its side.
    pub fn off(&self, p: P, line: usize) -> Option<f64> {
        let (a, w) = self.way(line)?;
        Some(w[0] * (p[1] - a[1]) - w[1] * (p[0] - a[0]))
    }

    /// The way of a line, or that of a round at this place.
    pub fn along(&self, curve: usize, at: usize) -> Option<P> {
        let Some((middle, r)) = self.round(curve) else {
            return Some(self.way(curve)?.1);
        };
        let (m, p) = (self.spots[middle], self.spots[at]);
        (r > 0.0).then(|| [(m[1] - p[1]) / r, (p[0] - m[0]) / r])
    }

    /// What the rule measures. Those without a number come to 0.
    pub fn measure(&self, rule: Rule) -> Option<f64> {
        let s = &self.spots;
        let cross = |(v, w): (P, P)| v[0] * w[1] - v[1] * w[0];
        Some(match rule {
            Rule::Level(k, p, q) | Rule::Along(k, p, q) => s[q][k] - s[p][k],
            Rule::Hold(k, p) => s[p][k],
            Rule::Far(p, q) => dist(s[p], s[q]),
            Rule::Apart(p, l) => self.off(s[p], l)?,
            Rule::On(p, c) => match self.round(c) {
                Some((m, r)) => dist(s[p], s[m]) - r,
                None => self.off(s[p], c)?,
            },
            Rule::Closed(c) => match *self.curves.get(c)? {
                Curve::Arc(m, a, b) => dist(s[m], s[a]) - dist(s[m], s[b]),
                _ => return None,
            },
            Rule::Wide(c, double) => self.round(c)?.1 * if double { 2.0 } else { 1.0 },
            Rule::Equal(c, d) => self.round(c)?.1 - self.round(d)?.1,
            Rule::Parallel(l, m) => cross((self.way(l)?.1, self.way(m)?.1)),
            Rule::Touch(a, b, at) => cross((self.along(a, at)?, self.along(b, at)?)),
            Rule::Turn(l, m, back) => {
                let (v, w) = (self.way(l)?.1, self.way(m)?.1);
                let turn = cross((v, w)).atan2(v[0] * w[0] + v[1] * w[1]);
                (turn - if back { PI } else { 0.0 }).rem_euclid(TAU)
            }
        })
    }

    /// The numbers that a rule depends on: x and y of each place, and behind them the radii.
    fn parts(&self, rule: Rule) -> Vec<usize> {
        let of = |c: usize| match self.curves[c] {
            Curve::Line(a, b) => vec![a, b],
            Curve::Circle(m) => vec![m],
            Curve::Arc(m, a, b) => vec![m, a, b],
        };
        let (mut spots, rounds) = match rule {
            Rule::Hold(_, p) => (vec![p], vec![]),
            Rule::Level(_, p, q) | Rule::Along(_, p, q) | Rule::Far(p, q) => (vec![p, q], vec![]),
            Rule::On(p, c) | Rule::Apart(p, c) => ([vec![p], of(c)].concat(), vec![c]),
            Rule::Touch(a, b, at) => ([vec![at], of(a), of(b)].concat(), vec![a, b]),
            Rule::Equal(a, b) | Rule::Parallel(a, b) | Rule::Turn(a, b, _) => {
                ([of(a), of(b)].concat(), vec![a, b])
            }
            Rule::Closed(c) | Rule::Wide(c, _) => (of(c), vec![c]),
        };
        spots.sort_unstable();
        spots.dedup();
        let is_circle = |c: &usize| matches!(self.curves[*c], Curve::Circle(_));
        let radii = rounds.into_iter().filter(is_circle);
        let radii: Vec<usize> = radii.map(|c| 2 * self.spots.len() + c).collect();
        let xy = spots.into_iter().flat_map(|p| [2 * p, 2 * p + 1]);
        xy.chain(radii).collect()
    }

    fn many(&self) -> usize {
        2 * self.spots.len() + self.curves.len()
    }

    fn number(&mut self, i: usize) -> &mut f64 {
        let n = 2 * self.spots.len();
        if i < n {
            &mut self.spots[i / 2][i % 2]
        } else {
            &mut self.radii[i - n]
        }
    }
}

/// How far a measure is from what it has to be. A whole turn more is the same angle.
pub fn miss(rule: Rule, is: f64, wanted: f64) -> f64 {
    match rule {
        Rule::Turn(..) => (is - wanted + PI).rem_euclid(TAU) - PI,
        _ => is - wanted,
    }
}

/// A row that was made square to those before it: how much of each of them it had, and how long it was itself.
#[derive(Clone)]
struct Row {
    clean: Vec<f64>,
    had: Vec<f64>,
    long: f64,
    left: f64,
}

fn length(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// How many numbers were worked through, by a system and all its copies, and how many it may be. It counts and does not look at a
/// clock, so that a drawing gives the same sketch on each computer.
pub struct Work {
    done: Cell<u64>,
    most: u64,
}

impl Work {
    pub fn new(most: u64) -> Rc<Self> {
        let done = Cell::new(0);
        Rc::new(Work { done, most })
    }

    pub fn done(&self) -> u64 {
        self.done.get()
    }

    /// Then no rule is taken any more, and nothing settles.
    pub fn is_over(&self) -> bool {
        self.done.get() > self.most
    }

    fn add(&self, rows: usize, long: usize) {
        let more = (rows as u64 + 1).saturating_mul(long as u64);
        self.done.set(self.done.get().saturating_add(more));
    }
}

/// The shape with the rules that hold in it, each of which says something new.
#[derive(Clone)]
pub struct System {
    pub shape: Shape,
    pub rules: Vec<(Rule, f64)>,
    rows: Vec<Row>,
    work: Rc<Work>,
}

impl System {
    /// Without a limit: for a few rules.
    pub fn new(shape: Shape) -> Self {
        System::within(shape, Work::new(u64::MAX))
    }

    pub fn within(shape: Shape, work: Rc<Work>) -> Self {
        System {
            shape,
            rules: Vec::new(),
            rows: Vec::new(),
            work,
        }
    }

    /// To try a rule in it. None when the work is over.
    pub fn copy(&self) -> Option<Self> {
        self.work.add(self.rows.len(), self.shape.many());
        (!self.work.is_over()).then(|| self.clone())
    }

    /// The row of this rule beside those that are there. None when it says nothing new.
    fn row(&self, rule: Rule) -> Option<Row> {
        self.work.add(self.rows.len(), self.shape.many());
        if self.work.is_over() {
            return None;
        }
        let mut clean = vec![0.0; self.shape.many()];
        let mut at = self.shape.clone();
        let is = at.measure(rule)?;
        for i in self.shape.parts(rule) {
            let was = *at.number(i);
            let mut side = |by: f64| {
                *at.number(i) = was + by;
                Some(miss(rule, at.measure(rule)?, is))
            };
            let (more, less) = (side(STEP)?, side(-STEP)?);
            *at.number(i) = was;
            clean[i] = (more - less) / (2.0 * STEP);
        }
        let long = length(&clean);
        if !long.is_finite() || long < NEW {
            return None;
        }
        clean.iter_mut().for_each(|x| *x /= long);
        let mut had = vec![0.0; self.rows.len()];
        // Twice, because the first time leaves the rounding of large shares.
        for _ in 0..2 {
            for (had, row) in had.iter_mut().zip(&self.rows) {
                let share: f64 = row.clean.iter().zip(&clean).map(|(a, b)| a * b).sum();
                *had += share;
                for (x, y) in clean.iter_mut().zip(&row.clean) {
                    *x -= share * y;
                }
            }
        }
        let left = length(&clean);
        if left < NEW {
            return None;
        }
        clean.iter_mut().for_each(|x| *x /= left);
        Some(Row {
            clean,
            had,
            long,
            left,
        })
    }

    /// Whether it says something that the others do not.
    pub fn is_new(&self, rule: Rule) -> bool {
        self.row(rule).is_some()
    }

    /// False when the others say it already, so that it was not taken, or when the work is over.
    pub fn add(&mut self, rule: Rule, wanted: f64) -> bool {
        let Some(row) = self.row(rule) else {
            return false;
        };
        self.rows.push(row);
        self.rules.push((rule, wanted));
        true
    }

    /// Moves the places until all rules hold, each as little as it can. False when they do not come together; then the system is
    /// of no more use.
    pub fn settle(&mut self) -> bool {
        for round in 0..ROUNDS {
            // The rows are those of the places as they are now. Only when these were moved they are made again.
            if round > 0 {
                self.rows.clear();
                for (rule, wanted) in std::mem::take(&mut self.rules) {
                    // Two rules that came to say the same.
                    if !self.add(rule, wanted) {
                        return false;
                    }
                }
            }
            let is = |(rule, wanted): &(Rule, f64)| {
                Some(miss(*rule, self.shape.measure(*rule)?, *wanted))
            };
            let Some(off) = self.rules.iter().map(is).collect::<Option<Vec<f64>>>() else {
                return false;
            };
            if self.work.is_over() {
                return false;
            }
            if off.iter().all(|o| o.abs() < HOLDS) {
                return true;
            }
            let mut by: Vec<f64> = Vec::new();
            for (row, off) in self.rows.iter().zip(&off) {
                let had: f64 = row.had.iter().zip(&by).map(|(a, b)| a * b).sum();
                by.push((-off / row.long - had) / row.left);
            }
            for i in 0..self.shape.many() {
                let steps = self.rows.iter().zip(&by).map(|(r, by)| r.clean[i] * by);
                let step: f64 = steps.sum();
                *self.shape.number(i) += step;
            }
        }
        false
    }

    /// One more place, which nothing holds yet.
    pub fn spot(&mut self, at: P) -> usize {
        let behind = 2 * self.shape.spots.len();
        for row in &mut self.rows {
            row.clean.splice(behind..behind, [0.0, 0.0]);
        }
        self.shape.spots.push(at);
        self.shape.spots.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A triangle with a level side from the origin.
    fn triangle() -> System {
        let shape = Shape {
            spots: vec![[0.0, 0.0], [4.1, 0.0], [4.0, 2.9]],
            curves: vec![Curve::Line(0, 1), Curve::Line(1, 2), Curve::Line(2, 0)],
            radii: vec![0.0; 3],
        };
        let mut out = System::new(shape);
        for rule in [Rule::Hold(0, 0), Rule::Hold(1, 0), Rule::Level(1, 0, 1)] {
            assert!(out.add(rule, 0.0));
        }
        out
    }

    #[test]
    fn three_sides_hold_a_triangle_and_the_right_angle_says_nothing_new() {
        let mut t = triangle();
        assert!(t.add(Rule::Far(0, 1), 4.0));
        assert!(t.add(Rule::Far(1, 2), 3.0));
        assert!(t.is_new(Rule::Hold(0, 2)));
        assert!(t.add(Rule::Far(2, 0), 5.0));
        assert!(t.settle());
        assert!(dist(t.shape.spots[2], [4.0, 3.0]) < 1e-9);
        assert!(!t.is_new(Rule::Level(0, 1, 2)));
        assert!(!t.is_new(Rule::Hold(0, 2)) && !t.is_new(Rule::Hold(1, 2)));
        let angle = t.shape.measure(Rule::Turn(0, 1, true)).unwrap_or_default();
        assert!((angle.to_degrees() - 270.0).abs() < 1e-9, "{angle}");
    }

    #[test]
    fn sides_that_make_no_triangle_do_not_come_together() {
        let mut t = triangle();
        for (p, q, long) in [(0, 1, 9.0), (1, 2, 3.0), (2, 0, 5.0)] {
            assert!(t.add(Rule::Far(p, q), long));
        }
        assert!(!t.settle());
    }
}
