//! Where a part can have a line: the edges of each body by itself, where the skins of two bodies meet, and where a round
//! turns away from the eye. More than there is: `draw` asks at each point whether the part has an edge there. Skins are met by
//! pairs, and only what gives a straight line or a circle is taken; another curve is refused, and the caller says so. That
//! idea is the one of plugin/importer/src/meet.rs (by its description; the code here is written anew).
//! Provenance: original code; school geometry.

use crate::geo::{FULL, P2, V3, across, flat, lift, on_arc};
use crate::meets::{odd, overlap, sides_meet};
use crate::outline::Edge;
use crate::solid::{Made, Solid};

#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    Line {
        a: V3,
        b: V3,
    },
    /// Around `c`, in the plane across `axis`; the angle counts from the lower of the two other axes to the higher one.
    Ring {
        c: V3,
        axis: usize,
        r: f64,
        from: f64,
        sweep: f64,
    },
}

impl Curve {
    /// The point at the share `s` of its length, 0 to 1.
    pub fn at(&self, s: f64) -> V3 {
        match *self {
            Curve::Line { a, b } => [
                a[0] + s * (b[0] - a[0]),
                a[1] + s * (b[1] - a[1]),
                a[2] + s * (b[2] - a[2]),
            ],
            Curve::Ring {
                c,
                axis,
                r,
                from,
                sweep,
            } => {
                let (i, j) = across(axis);
                let mut p = c;
                p[i] += r * (from + s * sweep).cos();
                p[j] += r * (from + s * sweep).sin();
                p
            }
        }
    }

    /// The way it runs there, one long.
    pub fn along(&self, s: f64) -> V3 {
        match *self {
            Curve::Line { a, b } => crate::geo::unit(crate::geo::sub(b, a)),
            Curve::Ring {
                axis, from, sweep, ..
            } => {
                let (i, j) = across(axis);
                let mut w = [0.0; 3];
                w[i] = -(from + s * sweep).sin();
                w[j] = (from + s * sweep).cos();
                w
            }
        }
    }

    pub fn long(&self) -> f64 {
        match *self {
            Curve::Line { a, b } => crate::geo::long(crate::geo::sub(b, a)),
            Curve::Ring { r, sweep, .. } => r * sweep.abs(),
        }
    }
}

/// A curve that may be a line of the part; `of`: the body that it comes from; `turn`: a round turns away from the eye there.
#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub curve: Curve,
    pub of: usize,
    pub turn: bool,
}

fn lifted(axis: usize, edge: &Edge, h: f64) -> Curve {
    match *edge {
        Edge::Line { a, b } => Curve::Line {
            a: lift(axis, a, h),
            b: lift(axis, b, h),
        },
        Edge::Arc { c, r, from, sweep } => Curve::Ring {
            c: lift(axis, c, h),
            axis,
            r,
            from,
            sweep,
        },
    }
}

fn upright(axis: usize, p: P2, from: f64, to: f64) -> Curve {
    Curve::Line {
        a: lift(axis, p, from),
        b: lift(axis, p, to),
    }
}

/// The edges that the part can have from any side, and whether two skins meet in a curve that this check cannot draw.
pub fn edges(solid: &Solid) -> (Vec<Cand>, bool) {
    let tiny = solid.span() * 1e-9;
    let mut out = Vec::new();
    let mut cannot = false;
    let mut planes: Vec<(usize, f64)> = Vec::new();
    for (of, lump) in solid.lumps.iter().enumerate() {
        let mut push = |curve| {
            out.push(Cand {
                curve,
                of,
                turn: false,
            })
        };
        let axis = lump.made.axis();
        let (from, to) = lump.made.ends();
        planes.extend([(axis, from), (axis, to)]);
        match &lump.made {
            Made::Pushed { outline, .. } => {
                let (i, j) = across(axis);
                for edge in &outline.edges {
                    push(lifted(axis, edge, from));
                    push(lifted(axis, edge, to));
                    if let Edge::Line { a, b } = *edge {
                        if (a[0] - b[0]).abs() < tiny {
                            planes.push((i, a[0]));
                        }
                        if (a[1] - b[1]).abs() < tiny {
                            planes.push((j, a[1]));
                        }
                    }
                }
                for joint in &outline.joints {
                    push(upright(axis, *joint, from, to));
                }
            }
            Made::Round { at, r, .. } => {
                for (h, r) in [(from, r[0]), (to, r[1])] {
                    if r > tiny {
                        push(Curve::Ring {
                            c: lift(axis, *at, h),
                            axis,
                            r,
                            from: 0.0,
                            sweep: FULL,
                        });
                    }
                }
            }
        }
    }
    planes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    planes.dedup_by(|a, b| a.0 == b.0 && (a.1 - b.1).abs() < tiny);
    for &(n, h) in &planes {
        for (of, lump) in solid.lumps.iter().enumerate() {
            cannot |= plane_meets(n, h, &lump.made, tiny, &mut |curve| {
                out.push(Cand {
                    curve,
                    of,
                    turn: false,
                })
            });
        }
    }
    for (a, one) in solid.lumps.iter().enumerate() {
        for other in &solid.lumps[a + 1..] {
            cannot |= if one.made.axis() == other.made.axis() {
                sides_meet(&one.made, &other.made, tiny, &mut |curve| {
                    out.push(Cand {
                        curve,
                        of: a,
                        turn: false,
                    })
                })
            } else {
                odd(&one.made, tiny)
                    .iter()
                    .any(|p| odd(&other.made, tiny).iter().any(|q| overlap(p, q, tiny)))
            };
        }
    }
    (out, cannot)
}

/// Where the plane across the axis `n` at `h` meets the skin of a body. True: in a curve that is no line and no circle.
fn plane_meets(n: usize, h: f64, made: &Made, tiny: f64, push: &mut impl FnMut(Curve)) -> bool {
    let axis = made.axis();
    let (from, to) = made.ends();
    let between = h > from + tiny && h < to - tiny;
    let (i, _) = across(axis);
    let (which, other) = if i == n { (0, 1) } else { (1, 0) };
    let beside = |d: f64, c: P2, sign: f64| {
        let mut p = [0.0; 2];
        p[which] = h;
        p[other] = c[other] + sign * d;
        p
    };
    match made {
        Made::Pushed { outline, .. } if axis == n => {
            if between {
                outline.edges.iter().for_each(|e| push(lifted(axis, e, h)));
            }
        }
        Made::Pushed { outline, .. } => {
            for edge in &outline.edges {
                match *edge {
                    Edge::Line { a, b } => {
                        let (da, db) = (a[which] - h, b[which] - h);
                        if (da > tiny && db < -tiny) || (da < -tiny && db > tiny) {
                            let t = da / (da - db);
                            push(upright(
                                axis,
                                [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])],
                                from,
                                to,
                            ));
                        }
                    }
                    Edge::Arc {
                        c,
                        r,
                        from: begin,
                        sweep,
                    } => {
                        let d = h - c[which];
                        if d.abs() < r {
                            for sign in [1.0, -1.0] {
                                let p = beside((r * r - d * d).sqrt(), c, sign);
                                if on_arc((p[1] - c[1]).atan2(p[0] - c[0]), begin, sweep, 1e-9) {
                                    push(upright(axis, p, from, to));
                                }
                            }
                        }
                    }
                }
            }
        }
        Made::Round { at, r, .. } if axis == n => {
            if between {
                push(Curve::Ring {
                    c: lift(axis, *at, h),
                    axis,
                    r: Made::radius(*r, from, to, h),
                    from: 0.0,
                    sweep: FULL,
                });
            }
        }
        Made::Round { at, r, .. } => {
            let d = (h - at[which]).abs();
            if (r[0] - r[1]).abs() > tiny {
                if d > tiny {
                    return d < r[0].max(r[1]) - tiny; // a cone, cut beside its axis
                }
                // Through its axis: two lines aslant.
                for sign in [1.0, -1.0] {
                    push(Curve::Line {
                        a: lift(axis, beside(r[0], *at, sign), from),
                        b: lift(axis, beside(r[1], *at, sign), to),
                    });
                }
                return false;
            }
            if d < r[0] - tiny {
                for sign in [1.0, -1.0] {
                    push(upright(
                        axis,
                        beside((r[0] * r[0] - d * d).sqrt(), *at, sign),
                        from,
                        to,
                    ));
                }
            }
        }
    }
    false
}

/// Where each round turns away from an eye that looks along an axis of the room: lines along the axis of the round.
pub fn turns(solid: &Solid, to_eye: V3) -> Vec<Cand> {
    let mut out = Vec::new();
    for (of, lump) in solid.lumps.iter().enumerate() {
        let axis = lump.made.axis();
        let (from, to) = lump.made.ends();
        let eye = flat(axis, to_eye);
        let l = eye[0].hypot(eye[1]);
        if l < 0.5 {
            continue; // the eye looks along the axis
        }
        let side = [-eye[1] / l, eye[0] / l];
        match &lump.made {
            Made::Round { at, r, .. } => {
                for s in [1.0, -1.0] {
                    let (a, b) = (
                        [at[0] + s * r[0] * side[0], at[1] + s * r[0] * side[1]],
                        [at[0] + s * r[1] * side[0], at[1] + s * r[1] * side[1]],
                    );
                    out.push(Cand {
                        curve: Curve::Line {
                            a: lift(axis, a, from),
                            b: lift(axis, b, to),
                        },
                        of,
                        turn: true,
                    });
                }
            }
            Made::Pushed { outline, .. } => {
                for edge in &outline.edges {
                    if let Edge::Arc {
                        c,
                        r,
                        from: begin,
                        sweep,
                    } = *edge
                    {
                        for s in [1.0, -1.0] {
                            if on_arc((s * side[1]).atan2(s * side[0]), begin, sweep, -1e-9) {
                                out.push(Cand {
                                    curve: upright(
                                        axis,
                                        [c[0] + s * r * side[0], c[1] + s * r * side[1]],
                                        from,
                                        to,
                                    ),
                                    of,
                                    turn: true,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
