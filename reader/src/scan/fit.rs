//! The straight line and the circle that lie nearest to many places.
//! Provenance: port of `lineThrough` and `circleThrough` in `web/page/scan-lines.js`, of this repository. Least squares, and for the
//! circle the sum of squares that is solved directly.

use crate::shapes::{Point, distance};

pub fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

/// The sums over places that a straight line needs. Those of two runs can be added.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sums([f64; 6]);

impl Sums {
    pub fn of(points: &[Point]) -> Self {
        let mut out = Self::default();
        for p in points {
            out.add(*p, 1.0);
        }
        out
    }

    pub fn add(&mut self, [x, y]: Point, weight: f64) {
        let one = [1.0, x, y, x * x, x * y, y * y];
        for (s, v) in self.0.iter_mut().zip(one) {
            *s += v * weight;
        }
    }

    pub fn and(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|k| self.0[k] + other.0[k]))
    }

    /// A place on the line, and its way as a unit vector.
    pub fn line(&self) -> (Point, Point) {
        let [n, x, y, xx, xy, yy] = self.0;
        let at = [x / n, y / n];
        let a = xx / n - at[0] * at[0];
        let b = xy / n - at[0] * at[1];
        let c = yy / n - at[1] * at[1];
        let (sin, cos) = (0.5 * (2.0 * b).atan2(a - c)).sin_cos();
        (at, [cos, sin])
    }

    /// Root-mean-square perpendicular deviation of the pixels from their fitted line.
    pub fn rms(&self) -> f64 {
        let [n, x, y, xx, xy, yy] = self.0;
        if n < 3.0 {
            return 0.0;
        }
        let at = [x / n, y / n];
        let a = xx / n - at[0] * at[0];
        let b = xy / n - at[0] * at[1];
        let c = yy / n - at[1] * at[1];
        ((a + c) / 2.0 - ((a - c) / 2.0).hypot(b)).max(0.0).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub centre: Point,
    pub radius: f64,
}

impl Circle {
    pub fn through(points: &[Point]) -> Option<Self> {
        let n = points.len() as f64;
        let mean = [0, 1].map(|k| points.iter().map(|p| p[k]).sum::<f64>() / n);
        let (mut uu, mut uv, mut vv, mut uz, mut vz) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for p in points {
            let [u, v] = minus(*p, mean);
            let z = u * u + v * v;
            (uu, uv, vv) = (uu + u * u, uv + u * v, vv + v * v);
            (uz, vz) = (uz + u * z, vz + v * z);
        }
        let det = uu * vv - uv * uv;
        if det.is_nan() || det.abs() <= 1e-6 * (uu + vv).powi(2) {
            return None;
        }
        let a = (uz * vv - vz * uv) / (2.0 * det);
        let b = (vz * uu - uz * uv) / (2.0 * det);
        Some(Self {
            centre: [a + mean[0], b + mean[1]],
            radius: (a * a + b * b + (uu + vv) / n).sqrt(),
        })
    }

    /// How far the farthest of these places is from it.
    pub fn worst(&self, points: &[Point]) -> f64 {
        let off = |p: &Point| (distance(*p, self.centre) - self.radius).abs();
        points.iter().map(off).fold(0.0, f64::max)
    }

    pub fn at(&self, angle: f64) -> Point {
        let (sin, cos) = angle.sin_cos();
        [
            self.centre[0] + self.radius * cos,
            self.centre[1] + self.radius * sin,
        ]
    }

    pub fn angle(&self, p: Point) -> f64 {
        (p[1] - self.centre[1]).atan2(p[0] - self.centre[0])
    }
}
