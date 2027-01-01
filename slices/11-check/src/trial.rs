//! Breaks what the check is given, on purpose, to measure the check as a detector: a right part with a hole moved, mirrored,
//! missing or of a wrong depth; one size wrong; one size missing; a view too many; and the faults that only moving a size
//! shows (#323). Each is made from the true input of a sheet, and `same` says whether the part is still the right one: a
//! part that is its own mirror image is not wrong when it is mirrored.
//! Provenance: original code. The list of faults is that of issue #319 and of the brief of this slice.

use crate::given::Given;
use crate::part::{Body, Does, Num, Shape};

/// One fault: of which kind, the input with the fault in it, and a word about it.
#[derive(Clone, Debug)]
pub struct Broken {
    pub kind: &'static str,
    pub given: Given,
    pub about: String,
    /// The size that was made wrong, by its number, where the fault is one wrong size.
    pub size: Option<usize>,
    /// Right sizes that say one thing together: each of them must have the others for a witness.
    pub ring: Vec<usize>,
}

fn fixed(n: f64) -> Num {
    Num::fixed(n)
}

fn mirror(num: &Num, sum: f64) -> Num {
    Num {
        rest: sum - num.rest,
        by: num.by.iter().map(|&(i, k)| (i, -k)).collect(),
    }
}

/// The body as its mirror image along an axis of the room; `sum`: the lowest and the highest place of the part there, added.
fn mirrored(body: &Body, along: usize, sum: f64) -> Body {
    let which = |axis: usize| usize::from(crate::geo::across(axis).0 != along);
    let shape = match &body.shape {
        Shape::Round {
            axis,
            at,
            wide,
            from,
            to,
        } if *axis == along => Shape::Round {
            axis: *axis,
            at: at.clone(),
            wide: [wide[1].clone(), wide[0].clone()],
            from: mirror(to, sum),
            to: mirror(from, sum),
        },
        Shape::Round {
            axis,
            at,
            wide,
            from,
            to,
        } => {
            let mut at = at.clone();
            at[which(*axis)] = mirror(&at[which(*axis)], sum);
            Shape::Round {
                axis: *axis,
                at,
                wide: wide.clone(),
                from: from.clone(),
                to: to.clone(),
            }
        }
        Shape::Pushed {
            axis,
            corners,
            from,
            to,
        } if *axis == along => Shape::Pushed {
            axis: *axis,
            corners: corners.clone(),
            from: mirror(to, sum),
            to: mirror(from, sum),
        },
        Shape::Pushed {
            axis,
            corners,
            from,
            to,
        } => {
            let mut corners = corners.clone();
            corners
                .iter_mut()
                .for_each(|c| c.at[which(*axis)] = mirror(&c.at[which(*axis)], sum));
            Shape::Pushed {
                axis: *axis,
                corners,
                from: from.clone(),
                to: to.clone(),
            }
        }
    };
    Body {
        shape,
        does: body.does,
    }
}

pub(crate) fn nums_of(body: &mut Body) -> Vec<&mut Num> {
    match &mut body.shape {
        Shape::Round {
            at, wide, from, to, ..
        } => at
            .iter_mut()
            .chain(wide.iter_mut())
            .chain([from, to])
            .collect(),
        Shape::Pushed {
            corners, from, to, ..
        } => corners
            .iter_mut()
            .flat_map(|c| c.at.iter_mut().chain([&mut c.round]))
            .chain([from, to])
            .collect(),
    }
}

/// The part is wrong and the sheet is right: a hole moved, the part mirrored, a body missing, a wrong depth.
pub fn wrong_parts(given: &Given) -> Vec<Broken> {
    let sizes = given.values();
    let solid = given.part.made(&sizes);
    let span = solid.span();
    let step = given
        .sizes
        .iter()
        .map(|s| s.step)
        .fold(f64::INFINITY, f64::min)
        .min(span);
    let mut out = Vec::new();
    let mut with = |kind: &'static str, about: String, change: &dyn Fn(&mut Given)| {
        let mut g = given.clone();
        change(&mut g);
        out.push(Broken {
            kind,
            given: g,
            about,
            size: None,
            ring: Vec::new(),
        });
    };
    for (b, body) in given.part.bodies.iter().enumerate() {
        let name = given.part.named(b, &sizes);
        if body.does == Does::Cut {
            for which in 0..2 {
                for (far, by) in [
                    ("far", 0.07 * span),
                    ("a little", 0.004 * span),
                    ("one last digit", step),
                ] {
                    with(
                        "a hole moved",
                        format!("{name}, {far}"),
                        &|g| match &mut g.part.bodies[b].shape {
                            Shape::Round { at, .. } => at[which].rest += by,
                            Shape::Pushed { corners, .. } => {
                                corners.iter_mut().for_each(|c| c.at[which].rest += by)
                            }
                        },
                    );
                }
            }
        }
        if body.does != Does::Add
            || given
                .part
                .bodies
                .iter()
                .filter(|o| o.does == Does::Add)
                .count()
                > 1
        {
            with("a body missing", name.clone(), &|g| {
                g.part.bodies.remove(b);
            });
        }
        if let (true, Shape::Round { axis, from, to, .. }) = (body.does == Does::Cut, &body.shape) {
            let (a, z) = (from.at(&sizes), to.at(&sizes));
            let (low, high) = (solid.low[*axis], solid.high[*axis]);
            let (open_a, open_z) = (a.min(z) <= low + 1e-9, a.max(z) >= high - 1e-9);
            let far_end = |g: &mut Given, n: Num| {
                if let Shape::Round { from, to, .. } = &mut g.part.bodies[b].shape {
                    // The end that lies in the part; of a hole that goes through, the far one.
                    let inner_is_to = if open_a && open_z {
                        z > a
                    } else {
                        (z > a) != open_z
                    };
                    *(if inner_is_to { to } else { from }) = n;
                }
            };
            if open_a && open_z {
                with("a wrong depth", format!("{name} ends in the part"), &|g| {
                    far_end(g, fixed((a + z) / 2.0))
                });
            } else {
                let (inner, outer) = if (z > a) != open_z { (z, a) } else { (a, z) };
                let through = if outer <= low + 1e-9 { high } else { low };
                with("a wrong depth", format!("{name} goes through"), &|g| {
                    far_end(g, fixed(through))
                });
                with("a wrong depth", format!("{name}, a tenth deeper"), &|g| {
                    far_end(g, fixed(inner + 0.1 * (inner - outer)))
                });
                with(
                    "a wrong depth",
                    format!("{name}, one last digit deeper"),
                    &|g| far_end(g, fixed(inner + step * (inner - outer).signum())),
                );
            }
        }
    }
    for along in 0..3 {
        let sum = solid.low[along] + solid.high[along];
        with(
            "mirrored",
            ["left and right", "front and back", "top and bottom"][along].to_string(),
            &|g| {
                g.part.bodies = g
                    .part
                    .bodies
                    .iter()
                    .map(|b| mirrored(b, along, sum))
                    .collect();
            },
        );
    }
    out
}
