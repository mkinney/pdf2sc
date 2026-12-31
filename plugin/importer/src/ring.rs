//! The face of a round edge on a turned part: what a circle makes that is turned around the axis X. With its middle on the axis
//! it is a ball.
//! Provenance: original code; the geometry of a circle and a line in the plane through the axis, as in any schoolbook.

use crate::path::{Path, SAME, dot, turns};
use crate::solid::{P3, others};
use crate::surfaces::Surface;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Ring {
    /// The place of the circle's middle along X, and how far it is from the axis.
    pub at: f64,
    pub far: f64,
    pub radius: f64,
}

/// A line in the plane through the axis: a place along X and away from it, and a way.
type Flat = [[f64; 2]; 2];

fn around(at: f64, radius: f64) -> Path {
    Path::Circle {
        axis: 0,
        centre: [at, 0.0, 0.0],
        radius,
    }
}

impl Ring {
    pub fn off(&self, p: P3) -> f64 {
        let up = p[1].hypot(p[2]) - self.far;
        (up.hypot(p[0] - self.at) - self.radius).abs()
    }

    /// The way straight out of it, not yet of length 1.
    pub fn normal(&self, p: P3) -> P3 {
        let up = p[1].hypot(p[2]);
        let share = if up < 1e-12 {
            0.0
        } else {
            (up - self.far) / up
        };
        [p[0] - self.at, p[1] * share, p[2] * share]
    }

    pub fn same(&self, other: &Ring) -> bool {
        let off = (self.at - other.at).hypot(self.far - other.far);
        off < SAME && (self.radius - other.radius).abs() < SAME
    }

    /// The middles of its circles on both sides of the axis.
    fn middles(&self) -> Vec<f64> {
        if self.far < SAME {
            vec![0.0]
        } else {
            vec![-self.far, self.far]
        }
    }

    /// Where such a line runs through the circle with its middle `far` from the axis: one place when it only touches it.
    fn through(&self, far: f64, [from, way]: Flat) -> Vec<f64> {
        let (u, v) = (self.at - from[0], far - from[1]);
        let long = way[0].hypot(way[1]);
        let nearest = (u * way[0] + v * way[1]) / (long * long);
        let off = (u * way[1] - v * way[0]).abs() / long;
        if (off - self.radius).abs() < SAME {
            return vec![nearest];
        }
        let square = self.radius * self.radius - off * off;
        if square < 0.0 {
            return Vec::new();
        }
        let half = square.sqrt() / long;
        vec![nearest - half, nearest + half]
    }

    fn round(&self, line: Flat) -> Vec<Path> {
        let at = |t: f64| [0, 1].map(|k| line[0][k] + t * line[1][k]);
        let all = self.through(self.far, line).into_iter().map(at);
        all.filter(|p| p[1] > SAME)
            .map(|p| around(p[0], p[1]))
            .collect()
    }

    fn meridians(&self, way: usize) -> Vec<Path> {
        let up = 3 - way;
        let one = |far: f64| {
            let mut centre = [self.at, 0.0, 0.0];
            centre[up] = far;
            Path::Circle {
                axis: way,
                centre,
                radius: self.radius,
            }
        };
        self.middles().into_iter().map(one).collect()
    }

    /// The circles that it has in common with another face; `None` when it is a line of another kind.
    pub fn meet(&self, other: &Surface) -> Option<Vec<Path>> {
        let is_middle = |axis: usize, c: [f64; 2]| axis == 0 && c[0].hypot(c[1]) < SAME;
        Some(match *other {
            Surface::Plane { normal, at } => {
                if normal[1].hypot(normal[2]) < 1e-9 {
                    return Some(self.round([[at / normal[0], 0.0], [0.0, 1.0]]));
                }
                let way = [1, 2].into_iter().find(|k| normal[*k].abs() > 1.0 - 1e-12);
                self.meridians(way.filter(|_| at.abs() < SAME)?)
            }
            Surface::Round {
                axis,
                centre,
                radius,
            } => {
                if !is_middle(axis, centre) {
                    return None;
                }
                self.round([[0.0, radius], [1.0, 0.0]])
            }
            Surface::Cone {
                axis,
                centre,
                start,
                grow,
            } => {
                if !is_middle(axis, centre) {
                    return None;
                }
                self.round([[0.0, start], [1.0, grow]])
            }
            Surface::Ring(ring) => {
                let (u, v) = (ring.at - self.at, ring.far - self.far);
                let far = u.hypot(v);
                let (r, s) = (self.radius, ring.radius);
                if far < SAME || far > r + s + SAME || far < (r - s).abs() - SAME {
                    return Some(Vec::new());
                }
                // The line through the places that both circles have.
                let along = (far * far + r * r - s * s) / (2.0 * far * far);
                let from = [self.at + along * u, self.far + along * v];
                self.round([from, [-v, u]])
            }
        })
    }

    pub fn beyond(&self, p: P3) -> bool {
        (p[1].hypot(p[2]) - self.far).hypot(p[0] - self.at) > self.radius
    }

    /// Where a path runs through it.
    pub fn on(&self, path: &Path) -> Vec<f64> {
        let is = |p: P3| self.beyond(p);
        match *path {
            Path::Mouth(_) => path.changes([0.0, TAU], &is),
            Path::Line { from, way } => {
                let side = if way[1].hypot(way[2]) > from[1].hypot(from[2]) * 1e-9 {
                    way
                } else {
                    from
                };
                let long = side[1].hypot(side[2]);
                if (from[1] * way[2] - from[2] * way[1]).abs() < 1e-9 {
                    // In a plane through the axis.
                    let up = |p: P3| {
                        if long < 1e-12 {
                            0.0
                        } else {
                            (p[1] * side[1] + p[2] * side[2]) / long
                        }
                    };
                    let line = [[from[0], up(from)], [way[0], up(way)]];
                    let both = self.middles().into_iter();
                    return both.flat_map(|far| self.through(far, line)).collect();
                }
                let near = dot([self.at - from[0], -from[1], -from[2]], way);
                let reach = self.far + self.radius + 1.0;
                path.changes([near - reach, near + reach], &is)
            }
            Path::Circle {
                axis,
                centre,
                radius,
            } => {
                let [a, b] = others(axis);
                if axis == 0 && centre[a].hypot(centre[b]) < SAME {
                    return Vec::new(); // all of it is as far away as any place on it
                }
                if axis == 0 || centre[axis].abs() > SAME {
                    return path.changes([0.0, TAU], &is);
                }
                let one = |far: f64| {
                    let (u, v) = (centre[0] - self.at, centre[b] - far);
                    let rest = self.radius * self.radius - radius * radius - u * u - v * v;
                    turns(2.0 * radius * u, 2.0 * radius * v, rest)
                };
                self.middles().into_iter().flat_map(one).collect()
            }
        }
    }

    /// The lines along which it turns away from an eye that looks along `way`.
    pub fn outline(&self, way: usize) -> Vec<Path> {
        let (r, mut out) = (self.radius, Vec::new());
        let circles = if way == 0 {
            [[self.at, self.far - r], [self.at, self.far + r]]
        } else {
            out = self.meridians(way);
            // Where it goes into a flat end, which is a straight line from the side.
            [[self.at - r, self.far], [self.at + r, self.far]]
        };
        let real = circles.into_iter().filter(|c| c[1] > SAME);
        out.extend(real.map(|c| around(c[0], c[1])));
        out
    }

    /// Circles on it, close enough to each other to find where another face runs across it.
    pub fn rulings(&self, turns: impl Iterator<Item = f64>) -> Vec<Path> {
        let one = |t: f64| {
            let (sin, cos) = t.sin_cos();
            let radius = self.far + self.radius * sin;
            (radius > SAME).then(|| around(self.at + self.radius * cos, radius))
        };
        turns.filter_map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edges::Skin;
    use crate::model::How;
    use crate::path::unit;
    use crate::solid::{Shape, Side, Solid};
    use std::f64::consts::{FRAC_PI_2, PI};

    const RING: Ring = Ring {
        at: 4.0,
        far: 16.0,
        radius: 4.0,
    };

    fn end(at: f64) -> Surface {
        Surface::Plane {
            normal: unit(0),
            at,
        }
    }

    fn circles(all: Option<Vec<Path>>) -> Vec<[f64; 2]> {
        let one = |p: Path| match p {
            Path::Circle { centre, radius, .. } => [centre[0], radius],
            _ => [f64::NAN; 2],
        };
        all.unwrap_or_default().into_iter().map(one).collect()
    }

    #[test]
    fn it_touches_the_end_and_the_outside_once() {
        assert_eq!(circles(RING.meet(&end(0.0))), [[0.0, 16.0]]);
        let outside = Surface::Round {
            axis: 0,
            centre: [0.0; 2],
            radius: 20.0,
        };
        assert_eq!(circles(RING.meet(&outside)), [[4.0, 20.0]]);
        assert_eq!(circles(RING.meet(&end(4.0))).len(), 2);
        assert!(circles(RING.meet(&end(9.0))).is_empty());
        let beside = Surface::Round {
            axis: 1,
            centre: [4.0, 0.0],
            radius: 2.0,
        };
        assert!(RING.meet(&beside).is_none());
    }

    /// A disc of 40 x 10 with a round of 4 at one end.
    fn disc(radius: f64) -> Solid {
        let r = radius;
        let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [r, 20.0]];
        let mut sides: Vec<Side> = corners.windows(2).map(|p| Side::Line(p[0], p[1])).collect();
        sides.push(Side::Arc {
            centre: [r, 20.0 - r],
            radius: r,
            from: FRAC_PI_2,
            sweep: FRAC_PI_2,
        });
        sides.push(Side::Line([0.0, 20.0 - r], [0.0, 0.0]));
        Solid {
            shapes: vec![(Shape::Around(sides), How::New)],
            ends: [[0.0, -20.0, -20.0], [10.0, 20.0, 20.0]],
        }
    }

    #[test]
    fn a_disc_with_a_round_edge_has_one_sharp_edge_and_its_volume() {
        let solid = disc(4.0);
        let skin = Skin::new(&solid);
        let edges = skin.edges().unwrap();
        let sharp: Vec<f64> = edges
            .iter()
            .filter(|p| !p.smooth)
            .map(|p| p.long())
            .collect();
        assert_eq!(sharp.len(), 1);
        assert!((sharp[0] - TAU * 20.0).abs() < 1e-6);
        assert_eq!(edges.iter().filter(|p| p.smooth).count(), 2);
        // Pappus: what the round takes away is r² (1 - π/4), with its middle this far from the corner.
        let lost = 16.0 * (1.0 - PI / 4.0);
        let from_corner = 4.0 * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI);
        let right = PI * 400.0 * 10.0 - lost * TAU * (20.0 - from_corner);
        assert!((solid.volume() - right).abs() < 1e-3 * right);
    }

    #[test]
    fn from_the_side_the_round_is_a_quarter_of_a_circle_above_and_below() {
        let solid = disc(4.0);
        let arcs: Vec<f64> = (Skin::new(&solid).outlines(2).iter())
            .filter(|p| matches!(p.path, Path::Circle { axis: 2, .. }))
            .map(|p| p.long())
            .collect();
        assert_eq!(arcs.len(), 2);
        assert!(arcs.iter().all(|l| (l - 4.0 * FRAC_PI_2).abs() < 1e-2));
    }

    #[test]
    fn a_line_beside_the_axis_is_cut_where_it_runs_through() {
        let line = Path::Line {
            from: [4.0, 0.0, 12.5],
            way: unit(1),
        };
        let all = RING.on(&line);
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|t| RING.off(line.at(*t)) < 1e-6));
    }
}
