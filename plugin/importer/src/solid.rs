//! The part as its features say it, without SolidCraft: which places are inside, and where a straight line along an axis runs
//! through it.
//! Provenance: original code; plane geometry, and sets of places that are joined, kept and cut (constructive solid geometry).

use crate::cutters::shapes;
use crate::model::{Feature, How};
use std::f64::consts::TAU;

pub type P3 = [f64; 3];
/// From where to where, along a line.
pub type Span = [f64; 2];

/// Farther than any part is large, in mm.
pub const FAR: f64 = 1e9;

/// A side of a profile, in the two axes that its plane has, in the order x, y, z. An arc runs counter-clockwise.
#[derive(Clone, Copy, Debug)]
pub enum Side {
    Line([f64; 2], [f64; 2]),
    Arc {
        centre: [f64; 2],
        radius: f64,
        from: f64,
        sweep: f64,
    },
}

/// Where the line on which coordinate `1 - k` is `at` crosses these sides, by coordinate `k`, in order.
fn crossings(sides: &[Side], k: usize, at: f64) -> Vec<f64> {
    let mut out = Vec::new();
    each_crossing(sides, k, at, |place| out.push(place));
    out.sort_by(f64::total_cmp);
    out
}

fn each_crossing(sides: &[Side], k: usize, at: f64, mut found: impl FnMut(f64)) {
    for side in sides {
        match *side {
            Side::Line(p, q) => {
                let (a, b) = (p[1 - k], q[1 - k]);
                if (a > at) != (b > at) {
                    found(p[k] + (q[k] - p[k]) * (at - a) / (b - a));
                }
            }
            Side::Arc {
                centre,
                radius,
                from,
                sweep,
            } => {
                let off = at - centre[1 - k];
                if off.abs() >= radius {
                    continue;
                }
                let half = (radius * radius - off * off).sqrt();
                for along in [-half, half] {
                    let turn = if k == 0 {
                        off.atan2(along)
                    } else {
                        along.atan2(off)
                    };
                    if (turn - from).rem_euclid(TAU) < sweep {
                        found(centre[k] + along);
                    }
                }
            }
        }
    }
}

/// One feature, or what is cut away for a section.
#[derive(Clone, Debug)]
pub enum Shape {
    /// Along `axis`, from where to where.
    Long {
        axis: usize,
        sides: Vec<Side>,
        reach: Span,
    },
    /// Around the axis X: the sides are given along it and away from it.
    Around(Vec<Side>),
    /// The chamfer around the mouth of a hole, or the point of a drill: at a place p along `axis` its radius is `start` + `grow` * p.
    Mouth {
        axis: usize,
        centre: [f64; 2],
        start: f64,
        grow: f64,
        reach: Span,
    },
    /// All beyond `at` on the side of `sign`.
    Half { axis: usize, sign: f64, at: f64 },
}

/// The two other axes, in order.
pub fn others(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

fn pairs(all: &[f64]) -> Vec<Span> {
    all.as_chunks().0.to_vec()
}

impl Shape {
    fn has(&self, p: P3) -> bool {
        let beyond = |sides: &[Side], [u, v]: [f64; 2]| {
            let mut inside = false;
            each_crossing(sides, 0, v, |x| inside ^= x > u);
            inside
        };
        match self {
            Shape::Long { axis, sides, reach } => {
                let [a, b] = others(*axis);
                p[*axis] > reach[0] && p[*axis] < reach[1] && beyond(sides, [p[a], p[b]])
            }
            Shape::Around(sides) => beyond(sides, [p[0], p[1].hypot(p[2])]),
            Shape::Mouth {
                axis,
                centre,
                start,
                grow,
                reach,
            } => {
                let [a, b] = others(*axis);
                let far = (p[a] - centre[0]).hypot(p[b] - centre[1]);
                p[*axis] > reach[0] && p[*axis] < reach[1] && far < start + grow * p[*axis]
            }
            Shape::Half { axis, sign, at } => (p[*axis] - at) * sign > 0.0,
        }
    }

    /// The parts of the line through `p` along `way` that are inside.
    fn along(&self, p: P3, way: usize) -> Vec<Span> {
        match self {
            Shape::Half { axis, .. } if *axis != way => {
                Vec::from_iter(self.has(p).then_some([-FAR, FAR]))
            }
            Shape::Half { sign, at, .. } if *sign > 0.0 => vec![[*at, FAR]],
            Shape::Half { at, .. } => vec![[-FAR, *at]],
            Shape::Long { axis, reach, .. } if *axis == way => {
                let mut inside = p;
                inside[way] = (reach[0] + reach[1]) / 2.0;
                Vec::from_iter(self.has(inside).then_some(*reach))
            }
            Shape::Long { axis, sides, reach } => {
                if p[*axis] <= reach[0] || p[*axis] >= reach[1] {
                    return Vec::new();
                }
                let two = others(*axis);
                let k = usize::from(two[1] == way);
                pairs(&crossings(sides, k, p[two[1 - k]]))
            }
            Shape::Mouth {
                axis,
                centre,
                start,
                grow,
                reach,
            } => {
                let [a, b] = others(*axis);
                let off = [p[a] - centre[0], p[b] - centre[1]];
                let span = if *axis == way {
                    // As wide as the line is away from the middle.
                    let at = (off[0].hypot(off[1]) - start) / grow;
                    if *grow > 0.0 {
                        [at.max(reach[0]), reach[1]]
                    } else {
                        [reach[0], at.min(reach[1])]
                    }
                } else if p[*axis] <= reach[0] || p[*axis] >= reach[1] {
                    return Vec::new();
                } else {
                    let k = usize::from(b == way);
                    let r = start + grow * p[*axis];
                    let half = (r * r - off[1 - k] * off[1 - k]).max(0.0).sqrt();
                    [centre[k] - half, centre[k] + half]
                };
                Vec::from_iter((span[1] > span[0]).then_some(span))
            }
            Shape::Around(sides) if way == 0 => pairs(&crossings(sides, 0, p[1].hypot(p[2]))),
            Shape::Around(sides) => {
                let off = p[3 - way];
                let mut out = Vec::new();
                for [from, to] in pairs(&crossings(sides, 1, p[0])) {
                    if to <= off.abs() {
                        continue;
                    }
                    let far = |r: f64| (r * r - off * off).max(0.0).sqrt();
                    if from <= off.abs() {
                        out.push([-far(to), far(to)]);
                    } else {
                        out.extend([[-far(to), -far(from)], [far(from), far(to)]]);
                    }
                }
                out.sort_by(|a: &Span, b| a[0].total_cmp(&b[0]));
                out
            }
        }
    }
}

/// What both lists have (`cut`: what only the first one has). Both are in order, and their parts do not touch.
fn both(a: &[Span], b: &[Span], cut: bool) -> Vec<Span> {
    let mut out = Vec::new();
    for &[from, to] in a {
        let mut at = from;
        for &[low, high] in b.iter().filter(|s| s[1] > from && s[0] < to) {
            if cut {
                out.push([at, low]);
                at = high;
            } else {
                out.push([low.max(from), high.min(to)]);
            }
        }
        if cut {
            out.push([at, to]);
        }
    }
    out.retain(|s| s[1] > s[0]);
    out
}

/// What one of the lists has or both. Parts that touch become one.
fn joined(a: &[Span], b: &[Span]) -> Vec<Span> {
    /// mm: two ends that are one place.
    const TOUCH: f64 = 1e-9;
    let mut all = [a, b].concat();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<Span> = Vec::new();
    for [from, to] in all {
        match out.last_mut().filter(|last| from <= last[1] + TOUCH) {
            Some(last) => last[1] = last[1].max(to),
            None => out.push([from, to]),
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Solid {
    pub shapes: Vec<(Shape, How)>,
    /// Its least and its greatest place.
    pub ends: [P3; 2],
}

/// The least and the greatest place of some sides.
pub fn ends(sides: &[Side]) -> [[f64; 2]; 2] {
    let mut out = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    let mut add = |p: [f64; 2]| {
        for k in 0..2 {
            out[0][k] = out[0][k].min(p[k]);
            out[1][k] = out[1][k].max(p[k]);
        }
    };
    for side in sides {
        match *side {
            Side::Line(p, q) => [p, q].into_iter().for_each(&mut add),
            // A little more than an arc has is no harm: other shapes and `seen` say what is there.
            Side::Arc { centre, radius, .. } => {
                add(centre.map(|c| c - radius));
                add(centre.map(|c| c + radius));
            }
        }
    }
    out
}

/// The least and the greatest place of a shape that adds to the part.
fn box_of(shape: &Shape) -> Option<[P3; 2]> {
    match shape {
        Shape::Long { axis, sides, reach } => {
            let ([low, high], [a, b]) = (ends(sides), others(*axis));
            let mut out = [[0.0; 3]; 2];
            for (i, side) in [low, high].into_iter().enumerate() {
                out[i][*axis] = reach[i];
                (out[i][a], out[i][b]) = (side[0], side[1]);
            }
            Some(out)
        }
        Shape::Around(sides) => {
            let [low, high] = ends(sides);
            let r = high[1];
            Some([[low[0], -r, -r], [high[0], r, r]])
        }
        Shape::Mouth { .. } | Shape::Half { .. } => None,
    }
}

impl Solid {
    /// None when a feature is not one that this module knows.
    pub fn new(features: &[Feature]) -> Option<Self> {
        let shapes: Option<Vec<_>> = features.iter().map(shapes).collect();
        let shapes = shapes?.concat();
        let mut box_ = box_of(&shapes.first()?.0)?;
        // What is raised from the body can be higher than that (#362).
        for (shape, _) in shapes.iter().filter(|s| s.1 == How::Join) {
            let more = box_of(shape)?;
            for k in 0..3 {
                box_[0][k] = box_[0][k].min(more[0][k]);
                box_[1][k] = box_[1][k].max(more[1][k]);
            }
        }
        Some(Solid { shapes, ends: box_ })
    }

    pub fn has(&self, p: P3) -> bool {
        self.shapes
            .iter()
            .fold(false, |is, (shape, how)| match how {
                How::New => shape.has(p),
                How::Keep => is && shape.has(p),
                How::Cut => is && !shape.has(p),
                How::Join => is || shape.has(p),
            })
    }

    /// The parts of the line through `p` along `way` that are inside.
    pub fn along(&self, p: P3, way: usize) -> Vec<Span> {
        let mut out: Vec<Span> = Vec::new();
        for (shape, how) in &self.shapes {
            let its = shape.along(p, way);
            if *how == How::Cut && its.is_empty() {
                // Most cuts are beside the line. The same as `both` makes of it, without a new list (#288).
                out.retain(|s| s[1] > s[0]);
                continue;
            }
            out = match how {
                How::New => its,
                How::Keep => both(&out, &its, false),
                How::Cut => both(&out, &its, true),
                How::Join => joined(&out, &its),
            };
        }
        out
    }

    /// The part without what stands on the side of `sign` beyond `at`: what a section shows.
    pub fn without(&self, axis: usize, sign: f64, at: f64) -> Self {
        let mut out = self.clone();
        out.shapes.push((Shape::Half { axis, sign, at }, How::Cut));
        out
    }
}
