//! A part as the scoreboard (#301) counts it: its box, its volume, its middle of mass and its round holes, from the solid that this crate
//! reckons with, by straight lines through it. Only with the feature `score`.
//! Provenance: original code; school geometry.

use crate::model::How;
use crate::solid::{P3, Shape, Side, Solid, Span, others};
use crate::tried::Tried;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A round hole: the axis that it runs along, its middle in the two others, how wide, from where to where.
#[derive(Clone, Debug)]
pub struct Hole {
    pub axis: usize,
    pub at: [f64; 2],
    pub wide: f64,
    pub reach: [f64; 2],
}

/// A part in mm. Its lowest corner is at zero.
#[derive(Clone, Debug)]
pub struct Made {
    /// `turned`, `flat` or `block`.
    pub kind: &'static str,
    pub long: P3,
    pub volume: f64,
    pub middle: P3,
    pub holes: Vec<Hole>,
    /// The name of the design says CHECK.
    pub check: bool,
    /// What is asked about its sizes.
    pub asked: Vec<String>,
    /// What the sheet does not say and was taken as it usually is, in the words of the builder.
    pub assumed: Vec<String>,
    /// The report: its first line, and each row.
    pub told: Vec<String>,
    /// The sizes of the design, each with its comment: its limits stand there.
    pub sizes: Vec<[String; 2]>,
}

/// So many lines through the part, one beside the other.
const N: f64 = 160.0;

/// Where its faces, its edges and the middles of its rounds are, along one axis.
fn breaks(solid: &Solid, k: usize) -> Vec<f64> {
    let mut out = vec![solid.ends[0][k], solid.ends[1][k]];
    for (shape, _) in &solid.shapes {
        match shape {
            Shape::Long { axis, reach, .. } if *axis == k => out.extend(reach),
            Shape::Long { axis, sides, .. } => {
                let u = usize::from(others(*axis)[1] == k);
                for side in sides {
                    match *side {
                        Side::Line(p, q) => out.extend([p[u], q[u]]),
                        Side::Arc { centre, radius, .. } => {
                            out.extend([-radius, 0.0, radius].map(|r| centre[u] + r));
                        }
                    }
                }
            }
            Shape::Around(sides) => {
                let u = usize::from(k > 0);
                let [low, high] = crate::solid::ends(sides);
                out.extend([low[u], high[u], -low[u], -high[u]]);
                for side in sides {
                    if let Side::Line(p, q) = side {
                        out.extend([p[u], q[u], -p[u], -q[u]]);
                    }
                }
            }
            Shape::Mouth { axis, reach, .. } if *axis == k => out.extend(reach),
            Shape::Mouth { .. } | Shape::Half { .. } => {}
        }
    }
    out.retain(|n| (solid.ends[0][k]..=solid.ends[1][k]).contains(n));
    out.sort_by(f64::total_cmp);
    out
}

/// Places along one axis, and how much of it each stands for. None is at a face, and between two faces there are some.
fn places(solid: &Solid, k: usize) -> Vec<[f64; 2]> {
    let (all, long) = (breaks(solid, k), solid.ends[1][k] - solid.ends[0][k]);
    let mut out = Vec::new();
    for pair in all.windows(2).filter(|w| w[1] - w[0] > 1e-7) {
        let n = (N * (pair[1] - pair[0]) / long).ceil().max(6.0);
        let step = (pair[1] - pair[0]) / n;
        out.extend((0..n as usize).map(|i| [pair[0] + (i as f64 + 0.5) * step, step]));
    }
    out
}

/// Lines through the solid along `way`: the place of each in the two others, how much area it stands for, and its parts inside.
fn rays(solid: &Solid, way: usize) -> Vec<(P3, f64, Vec<Span>)> {
    let [a, b] = others(way);
    let (first, second) = (places(solid, a), places(solid, b));
    let pairs = first
        .iter()
        .flat_map(|x| second.iter().map(move |y| (x, y)));
    let one = |([x, w], [y, v]): (&[f64; 2], &[f64; 2])| {
        let mut p = [0.0; 3];
        (p[a], p[b]) = (*x, *y);
        (p, w * v, solid.along(p, way))
    };
    pairs.map(one).collect()
}

/// Its least and its greatest place. `ends` of the solid can be farther out, for an arc in its outline. Of a round the line that goes
/// farthest is looked for in smaller and smaller steps.
fn reach(solid: &Solid) -> [P3; 2] {
    let mut out = [[0.0; 3]; 2];
    for way in [0, 1, 2] {
        let all = rays(solid, way);
        for (i, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let far = |spans: &[Span]| {
                let ends = spans.iter().map(|s| s[i] * sign);
                ends.fold(f64::NEG_INFINITY, f64::max)
            };
            let first = all.iter().max_by(|a, b| far(&a.2).total_cmp(&far(&b.2)));
            let Some((mut p, _, spans)) = first.cloned() else {
                continue;
            };
            let (mut best, [a, b]) = (far(&spans), others(way));
            let mut step = [a, b].map(|k| (solid.ends[1][k] - solid.ends[0][k]) / N);
            for _ in 0..40 {
                let before = p;
                for (u, v) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    let mut q = before;
                    (q[a], q[b]) = (q[a] + u * step[0], q[b] + v * step[1]);
                    let its = far(&solid.along(q, way));
                    if its > best {
                        (best, p) = (its, q);
                    }
                }
                if p == before {
                    step = step.map(|n| n / 2.0);
                }
            }
            out[i][way] = best * sign;
        }
    }
    out
}

/// The volume and the middle of mass, by many lines through it, along the axis that the fewest rounds have: a line across a round says
/// how wide it is there, and one along it only whether it is in it.
fn weighed(solid: &Solid) -> (f64, P3) {
    let rounds = |way: usize| {
        let of = |shape: &Shape| match shape {
            Shape::Long { axis, sides, .. } if *axis == way => {
                let arcs = sides.iter().filter(|s| matches!(s, Side::Arc { .. }));
                arcs.count()
            }
            Shape::Mouth { axis, .. } => usize::from(*axis == way),
            Shape::Around(_) => usize::from(way == 0),
            _ => 0,
        };
        solid
            .shapes
            .iter()
            .map(|(shape, _)| of(shape))
            .sum::<usize>()
    };
    let way = (0..3).min_by_key(|way| rounds(*way)).unwrap_or(0);
    let (mut sum, mut all) = (0.0, [0.0; 3]);
    for (mut p, area, spans) in rays(solid, way) {
        for [a, b] in spans {
            let piece = (b - a) * area;
            p[way] = (a + b) / 2.0;
            sum += piece;
            (0..3).for_each(|k| all[k] += piece * p[k]);
        }
    }
    (sum, all.map(|n| n / sum))
}

/// The circles among these sides: a cut can have several, for holes that are alike.
fn circles(sides: &[Side]) -> Vec<([f64; 2], f64)> {
    let one = |side: &Side| match *side {
        Side::Arc {
            centre,
            radius,
            sweep,
            ..
        } if sweep > TAU - 1e-6 => Some((centre, radius)),
        _ => None,
    };
    sides.iter().filter_map(one).collect()
}

/// The rounds that are cut out of it, each as far as there is something to cut.
fn holes(solid: &Solid, low: P3) -> Vec<Hole> {
    let is_round = |(shape, how): &(Shape, How)| {
        let round =
            matches!(shape, Shape::Long { sides, .. } if circles(sides).len() == sides.len());
        *how == How::Cut && round
    };
    let (mut whole, mut out) = (solid.clone(), Vec::new());
    whole.shapes.retain(|one| !is_round(one));
    for (shape, _) in solid.shapes.iter().filter(|one| is_round(one)) {
        let Shape::Long { axis, sides, reach } = shape else {
            continue;
        };
        let (axis, [a, b]) = (*axis, others(*axis));
        for (centre, radius) in circles(sides) {
            let mut p = [0.0; 3];
            (p[a], p[b]) = (centre[0], centre[1]);
            for [from, to] in whole.along(p, axis) {
                let (from, to) = (from.max(reach[0]), to.min(reach[1]));
                if to > from + 1e-6 {
                    out.push(Hole {
                        axis,
                        at: [centre[0] - low[a], centre[1] - low[b]],
                        wide: 2.0 * radius,
                        reach: [from - low[axis], to - low[axis]],
                    });
                }
            }
        }
    }
    out
}

pub(super) fn made(tried: &Tried, report: &Value) -> Made {
    let (built, solid) = (&tried.built, &tried.built.solid);
    let (volume, middle) = weighed(solid);
    let [low, high] = reach(solid);
    let kind = match solid.shapes.first() {
        Some((Shape::Around(_), _)) => "turned",
        _ if tried.guesses.plate.is_some() => "flat",
        _ => "block",
    };
    let word = |p: &Value, key: &str| p[key].as_str().unwrap_or_default().to_string();
    let rows = report["items"].as_array().into_iter().flatten();
    let rows = rows.filter_map(|r| r["message"].as_str());
    let first = report["summary"].as_str().into_iter();
    Made {
        kind,
        long: [0, 1, 2].map(|k| high[k] - low[k]),
        volume,
        middle: [0, 1, 2].map(|k| middle[k] - low[k]),
        holes: holes(solid, low),
        check: !tried.guesses.is_sure(built),
        asked: built.params.checks.iter().map(|c| c.row()).collect(),
        assumed: built.assumed.clone(),
        told: first.chain(rows).map(str::to_string).collect(),
        sizes: built
            .params
            .all
            .iter()
            .map(|p| [word(p, "expr"), word(p, "comment")])
            .collect(),
    }
}

impl Made {
    /// For a judge that shares no code with this crate.
    pub fn json(&self) -> Value {
        let hole =
            |h: &Hole| json!({ "axis": h.axis, "at": h.at, "wide": h.wide, "reach": h.reach });
        let holes: Vec<Value> = self.holes.iter().map(hole).collect();
        json!({
            "kind": self.kind, "long": self.long, "volume": self.volume, "middle": self.middle, "holes": holes,
            "check": self.check, "asked": self.asked, "told": self.told,
        })
    }
}
