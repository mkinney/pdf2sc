//! Which places of a sketch a size of the drawing measures (#359): the marks of a size stand on its lines, so a length ends where
//! corners lie, a round has its marks on it, and the arms of an angle run along edges. All in mm, y up.
//! Provenance: original code; school geometry. How marks lie on a drawing: docs/format.md.

use super::solve::{Curve, Rule, System};
use crate::build::page::{P, circle, dist};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_2, TAU};

/// The sine between two ways that are one.
const SAME_WAY: f64 = 0.02;
/// Of the places at one end of a slanted size only so many, the nearest, are compared with those at the other end.
const NEAREST: usize = 100;

/// A size of the drawing. A length in mm, an angle in radians.
#[derive(Clone, Debug)]
pub struct Size {
    pub size: usize,
    pub kind: Kind,
    pub value: f64,
    pub count: usize,
    pub marks: Vec<P>,
}

/// What a size measures.
#[derive(Clone, Debug)]
pub struct Tie {
    pub rule: Rule,
    /// What the size says beside its number.
    pub with: Vec<Rule>,
    /// Where the places lie that a round got for it.
    pub own: Vec<Rule>,
    /// Where its text stands, as SolidCraft keeps it: from the middle of what it measures, along it and across; at a round and
    /// at an angle from the middle or the corner.
    pub text: P,
}

/// Where a length ends.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Spot(usize),
    /// The outermost place of a round, on this side of its middle.
    Side(usize, f64),
}

pub struct Finder<'a> {
    pub system: &'a mut System,
    /// How many of the first places belong to the outline. Those of hidden lines come behind them.
    pub outline: usize,
    /// mm: how far a mark can be from its place.
    pub off: f64,
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn angle(a: P) -> f64 {
    a[1].atan2(a[0])
}

/// A place from the middle of two others, along a way and across.
fn from_middle(at: P, a: P, b: P, way: P) -> P {
    let m = sub(at, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    [dot(m, way), cross(way, m)]
}

fn least<T>(all: impl Iterator<Item = (f64, T)>) -> Option<T> {
    all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|a| a.1)
}

impl Finder<'_> {
    /// Hidden lines count only when no edge is there.
    fn hidden_by(&self, spot: usize) -> f64 {
        if spot < self.outline { 0.0 } else { 1e6 }
    }

    fn rounds(&self) -> Vec<(usize, P, f64)> {
        let shape = &self.system.shape;
        let one = |c| {
            let (middle, r) = shape.round(c)?;
            Some((c, shape.spots[middle], r))
        };
        (0..shape.curves.len()).filter_map(one).collect()
    }

    /// Whether a round has a place in this direction.
    fn reaches(&self, round: usize, to: f64) -> bool {
        let s = &self.system.shape.spots;
        match self.system.shape.curves[round] {
            Curve::Arc(m, a, b) => {
                let [from, end] = [a, b].map(|p| angle(sub(s[p], s[m])));
                (to - from).rem_euclid(TAU) < (end - from).rem_euclid(TAU)
            }
            _ => true,
        }
    }

    /// What lies at this height of an axis: of several places the one next to the mark.
    fn end(&self, k: usize, mark: P) -> Option<End> {
        let across = |p: P| (p[1 - k] - mark[1 - k]).abs();
        let spots = self.system.shape.spots.iter().enumerate();
        let there = spots.filter(|(_, p)| (p[k] - mark[k]).abs() < self.off);
        let spot = least(there.map(|(i, p)| (across(*p) + self.hidden_by(i), End::Spot(i))));
        spot.or_else(|| {
            let sides = self.rounds().into_iter().flat_map(|(c, m, r)| {
                [-1.0, 1.0].map(|side| {
                    let turn = FRAC_PI_2 * k as f64 + if side < 0.0 { TAU / 2.0 } else { 0.0 };
                    let there = (m[k] + side * r - mark[k]).abs() < self.off;
                    (there && self.reaches(c, turn)).then_some((across(m), End::Side(c, side)))
                })
            });
            least(sides.flatten())
        })
    }

    /// The outermost place of a round gets a point of its own, which stays there when the round changes.
    fn spot(&mut self, k: usize, end: End, own: &mut Vec<Rule>) -> Option<usize> {
        let (round, side) = match end {
            End::Spot(i) => return Some(i),
            End::Side(round, side) => (round, side),
        };
        let (middle, r) = self.system.shape.round(round)?;
        let mut at = self.system.shape.spots[middle];
        at[k] += side * r;
        let new = self.system.spot(at);
        for rule in [Rule::Level(1 - k, middle, new), Rule::On(new, round)] {
            self.system.add(rule, 0.0);
            own.push(rule);
        }
        Some(new)
    }

    fn along(&mut self, k: usize, [p, q]: [P; 2]) -> Option<Tie> {
        let (low, high) = if p[k] < q[k] { (p, q) } else { (q, p) };
        let ends = [self.end(k, low)?, self.end(k, high)?];
        if ends[0] == ends[1] {
            return None;
        }
        let mut own = Vec::new();
        let a = self.spot(k, ends[0], &mut own)?;
        let b = self.spot(k, ends[1], &mut own)?;
        let s = &self.system.shape.spots;
        if s[b][k] - s[a][k] <= self.off {
            return None;
        }
        let way = if k == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
        let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        Some(Tie {
            rule: Rule::Along(k, a, b),
            with: Vec::new(),
            own,
            text: from_middle(middle, s[a], s[b], way),
        })
    }

    /// Along a slope: from corner to corner, or square to an edge.
    fn slanted(&self, [p, q]: [P; 2]) -> Option<Tie> {
        let long = dist(p, q);
        let way = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
        let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        let shape = &self.system.shape;
        let far = |(i, s): &(usize, P)| cross(way, sub(*s, p)).abs() + self.hidden_by(*i);
        let level = |mark: P| -> Vec<(usize, P)> {
            let all = shape.spots.iter().copied().enumerate();
            let there = all.filter(|(_, s)| dot(sub(*s, mark), way).abs() < self.off);
            let mut there: Vec<(usize, P)> = there.collect();
            there.sort_by(|a, b| far(a).total_cmp(&far(b)));
            there.truncate(NEAREST);
            there
        };
        let (from, to) = (level(p), level(q));
        let pairs = from.iter().flat_map(|a| to.iter().map(move |b| (*a, *b)));
        let corners = pairs.filter(|(a, b)| cross(way, sub(b.1, a.1)).abs() < self.off);
        if let Some((a, b)) = least(corners.map(|(a, b)| (far(&a).max(far(&b)), (a, b)))) {
            let its = sub(b.1, a.1);
            let its = [its[0] / dist(a.1, b.1), its[1] / dist(a.1, b.1)];
            return Some(Tie {
                rule: Rule::Far(a.0, b.0),
                with: Vec::new(),
                own: Vec::new(),
                text: from_middle(middle, a.1, b.1, its),
            });
        }
        // An edge square to the size at one of its ends, and a place at the other one.
        let edges = |mark: P| -> Vec<usize> {
            let square = |l: &usize| {
                let its = shape.way(*l).map(|w| dot(w.1, way).abs() < SAME_WAY);
                let off = shape.off(mark, *l).map(|off| off.abs() < self.off);
                its == Some(true) && off == Some(true)
            };
            (0..shape.curves.len()).filter(square).collect()
        };
        let one = |(line, others, mark): (usize, &[(usize, P)], P)| {
            let (i, s) = least(others.iter().map(|o| (far(o), *o)))?;
            let off = shape.off(s, line)?;
            let normal = {
                let w = shape.way(line)?.1;
                [-w[1] * off.signum(), w[0] * off.signum()]
            };
            let foot = [s[0] - normal[0] * off.abs(), s[1] - normal[1] * off.abs()];
            let ends_there = |l: &usize| match shape.curves[*l] {
                Curve::Line(a, b) => a == i || b == i,
                _ => false,
            };
            let beside = edges(mark).into_iter().find(ends_there);
            Some(Tie {
                rule: Rule::Apart(i, line),
                with: beside
                    .map(|l| Rule::Parallel(line, l))
                    .into_iter()
                    .collect(),
                own: Vec::new(),
                text: from_middle(middle, foot, s, normal),
            })
        };
        let first = edges(p).into_iter().map(|l| (l, to.as_slice(), q));
        let second = edges(q).into_iter().map(|l| (l, from.as_slice(), p));
        first.chain(second).find_map(one)
    }

    fn round(&mut self, s: &Size) -> Option<Tie> {
        let (m, r) = circle(&s.marks)?;
        let all = self.rounds();
        let first = s.marks[0];
        let on = |(_, c, r): &&(usize, P, f64)| {
            let near = |p: &P| (dist(*p, *c) - r).abs() < self.off;
            s.marks.iter().all(near)
        };
        // A size beside a view stands in line with its round.
        let beside = |(_, c, its): &&(usize, P, f64)| {
            (its - r).abs() < self.off && (0..2).any(|k| (c[k] - m[k]).abs() < self.off)
        };
        let next = |(c, at, r): &(usize, P, f64)| (dist(*at, m), (*c, *at, *r));
        let its = least(all.iter().filter(on).map(next));
        let its = its.or_else(|| least(all.iter().filter(beside).map(next)));
        let double = s.kind == Kind::Diameter;
        let Some((c, at, r)) = its else {
            return if double {
                self.seen_from_its_side(m, r)
            } else {
                None
            };
        };
        let same = |o: &&(usize, P, f64)| (o.2 - r).abs() < self.off;
        let same: Vec<usize> = all.iter().filter(same).map(|o| o.0).collect();
        // `4X`, and there are so many.
        let others = same.iter().filter(|o| **o != c && same.len() == s.count);
        let out = sub(first, at);
        let by = 1.6 * r / dist(first, at).max(1e-9);
        Some(Tie {
            rule: Rule::Wide(c, double),
            with: others.map(|o| Rule::Equal(c, *o)).collect(),
            own: Vec::new(),
            text: [out[0] * by, out[1] * by],
        })
    }

    /// The diameter of a turned part in the view from its side is a length across.
    fn seen_from_its_side(&mut self, m: P, r: f64) -> Option<Tie> {
        let ends = |k: usize| {
            let mut both = [m, m];
            both[0][k] -= r;
            both[1][k] += r;
            both
        };
        let fits = |k: &usize| ends(*k).iter().all(|e| self.end(*k, *e).is_some());
        match (0..2).filter(fits).collect::<Vec<_>>().as_slice() {
            &[k] => self.along(k, ends(k)),
            _ => None,
        }
    }

    /// The edge along the arm of an angle. An arm that is level or upright and has none goes by the next edge that lies so.
    fn arm(&self, corner: P, arm: P) -> Option<usize> {
        let shape = &self.system.shape;
        let to = sub(arm, corner);
        let long = dist(arm, corner);
        let one = |l: usize| {
            let same = cross(shape.way(l)?.1, to).abs() < SAME_WAY * long;
            let worst = shape.off(corner, l)?.abs().max(shape.off(arm, l)?.abs());
            same.then_some((worst, l))
        };
        let all: Vec<(f64, usize)> = (0..shape.curves.len()).filter_map(one).collect();
        let straight = (0..2).any(|k| to[k].abs() < SAME_WAY * long);
        let near = |a: &&(f64, usize)| straight || a.0 < 2.0 * self.off;
        least(all.iter().filter(near).copied())
    }

    fn angle(&self, s: &Size) -> Option<Tie> {
        let &[corner, p, q] = s.marks.as_slice() else {
            return None;
        };
        // Which of the two angles between the arms is meant its number says.
        let turn = (angle(sub(q, corner)) - angle(sub(p, corner))).rem_euclid(TAU);
        let (p, q, turn) = if (turn - s.value).abs() <= (TAU - turn - s.value).abs() {
            (p, q, turn)
        } else {
            (q, p, TAU - turn)
        };
        let (l, m) = (self.arm(corner, p)?, self.arm(corner, q)?);
        let shape = &self.system.shape;
        let ahead = |line: usize, arm: P| Some(dot(shape.way(line)?.1, sub(arm, corner)) > 0.0);
        let back = ahead(l, p)? != ahead(m, q)?;
        let half = angle(sub(p, corner)) + turn / 2.0;
        let far = dist(p, corner).max(dist(q, corner));
        (l != m).then(|| Tie {
            rule: Rule::Turn(l, m, back),
            with: Vec::new(),
            own: Vec::new(),
            text: [far * half.cos(), far * half.sin()],
        })
    }

    /// None when no two places of this sketch are what it measures.
    pub fn tie(&mut self, s: &Size) -> Option<Tie> {
        match (s.kind, s.marks.as_slice()) {
            (Kind::Length, &[p, q]) => {
                let by = sub(q, p).map(f64::abs);
                // As exact as the marks are, and never a slope that somebody drew as one.
                let flat = |k: usize| by[1 - k] < self.off.min(0.01 * by[k]);
                match (0..2).find(|k| flat(*k)) {
                    Some(k) => self.along(k, [p, q]),
                    None => self.slanted([p, q]),
                }
            }
            (Kind::Diameter | Kind::Radius, _) => self.round(s),
            (Kind::Angle, _) => self.angle(s),
            _ => None,
        }
    }
}
