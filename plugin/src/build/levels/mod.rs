//! Parts with places of different height (#362): steps, pads, rims and pockets, from two or three views at right angles. The lines of all
//! views divide the part into boxes (grid.rs), and all ways to fill them that the views fit are found (fit.rs). One of them is made,
//! each area for itself (shape.rs, body.rs), and which others there are is said.
//! Decision: docs/decisions/362-levels.md. Provenance: original code.

mod body;
mod edge;
mod fit;
mod grid;
mod hollow;
mod join;
mod shape;
mod slant;
mod slice;
mod squares;
#[cfg(test)]
mod tests;

use super::angles::Angles;
use super::chamfers::Chamfers;
use super::hole_edges::Paper;
use super::lost::no_shared_middle;
use super::page::View;
use super::prism::Prism;
use super::ready::{Ready, ready};
use super::scale::on_part;
use super::side_holes::SideHole;
use super::sides::{roles, toward};
use super::steps::Script;
use super::{Draft, Given, Res, stop};
use crate::file::Drawing;
use body::{Body, Named};
use fit::{Boxes, fits};
use grid::Net;
use shape::{Cells, Shape, What, shape};
use std::collections::BTreeSet;

pub use grid::TOO_MANY;
pub use shape::{BLIND_SIDE, ROOTS, UNDERCUT};
pub use squares::{SLANTED, STRANGE};

/// All parts that these views fit and that can be made were asked for.
pub const NO_MORE: &str = "no more parts that fit these views";

/// Which other parts the views fit too.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fits {
    /// What can be otherwise, each as a sentence about one area. None: this is the only part.
    pub others: Vec<String>,
    /// The sizes that say how high these areas are.
    pub sizes: BTreeSet<usize>,
}

impl Fits {
    /// With lengths on the page as lengths of the part.
    pub(super) fn on_part(mut self, drawing: &Drawing) -> Fits {
        for text in &mut self.others {
            *text = on_part(text, drawing);
        }
        self
    }

    fn add(&mut self, all: &[Named], net: &Net, b: usize, what: &str) {
        let its = all.iter().rev().find(|n| {
            let cells = Cells(net.cells(n.act.view));
            let mine = |c: &[usize; 2]| n.act.cells[cells.at(*c)];
            n.act.what != What::Through
                && cells
                    .all()
                    .filter(mine)
                    .any(|c| net.row(n.act.view, c).contains(&b))
        });
        let name = its.map_or("the part", |n| n.name.as_str());
        let text = format!("{name} could {what}");
        if !self.others.contains(&text) {
            self.others.push(text);
        }
        self.sizes.extend(its.iter().flat_map(|n| &n.sizes));
    }
}

/// A part that fits, and the shape that is the least to make. An error says what cannot be made.
struct Fit {
    full: Boxes,
    shapes: Res<Vec<Shape>>,
}

fn fit(net: &Net, full: Boxes) -> Fit {
    let mut why = None;
    let mut shapes = Vec::new();
    for base in 0..net.looks.len() {
        match shape(net, &full, base) {
            Ok(one) => shapes.push(one),
            Err(new) => why = why.or(Some(new)),
        }
    }
    shapes.sort_by_key(Shape::many);
    let shapes = match why {
        Some(why) if shapes.is_empty() => Err(why),
        _ => Ok(shapes),
    };
    Fit { full, shapes }
}

/// The n-th part, the simplest first, that these views fit and that can be made. `views`, `sizes`, `side`, `first`, `hatched` and
/// `chamfers` as for a plate (prism.rs).
pub fn levels(
    nth: usize,
    views: &mut [View],
    (sizes, side, angles): (&[Given], &[SideHole], &Angles),
    first: bool,
    hatched: Option<usize>,
    chamfers: &Chamfers,
    paper: Paper,
) -> Res<Draft> {
    roles(views, first)?;
    let views = &*views;
    let ways: BTreeSet<usize> = views.iter().map(|v| toward(v.role).0).collect();
    if ways.len() < 2 {
        return Err(stop("only one view", ""));
    }
    if hatched.is_some() || !chamfers.mouths.is_empty() {
        return Err(stop(STRANGE, ""));
    }
    if !side.is_empty() {
        return Err(stop(BLIND_SIDE, ""));
    }
    let net = Net::new(views)?;
    let all = fits(&net)?.into_iter().map(|full| fit(&net, full));
    let mut all: Vec<Fit> = all.collect();
    all.sort_by_key(|f| {
        let shapes = f.shapes.as_ref();
        shapes.map_or(usize::MAX, |s| s[0].many())
    });
    let Ready {
        solver,
        rounds,
        loops,
        follows,
        bent,
    } = ready(views, sizes, side, chamfers, false, paper)?;
    no_shared_middle(&solver, side)?;
    let part = Prism {
        solver,
        loops,
        hatched: None,
        thick: None,
    };
    let (mut made, mut why) = (0, None);
    for i in 0..all.len() {
        let shapes = std::mem::replace(&mut all[i].shapes, Ok(Vec::new()));
        let body = Body {
            net: &net,
            part: &part,
            rounds: &rounds,
            full: &all[i].full,
        };
        let built = shapes.and_then(|shapes| simplest(&body, shapes, sizes));
        let (mut draft, script, named) = match built {
            Ok(_) if made < nth => {
                made += 1;
                continue;
            }
            Ok(built) => built,
            Err(new) => {
                why = why.or(Some(new));
                continue;
            }
        };
        draft.assumed.extend(follows.0);
        draft.assumed.extend(bent);
        draft.not.extend(follows.1);
        draft.even.clone_from(&part.solver.even);
        part.solver.all_reached()?;
        angles.agree_with(&part.solver, views, sizes, &mut draft)?;
        draft.tolerated = script.tolerated.into_iter().collect();
        part.solver.name_lengths(&mut draft, false);
        draft.steps = script.steps;
        draft.levels = Some(others(&net, &all, i, &named));
        return Ok(draft);
    }
    let more = || stop(NO_MORE, "");
    Err(if made > 0 {
        more()
    } else {
        why.unwrap_or_else(more)
    })
}

/// The first of these shapes for which all sizes are there.
fn simplest(body: &Body, shapes: Vec<Shape>, sizes: &[Given]) -> Res<(Draft, Script, Vec<Named>)> {
    let mut why = None;
    for shape in shapes {
        let (mut draft, mut script) = (Draft::new("stepped block"), Script::new(sizes));
        match body.make(shape, &mut script, &mut draft) {
            Ok(named) => return Ok((draft, script, named)),
            Err(new) => why = why.or(Some(new)),
        }
    }
    Err(why.unwrap_or_else(|| stop(STRANGE, "")))
}

/// Where the other parts differ from this one.
fn others(net: &Net, all: &[Fit], mine: usize, named: &[Named]) -> Fits {
    let mut out = Fits::default();
    let full = &all[mine].full;
    for (_, other) in all.iter().enumerate().filter(|o| o.0 != mine) {
        for b in (0..full.len()).filter(|b| full[*b] != other.full[*b]) {
            out.add(named, net, b, "have another height");
        }
    }
    for one in named.iter().filter(|n| n.ends_unseen(net, full)) {
        let could = if one.is_open() {
            "end inside"
        } else {
            "have another height"
        };
        let text = format!("{} could {could}", one.name);
        if !out.others.contains(&text) {
            out.others.push(text);
        }
        out.sizes.extend(&one.sizes);
    }
    for b in slant::slanted(net, full) {
        out.add(named, net, b, "have a slanted side");
    }
    out
}
