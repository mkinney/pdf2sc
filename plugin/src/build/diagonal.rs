//! A length that lies aslant between the middles of two equal holes, as a square pattern of four is given by its diagonal (#201).
//! Drawn at 45 degrees it says how far they are apart both ways; and when a round stands in the middle between them, they lie evenly
//! about it. No text says either, so it is taken only with a mark (lack.rs), and else it is a question.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::lack::Open;
use super::page::{Arc, P, View, dist, near};
use super::places::Solver;
use super::unplaced::EQUAL;
use super::{Given, Res, Stop, stop};
use crate::assume::AS_DRAWN;
use crate::file::Kind;
use std::f64::consts::FRAC_1_SQRT_2;

const ASLANT: &str = "a length that lies aslant";

/// Points: how far a mark may be beside the middle that its extension line leads to, and 45 degrees may be off at the far end.
const SLIP: f64 = 0.4;
/// Points: how far the middle of the pattern may be from that of the round, as in lack.rs.
const EVEN: f64 = 0.2;

/// The two marks of a length that is neither level nor upright.
pub fn aslant(s: &Given) -> Option<[P; 2]> {
    match (s.kind, s.points.as_slice()) {
        (Kind::Length, &[p, q]) => (0..2).all(|k| !near(p[k], q[k], 0.3)).then_some([p, q]),
        _ => None,
    }
}

/// The middles of the two holes of this view that a slanted length is about: straight across from its two marks, equally far, at 45
/// degrees. None when no two holes are there, or more than two.
pub fn ends(v: &View, s: &Given) -> Option<[P; 2]> {
    let [a, b] = pair(v, s)?;
    let both = [0, 1].map(|k| (a[k] - b[k]).abs());
    near(both[0], both[1], SLIP).then_some([a, b])
}

/// The same at any angle.
fn pair(v: &View, s: &Given) -> Option<[P; 2]> {
    let [p, q] = aslant(s)?;
    let long = dist(p, q);
    let way = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
    let along = |c: P, from: P| (c[0] - from[0]) * way[0] + (c[1] - from[1]) * way[1];
    let beside = |c: P| (c[1] - p[1]) * way[0] - (c[0] - p[0]) * way[1];
    let holes = |from: P| {
        let mut all: Vec<&Arc> = Vec::new();
        for c in v.arcs.iter().filter(|c| c.whole()) {
            if near(along(c.centre, from), 0.0, SLIP) {
                all.push(c);
            }
        }
        all
    };
    let mut found: Vec<[P; 2]> = Vec::new();
    for a in holes(p) {
        for b in holes(q) {
            let fits = near(a.radius, b.radius, EQUAL)
                && near(beside(a.centre), beside(b.centre), SLIP)
                && found.iter().all(|f| dist(f[0], a.centre) > SLIP);
            if fits {
                found.push([a.centre, b.centre]);
            }
        }
    }
    let [one] = found[..] else { return None };
    Some(one)
}

/// The only view that has these two holes, and their middles.
pub fn holes(views: &[View], s: &Given) -> Option<(usize, [P; 2])> {
    only(views, |v| ends(v, s))
}

/// The same at any angle.
pub fn between_holes(views: &[View], s: &Given) -> Option<(usize, [P; 2])> {
    only(views, |v| pair(v, s))
}

fn only(views: &[View], of: impl Fn(&View) -> Option<[P; 2]>) -> Option<(usize, [P; 2])> {
    let mut all = (0..views.len()).filter_map(|i| Some((i, of(&views[i])?)));
    all.next().filter(|_| all.next().is_none())
}

/// How far the two middles are apart along each way of the paper, in mm.
pub fn each_way(s: &Given) -> f64 {
    s.value * FRAC_1_SQRT_2
}

/// The middle of the round between the two holes.
fn between(v: &View, [a, b]: [P; 2]) -> Option<P> {
    let middle = [0, 1].map(|k| (a[k] + b[k]) / 2.0);
    let is = |c: &&Arc| c.whole() && (0..2).all(|k| near(c.centre[k], middle[k], EVEN));
    v.arcs.iter().find(is).map(|c| c.centre)
}

impl Solver<'_> {
    /// Whether this length lies aslant. Then its two holes get their steps, when it may be taken as it is drawn.
    pub fn aslant(&mut self, s: &Given) -> Res<bool> {
        if aslant(s).is_none() {
            return Ok(false);
        }
        let why = stop(ASLANT, &s.name());
        let Some((view, ends)) = holes(self.views, s) else {
            return Err(why);
        };
        if s.centered.as_deref() != Some(AS_DRAWN) {
            let size = s.size;
            let open = Some(Open::Aslant { view, size, ends }.into());
            return Err(Stop { open, ..why });
        }
        let told = self.diagonal(s, view, ends);
        self.taken.push(told);
        Ok(true)
    }

    /// Leads from the one hole to the other, by the round between them when there is one. Returns what is told about it.
    fn diagonal(&mut self, s: &Given, view: usize, ends: [P; 2]) -> String {
        let v = &self.views[view];
        let middle = between(v, ends);
        let spots: Vec<P> = [Some(ends[0]), middle, Some(ends[1])]
            .into_iter()
            .flatten()
            .collect();
        let share = FRAC_1_SQRT_2 / (spots.len() - 1) as f64;
        for pair in spots.windows(2) {
            for k in [0, 1] {
                let (axis, a) = self.on(view, k, pair[0][k]);
                let (_, b) = self.on(view, k, pair[1][k]);
                let sign = if b > a { 1.0 } else { -1.0 };
                self.step(axis, a, b, s.num().times(share * sign));
            }
        }
        let about = if middle.is_some() {
            " and evenly about the round between its two holes"
        } else {
            ""
        };
        let (name, called) = (s.name(), v.called());
        format!("{name} is drawn at 45 degrees{about} in {called}, and no text says so")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn hole(x: f64, y: f64, radius: f64) -> Arc {
        Arc {
            centre: [x, y],
            radius,
            from: 0.0,
            sweep: TAU,
            id: 0,
            other: None,
        }
    }

    fn view(holes: &[Arc]) -> View {
        View::new(vec![([0.0, 0.0], [100.0, 100.0])], holes)
    }

    /// Its line is 30 points beside the two holes, down to the right.
    fn slanted([a, b]: [P; 2]) -> Given {
        let off = 30.0 * FRAC_1_SQRT_2;
        let mark = |p: P| [p[0] + off, p[1] - off];
        Given {
            value: 20.0,
            points: vec![mark(a), mark(b)],
            ..Given::new(0, Kind::Length)
        }
    }

    #[test]
    fn a_slanted_length_finds_the_two_holes_across_from_its_marks() {
        let (a, b) = ([30.0, 30.0], [70.0, 70.0]);
        let four = [hole(30.0, 30.0, 4.0), hole(70.0, 30.0, 4.0)];
        let four = [four, [hole(30.0, 70.0, 4.0), hole(70.0, 70.0, 4.0)]].concat();
        assert_eq!(ends(&view(&four), &slanted([a, b])), Some([a, b]));
        // Two pairs in line with the marks: nobody knows which one is meant.
        let more = [hole(20.0, 40.0, 3.0), hole(60.0, 80.0, 3.0)];
        let six = [four, more.to_vec()].concat();
        assert_eq!(ends(&view(&six), &slanted([a, b])), None);
        // A hole of another size is not the other end of it.
        let two = [hole(30.0, 30.0, 4.0), hole(70.0, 70.0, 5.0)];
        assert_eq!(ends(&view(&two), &slanted([a, b])), None);
    }

    #[test]
    fn another_angle_than_45_degrees_says_nothing_about_the_two_ways() {
        let (a, b) = ([30.0, 30.0], [70.0, 71.0]);
        let long = dist(a, b);
        let off = [30.0 * 41.0 / long, -30.0 * 40.0 / long];
        let mark = |p: P| [p[0] + off[0], p[1] + off[1]];
        let mut s = slanted([a, b]);
        s.points = vec![mark(a), mark(b)];
        let two = view(&[hole(30.0, 30.0, 4.0), hole(70.0, 71.0, 4.0)]);
        assert_eq!(ends(&two, &s), None);
    }
}
