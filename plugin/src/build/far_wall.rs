//! Through how many walls of a hollow part a hole goes that crosses the hollow (#378). `THRU` can mean one wall or both, so the far
//! wall is known only when another view shows the hole there by lines that nothing else can have drawn (`others` in walls.rs). Else
//! both are cut, and the size of the hole says "one wall or both?". One rule for each builder: cross_build.rs, prism.rs and levels/.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::Given;
use super::page::{Line, TOUCH, near};
use super::places::{Round, Solver};
use super::sides::{page_at, runs, toward};
use super::walls::{NEAR, others, reach};
use super::windows::covered;

/// In the text about a hole that only one wall of a hollow part has. The importer and the page mark its size by it.
pub const ONE_WALL: &str = "goes through one wall only";
/// How the text ends about a hole of which that is not known. They mark its size by it too.
pub const ONE_OR_BOTH: &str = "whether it is one wall or both";

/// What the other views show of the walls of a hole. Each has the name of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// In all material that it meets. `own`: by lines that nothing else can have drawn beyond the hollow.
    Both {
        by: &'static str,
        own: bool,
    },
    /// Only in the wall on the side of the eye that sees the circle.
    Near(&'static str),
    Other(&'static str),
    Nothing,
}

/// A hole, and what is around it.
pub struct Across<'a> {
    pub solver: &'a Solver<'a>,
    /// The view that shows it as a circle.
    pub view: usize,
    pub round: &'a Round,
    /// The lines of a view that can be its walls.
    pub lines: &'a dyn Fn(usize) -> Vec<Line>,
    /// For a view, and how far along the axis across the hole there: from where to where along the hole there is material, from the
    /// lowest piece to the highest, all as `on` of the solver counts.
    pub pieces: &'a dyn Fn(usize, f64) -> Vec<[f64; 2]>,
    /// For a view that looks along a hollow, and an axis across the hole there: where the sides of that hollow are.
    pub sides: &'a dyn Fn(usize, usize) -> Vec<f64>,
}

impl Across<'_> {
    /// What all views show together. Where one shows one wall and another one both, they do not fit.
    pub fn shown(&self) -> Shown {
        let views = (0..self.solver.views.len()).filter(|i| *i != self.view);
        let all: Vec<Shown> = views.filter_map(|i| self.in_view(i)).collect();
        let first = |is: &dyn Fn(&Shown) -> bool| all.iter().copied().find(is);
        let own = first(&|s| matches!(s, Shown::Both { own: true, .. }));
        let one = first(&|s| matches!(s, Shown::Near(_)));
        if let (Some(_), Some(Shown::Near(by))) = (own, one) {
            return Shown::Other(by);
        }
        let shared = first(&|s| matches!(s, Shown::Both { .. }));
        let any = own.or(one).or(shared).or(all.first().copied());
        any.unwrap_or(Shown::Nothing)
    }

    /// None when this view has no line that can be a wall of the hole.
    fn in_view(&self, i: usize) -> Option<Shown> {
        let (solver, arc) = (self.solver, &self.round.arc);
        let role = solver.views[self.view].role;
        let (deep, sign) = toward(role);
        let w = &solver.views[i];
        let k = (0..2).find(|k| runs(w.role)[1 - k].0 == deep)?;
        let axis = runs(w.role)[k].0;
        let j = (0..2).find(|j| runs(role)[*j].0 == axis)?;
        let middle = solver.on(self.view, j, arc.centre[j]).1;
        let walls = reach(arc.radius, Some(&solver.sizes[self.round.given]));
        let hollow = (self.sides)(i, axis);
        let others = others(solver, (self.view, self.round), axis, &hollow);
        let lines = (self.lines)(i);
        // Each line along the hole that is as far from its middle as a wall: on which side, where, and whether nothing else can be there.
        let along = lines.iter().filter(|l| near(l.0[k], l.1[k], 0.05));
        let along = along.filter_map(|l| {
            let at = solver.on(i, k, l.0[k]).1;
            let off = at - middle;
            let is = walls[0] - NEAR < off.abs() && off.abs() < walls[1] + NEAR;
            let own = !others.iter().any(|o| o[0] < at && at < o[1]);
            is.then_some((off.signum(), *l, own))
        });
        let along: Vec<(f64, Line, bool)> = along.collect();
        if along.is_empty() {
            return None;
        }
        let by = w.called();
        let page = |at: f64| page_at(w, 1 - k, at);
        let (mut near_by, mut far_by, mut own, mut beyond) = (true, true, true, false);
        for side in [1.0, -1.0] {
            let mut pieces = (self.pieces)(i, middle + side * arc.radius);
            if sign > 0.0 {
                pieces.reverse();
            }
            let Some(first) = pieces.first() else {
                return Some(Shown::Other(by));
            };
            let its = || along.iter().filter(|l| l.0 == side);
            let has = |p: &[f64; 2], alone: bool| {
                let (a, b) = (page(p[0]), page(p[1]));
                let all = |at: f64| covered(&lines, k, at, a.min(b), a.max(b));
                its().any(|l| (l.2 || !alone) && all(l.1.0[k]))
            };
            let far = &pieces[usize::from(pieces.len() > 1)..];
            near_by &= pieces.len() > 1 && has(first, false);
            far_by &= far.iter().all(|p| has(p, false));
            own &= far.iter().all(|p| has(p, true));
            beyond |= its().any(|(_, l, _)| {
                let ends = [l.0, l.1].map(|p| solver.on(i, 1 - k, p[1 - k]).1);
                let (low, high) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
                let meets = |p: &[f64; 2]| low < p[1] - TOUCH && high > p[0] + TOUCH;
                far.iter().any(meets)
            });
        }
        Some(match (far_by, near_by && !beyond) {
            (true, _) => Shown::Both { by, own },
            (_, true) => Shown::Near(by),
            _ => Shown::Other(by),
        })
    }
}

/// The text about a hole that is cut through each wall of a hollow part. None when a view shows that it goes so far.
pub fn in_doubt(given: &Given, shown: Shown) -> Option<String> {
    let said = match (given.through, given.noted) {
        (true, _) => "the drawing says THRU",
        (_, true) => "the sheet has a note that all holes go through",
        _ => "the drawing does not say how far it goes",
    };
    let why = match shown {
        Shown::Both { own: true, .. } => return None,
        Shown::Both { by, .. } => {
            format!("and something else can have drawn its walls in {by}, so nothing shows")
        }
        Shown::Near(by) => {
            format!("and {by} shows its walls in one of them only, so it is not clear")
        }
        Shown::Other(by) => format!("and the lines at its walls in {by} do not show"),
        Shown::Nothing => "and no view shows".into(),
    };
    Some(format!(
        "the hole {} goes through both walls of the hollow part: {said}, {why} {ONE_OR_BOTH}",
        given.name()
    ))
}

/// What is left of these pieces without the places from `low` to `high`.
pub fn without(pieces: Vec<[f64; 2]>, [low, high]: [f64; 2]) -> Vec<[f64; 2]> {
    let both = |p: [f64; 2]| [[p[0], p[1].min(low)], [p[0].max(high), p[1]]];
    let all = pieces.into_iter().flat_map(both);
    all.filter(|p| p[1] - p[0] > TOUCH).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hollow_divides_the_material_along_a_hole() {
        let all = vec![[0.0, 90.0]];
        assert_eq!(
            without(all.clone(), [20.0, 70.0]),
            [[0.0, 20.0], [70.0, 90.0]]
        );
        assert_eq!(without(all.clone(), [0.3, 70.0]), [[70.0, 90.0]]);
        assert_eq!(without(all.clone(), [95.0, 99.0]), all);
    }
}
