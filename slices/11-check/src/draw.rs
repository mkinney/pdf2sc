//! Draws the part again as one view shows it: each line that it has from there, seen or hidden. No CAD program.
//! One rule for all shapes. Along each curve where the part can have a line, points are asked two things. Is there an edge:
//! on a small ring around the point, across the curve, the part fills neither all nor nothing nor just one half. Is it seen:
//! from one of the empty places of that ring the way to the eye is free. Where the answer changes along a curve, the place
//! is found by halving.
//! Provenance: original code. That a line is found by asking points and seen by a ray to the eye is common knowledge of
//! computer graphics (ray casting); the ring is our own.

use crate::curves::{Cand, Curve, edges, turns};
use crate::few::{Boxes, Few};
use crate::flat::{Path, Piece, tidy};
use crate::geo::{FULL, P2, V3, across, add, cross, dot, far, times};
use crate::outline::Outline;
use crate::part::Does;
use crate::solid::{Lump, Made, Solid};
use std::ops::Range;
use std::sync::LazyLock;

/// How a view looks at the part: what of the room goes to the right on the paper, and what goes up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub right: V3,
    pub up: V3,
}

impl Frame {
    pub const FRONT: Self = Self {
        right: [1.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
    };
    pub const ABOVE: Self = Self {
        right: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
    };
    pub const RIGHT: Self = Self {
        right: [0.0, 1.0, 0.0],
        up: [0.0, 0.0, 1.0],
    };
    pub const LEFT: Self = Self {
        right: [0.0, -1.0, 0.0],
        up: [0.0, 0.0, 1.0],
    };

    /// From the part to the eye.
    pub fn to_eye(&self) -> V3 {
        cross(self.right, self.up)
    }

    pub fn flat(&self, p: V3) -> P2 {
        [dot(p, self.right), dot(p, self.up)]
    }

    /// Does it look along an axis of the room, with the two others level and upright on the paper?
    pub fn is_plain(&self) -> bool {
        let one = |w: V3| {
            w.iter().filter(|n| n.abs() > 1e-9).count() == 1 && (dot(w, w) - 1.0).abs() < 1e-9
        };
        one(self.right) && one(self.up) && dot(self.right, self.up).abs() < 1e-9
    }

    /// From which side it looks, in a word.
    pub fn name(&self) -> &'static str {
        let e = self.to_eye();
        match (0..3).find(|&k| e[k].abs() > 0.5) {
            Some(0) if e[0] > 0.0 => "right",
            Some(0) => "left",
            Some(1) if e[1] > 0.0 => "back",
            Some(1) => "front",
            Some(2) if e[2] > 0.0 => "top",
            Some(2) => "bottom",
            _ => "slanted",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Drawn {
    /// In the unit of the part: the first number to the right, the second one up.
    pub pieces: Vec<Piece>,
    /// The edges with a slight bend: a sheet may show them or leave them out.
    pub slight: Vec<Piece>,
    /// Two bodies meet in a curve that is no line and no circle, or the view is aslant: lines may be missing.
    pub cannot: bool,
}

/// The part without all that is nearer to the eye than `at` (counted along the way to the eye): what a section shows.
pub fn cut_open(solid: &Solid, frame: &Frame, at: f64) -> Solid {
    let e = frame.to_eye();
    let Some(axis) = (0..3).find(|&k| e[k].abs() > 0.5) else {
        return solid.clone();
    };
    let room = solid.span() + 1.0;
    let (from, to) = if e[axis] > 0.0 {
        (at, solid.high[axis] + room)
    } else {
        (solid.low[axis] - room, -at)
    };
    let (i, j) = across(axis);
    let (a, b) = (
        [solid.low[i] - room, solid.low[j] - room],
        [solid.high[i] + room, solid.high[j] + room],
    );
    let outline = Outline::of(&[(a, 0.0), ([b[0], a[1]], 0.0), (b, 0.0), ([a[0], b[1]], 0.0)]);
    let mut lumps = solid.lumps.clone();
    lumps.push(Lump {
        made: Made::Pushed {
            axis,
            outline,
            from,
            to,
        },
        does: Does::Cut,
    });
    Solid {
        lumps,
        low: solid.low,
        high: solid.high,
    }
}

const RING: usize = 32;

/// The ring's places, each as its two shares across the curve.
static PLACES: LazyLock<[(f64, f64); RING]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        // Not along a face that stands square or at 45 degrees to the axes.
        let a = place(i as f64);
        (a.cos(), a.sin())
    })
});

/// Radians along the ring.
fn place(i: f64) -> f64 {
    0.1234 + i * FULL / RING as f64
}

/// Degrees: an edge with less of a bend may be left out, as in SolidCraft's picture of a part (look_bend.rs of the builder has the
/// same two numbers), and with less than the first one it is no edge.
const SLIGHT: Range<f64> = 0.3..10.0;

/// How much the face bends that goes through the middle of a ring, where the ring changes twice: in degrees, 0 for a flat one.
fn bend(filled: &[bool; RING], ask: impl Fn(f64) -> bool) -> f64 {
    let changes = (0..RING).filter(|&i| filled[i] != filled[(i + 1) % RING]);
    let ends = changes.map(|i| {
        let (mut low, mut high) = (i as f64, i as f64 + 1.0);
        for _ in 0..8 {
            let m = (low + high) / 2.0;
            if ask(place(m)) == filled[i] {
                low = m;
            } else {
                high = m;
            }
        }
        place((low + high) / 2.0)
    });
    let apart = ends.fold(0.0, |gone, a| a - gone);
    (apart - FULL / 2.0).abs().to_degrees()
}

/// What the part has at a point of a curve: nothing, or a line that is seen (true) or hidden, and whether its bend is slight.
fn look(
    few: &Few,
    p: V3,
    along: V3,
    turn: bool,
    to_eye: V3,
    near: f64,
    breaks: &mut Vec<f64>,
) -> Option<(bool, bool)> {
    // Two ways across the curve.
    let k = (0..3)
        .min_by(|&a, &b| along[a].abs().total_cmp(&along[b].abs()))
        .unwrap_or(0);
    let mut other = [0.0; 3];
    other[k] = 1.0;
    let u = crate::geo::unit(cross(along, other));
    let v = cross(along, u);
    let mut filled = [false; RING];
    let mut ways = [[0.0; 3]; RING];
    for (i, (cos, sin)) in PLACES.iter().enumerate() {
        ways[i] = add(times(u, *cos), times(v, *sin));
        filled[i] = few.inside(add(p, times(ways[i], near)));
    }
    let count = filled.iter().filter(|f| **f).count();
    if count == 0 || count == RING {
        return None;
    }
    let changes = (0..RING)
        .filter(|&i| filled[i] != filled[(i + 1) % RING])
        .count();
    let ask = |a: f64| {
        let way = add(times(u, a.cos()), times(v, a.sin()));
        few.inside(add(p, times(way, near)))
    };
    let face = !turn && changes == 2 && count.abs_diff(RING / 2) <= 1;
    let bent = if face { bend(&filled, ask) } else { SLIGHT.end };
    if bent < SLIGHT.start {
        return None; // a face, flat or round, goes through here: no edge
    }
    let seen = (0..RING).any(|i| {
        !filled[i] && !few.blocked(add(p, times(ways[i], near)), to_eye, 4.0 * near, breaks)
    });
    Some((seen, bent < SLIGHT.end))
}

/// A round in four quarters, so that each piece of it runs one way on the paper also when it is seen from the side.
fn quarters(curve: &Curve) -> Vec<Curve> {
    match *curve {
        Curve::Line { .. } => vec![curve.clone()],
        Curve::Ring {
            c,
            axis,
            r,
            from,
            sweep,
        } => {
            let (begin, gone) = if sweep < 0.0 {
                (from + sweep, -sweep)
            } else {
                (from, sweep)
            };
            let quarter = FULL / 4.0;
            let mut out = Vec::new();
            let mut a = begin;
            while a < begin + gone - 1e-12 {
                let b = (((a / quarter) + 1e-9).floor() * quarter + quarter).min(begin + gone);
                out.push(Curve::Ring {
                    c,
                    axis,
                    r,
                    from: a,
                    sweep: b - a,
                });
                a = b;
            }
            out
        }
    }
}

fn on_paper(curve: &Curve, s0: f64, s1: f64, frame: &Frame, small: f64) -> Option<Path> {
    let (a, b) = (frame.flat(curve.at(s0)), frame.flat(curve.at(s1)));
    match *curve {
        Curve::Ring {
            c, axis, r, sweep, ..
        } if frame.to_eye()[axis].abs() > 0.5 => {
            let (c, m) = (frame.flat(c), frame.flat(curve.at((s0 + s1) / 2.0)));
            let from = (a[1] - c[1]).atan2(a[0] - c[0]);
            let way = ((a[0] - c[0]) * (m[1] - c[1]) - (a[1] - c[1]) * (m[0] - c[0])).signum();
            Some(Path::Arc {
                c,
                r,
                from,
                sweep: way * sweep.abs() * (s1 - s0),
            })
        }
        _ => (far(a, b) > small).then_some(Path::Line { a, b }),
    }
}

/// The view of a part from one side.
pub fn draw(solid: &Solid, frame: &Frame) -> Drawn {
    if !frame.is_plain() {
        return Drawn {
            cannot: true,
            ..Drawn::default()
        };
    }
    let to_eye = frame.to_eye();
    let span = solid.span();
    if span <= 0.0 {
        return Drawn::default();
    }
    let (near, small) = (span * 1e-5, span * 1e-6);
    let (mut cands, cannot) = edges(solid);
    cands.extend(turns(solid, to_eye));
    let boxes = Boxes::of(solid);
    let (mut pieces, mut slight) = (Vec::new(), Vec::new());
    let mut breaks = Vec::new();
    for Cand { curve, of, turn } in &cands {
        for part in quarters(curve) {
            let l = part.long();
            // What stands end on to the eye is a point on the paper.
            if l < 4.0 * near || on_paper(&part, 0.0, 1.0, frame, small).is_none() {
                continue;
            }
            let n = ((l / (span / 150.0)).ceil() as usize).clamp(6, 160);
            // A quarter of a round runs from one corner of its box to the other, as a line does.
            let few = boxes.few(part.at(0.0), part.at(1.0), 2.0 * near, to_eye);
            let mut ask = |s: f64| {
                look(
                    &few,
                    part.at(s),
                    part.along(s),
                    *turn,
                    to_eye,
                    near,
                    &mut breaks,
                )
            };
            let at = |i: usize| (i as f64 + 0.5) / n as f64;
            let said: Vec<Option<(bool, bool)>> = (0..n).map(|i| ask(at(i))).collect();
            let mut begin = 0.0;
            for i in 0..n {
                let end = if i + 1 == n {
                    1.0
                } else if said[i + 1] == said[i] {
                    continue;
                } else {
                    let (mut low, mut high) = (at(i), at(i + 1));
                    for _ in 0..16 {
                        let m = (low + high) / 2.0;
                        if ask(m) == said[i] { low = m } else { high = m }
                    }
                    (low + high) / 2.0
                };
                if let (Some((seen, bent)), Some(path)) =
                    (said[i], on_paper(&part, begin, end, frame, small))
                {
                    let all = if bent { &mut slight } else { &mut pieces };
                    all.push(Piece {
                        path,
                        seen,
                        of: *of,
                    });
                }
                begin = end;
            }
        }
    }
    Drawn {
        pieces: tidy(&pieces, small * 10.0),
        slight: tidy(&slight, small * 10.0),
        cannot,
    }
}
