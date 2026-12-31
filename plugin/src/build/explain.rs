//! A first look at the lines of the views, before anything is built: a line at a place that no outline and
//! no round has is a pocket, a rib or a step that the builder does not know. This asks only where a line
//! lies, and names the reason. Whether each line also runs as far as it should is asked of the built part.
//! Provenance: original code, the same rules as tools/roundtrip/explain.py of this repository.

use super::look_thread::Threaded;
use super::outer::Loop;
use super::page::{Line, P, View, dist, near};
use super::places::Solver;
use super::side_drill::explains;
use super::side_holes::SideHole;
use super::sides::{runs, toward};
use super::{Res, stop};

/// The reason when a view has dashed lines for which the part has nothing.
pub const UNEXPLAINED: &str = "dashed lines that no round and no outline explains";

/// The bottom of a hole: the view that shows the hole, and how far along its axis it lies, from 0 at the lowest end of the
/// part to 1 at the other one.
pub struct Floor {
    pub view: usize,
    pub share: f64,
}

impl Floor {
    /// Its axis, and how far along it on the page.
    pub fn on_page(&self, views: &[View]) -> Option<(usize, f64)> {
        let axis = toward(views.get(self.view)?.role).0;
        let long = |v: &View| Some(v.size()[(0..2).find(|k| runs(v.role)[*k].0 == axis)?]);
        Some((axis, self.share * views.iter().find_map(long)?))
    }
}

/// Where the bottom of a hole lies along the paper's k of a view, from the lowest end of the part; none when that is
/// another axis.
pub fn floor_at(solver: &Solver, f: &Floor, view: usize, k: usize) -> Option<f64> {
    let v = &solver.views[view];
    let deep = toward(solver.views[f.view].role).0;
    (runs(v.role)[k].0 == deep).then(|| f.share * v.size()[k])
}

/// Whether a line of a view lies where the view shows this floor from the side.
pub fn on_floor(solver: &Solver, f: &Floor, view: usize, (a, b): &Line) -> bool {
    way(*a, *b).is_some_and(|k| {
        let at = solver.on(view, k, a[k]).1;
        floor_at(solver, f, view, k).is_some_and(|p| near(p, at, 0.6))
    })
}

pub fn way(a: P, b: P) -> Option<usize> {
    (0..2).find(|k| near(a[*k], b[*k], 0.05))
}

/// Every straight line inside a view has to be a step that the outline of another view shows.
pub fn explained(solver: &Solver, loops: &[Loop], view: usize, windows: &[Line]) -> Res<()> {
    let v = &solver.views[view];
    let known = |l: &Line| windows.contains(l) || shown(solver, loops, view, l);
    if v.lines.iter().all(known) {
        return Ok(());
    }
    Err(stop(
        "lines inside a view: a pocket, a rib or a step that no outline shows",
        v.called(),
    ))
}

/// Whether a line is on the outline of its view, or a step that the outline of another view shows.
pub fn shown(solver: &Solver, loops: &[Loop], view: usize, (a, b): &Line) -> bool {
    on_rim(&loops[view], *a, *b)
        || way(*a, *b).is_some_and(|k| {
            let (axis, at) = solver.on(view, k, a[k]);
            solver.views.iter().enumerate().any(|(i, w)| {
                let along = |j: usize| i != view && runs(w.role)[j].0 == axis;
                let mut corners = loops[i].corners().iter();
                corners
                    .any(|c| (0..2).any(|j| along(j) && near(solver.on(i, j, c.at[j]).1, at, 0.5)))
            })
        })
}

fn on_rim(of: &Loop, a: P, b: P) -> bool {
    let all = of.corners();
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    (0..all.len()).any(|i| {
        let (p, q) = (all[i].at, all[(i + 1) % all.len()].at);
        let long = dist(p, q);
        let off =
            |c: P| ((c[0] - p[0]) * (q[1] - p[1]) - (c[1] - p[1]) * (q[0] - p[0])).abs() / long;
        let along =
            ((middle[0] - p[0]) * (q[0] - p[0]) + (middle[1] - p[1]) * (q[1] - p[1])) / long;
        all[i].arc.is_none()
            && long > 0.0
            && off(a) < 0.4
            && off(b) < 0.4
            && -0.5 < along
            && along < long + 0.5
    })
}

/// The same for the dashed lines: each is the side of a round, a corner of an outline, the floor of a hole
/// or a corner of a window. `windows`: the view and the corners of each. `threads`: a thread has two walls, the drilled one
/// and the outside, and a drawing can show both.
pub fn hidden_too(
    solver: &Solver,
    loops: &[Loop],
    floors: &[Floor],
    windows: &[(usize, Vec<P>)],
    threads: &[Threaded],
    side_holes: &[SideHole],
) -> Res<()> {
    let views = solver.views;
    for (n, view) in views.iter().enumerate() {
        for (a, b) in &view.dashed {
            let k =
                way(*a, *b).ok_or_else(|| stop("a dashed line that goes aslant", view.called()))?;
            let (axis, at) = solver.on(n, k, a[k]);
            let mut places = Vec::new();
            for (i, w) in views.iter().enumerate() {
                for j in (0..2).filter(|j| runs(w.role)[*j].0 == axis) {
                    let mut here: Vec<f64> = Vec::new();
                    if i != n {
                        let sides =
                            |c: &super::page::Arc| [c.centre[j] - c.radius, c.centre[j] + c.radius];
                        here.extend(w.arcs.iter().flat_map(sides));
                        let behind = solver.hidden.iter().filter(|(v, _)| *v == i);
                        here.extend(behind.flat_map(|(_, r)| sides(&r.arc)));
                    }
                    here.extend(loops[i].corners().iter().map(|c| c.at[j]));
                    let mine = windows.iter().filter(|(v, _)| *v == i);
                    here.extend(mine.flat_map(|(_, all)| all.iter().map(|p| p[j])));
                    places.extend(here.into_iter().map(|p| solver.on(i, j, p).1));
                }
            }
            places.extend(floors.iter().filter_map(|f| floor_at(solver, f, n, k)));
            let in_thread = |t: &Threaded| {
                if let Some(side_k) = t.side {
                    let off = (t.middle[side_k] - a[k]).abs();
                    return t.view == n
                        && k == side_k
                        && t.drawn - 0.6 < off
                        && off < t.outside + 0.6;
                }
                let ways = runs(views[t.view].role);
                (0..2).filter(|j| ways[*j].0 == axis).any(|j| {
                    let off = (solver.on(t.view, j, t.middle[j]).1 - at).abs();
                    t.drawn - 0.6 < off && off < t.outside + 0.6
                })
            };
            if !places.iter().any(|p| near(*p, at, 0.6))
                && !threads.iter().any(in_thread)
                && !explains(side_holes, n, k, a[k])
            {
                return Err(stop(UNEXPLAINED, view.called()));
            }
        }
    }
    Ok(())
}
