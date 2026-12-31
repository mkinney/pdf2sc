//! A flat plate from its side (#201): whether a view shows nothing but the edge of a plate that is cut right through, or a pocket, a
//! blind hole or a hole from the side, in full or in dashed lines.
//! Provenance: original code; plane geometry.

use super::hatched::HATCH;
use super::heaps::{Heap, line_up};
use super::over::other_lines;
use super::page::{Arc, Bounds, Group, Line, P, View, dist, near, outlines};
use super::{Given, turned::hatching};

/// Points: a line ends at the side of its view.
pub const AT: f64 = 1.0;
/// Points: the gap of a dashed line can be so wide. One that ends nearer to a face may go on to it.
const GAP: f64 = 4.0;

/// A view beside the plate that shows its edge: which way of the paper it is thick there, and how much.
pub struct Edge {
    pub k: usize,
    pub points: f64,
    /// There is more in it, in another width of line than its edges: a hole or the floor of a step can be drawn so.
    pub more: bool,
}

/// The dashed lines and rounds inside of a view.
pub fn hidden(of: &Heap, groups: &[Group]) -> (Vec<Line>, Vec<Arc>) {
    let b = of.bounds;
    let inside = |p: &P| (0..2).all(|k| b[k] - AT < p[k] && p[k] < b[k + 2] + AT);
    let dashed = || groups.iter().filter(|g| g.dash && !g.chain);
    let lines = dashed().flat_map(|g| &g.lines);
    let lines = lines.filter(|(p, q)| inside(p) && inside(q)).copied();
    let arcs = dashed().flat_map(|g| &g.arcs);
    (
        lines.collect(),
        arcs.filter(|c| inside(&c.centre)).copied().collect(),
    )
}

/// What a view has in another width of line than its edges, without its hatching and the lines of the sizes.
fn has_more(of: &Heap, groups: &[Group], sizes: &[Given]) -> bool {
    let view = View::new(of.lines.clone(), &of.arcs);
    let hatched = hatching(groups, &view) >= HATCH;
    let width = outlines(groups, sizes).map(|o| o.width);
    width.is_ok_and(|width| {
        let (lines, arcs) = other_lines((groups, width), &view, sizes, &[], hatched);
        !lines.is_empty() || !arcs.is_empty()
    })
}

/// Whether a plate that is cut right through looks like this from its side: a box, and each line in it goes from face to face.
pub fn edge(of: &Heap, plate: &Heap, groups: &[Group], sizes: &[Given]) -> Option<Edge> {
    let (b, p) = (of.bounds, plate.bounds);
    if !line_up(&b, &p) || !of.arcs.is_empty() {
        return None;
    }
    let as_wide = near(b[0], p[0], AT) && near(b[2], p[2], AT);
    let k = usize::from(as_wide);
    let (lines, arcs) = hidden(of, groups);
    let at_face = |v: f64| near(v, b[k], AT) || near(v, b[k + 2], AT);
    let plain = |(p, q): &Line| {
        let on_face = near(p[k], q[k], 0.3) && at_face(p[k]);
        let across = near(p[1 - k], q[1 - k], 0.3) && at_face(p[k]) && at_face(q[k]);
        on_face || across
    };
    let all = of.lines.iter().chain(&lines).all(plain);
    (all && arcs.is_empty()).then(|| Edge {
        k,
        points: b[k + 2] - b[k],
        more: has_more(of, groups, sizes),
    })
}

/// Whether a view in line with the plate shows what no flat plate has: a hole from the side, or a wall that ends inside its
/// thickness, as that of a pocket or a blind hole does. Dashed lines count as full ones do.
pub fn against(of: &Heap, plate: &Heap, groups: &[Group]) -> bool {
    let (b, p) = (of.bounds, plate.bounds);
    let long = |b: &Bounds, k: usize| b[k + 2] - b[k];
    let same = |k: usize| near(b[k], p[k], AT) && near(b[k + 2], p[k + 2], AT);
    let Some(k) = (0..2).find(|k| same(1 - k)) else {
        return false;
    };
    if near(long(&b, k), long(&p, k), AT) {
        // The other face of the plate shows all that this one does. A part that is as deep as it is wide shows other rounds there.
        let level = |a: f64, b: f64| near(a, b, AT);
        let its = |a: &Arc| {
            let mut all = plate.arcs.iter().filter(|c| c.whole());
            all.any(|c| level(c.radius, a.radius) && level(c.centre[1 - k], a.centre[1 - k]))
        };
        return !of.arcs.iter().filter(|a| a.whole()).all(its);
    }
    ends_inside(of, k, groups)
}

/// The same for a view that is thick along k, wherever it stands.
pub fn ends_inside(of: &Heap, k: usize, groups: &[Group]) -> bool {
    let b = of.bounds;
    let (dashed, rounds) = hidden(of, groups);
    let at_face = |v: f64| near(v, b[k], AT) || near(v, b[k + 2], AT);
    let along = |(p, q): &Line| near(p[k], q[k], 0.3) && !near(p[1 - k], q[1 - k], AT);
    let across = |(p, q): &Line| near(p[1 - k], q[1 - k], 0.3) && !near(p[k], q[k], AT);
    let all = || of.lines.iter().chain(&dashed);
    let ends_at = |(p, q): &Line, end: &P| dist(*p, *end) < AT || dist(*q, *end) < AT;
    // The floor of a pocket begins where its wall ends. A line that is drawn in pieces goes on there.
    let floor_at = |end: &P| all().any(|l| along(l) && ends_at(l, end));
    let wall_to_floor = |l: &Line| {
        let ends = [l.0, l.1];
        across(l) && ends.iter().any(|end| !at_face(end[k]) && floor_at(end))
    };
    // Dashed, a floor says so without its walls, and a wall without its floor, or with the point of a drill behind it.
    let is_floor = |l: &Line| along(l) && !at_face(l.0[k]);
    let goes_on = |l: &Line, end: &P| {
        all().any(|o| {
            let (low, high) = (o.0[k].min(o.1[k]), o.0[k].max(o.1[k]));
            o != l
                && across(o)
                && near(o.0[1 - k], end[1 - k], AT)
                && low - GAP < end[k]
                && end[k] < high + GAP
        })
    };
    let to_face = |end: &P| (end[k] - b[k]).abs().min((end[k] - b[k + 2]).abs());
    let point_at = |end: &P| {
        let mut slanted = dashed.iter().filter(|l| !along(l) && !across(l));
        slanted.any(|l| ends_at(l, end))
    };
    let is_open = |l: &Line| {
        let open = |end: &P| to_face(end) > GAP && !goes_on(l, end);
        let ends = [l.0, l.1];
        across(l)
            && ends
                .iter()
                .any(|e| !at_face(e[k]) && (open(e) || point_at(e)))
    };
    of.arcs.iter().chain(&rounds).any(Arc::whole)
        || all().any(wall_to_floor)
        || dashed.iter().any(|l| is_floor(l) || is_open(l))
}
