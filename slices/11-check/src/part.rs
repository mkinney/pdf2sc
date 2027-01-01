//! The part as the check gets it: bodies that are added or cut away, and each of their numbers as a formula of the sizes of
//! the sheet. Two shapes are enough for what we build: an outline whose corners may be round, pushed along an axis (a block, a
//! step, a slot, a pocket), and a round along an axis whose ends may differ (a pin, a hole, a cone). The part is what is in an
//! added body, in each kept one and in no cut one. Numbers are in the unit of the sheet; x goes to the right, y away from the person, z up.
//! Provenance: original code. That places are formulas of the sizes is docs/decisions/7-build.md.

use crate::geo::P2;
use crate::outline::Outline;
use crate::solid::{Lump, Made, Solid};

/// A number of the part: `rest` plus so many times each size. Without sizes it was measured or assumed, and no size drives it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Num {
    pub rest: f64,
    /// (the size by its number, how many times)
    pub by: Vec<(usize, f64)>,
}

impl Num {
    pub fn fixed(rest: f64) -> Self {
        Self {
            rest,
            by: Vec::new(),
        }
    }

    /// The size itself.
    pub fn size(size: usize) -> Self {
        Self {
            rest: 0.0,
            by: vec![(size, 1.0)],
        }
    }

    /// Its value with these values of the sizes. A size that is not there counts as 0.
    pub fn at(&self, sizes: &[f64]) -> f64 {
        self.rest
            + self
                .by
                .iter()
                .map(|&(i, k)| k * sizes.get(i).copied().unwrap_or(0.0))
                .sum::<f64>()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Corner {
    /// Across the axis of its body, the lower axis first.
    pub at: [Num; 2],
    /// The radius of its round; 0 for a sharp corner.
    pub round: Num,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// An outline, pushed along `axis` (0, 1, 2 for x, y, z) from `from` to `to`.
    Pushed {
        axis: usize,
        corners: Vec<Corner>,
        from: Num,
        to: Num,
    },
    /// A round along `axis` with its middle `at`; `wide`: its diameter at `from` and at `to`.
    Round {
        axis: usize,
        at: [Num; 2],
        wide: [Num; 2],
        from: Num,
        to: Num,
    },
}

/// What a body does to the part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Add,
    Cut,
    /// All that is outside of it is taken away: a block that each view shows as an outline is what all of them have.
    Keep,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub shape: Shape,
    pub does: Does,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Part {
    pub bodies: Vec<Body>,
}

impl Part {
    /// The part in numbers, with these values of the sizes.
    pub fn made(&self, sizes: &[f64]) -> Solid {
        let lumps = self
            .bodies
            .iter()
            .map(|body| {
                let made = match &body.shape {
                    Shape::Pushed {
                        axis,
                        corners,
                        from,
                        to,
                    } => {
                        let at: Vec<(P2, f64)> = corners
                            .iter()
                            .map(|c| ([c.at[0].at(sizes), c.at[1].at(sizes)], c.round.at(sizes)))
                            .collect();
                        let (a, b) = (from.at(sizes), to.at(sizes));
                        Made::Pushed {
                            axis: (*axis).min(2),
                            outline: Outline::of(&at),
                            from: a.min(b),
                            to: a.max(b),
                        }
                    }
                    Shape::Round {
                        axis,
                        at,
                        wide,
                        from,
                        to,
                    } => {
                        let (a, b) = (from.at(sizes), to.at(sizes));
                        let (ra, rb) = (wide[0].at(sizes) / 2.0, wide[1].at(sizes) / 2.0);
                        let (r, from, to) = if a <= b {
                            ([ra, rb], a, b)
                        } else {
                            ([rb, ra], b, a)
                        };
                        Made::Round {
                            axis: (*axis).min(2),
                            at: [at[0].at(sizes), at[1].at(sizes)],
                            r,
                            from,
                            to,
                        }
                    }
                };
                Lump {
                    made,
                    does: body.does,
                }
            })
            .collect();
        Solid::of(lumps)
    }

    /// In plain words what a body is, for a sentence about it: "a hole of 7", "a cut-out", "a round body of 24".
    pub fn named(&self, body: usize, sizes: &[f64]) -> String {
        let Some(b) = self.bodies.get(body) else {
            return "something".to_string();
        };
        match (&b.shape, b.does == Does::Cut) {
            (Shape::Round { wide, .. }, cut) => {
                let (d, e) = (wide[0].at(sizes), wide[1].at(sizes));
                let kind = if cut { "hole" } else { "round body" };
                if (d - e).abs() < 1e-9 {
                    format!("the {kind} of {}", plain(d))
                } else {
                    format!("the {kind} from {} to {}", plain(d), plain(e))
                }
            }
            (Shape::Pushed { .. }, true) => "a cut-out".to_string(),
            (Shape::Pushed { .. }, false) => "the body".to_string(),
        }
    }
}

/// A number as a person writes it: no more digits than it needs.
pub fn plain(n: f64) -> String {
    let s = format!("{n:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A block from the corner 0, 0, 0, with fixed numbers: for tests and examples.
pub fn block(wide: f64, deep: f64, high: f64) -> Body {
    let c = |x: f64, z: f64| Corner {
        at: [Num::fixed(x), Num::fixed(z)],
        round: Num::fixed(0.0),
    };
    Body {
        shape: Shape::Pushed {
            axis: 1,
            corners: vec![c(0.0, 0.0), c(wide, 0.0), c(wide, high), c(0.0, high)],
            from: Num::fixed(0.0),
            to: Num::fixed(deep),
        },
        does: Does::Add,
    }
}

/// A round with fixed numbers: for tests and examples.
pub fn rod(axis: usize, at: P2, wide: [f64; 2], from: f64, to: f64, cut: bool) -> Body {
    Body {
        shape: Shape::Round {
            axis,
            at: [Num::fixed(at[0]), Num::fixed(at[1])],
            wide: [Num::fixed(wide[0]), Num::fixed(wide[1])],
            from: Num::fixed(from),
            to: Num::fixed(to),
        },
        does: if cut { Does::Cut } else { Does::Add },
    }
}
