//! Straight lines and circles in space, and the mouth of a cross hole (mouth.rs).
//! Provenance: original code; schoolbook geometry.

use crate::mouth::Mouth;
use crate::solid::{P3, others};
use std::f64::consts::TAU;

/// mm: two places that are one.
pub const SAME: f64 = 1e-6;
/// A share: what only touches a round may miss it by so little, because numbers are rounded.
const TOUCH: f64 = 1e-7;

#[derive(Clone, Copy, Debug)]
pub enum Path {
    /// `from` + t * `way`, with a way of length 1.
    Line { from: P3, way: P3 },
    /// Around a line along `axis`. t is the turn from the first of the two other axes to the second one.
    Circle {
        axis: usize,
        centre: P3,
        radius: f64,
    },
    /// Around a hole, where it goes through another round face.
    Mouth(Mouth),
}

pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn go(from: P3, way: P3, far: f64) -> P3 {
    [0, 1, 2].map(|k| from[k] + way[k] * far)
}

pub fn unit(axis: usize) -> P3 {
    let mut out = [0.0; 3];
    out[axis] = 1.0;
    out
}

/// A place with these coordinates in the two other axes.
pub fn at_axis([u, v]: [f64; 2], axis: usize, along: f64) -> P3 {
    let mut out = [0.0; 3];
    let [a, b] = others(axis);
    (out[axis], out[a], out[b]) = (along, u, v);
    out
}

/// The t with a t² + 2 b t + c = 0.
pub fn roots(a: f64, b: f64, c: f64) -> Vec<f64> {
    if a.abs() < 1e-12 {
        return if b.abs() < 1e-12 {
            Vec::new()
        } else {
            vec![-c / (2.0 * b)]
        };
    }
    let under = b * b - a * c;
    if under < -TOUCH * (b * b + (a * c).abs()) {
        return Vec::new();
    }
    let root = under.max(0.0).sqrt();
    [-1.0, 1.0].map(|s| (-b + s * root) / a).into()
}

/// The turns at which u cos t + v sin t = w.
pub fn turns(u: f64, v: f64, w: f64) -> Vec<f64> {
    let long = u.hypot(v);
    if long < 1e-12 || w.abs() > long * (1.0 + TOUCH) {
        return Vec::new();
    }
    let (middle, half) = (v.atan2(u), (w / long).clamp(-1.0, 1.0).acos());
    vec![middle - half, middle + half]
}

impl Path {
    pub fn at(&self, t: f64) -> P3 {
        match *self {
            Path::Line { from, way } => go(from, way, t),
            Path::Circle {
                axis,
                centre,
                radius,
            } => {
                let [a, b] = others(axis);
                let out = go(centre, unit(a), radius * t.cos());
                go(out, unit(b), radius * t.sin())
            }
            Path::Mouth(m) => m.at(t),
        }
    }

    /// The t between these two at which this changes, looked for step by step: for what is no square root.
    pub fn changes(&self, [first, last]: [f64; 2], is: &dyn Fn(P3) -> bool) -> Vec<f64> {
        const N: usize = 720;
        let at = |i: usize| first + i as f64 * (last - first) / N as f64;
        let is = |t: f64| is(self.at(t));
        let through = (0..N).filter(|i| is(at(*i)) != is(at(i + 1)));
        let exact = through.map(|i| {
            let (mut low, mut high) = (at(i), at(i + 1));
            for _ in 0..50 {
                let middle = (low + high) / 2.0;
                if is(middle) == is(low) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            low
        });
        exact.collect()
    }

    /// Whether it comes back to where it began.
    pub fn is_closed(&self) -> bool {
        !matches!(self, Path::Line { .. })
    }

    /// How long it is from t to t.
    pub fn long(&self, from: f64, to: f64) -> f64 {
        match self {
            Path::Mouth(m) => m.long(from, to),
            _ => (to - from) * self.speed(),
        }
    }

    /// mm for a step of 1 in t, about.
    pub fn speed(&self) -> f64 {
        match self {
            Path::Line { .. } => 1.0,
            Path::Circle { radius, .. } => *radius,
            Path::Mouth(m) => m.hole.radius,
        }
    }

    pub fn same(&self, other: &Path) -> bool {
        match (*self, *other) {
            (Path::Line { from: p, way: a }, Path::Line { from: q, way: b }) => {
                let between = go(q, p, -1.0);
                let off = go(between, a, -dot(between, a));
                dot(a, b).abs() > 1.0 - 1e-12 && dot(off, off).sqrt() < SAME
            }
            (
                Path::Circle {
                    axis: a,
                    centre: p,
                    radius: r,
                },
                Path::Circle {
                    axis: b,
                    centre: q,
                    radius: s,
                },
            ) => {
                let off = go(p, q, -1.0);
                a == b && (r - s).abs() < SAME && dot(off, off).sqrt() < SAME
            }
            (Path::Mouth(a), Path::Mouth(b)) => a.same(&b),
            _ => false,
        }
    }
}

/// All turns once, from 0 on.
pub fn once(t: f64) -> f64 {
    let t = t.rem_euclid(TAU);
    if TAU - t < 1e-12 { 0.0 } else { t }
}
