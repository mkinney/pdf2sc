//! The lines that the builder passes over: whole ones inside of a view, in another width than its edges, that are not
//! the lines of a size. They are counted and told before and after the part is built.
//! Provenance: original code; the distances are those of our own drawings (tools/roundtrip/sheet.py).

use super::inside::{Known, can_be_edges};
use super::left_lines::KNOWN;
use super::letters::{LETTERS, letters_in};
use super::look_thread::Threaded;
use super::of_a_size::{ARROW, ends_at, from_line, is_between, runs_along};
pub use super::of_a_size::{across_round, drawn_for, goes_on};
use super::one_width::{COLORED, LOOSE};
use super::page::{Arc, Group, Line, P, View, circle, dist, near, outlines};
use super::small_lines;
pub use super::small_lines::unread_marks;
use super::turned::aslant;
use super::{Given, Res};
use crate::file::Kind;

/// Shorter lines and smaller rounds than these are arrows and letters; in a small view they are a share of it.
const SHORT: f64 = 6.0;
const SHARE: f64 = 0.2;

/// The same where the width does not say that the line is no edge of this view (one_width.rs). A mark at an edge needs no
/// extension line, so a line that only ends there or goes on behind it is none. A leader does end at an edge: that of a
/// round points at its middle, and a note has one mark.
pub(super) fn drawn_for_not_edge(s: &Given, line: Line, v: &View) -> bool {
    let (a, b) = line;
    let at_edge = |p: P| {
        let on = |c: &Arc| near(dist(p, c.centre), c.radius, 1.0);
        v.lines.iter().any(|l| from_line(p, *l).0 < 1.0) || v.arcs.iter().any(on)
    };
    let (between, leader) = match *s.points.as_slice() {
        [_] => (false, true),
        [p, q] => {
            let nearer = |e: P| if dist(e, p) < dist(e, q) { p } else { q };
            let explained = |e: P| from_line(e, (p, q)).0 < 1.0 || !at_edge(nearer(e));
            (
                is_between(p, q, line) && explained(a) && explained(b),
                false,
            )
        }
        _ if s.kind == Kind::Angle => (runs_along(s, line), false),
        _ => {
            let points_at = |(m, _): (P, f64)| {
                let area = (b[0] - a[0]) * (m[1] - a[1]) - (b[1] - a[1]) * (m[0] - a[0]);
                area.abs() < dist(a, b)
            };
            (false, circle(&s.points).is_some_and(points_at))
        }
    };
    let mut marks = s.points.iter();
    between || marks.any(|p| ends_at(*p, line) && (leader || !at_edge(*p)))
}

/// Whether a line ends at edges of its view on both sides, as an edge does, and is not the dimension line between the own marks of
/// a size. An extension line can end so by chance, and nothing tells the two apart.
pub(super) fn joins_edges((a, b): Line, v: &View, sizes: &[Given]) -> bool {
    let on_arc = |p: P, c: &Arc| c.pieces().iter().any(|l| from_line(p, *l).0 < 1.0);
    let meets = |p: P| {
        v.lines.iter().any(|l| from_line(p, *l).0 < 1.0) || v.arcs.iter().any(|c| on_arc(p, c))
    };
    let is_its = |s: &Given| match *s.points.as_slice() {
        [p, q] => [(a, b), (b, a)]
            .iter()
            .any(|(a, b)| dist(*a, p).max(dist(*b, q)) < 1.0),
        // Through the middle of a round, from side to side.
        _ if s.kind == Kind::Diameter => circle(&s.points).is_some_and(|(middle, r)| {
            let on = |e: P| near(dist(e, middle), r, 1.0);
            from_line(middle, (a, b)).0 < 1.0 && on(a) && on(b)
        }),
        _ => false,
    };
    meets(a) && meets(b) && !sizes.iter().any(is_its)
}

/// How much of a line is inside of a view and not along its sides.
pub(super) fn length_inside(v: &View, (a, b): Line) -> f64 {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (k, low, high) in [(0, v.x0, v.x1), (1, v.y0, v.y1)] {
        let (low, high, way) = (low + 1.0, high - 1.0, b[k] - a[k]);
        if way != 0.0 {
            let [p, q] = [(low - a[k]) / way, (high - a[k]) / way];
            from = from.max(p.min(q));
            to = to.min(p.max(q));
        } else if a[k] < low || high < a[k] {
            return 0.0;
        }
    }
    (to - from).max(0.0) * dist(a, b)
}

/// Whether an arc is the outside of a thread, which is drawn thin around its hole; or a line its leader.
pub(super) fn round_thread(t: &Threaded, c: &Arc) -> bool {
    t.side.is_none()
        && dist(t.middle, c.centre) < 1.0
        && t.drawn - 0.6 < c.radius
        && c.radius < t.outside + 0.6
}

pub fn leads_to_thread(t: &Threaded, (a, b): Line) -> bool {
    let at =
        |p: P, q: P| dist(t.middle, p) < t.outside + 1.0 && dist(t.middle, q) > 3.0 * t.outside;
    at(a, b) || at(b, a)
}

/// Up to which length a line of this view is a small one.
fn short_in(v: &View) -> f64 {
    let [wide, high] = v.size();
    SHORT.min(SHARE * wide.min(high))
}

/// The lines and rounds inside of a view that are in another width than its edges, which have this `width`, and are drawn for no
/// size and no thread. On a sheet with one width such a line may go a little beyond the view. `hatched`: the view is a section,
/// and its slanted lines are none of the part.
pub fn other_lines(
    (groups, width): (&[Group], f64),
    v: &View,
    sizes: &[Given],
    threads: &[&Threaded],
    hatched: bool,
) -> (Vec<Line>, Vec<Arc>) {
    let is_other = |g: &&Group| !g.dash && g.width != width && g.width != LETTERS;
    let others = || groups.iter().filter(is_other);
    let short = short_in(v);
    let counts = |(width, l): &(f64, &Line)| {
        let (a, b) = **l;
        let (colored, loose) = (*width == COLORED, [LOOSE, COLORED].contains(width));
        let near_by = |p: &P| {
            v.x0 - ARROW < p[0] && p[0] < v.x1 + ARROW && v.y0 - ARROW < p[1] && p[1] < v.y1 + ARROW
        };
        let inside = v.holds(&a) && v.holds(&b) && dist(a, b) > short;
        let crosses = || near_by(&a) && near_by(&b) && length_inside(v, (a, b)) > short;
        let of_size = |s: &Given| {
            if loose {
                drawn_for_not_edge(s, **l, v)
            } else {
                drawn_for(s, **l)
            }
        };
        // The same edge once more.
        let on = |edge: &Line| from_line(a, *edge).0 < 0.3 && from_line(b, *edge).0 < 0.3;
        (inside || loose && crosses())
            && !(hatched && aslant(l))
            && !v.lines.iter().any(on)
            && (colored && joins_edges(**l, v, sizes)
                || !sizes.iter().any(of_size) && !threads.iter().any(|t| leads_to_thread(t, **l)))
    };
    let inside = |c: &&Arc| {
        let all = || c.extremes().iter().all(|p| v.holds(p));
        c.radius > short / 2.0
            && (v.holds(&c.centre) || all())
            && !sizes.iter().any(|s| goes_on(s, c))
            && !threads.iter().any(|t| round_thread(t, c))
    };
    let lines = others().flat_map(|g| g.lines.iter().map(move |l| (g.width, l)));
    let lines = lines.filter(counts).map(|(_, l)| *l).collect();
    let arcs = others().flat_map(|g| &g.arcs).filter(inside);
    (lines, arcs.copied().collect())
}

/// What the view of the face of a flat plate shows dashed, in words: no such plate has anything behind its face.
pub fn hidden_in_face(v: &View, threads: &[Threaded]) -> Option<String> {
    let seen = |(a, b): &&Line| {
        let on = |edge: &Line| from_line(*a, *edge).0 < 0.3 && from_line(*b, *edge).0 < 0.3;
        v.lines.iter().any(on)
    };
    let again = |c: &&Arc| {
        let one = |o: &Arc| dist(o.centre, c.centre) < 1.0 && near(o.radius, c.radius, 0.3);
        v.arcs.iter().any(one) || threads.iter().any(|t| round_thread(t, c))
    };
    let lines = v.dashed.iter().filter(|l| !seen(l)).count();
    let many = lines + v.dashed_arcs.iter().filter(|c| !again(c)).count();
    let what = if many == 1 { "line" } else { "lines" };
    (many > 0).then(|| {
        format!(
            "{many} dashed {what} inside of {}, though it was made as one flat plate (if something is cut from behind there, this is not the whole part)",
            v.called()
        )
    })
}

/// How the text about lines goes on that are no edges by their color alone.
pub const BY_COLOR: &str = " of the part, because of ";

fn by_color(many: usize, v: &View) -> String {
    let (what, is_none, color, if_so) = match many {
        1 => ("line", "is no edge", "its color", "it is an edge"),
        _ => ("lines", "are no edges", "their color", "they are edges"),
    };
    format!(
        "{many} {what} in {} {is_none}{BY_COLOR}{color} (if {if_so}, this is not the whole part)",
        v.called()
    )
}

/// The lines that are passed over.
#[derive(Default)]
pub struct Over {
    /// What is left out, in words, one text for each view that has such lines.
    pub told: Vec<String>,
    /// What was taken for no edge by its color, in the same way.
    pub by_color: Vec<String>,
    /// One of those of `told` can be an edge (inside.rs).
    pub can_be_edge: bool,
}

/// `cut`: the view that is a section; its hatching is no line of the part. `arrows`: those of the sheet (inside.rs). `side`: the
/// view of a turned part from its side.
pub fn passed_over(
    groups: &[Group],
    sizes: &[Given],
    views: &[View],
    threads: &[Threaded],
    cut: Option<usize>,
    (arrows, side): (&[[P; 2]], Option<usize>),
) -> Res<Over> {
    let width = outlines(groups, sizes)?.width;
    let what = if groups.iter().any(|g| !g.dash && g.width < 0.0) {
        "apart from its closed outlines"
    } else {
        "in another width than its edges"
    };
    // Then all lines that are not as wide as the edges are so by their color, but for letters.
    let is_colored = groups.iter().any(|g| g.width == COLORED);
    let is_other = |g: &&Group| !g.dash && g.width != width && g.width != LETTERS;
    let others: Vec<&Group> = groups.iter().filter(is_other).collect();
    let lines: Vec<Line> = others.iter().flat_map(|g| g.lines.clone()).collect();
    let arcs: Vec<Arc> = others.iter().flat_map(|g| g.arcs.clone()).collect();
    let mut out = Over::default();
    for (i, v) in views.iter().enumerate() {
        let its: Vec<&Threaded> = threads.iter().filter(|t| t.view == i).collect();
        let hatched = cut == Some(i);
        let known = Known {
            arrows,
            view: v,
            turned: side == Some(i),
            lines: &lines,
            arcs: &arcs,
        };
        let (mut mine, mut rounds) = other_lines((groups, width), v, sizes, &its, hatched);
        // No line is too small to be named, whatever says that it is no edge.
        let mut small =
            small_lines::can_be_edges(&others, &known, sizes, &its, (short_in(v), hatched));
        if is_colored && mine.len() + rounds.len() + small > 0 {
            let many = mine.len() + rounds.len() + small;
            out.by_color.push(by_color(many, v));
            (mine, rounds, small) = (Vec::new(), Vec::new(), 0);
        }
        let asked = can_be_edges(&known, &mine, &rounds);
        let open = asked + small + letters_in(groups, v);
        let line = |n: usize| format!("{n} {}", if n == 1 { "line" } else { "lines" });
        let others = mine.len() + rounds.len() - asked;
        if others > 0 {
            let its = v.called();
            out.told
                .push(format!("{} inside of {its}, {KNOWN}", line(others)));
        }
        if open > 0 {
            out.can_be_edge = true;
            let if_so = match open {
                1 => "it is an edge",
                _ => "they are edges",
            };
            out.told.push(format!(
                "{} inside of {}, {what} (if {if_so}, this is not the whole part)",
                line(open),
                v.called()
            ));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_belongs_to_a_radius_only_on_its_own_round() {
        let size = |kind| Given {
            value: 10.0,
            points: vec![[110.0, 100.0], [100.0, 110.0], [90.0, 100.0]],
            ..Given::new(0, kind)
        };
        let arc = |x: f64, radius: f64, sweep: f64| Arc {
            centre: [x, 100.0],
            radius,
            from: 0.0,
            sweep,
            id: 0,
            other: None,
        };
        let radius = size(Kind::Radius);
        assert!(goes_on(&radius, &arc(100.0, 10.0, 1.0)));
        assert!(!goes_on(&radius, &arc(100.0, 14.0, 1.0)), "beside it");
        assert!(!goes_on(&radius, &arc(105.0, 10.0, 1.0)), "another middle");
        assert!(!goes_on(&radius, &arc(100.0, 10.0, 7.0)), "a whole circle");
        assert!(!goes_on(&size(Kind::Diameter), &arc(100.0, 10.0, 1.0)));
    }
}
