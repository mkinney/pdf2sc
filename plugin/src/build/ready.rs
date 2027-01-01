//! What every part of flat faces begins with: the size of each round and the true place of each line, before a body is made
//! (prism.rs, levels/).
//! Provenance: original code; moved out of prism.rs.

use super::chamfers::Chamfers;
use super::follows::follow;
use super::hole_edges::Paper;
use super::outer::{Loop, outer_loops};
use super::page::View;
use super::places::{Round, Solver};
use super::side_holes::SideHole;
use super::{Given, Res};

pub struct Ready<'a> {
    pub solver: Solver<'a>,
    /// The rounds of each view that have a size.
    pub rounds: Vec<Vec<Round>>,
    pub loops: Vec<Loop>,
    /// What was taken for places without a size of their own, and what the drawing says and nobody can check.
    pub follows: (Vec<String>, Vec<String>),
    /// What was taken for the outer rounds of bent walls.
    pub bent: Vec<String>,
}

/// `views`: with their roles. `cut`: one of them is a section. `paper`: of the sheet.
pub fn ready<'a>(
    views: &'a [View],
    sizes: &'a [Given],
    side: &[SideHole],
    chamfers: &Chamfers,
    cut: bool,
    paper: Paper,
) -> Res<Ready<'a>> {
    let mut solver = Solver::new(views, sizes)?;
    let edges = chamfers.edges.iter();
    edges.for_each(|c| c.step(&mut solver, &[0, 1]));
    let (mut rounds, mut open) = (Vec::new(), Vec::new());
    for v in 0..views.len() {
        let (sized, others) = solver.round_sizes(v)?;
        rounds.push(sized);
        open.extend(others.into_iter().map(|arc| (v, arc)));
    }
    solver.hidden_rounds()?;
    super::side_drill::mark_used(&mut solver, side);
    solver.all_used()?;
    for (v, all) in rounds.iter().enumerate() {
        for round in all.iter().filter(|r| !r.arc.whole()) {
            solver.touch(v, round);
        }
        solver.slot_tips(v);
    }
    solver.hole_edges(paper);
    solver.solve()?;
    let bent = solver.bent(open, &mut rounds)?;
    let loops = outer_loops(views)?;
    let follows = follow(&mut solver, &loops, cut)?;
    Ok(Ready {
        solver,
        rounds,
        loops,
        follows,
        bent,
    })
}
