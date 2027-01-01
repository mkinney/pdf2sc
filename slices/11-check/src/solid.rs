//! The part in numbers: is a point in it, and does something of it stand between a point and the eye. A ray is cut where it
//! crosses the skin of any body, and each piece between two cuts is asked in its middle: so no body needs to be convex.
//! Provenance: original code; school geometry (a ray against a plane, a circle and a cone).

use crate::geo::{P2, V3, across, flat, within};
use crate::outline::Outline;
use crate::part::Does;

#[derive(Clone, Debug, PartialEq)]
pub enum Made {
    Pushed {
        axis: usize,
        outline: Outline,
        from: f64,
        to: f64,
    },
    /// `r`: the radius at `from` and at `to`.
    Round {
        axis: usize,
        at: P2,
        r: [f64; 2],
        from: f64,
        to: f64,
    },
}

impl Made {
    pub fn axis(&self) -> usize {
        match self {
            Made::Pushed { axis, .. } | Made::Round { axis, .. } => *axis,
        }
    }

    /// From where to where it goes along its axis.
    pub fn ends(&self) -> (f64, f64) {
        match self {
            Made::Pushed { from, to, .. } | Made::Round { from, to, .. } => (*from, *to),
        }
    }

    /// The radius of a round at this place along its axis.
    pub fn radius(r: [f64; 2], from: f64, to: f64, along: f64) -> f64 {
        if to - from < 1e-300 {
            r[0]
        } else {
            r[0] + (r[1] - r[0]) * (along - from) / (to - from)
        }
    }

    pub fn inside(&self, p: V3) -> bool {
        let (from, to) = self.ends();
        let along = p[self.axis()];
        if along <= from || along >= to {
            return false;
        }
        match self {
            Made::Pushed { axis, outline, .. } => outline.inside(flat(*axis, p)),
            Made::Round { axis, at, r, .. } => {
                within(flat(*axis, p), *at, Self::radius(*r, from, to, along))
            }
        }
    }

    /// How far along the ray from `o` along `w` it crosses the skin of this body, and the planes of its ends.
    pub fn breaks(&self, o: V3, w: V3, out: &mut Vec<f64>) {
        let axis = self.axis();
        let (from, to) = self.ends();
        if w[axis].abs() > 1e-14 {
            out.push((from - o[axis]) / w[axis]);
            out.push((to - o[axis]) / w[axis]);
        }
        let (i, j) = across(axis);
        let (o2, w2) = ([o[i], o[j]], [w[i], w[j]]);
        match self {
            Made::Pushed { outline, .. } => outline.breaks(o2, w2, out),
            Made::Round { at, r, .. } => {
                // (u + t wu)² + (v + t wv)² = (r0 + s (o + t w - from))²: a cone, and a cylinder where s is 0.
                let s = if to - from < 1e-300 {
                    0.0
                } else {
                    (r[1] - r[0]) / (to - from)
                };
                let (u, v) = (o2[0] - at[0], o2[1] - at[1]);
                let (r0, rw) = (r[0] + s * (o[axis] - from), s * w[axis]);
                let a = w2[0] * w2[0] + w2[1] * w2[1] - rw * rw;
                let b = u * w2[0] + v * w2[1] - r0 * rw;
                let c = u * u + v * v - r0 * r0;
                if a.abs() < 1e-14 {
                    if b.abs() > 1e-14 {
                        out.push(-c / (2.0 * b));
                    }
                } else if b * b - a * c >= 0.0 {
                    let root = (b * b - a * c).sqrt();
                    out.push((-b - root) / a);
                    out.push((-b + root) / a);
                }
            }
        }
    }

    /// The box around it.
    pub fn reach(&self) -> (V3, V3) {
        let axis = self.axis();
        let (from, to) = self.ends();
        let (i, j) = across(axis);
        let (low2, high2) = match self {
            Made::Pushed { outline, .. } => outline.reach(),
            Made::Round { at, r, .. } => {
                let m = r[0].max(r[1]);
                ([at[0] - m, at[1] - m], [at[0] + m, at[1] + m])
            }
        };
        let (mut low, mut high) = ([0.0; 3], [0.0; 3]);
        (low[i], low[j], low[axis]) = (low2[0], low2[1], from);
        (high[i], high[j], high[axis]) = (high2[0], high2[1], to);
        (low, high)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lump {
    pub made: Made,
    pub does: Does,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Solid {
    pub lumps: Vec<Lump>,
    /// The box around all that is added.
    pub low: V3,
    pub high: V3,
}

impl Solid {
    pub fn of(lumps: Vec<Lump>) -> Self {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for lump in lumps.iter().filter(|l| l.does == Does::Add) {
            let (a, b) = lump.made.reach();
            for k in 0..3 {
                low[k] = low[k].min(a[k]);
                high[k] = high[k].max(b[k]);
            }
        }
        if lumps.iter().all(|l| l.does != Does::Add) {
            (low, high) = ([0.0; 3], [0.0; 3]);
        }
        Self { lumps, low, high }
    }

    /// Its longest side: what "small" is measured by.
    pub fn span(&self) -> f64 {
        (0..3)
            .map(|k| self.high[k] - self.low[k])
            .fold(0.0, f64::max)
    }

    pub fn inside(&self, p: V3) -> bool {
        inside(self.lumps.iter(), p)
    }

    /// Is more than `least` of the part on the ray from `o` along `w`, in one piece?
    pub fn blocked(&self, o: V3, w: V3, least: f64, breaks: &mut Vec<f64>) -> bool {
        blocked(self.lumps.iter(), o, w, least, breaks)
    }
}

/// Is the point in what these bodies make together?
pub fn inside<'a>(lumps: impl Iterator<Item = &'a Lump>, p: V3) -> bool {
    let mut added = false;
    for lump in lumps {
        match (lump.does, lump.made.inside(p)) {
            (Does::Add, is) => added |= is,
            (Does::Cut, true) | (Does::Keep, false) => return false,
            _ => {}
        }
    }
    added
}

/// Is more than `least` of what these bodies make on the ray from `o` along `w`, in one piece?
pub fn blocked<'a>(
    lumps: impl Iterator<Item = &'a Lump> + Clone,
    o: V3,
    w: V3,
    least: f64,
    breaks: &mut Vec<f64>,
) -> bool {
    breaks.clear();
    for lump in lumps.clone() {
        lump.made.breaks(o, w, breaks);
    }
    breaks.retain(|t| t.is_finite() && *t > 0.0);
    breaks.push(0.0);
    breaks.sort_by(f64::total_cmp);
    breaks.windows(2).any(|t| {
        let m = (t[0] + t[1]) / 2.0;
        let p = [o[0] + m * w[0], o[1] + m * w[1], o[2] + m * w[2]];
        t[1] - t[0] > least && inside(lumps.clone(), p)
    })
}

#[cfg(test)]
mod tests {
    use crate::part::{Does, Part, block, rod};

    #[test]
    fn a_hole_takes_its_room_out_of_a_block() {
        let part = Part {
            bodies: vec![
                block(30.0, 20.0, 10.0),
                rod(2, [10.0, 10.0], [6.0, 6.0], 0.0, 10.0, true),
            ],
        };
        let s = part.made(&[]);
        assert!(
            s.inside([20.0, 10.0, 5.0])
                && !s.inside([10.0, 10.0, 5.0])
                && !s.inside([31.0, 10.0, 5.0])
        );
        let mut b = Vec::new();
        assert!(s.blocked([-5.0, 10.0, 5.0], [1.0, 0.0, 0.0], 1e-6, &mut b));
        assert!(
            !s.blocked([10.0, 10.0, -5.0], [0.0, 0.0, 1.0], 1e-6, &mut b),
            "a look through the hole is free"
        );
        assert!((s.span() - 30.0).abs() < 1e-12);
    }

    /// A block that is an L from the front and has a corner off from above.
    #[test]
    fn what_is_kept_is_what_both_have() {
        let mut kept = block(20.0, 20.0, 10.0);
        kept.does = Does::Keep;
        let part = Part {
            bodies: vec![block(30.0, 20.0, 10.0), kept],
        };
        let s = part.made(&[]);
        assert!(s.inside([10.0, 10.0, 5.0]) && !s.inside([25.0, 10.0, 5.0]));
        let mut b = Vec::new();
        assert!(!s.blocked([25.0, -5.0, 5.0], [0.0, 1.0, 0.0], 1e-6, &mut b));
    }

    #[test]
    fn a_cone_is_as_wide_as_its_place_along_the_axis_says() {
        let s = Part {
            bodies: vec![rod(0, [0.0, 0.0], [20.0, 10.0], 0.0, 10.0, false)],
        }
        .made(&[]);
        assert!(
            s.inside([1.0, 9.0, 0.0])
                && !s.inside([9.0, 9.0, 0.0])
                && s.inside([9.0, 5.2, 0.0])
                && !s.inside([9.0, 5.6, 0.0])
        );
        let mut b = Vec::new();
        assert!(s.blocked([5.0, -20.0, 0.0], [0.0, 1.0, 0.0], 1e-6, &mut b));
        assert!(!s.blocked([9.0, -20.0, 5.6], [0.0, 1.0, 0.0], 1e-6, &mut b));
    }
}
