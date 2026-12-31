//! The views of the part that the sheet has, drawn from its edges: each piece seen or hidden. The builder compares them with
//! the lines of the drawing (`look::unlike` in the plugin). SolidCraft gives an importer no pictures of a part.
//! Provenance: original code; the fields of a picture are those that `plugin/src/build/look.rs` reads.

use crate::edges::{Piece, Skin};
use crate::mouth::Mouth;
use crate::path::{Path, go, unit};
use crate::solid::{P3, Solid, others};
use pdf2sc_plugin::build::page::Role;
use pdf2sc_plugin::build::sheet::Sheet;
use pdf2sc_plugin::build::sides::{runs, toward, upward};
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

/// mm: how far beside a place is looked past what stands before it.
const BESIDE: f64 = 2e-4;
/// mm: what stands so little before a place does not hide it. It is more than a steep face rises over `BESIDE`.
const BEFORE: f64 = 4e-3;
/// Places that are looked at along the longest side of the part.
const LOOKS: f64 = 400.0;

/// How one view looks at the part.
struct Eye {
    /// The axis along which it looks, and its sign towards the eye.
    way: usize,
    sign: f64,
    /// Which axis runs to the right and which one up, with their signs.
    right: (usize, f64),
    up: (usize, f64),
}

impl Eye {
    fn new(role: Role) -> Self {
        let (way, sign) = toward(role);
        let run = |k: usize| (runs(role)[k].0, upward(role, k));
        Eye {
            way,
            sign,
            right: run(0),
            up: run(1),
        }
    }

    fn at(&self, p: P3) -> [f64; 2] {
        [self.right, self.up].map(|(axis, sign)| p[axis] * sign)
    }

    /// Is there a way past what stands before this place?
    fn sees(&self, solid: &Solid, p: P3) -> bool {
        let depth = p[self.way] * self.sign + BEFORE;
        (0..8).any(|i| {
            let (sin, cos) = (f64::from(i) * TAU / 8.0 + 0.21).sin_cos();
            let [a, b] = others(self.way);
            let past = go(go(p, unit(a), BESIDE * cos), unit(b), BESIDE * sin);
            let before = |s: &[f64; 2]| s.iter().any(|end| end * self.sign > depth);
            !solid.along(past, self.way).iter().any(before)
        })
    }
}

/// The piece, cut where it goes behind something, and whether each part is seen.
fn split(eye: &Eye, solid: &Solid, piece: &Piece, step: f64) -> Vec<(Piece, bool)> {
    let sees = |t: f64| eye.sees(solid, piece.path.at(t));
    let n = (piece.long() / step).ceil().clamp(6.0, 2.0 * LOOKS) as usize;
    let at = |i: usize| piece.from + (piece.to - piece.from) * (i as f64 + 0.5) / n as f64;
    let mut out = Vec::new();
    let (mut from, mut is) = (piece.from, sees(at(0)));
    for i in 1..n {
        if sees(at(i)) == is {
            continue;
        }
        let (mut low, mut high) = (at(i - 1), at(i));
        while (high - low) * piece.path.speed() > 1e-5 {
            let middle = (low + high) / 2.0;
            if sees(middle) == is {
                low = middle;
            } else {
                high = middle;
            }
        }
        out.push((
            Piece {
                from,
                to: low,
                ..*piece
            },
            is,
        ));
        (from, is) = (high, !is);
    }
    out.push((Piece { from, ..*piece }, is));
    out
}

/// The mouth of a cross hole: along one of the two axes it lies on a circle, and across both it is a curve of its own, as many short
/// lines with the word `mouth`.
fn mouth(eye: &Eye, piece: &Piece, m: &Mouth) -> Option<(Vec<Value>, Vec<[f64; 2]>)> {
    if eye.way == m.hole.axis {
        let path = m.circle();
        return drawn(eye, &Piece { path, ..*piece });
    }
    let all: Vec<[f64; 2]> = m
        .pieces(piece.from, piece.to)
        .iter()
        .map(|p| eye.at(*p))
        .collect();
    if eye.way == m.across() {
        let lines = all
            .windows(2)
            .map(|p| json!({"type": "line", "a": p[0], "b": p[1], "mouth": true}));
        return Some((lines.collect(), all));
    }
    let ([a, b], centre, radius) = m.rim();
    let mut middle = [0.0; 3];
    (middle[a], middle[b]) = (centre[0], centre[1]);
    let middle = eye.at(middle);
    // From the middle of the mouth to both sides: it is less than half of the circle.
    let turn = |p: &[f64; 2]| (p[1] - middle[1]).atan2(p[0] - middle[0]);
    let first = turn(all.first()?);
    let off = |p: &[f64; 2]| (turn(p) - first + PI).rem_euclid(TAU) - PI;
    let low = all.iter().map(off).fold(0.0, f64::min);
    let high = all.iter().map(off).fold(0.0, f64::max);
    let arc = json!({"type": "arc", "center": middle, "radius": radius, "start": first + low, "sweep": high - low});
    (high - low > 1e-6).then_some((vec![arc], all))
}

/// The piece as the eye sees it: a line or an arc, with the places it reaches to. None when it is only a point.
fn drawn(eye: &Eye, piece: &Piece) -> Option<(Vec<Value>, Vec<[f64; 2]>)> {
    if let Path::Mouth(m) = &piece.path {
        return mouth(eye, piece, m);
    }
    let line = |a: [f64; 2], b: [f64; 2]| {
        let long = (a[0] - b[0]).hypot(a[1] - b[1]);
        (long > 1e-6).then(|| (vec![json!({"type": "line", "a": a, "b": b})], vec![a, b]))
    };
    let at = |t: f64| eye.at(piece.path.at(t));
    let Path::Circle {
        axis,
        centre,
        radius,
    } = piece.path
    else {
        return line(at(piece.from), at(piece.to));
    };
    let all: Vec<[f64; 2]> = piece.farthest().into_iter().map(|p| eye.at(p)).collect();
    if axis != eye.way {
        // From the side a circle is a straight line.
        let order = |a: &&[f64; 2], b: &&[f64; 2]| (a[0] + a[1]).total_cmp(&(b[0] + b[1]));
        return line(*all.iter().min_by(order)?, *all.iter().max_by(order)?);
    }
    let centre = eye.at(centre);
    let turn = |t: f64| {
        let p = at(t);
        (p[1] - centre[1]).atan2(p[0] - centre[0])
    };
    // The way round is the other one when the eye stands on the other side.
    let quarter = turn(piece.from + 0.1) - turn(piece.from);
    let sign = if quarter.rem_euclid(TAU) < 1.0 {
        1.0
    } else {
        -1.0
    };
    let arc = json!({
        "type": "arc", "center": centre, "radius": radius, "start": turn(piece.from),
        "sweep": sign * (piece.to - piece.from),
    });
    Some((vec![arc], all))
}

/// What one view shows of the part, or `None` when it has an edge that cannot be drawn.
fn shot(solid: &Solid, role: Role) -> Option<Value> {
    let eye = Eye::new(role);
    let skin = Skin::new(solid);
    let [low, high] = solid.ends;
    let size = (0..3).map(|k| high[k] - low[k]).fold(0.0, f64::max);
    let mut pieces = skin.edges()?;
    pieces.extend(skin.outlines(eye.way));
    let (mut lines, mut min, mut max) = (Vec::new(), [f64::MAX; 2], [f64::MIN; 2]);
    for piece in &pieces {
        for (part, seen) in split(&eye, solid, piece, size / LOOKS) {
            let Some((path, places)) = drawn(&eye, &part) else {
                continue;
            };
            for p in places {
                for k in 0..2 {
                    min[k] = min[k].min(p[k]);
                    max[k] = max[k].max(p[k]);
                }
            }
            let seen = if seen { "visible" } else { "hidden" };
            lines.push(json!({
                "source": {"tangent": piece.smooth}, "pieces": [{"visibility": seen, "path": path}],
            }));
        }
    }
    (!lines.is_empty()).then(|| json!({"boundary_mm": {"min": min, "max": max}, "lines": lines}))
}

/// The part in the views of the sheet, in their order. In the one that is a section, what stands before it is cut away.
pub fn shots(solid: &Solid, sheet: &Sheet) -> Option<Vec<Value>> {
    let all = sheet.views.iter().enumerate().map(|(i, view)| {
        let role = view.view().role;
        match sheet.section.filter(|s| s.view == i) {
            Some(s) => shot(&solid.without(s.axis, s.sign, s.at), role),
            None => shot(solid, role),
        }
    });
    all.collect()
}
