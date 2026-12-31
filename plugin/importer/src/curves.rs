//! The edges that are neither a straight line nor a circle: where a round ends in a slanted face, or in another round that stands
//! across it (#373). Each is followed along the straight lines of the round, as a run of points.
//! Provenance: original code; the geometry of planes, cylinders and cones, as in any schoolbook.

use crate::edges::{Skin, Spot};
use crate::meet::meet;
use crate::path::{dot, go};
use crate::solid::P3;
use crate::surfaces::{Surface, ruling};
use std::f64::consts::TAU;

/// Places around a round that are looked at. A multiple of 4, so that a curve has its farthest places.
const N: usize = 720;
/// mm: so far the middle of a curve may be beside the straight way from one point to the next.
const FLAT: f64 = 1e-3;
/// mm: a piece that is shorter is none.
const SHORT: f64 = 1e-3;

/// An edge as a run of points.
#[derive(Clone, Debug)]
pub struct Curve {
    pub points: Vec<P3>,
    /// The round whose lines it was followed along.
    pub round: Surface,
}

fn far(a: P3, b: P3) -> f64 {
    let way = go(a, b, -1.0);
    dot(way, way).sqrt()
}

impl Curve {
    pub fn long(&self) -> f64 {
        self.points.windows(2).map(|p| far(p[0], p[1])).sum()
    }

    /// The axis of the round that it goes around.
    pub fn axis(&self) -> Option<usize> {
        match self.round {
            Surface::Round { axis, .. } | Surface::Cone { axis, .. } => Some(axis),
            Surface::Plane { .. } => None,
        }
    }

    /// Cut where it turns back for an eye along `way`: each run then goes once from one side of its round to the other one.
    pub fn runs(&self, way: usize) -> Vec<Vec<P3>> {
        let Some(side) = self.axis().filter(|a| *a != way).map(|a| 3 - a - way) else {
            return vec![self.points.clone()];
        };
        let mut p = self.points.clone();
        if far(p[0], p[p.len() - 1]) < SHORT {
            // It goes around: it begins where it goes farthest to the side.
            p.pop();
            let farthest = (0..p.len()).max_by(|a, b| p[*a][side].total_cmp(&p[*b][side]));
            p.rotate_left(farthest.unwrap_or(0));
            p.push(p[0]);
        }
        let turns =
            |i: &usize| (p[*i][side] - p[i - 1][side]) * (p[i + 1][side] - p[*i][side]) < 0.0;
        let mut cuts = vec![0];
        cuts.extend((1..p.len().saturating_sub(1)).filter(turns));
        cuts.push(p.len() - 1);
        cuts.windows(2).map(|c| p[c[0]..=c[1]].to_vec()).collect()
    }

    /// The place at half of its length.
    pub fn middle(&self) -> P3 {
        let half = self.long() / 2.0;
        let mut gone = 0.0;
        for p in self.points.windows(2) {
            let step = far(p[0], p[1]);
            if gone + step >= half && step > 0.0 {
                let way = go(p[1], p[0], -1.0);
                return go(p[0], way, (half - gone) / step);
            }
            gone += step;
        }
        self.points.first().copied().unwrap_or_default()
    }
}

/// The common line of two faces, one place for each turn around the first one. `which`: the first or the second time that the
/// straight line there runs through the other face.
struct Way<'a> {
    round: &'a Surface,
    other: &'a Surface,
    which: usize,
}

impl Way<'_> {
    fn at(&self, turn: f64) -> Option<P3> {
        let line = ruling(self.round, turn)?;
        let mut all = self.other.on(&line);
        all.retain(|t| t.is_finite());
        all.sort_by(f64::total_cmp);
        all.get(self.which).map(|t| line.at(*t))
    }

    /// Between two turns with a different answer: the last one that answers as the first.
    fn change(&self, mut low: f64, mut high: f64, is: &dyn Fn(f64) -> bool) -> [f64; 2] {
        let first = is(low);
        for _ in 0..45 {
            let middle = (low + high) / 2.0;
            if is(middle) == first {
                low = middle;
            } else {
                high = middle;
            }
        }
        [low, high]
    }

    /// The points from one turn to another, so close that the straight ways between them lie on the curve.
    fn points(&self, from: f64, to: f64) -> Option<Vec<P3>> {
        let first = (from / TAU * N as f64).floor() as i64 + 1;
        let last = (to / TAU * N as f64).ceil() as i64;
        let mut turns = vec![from];
        turns.extend((first..last).map(|i| i as f64 * TAU / N as f64));
        turns.push(to);
        let mut out = vec![self.at(from)?];
        for two in turns.windows(2) {
            self.between(two[0], two[1], 12, &mut out)?;
        }
        Some(out)
    }

    fn between(&self, from: f64, to: f64, more: u32, out: &mut Vec<P3>) -> Option<()> {
        let middle = (from + to) / 2.0;
        let (a, m, b) = (self.at(from)?, self.at(middle)?, self.at(to)?);
        let straight = go(a, go(b, a, -1.0), 0.5);
        if more > 0 && far(m, straight) > FLAT {
            self.between(from, middle, more - 1, out)?;
            return self.between(middle, to, more - 1, out);
        }
        out.push(b);
        Some(())
    }
}

/// On which side of a face a place is.
fn side(face: &Surface, p: P3) -> bool {
    face.beyond(p) > 0.0
}

impl Skin<'_> {
    /// All edges of the part that are neither lines nor circles; `None` when one of them cannot be followed.
    pub fn curves(&self) -> Option<Vec<Curve>> {
        self.bent.get_or_init(|| self.follow()).clone()
    }

    fn follow(&self) -> Option<Vec<Curve>> {
        let mut out = Vec::new();
        for (i, one) in self.surfaces.iter().enumerate() {
            for other in &self.surfaces[..i] {
                if meet(one, other).is_some() {
                    continue;
                }
                let (round, other) = by_which(one, other);
                for which in 0..2 {
                    let way = Way {
                        round,
                        other,
                        which,
                    };
                    self.along(&way, &mut out)?;
                }
            }
        }
        Some(out)
    }

    /// The pieces of one common line that are edges: cut where it begins or ends, and where a third face runs through it.
    fn along(&self, way: &Way, out: &mut Vec<Curve>) -> Option<()> {
        let turn = |i: usize| i as f64 * TAU / N as f64;
        let at: Vec<Option<P3>> = (0..=N).map(|i| way.at(turn(i))).collect();
        let others: Vec<&Surface> = self
            .surfaces
            .iter()
            .filter(|s| !std::ptr::eq(*s, way.round) && !std::ptr::eq(*s, way.other))
            .collect();
        // Turns between which nothing changes.
        let mut spans: Vec<[f64; 2]> = Vec::new();
        let mut from = at[0].map(|_| 0.0);
        for i in 0..N {
            let (low, high) = (turn(i), turn(i + 1));
            match (at[i], at[i + 1]) {
                (Some(p), Some(q)) => {
                    let through = others.iter().filter(|s| side(s, p) != side(s, q));
                    let mut cuts: Vec<f64> = through
                        .map(|s| {
                            let is = |t: f64| way.at(t).is_some_and(|p| side(s, p));
                            way.change(low, high, &is)[0]
                        })
                        .collect();
                    cuts.sort_by(f64::total_cmp);
                    for cut in cuts {
                        spans.extend(from.map(|f| [f, cut]));
                        from = Some(cut);
                    }
                }
                (Some(_), None) => {
                    let end = way.change(low, high, &|t| way.at(t).is_some())[0];
                    spans.extend(from.map(|f| [f, end]));
                    from = None;
                }
                (None, Some(_)) => {
                    from = Some(way.change(low, high, &|t| way.at(t).is_some())[1]);
                }
                (None, None) => {}
            }
        }
        spans.extend(from.map(|f| [f, TAU]));
        let is_edge = |s: &[f64; 2]| {
            // More than one place: near one where two equal rounds cross, they run along each other and seem smooth.
            let looks = |share: &f64| way.at(s[0] + (s[1] - s[0]) * share);
            let mut all = [0.4871, 0.2113, 0.7639].iter().filter_map(looks);
            all.any(|p| self.spot(p) == Spot::Edge)
        };
        let mut runs: Vec<[f64; 2]> = Vec::new();
        for span in spans.into_iter().filter(is_edge) {
            match runs.last_mut().filter(|r| r[1] == span[0]) {
                Some(run) => run[1] = span[1],
                None => runs.push(span),
            }
        }
        // It has no first place: what goes on over it is one piece.
        if let ([first, .., last], true) = (runs.as_slice(), at[0].is_some())
            && first[0] == 0.0
            && last[1] == TAU
        {
            let whole = [last[0], first[1] + TAU];
            runs.pop();
            runs[0] = whole;
        }
        for [from, to] in runs {
            let curve = Curve {
                points: way.points(from, to)?,
                round: *way.round,
            };
            if curve.long() > SHORT {
                out.push(curve);
            }
        }
        Some(())
    }
}

/// The round to go around, and the other face: the narrower one of two, which lies in the other one with more of its lines.
fn by_which<'a>(one: &'a Surface, other: &'a Surface) -> (&'a Surface, &'a Surface) {
    match (one, other) {
        (Surface::Plane { .. }, _) => (other, one),
        (_, Surface::Plane { .. }) => (one, other),
        (Surface::Round { radius: r, .. }, Surface::Round { radius: s, .. }) if r > s => {
            (other, one)
        }
        (Surface::Cone { .. }, Surface::Round { .. }) => (other, one),
        _ => (one, other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::How;
    use crate::solid::{Shape, Side, Solid};
    use std::f64::consts::PI;

    fn round(axis: usize, centre: [f64; 2], radius: f64, reach: [f64; 2]) -> (Shape, How) {
        let sides = vec![Side::Arc {
            centre,
            radius,
            from: 0.0,
            sweep: TAU,
        }];
        (Shape::Long { axis, sides, reach }, How::Cut)
    }

    /// A block of 60 x 40 x 30 mm along y, its corners in x and z.
    fn block(corners: &[[f64; 2]], cuts: Vec<(Shape, How)>) -> Solid {
        let next = |i: usize| corners[(i + 1) % corners.len()];
        let sides = (0..corners.len()).map(|i| Side::Line(corners[i], next(i)));
        let body = Shape::Long {
            axis: 1,
            sides: sides.collect(),
            reach: [0.0, 40.0],
        };
        let mut shapes = vec![(body, How::New)];
        shapes.extend(cuts);
        Solid {
            shapes,
            ends: [[0.0; 3], [60.0, 40.0, 30.0]],
        }
    }

    const PLAIN: [[f64; 2]; 4] = [[0.0, 0.0], [60.0, 0.0], [60.0, 30.0], [0.0, 30.0]];

    /// The way around an ellipse by Ramanujan's second formula, good to far more than is asked here.
    fn ellipse(a: f64, b: f64) -> f64 {
        let h = ((a - b) / (a + b)).powi(2);
        PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()))
    }

    #[test]
    fn a_hole_in_a_slanted_face_ends_in_an_ellipse() {
        // The face rises 3 for each 4: a circle of radius 5 becomes 5 by 6.25.
        let corners = [
            [0.0, 0.0],
            [60.0, 0.0],
            [60.0, 30.0],
            [40.0, 30.0],
            [0.0, 0.0],
        ];
        let hole = round(2, [20.0, 20.0], 5.0, [-1.0, 31.0]);
        let solid = block(&corners[..4], vec![hole]);
        let curves = Skin::new(&solid).curves().expect("curves");
        assert_eq!(curves.len(), 1);
        let (long, right) = (curves[0].long(), ellipse(6.25, 5.0));
        assert!((long / right - 1.0).abs() < 1e-5, "{long} {right}");
    }

    #[test]
    fn a_hole_through_a_cross_hole_has_two_curves_and_a_blind_one_has_one() {
        let cross = round(1, [30.0, 15.0], 7.0, [-1.0, 41.0]);
        for (low, count) in [(-1.0, 2), (15.0, 1)] {
            let hole = round(2, [30.0, 20.0], 4.0, [low, 31.0]);
            let solid = block(&PLAIN, vec![cross.clone(), hole]);
            let skin = Skin::new(&solid);
            let curves = skin.curves().expect("curves");
            assert_eq!(curves.len(), count);
            for p in curves.iter().flat_map(|c| &c.points) {
                assert!(((p[0] - 30.0).hypot(p[2] - 15.0) - 7.0).abs() < 1e-6);
                assert!(((p[0] - 30.0).hypot(p[1] - 20.0) - 4.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn holes_that_do_not_meet_have_none() {
        let cross = round(1, [30.0, 15.0], 4.0, [-1.0, 41.0]);
        let hole = round(2, [45.0, 20.0], 4.0, [-1.0, 31.0]);
        let solid = block(&PLAIN, vec![cross, hole]);
        assert!(Skin::new(&solid).curves().expect("curves").is_empty());
    }

    #[test]
    fn equally_wide_holes_meet_in_two_half_ellipses_each_way() {
        let cross = round(1, [30.0, 15.0], 4.0, [-1.0, 41.0]);
        let hole = round(2, [30.0, 20.0], 4.0, [-1.0, 31.0]);
        let solid = block(&PLAIN, vec![cross, hole]);
        let curves = Skin::new(&solid).curves().expect("curves");
        let long: f64 = curves.iter().map(Curve::long).sum();
        // Two whole ellipses in planes at 45 degrees.
        let right = 2.0 * ellipse(4.0 * 2f64.sqrt(), 4.0);
        assert!((long / right - 1.0).abs() < 1e-4, "{long} {right}");
    }
}
