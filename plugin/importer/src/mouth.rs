//! The line in which a round hole goes through another round face whose axis stands across its own: the mouth of a cross hole in a
//! shaft, or of one that breaks into a bore.
//! Provenance: original code; the geometry of two cylinders, as in any schoolbook.

use crate::path::{Path, SAME, dot, go};
use crate::solid::{P3, others};
use std::f64::consts::TAU;

/// A cylinder around a line along `axis`, which stands at `centre` in the two other axes.
#[derive(Clone, Copy, Debug)]
pub struct Tube {
    pub axis: usize,
    pub centre: [f64; 2],
    pub radius: f64,
}

impl Tube {
    /// Where its axis stands along `k`, which is not its own way.
    fn middle(&self, k: usize) -> f64 {
        self.centre[usize::from(others(self.axis)[0] != k)]
    }
}

/// All of the hole goes through the wide one, on the side of `sign`. t is the turn around the hole, from the first of the two other
/// axes to the second one, as at a circle.
#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub hole: Tube,
    pub wide: Tube,
    pub sign: f64,
}

impl Mouth {
    /// The way across both axes.
    pub fn across(&self) -> usize {
        3 - self.hole.axis - self.wide.axis
    }

    pub fn at(&self, t: f64) -> P3 {
        let (hole, wide) = (&self.hole, &self.wide);
        let [a, b] = others(hole.axis);
        let mut p = [0.0; 3];
        p[a] = hole.centre[0] + hole.radius * t.cos();
        p[b] = hole.centre[1] + hole.radius * t.sin();
        let off = p[self.across()] - wide.middle(self.across());
        let high = (wide.radius * wide.radius - off * off).max(0.0).sqrt();
        p[hole.axis] = wide.middle(hole.axis) + self.sign * high;
        p
    }

    /// How long it is from turn to turn: by many short straight pieces, and by half as many, from which follows what both lack.
    pub fn long(&self, from: f64, to: f64) -> f64 {
        const N: usize = 1024;
        let by = |n: usize| -> f64 {
            let at = |i: usize| self.at(from + (to - from) * i as f64 / n as f64);
            let piece = |i: usize| {
                let way = go(at(i + 1), at(i), -1.0);
                dot(way, way).sqrt()
            };
            (0..n).map(piece).sum()
        };
        let (fine, rough) = (by(N), by(N / 2));
        fine + (fine - rough) / 3.0
    }

    pub fn same(&self, other: &Mouth) -> bool {
        [0.3, 1.9, 4.4].into_iter().all(|t| {
            let off = go(self.at(t), other.at(t), -1.0);
            self.hole.axis == other.hole.axis && dot(off, off).sqrt() < SAME
        })
    }

    /// The circle that the hole itself is, as an eye along its axis sees the mouth.
    pub fn circle(&self) -> Path {
        let [a, b] = others(self.hole.axis);
        let mut centre = [0.0; 3];
        (centre[a], centre[b]) = (self.hole.centre[0], self.hole.centre[1]);
        Path::Circle {
            axis: self.hole.axis,
            centre,
            radius: self.hole.radius,
        }
    }

    /// The circle of the wide one, on which the mouth lies for an eye along that axis.
    pub fn rim(&self) -> ([usize; 2], [f64; 2], f64) {
        (others(self.wide.axis), self.wide.centre, self.wide.radius)
    }

    /// Straight pieces between these turns, each so short that it is the curve on any paper.
    pub fn pieces(&self, from: f64, to: f64) -> Vec<P3> {
        let n = ((to - from) / TAU * 96.0).ceil().max(2.0);
        (0..=n as usize)
            .map(|i| self.at(from + (to - from) * i as f64 / n))
            .collect()
    }
}

/// Both lines in which two such cylinders meet; `None` when the thin one breaks out at the side of the wide one: then it is one line
/// that turns back.
pub fn mouths(one: Tube, other: Tube) -> Option<Vec<Path>> {
    let (hole, wide) = if one.radius < other.radius {
        (one, other)
    } else {
        (other, one)
    };
    let across = 3 - hole.axis - wide.axis;
    let off = (hole.middle(across) - wide.middle(across)).abs();
    if off >= hole.radius + wide.radius {
        return Some(Vec::new());
    }
    // Close to the side the line is so sharp that nothing here is exact.
    if off + hole.radius > 0.999 * wide.radius {
        return None;
    }
    let mouth = |sign: f64| Path::Mouth(Mouth { hole, wide, sign });
    Some(vec![mouth(-1.0), mouth(1.0)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edges::Skin;
    use crate::model::How;
    use crate::solid::{Shape, Side, Solid};
    use std::f64::consts::PI;

    fn tube(axis: usize, centre: [f64; 2], radius: f64) -> Tube {
        Tube {
            axis,
            centre,
            radius,
        }
    }

    fn pin(hole: f64, at: f64) -> Solid {
        let corners = [[0.0, 0.0], [60.0, 0.0], [60.0, 12.0], [0.0, 12.0]];
        let sides = (0..4).map(|i| Side::Line(corners[i], corners[(i + 1) % 4]));
        let round = vec![Side::Arc {
            centre: [38.0, at],
            radius: hole,
            from: 0.0,
            sweep: TAU,
        }];
        let cut = Shape::Long {
            axis: 1,
            sides: round,
            reach: [-20.0, 20.0],
        };
        Solid {
            shapes: vec![(Shape::Around(sides.collect()), How::New), (cut, How::Cut)],
            ends: [[0.0, -12.0, -12.0], [60.0, 12.0, 12.0]],
        }
    }

    #[test]
    fn a_mouth_lies_on_both_faces() {
        let all = mouths(tube(1, [38.0, 1.0], 4.0), tube(0, [0.0, 0.0], 12.0));
        let all = all.unwrap();
        assert_eq!(all.len(), 2);
        for path in all {
            for t in [0.0, 1.0, 2.5, 5.0] {
                let p = path.at(t);
                assert!(((p[0] - 38.0).hypot(p[2] - 1.0) - 4.0).abs() < 1e-9);
                assert!((p[1].hypot(p[2]) - 12.0).abs() < 1e-9);
            }
        }
        // As wide as the shaft, or out at its side.
        assert!(mouths(tube(1, [38.0, 0.0], 12.0), tube(0, [0.0; 2], 12.0)).is_none());
        assert!(mouths(tube(1, [38.0, 10.0], 4.0), tube(0, [0.0; 2], 12.0)).is_none());
        assert!(
            mouths(tube(1, [38.0, 20.0], 4.0), tube(0, [0.0; 2], 12.0))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_small_mouth_is_about_as_long_as_its_circle_and_a_large_one_longer() {
        let long = |r: f64| {
            let all = mouths(tube(1, [0.0, 0.0], r), tube(0, [0.0; 2], 12.0)).unwrap();
            all[0].long(0.0, TAU) / (TAU * r)
        };
        assert!((long(0.01) - 1.0).abs() < 1e-5);
        // The same integral with its derivative by hand, in 200,000 steps.
        assert!((long(8.0) * TAU * 8.0 - 52.05156270808165).abs() < 1e-7);
    }

    #[test]
    fn a_cross_hole_has_its_two_mouths_as_edges() {
        let solid = pin(4.0, 0.0);
        let edges = Skin::new(&solid).edges().unwrap();
        let mouths: Vec<_> = edges
            .iter()
            .filter(|p| matches!(p.path, Path::Mouth(_)))
            .collect();
        assert_eq!(mouths.len(), 2);
        assert!(
            mouths
                .iter()
                .all(|p| !p.smooth && p.to - p.from > TAU - 1e-6)
        );
        // The two ends of the pin, and nothing else.
        assert_eq!(edges.iter().filter(|p| !p.smooth).count(), 4);
        // A hole that is out at the side has another edge, and nothing is said about it.
        assert!(Skin::new(&pin(4.0, 10.0)).edges().is_none());
        assert!(solid.volume() < PI * 144.0 * 60.0);
    }
}
