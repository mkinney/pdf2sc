//! The two axes of a view (#201): middle lines, one level and one upright, across all of it. A sheet can measure its places from
//! them, though the part has no edge and no round there.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-hole-table.md.

use super::Given;
use super::beyond::{INSIDE, inside};
use super::page::{Group, Line, View, near};
use super::sheet::Marked;
use crate::file::Kind;

/// Points: the end of a size stands at a line, as in `Solver::view_of`.
const AT: f64 = 0.4;

/// Points: how far a line may be from the middle. The places of a file are often rounded to a tenth, and the middle of two of them
/// is off by no more than that.
pub const EXACT: f64 = 0.12;
/// The share of the view that a middle line of the outline runs along. The cross of a hole is shorter.
const WHOLE: f64 = 0.9;

/// From where to where a view goes along the paper's k.
fn ends(v: &View, k: usize) -> [f64; 2] {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

/// Whether this line goes level (k = 0) or upright (k = 1) across the whole view.
fn crosses(l: &Line, k: usize, v: &View) -> bool {
    let [low, high] = ends(v, k);
    let level = near(l.0[1 - k], l.1[1 - k], 0.05);
    level && l.0[k].min(l.1[k]) < low - 1.0 && high + 1.0 < l.0[k].max(l.1[k])
}

/// Whether these are two middle lines, one level and one upright, and each crosses the whole view: the axes that a sheet measures
/// from. One alone can be the only trace of a hole that the builder does not see, and so can a third one.
fn are_axes(lines: &[Line], v: &View) -> bool {
    matches!(lines, [a, b] if (0..2).any(|k| crosses(a, k, v) && crosses(b, 1 - k, v)))
}

/// The axes of a view, when no other middle line crosses all of it: a length may end at them. Else those that run through the middle
/// of the view (#383).
pub fn axes(groups: &[Group], v: &View) -> Vec<Line> {
    let chained = groups.iter().filter(|g| g.dash && g.chain);
    let across = chained.flat_map(|g| &g.lines);
    let across = across.filter(|l| inside(**l, v) >= INSIDE && (0..2).any(|k| crosses(l, k, v)));
    let mut all: Vec<Line> = across.copied().collect();
    if !are_axes(&all, v) {
        all.retain(|l| (0..2).any(|k| in_the_middle(l, v, k)));
    }
    all
}

/// Whether this chain line runs along the whole view and through its middle, across the paper's k.
pub fn in_the_middle(line: &Line, v: &View, k: usize) -> bool {
    let (whole, along) = (ends(v, k), ends(v, 1 - k));
    let [from, to] = [line.0, line.1].map(|p| p[1 - k].clamp(along[0], along[1]));
    near(line.0[k], line.1[k], 0.05)
        && near(line.0[k], (whole[0] + whole[1]) / 2.0, EXACT)
        && (to - from).abs() > WHOLE * (along[1] - along[0])
}

/// The middle of the view along the paper's k, when a middle line runs through it. `cut`: a view is a section, and a line across the
/// whole of another one can be the line where it is cut. That one says nothing about the middle.
pub fn middle_of(v: &View, k: usize, cut: bool) -> Option<f64> {
    let whole = ends(v, k);
    let across = v.axes.iter().filter(|_| !cut);
    let mut all = across.chain(&v.middles);
    all.any(|l| in_the_middle(l, v, k))
        .then_some((whole[0] + whole[1]) / 2.0)
}

/// Whether a length of the drawing is measured from this line.
pub fn is_measured_from((a, b): Line, sizes: &[Given]) -> bool {
    let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
        return false;
    };
    let from = |s: &Given| match s.points[..] {
        [p, q] if s.kind == Kind::Length => {
            near(p[1 - k], q[1 - k], 0.3) && [p, q].iter().any(|e| near(e[k], a[k], AT))
        }
        _ => false,
    };
    sizes.iter().any(from)
}

/// Where the part has nothing at an axis, a length from there cannot be found in it. Two of them can: their other ends are as far
/// apart as their numbers say. So each is compared with another one from the same axis.
pub fn compare(views: &[View], sizes: &mut [Marked]) {
    for v in views {
        for (a, b) in &v.axes {
            let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
                continue;
            };
            let axis = a[k];
            let lines = v.lines.iter().flat_map(|l| [l.0[k], l.1[k]]);
            let mut there = lines.chain(v.arcs.iter().map(|c| c.centre[k]));
            if there.any(|at| near(at, axis, AT)) {
                continue;
            }
            // The number of the size, its other end, and how far that is with its sign.
            let from_axis = |(i, s): (usize, &Marked)| match *s {
                Marked::Length(_, value, way, [p, q]) if way == k => {
                    let far = if near(p, axis, AT) {
                        q
                    } else if near(q, axis, AT) {
                        p
                    } else {
                        return None;
                    };
                    Some((i, far, value * (far - axis).signum()))
                }
                _ => None,
            };
            let all: Vec<_> = sizes.iter().enumerate().filter_map(from_axis).collect();
            for (n, (i, far, value)) in all.iter().enumerate() {
                let others = all[n + 1..].iter().chain(&all[..n]);
                let mut others = others.filter(|o| !near(o.1, *far, 2.0 * AT));
                if let Some((_, end, other)) = others.next()
                    && let Marked::Length(_, long, _, ends) = &mut sizes[*i]
                {
                    (*long, *ends) = ((value - other).abs(), [*far, *end]);
                }
            }
        }
    }
}
