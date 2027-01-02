//! The small lines and rounds inside of a view that are no edges by their color alone, or because they close nothing (#361). A small hole,
//! a slot, a key seat or a short slanted edge can be drawn so, and no length is too short for one. So each of them is counted, but for
//! those that are proven to be something else: a piece of an arrow head, of a dimension line, of a leader, of a middle line or of hatching.
//! Provenance: original code; plane geometry.

use super::Given;
use super::given::Turn;
use super::heads;
use super::inside::{Known, is_hatching, is_middle};
use super::look_thread::Threaded;
use super::of_a_size::{from_line, goes_on};
use super::over::{drawn_for_not_edge, joins_edges, leads_to_thread, length_inside, round_thread};
use super::page::{Arc, Group, Line, P, TOUCH, View, bounds, dist, near};
use super::signs::leaders;
use crate::file::{File, Kind};

/// Points: what is shorter has no direction, as a dot.
const DOT: f64 = 0.05;
/// Points: two rounds are one.
const SAME: f64 = 0.3;
/// So many pairs of lines are looked at. With more, each small line is counted without a look.
const MOST: usize = 4_000_000;

fn middle((a, b): Line) -> P {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// Whether this place is on a line or a round of these groups or of the view, but for the line itself, drawn once or more often.
fn is_held(p: P, own: Line, groups: &[&Group], v: &View) -> bool {
    let twin = |l: &Line| {
        let is = |a: P, b: P| dist(l.0, a) < SAME && dist(l.1, b) < SAME;
        is(own.0, own.1) || is(own.1, own.0)
    };
    let on = |l: &Line| from_line(p, *l).0 < TOUCH && !twin(l);
    let on_arc = |c: &Arc| {
        near(dist(p, c.centre), c.radius, TOUCH)
            && c.pieces().iter().any(|l| from_line(p, *l).0 < TOUCH)
    };
    let lines = groups.iter().flat_map(|g| &g.lines);
    let arcs = groups.iter().flat_map(|g| &g.arcs);
    lines.chain(&v.lines).any(on) || arcs.chain(&v.arcs).any(on_arc)
}

/// Whether it lies between the two marks of a length, as a piece of its dimension line.
fn between_marks(s: &Given, line: Line) -> bool {
    let &[p, q] = s.points.as_slice() else {
        return false;
    };
    let on = |e: P| from_line(e, (p, q)).0 < 1.0;
    s.kind == Kind::Length && on(line.0) && on(line.1)
}

/// How many small lines and rounds of these groups can be edges of the view. `others`: all groups in no width of the edges. `short`:
/// longer ones are looked at in over.rs. `is_cut`: the view is a section.
pub fn can_be_edges(
    others: &[&Group],
    of: &Known,
    sizes: &[Given],
    threads: &[&Threaded],
    (short, is_cut): (f64, bool),
) -> usize {
    let v = of.view;
    let is_small = |l: &&Line| {
        let long = dist(l.0, l.1);
        let is_in = v.holds(&l.0) && v.holds(&l.1) || v.holds(&middle(**l));
        // Or a longer line that comes into the view for a short way.
        (DOT..=short).contains(&long) && is_in
            || long > short
                && !(v.holds(&l.0) && v.holds(&l.1))
                && (2.0 * TOUCH..=short).contains(&length_inside(v, **l))
    };
    let small: Vec<Line> = others
        .iter()
        .flat_map(|g| &g.lines)
        .filter(is_small)
        .copied()
        .collect();
    let arcs = others.iter().flat_map(|g| &g.arcs);
    let is_round = |c: &&Arc| {
        let known = |s: &Given| {
            let alike = |c: &Arc| {
                let same =
                    |o: &Arc| dist(o.centre, c.centre) < SAME && near(o.radius, c.radius, SAME);
                v.arcs.iter().any(same)
            };
            goes_on(s, c) && (s.kind == Kind::Angle || alike(c))
        };
        c.radius <= short / 2.0
            && (v.holds(&c.centre) || c.extremes().iter().any(|p| v.holds(p)))
            && !sizes.iter().any(known)
            && !threads.iter().any(|t| round_thread(t, c))
    };
    let rounds = arcs.filter(is_round).count();
    let many = others
        .iter()
        .map(|g| g.lines.len() + g.arcs.len())
        .sum::<usize>();
    let all = many + v.lines.len() + v.arcs.len() + sizes.len();
    if small.is_empty() || small.len().saturating_mul(all) > MOST {
        return small.len() + rounds;
    }
    let mut lines = Group {
        lines: others.iter().flat_map(|g| g.lines.clone()).collect(),
        ..Group::default()
    };
    let heads = heads::take(&mut lines).unwrap_or_default();
    // A longer line that comes into the view can be a leader. A short one is not asked: the sides of a small shape on a leader would
    // go with it.
    let led = leaders(of.arrows, of.lines).unwrap_or_default();
    let is_explained = |line: &Line| {
        // The same edge once more.
        let on = |edge: &Line| from_line(line.0, *edge).0 < 0.3 && from_line(line.1, *edge).0 < 0.3;
        let is_loose = || {
            let held = |p: P| is_held(p, *line, others, v);
            !(held(line.0) && held(line.1))
        };
        // An edge can lie at a mark as well, but both of its ends are held.
        let of_a_size = || {
            sizes.iter().any(|s| {
                between_marks(s, *line) && !joins_edges(*line, v, sizes)
                    || drawn_for_not_edge(s, *line, v) && is_loose()
            })
        };
        v.lines.iter().any(on)
            || heads.contains(line)
            || dist(line.0, line.1) > short && led.contains(line)
            || is_middle(of, *line)
            || is_cut && is_hatching(of, *line)
            || of_a_size()
            || threads.iter().any(|t| leads_to_thread(t, *line)) && is_loose()
    };
    rounds + small.iter().filter(|l| !is_explained(l)).count()
}

/// How the text about marks goes on that the reader of a picture could make nothing of.
pub const NOT_READ: &str = " of the part, though nobody could read ";
/// Points: so near at a view a mark can be an edge of it.
const BESIDE: f64 = 4.0;

/// The marks in or at each view that are neither a line nor a letter for the reader of a picture, in words: what the part may lack.
pub fn unread_marks(file: &File, turn: &Turn, views: &[View]) -> Vec<String> {
    let boxes = file.unexplained.iter().map(|[x0, y0, x1, y1]| {
        let corners = [[*x0, *y0], [*x1, *y0], [*x1, *y1], [*x0, *y1]];
        bounds(&corners.map(|p| turn.at(p)))
    });
    let boxes: Vec<_> = boxes.collect();
    let told = |v: &View| {
        let at = |b: &&[f64; 4]| {
            v.x0 - BESIDE < b[2]
                && b[0] < v.x1 + BESIDE
                && v.y0 - BESIDE < b[3]
                && b[1] < v.y1 + BESIDE
        };
        let many = boxes.iter().filter(at).count();
        let (what, is_none, it, if_so) = match many {
            0 => return None,
            1 => ("small mark", "is no edge", "it", "it is an edge"),
            _ => ("small marks", "are no edges", "them", "they are edges"),
        };
        Some(format!(
            "{many} {what} in {} {is_none}{NOT_READ}{it} (if {if_so}, this is not the whole part)",
            v.called()
        ))
    };
    views.iter().filter_map(told).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many of these small lines and rounds in a view of 200 x 100 can be edges. The view has a hole of 20 at [70, 30].
    fn left(lines: &[Line], arcs: &[Arc], sizes: &[Given]) -> usize {
        let p = [[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]];
        let sides = (0..4).map(|i| (p[i], p[(i + 1) % 4])).collect();
        let view = View::new(sides, &[round([70.0, 30.0], 10.0)]);
        let group = Group {
            lines: lines.to_vec(),
            arcs: arcs.to_vec(),
            ..Group::default()
        };
        let of = Known {
            arrows: &[],
            view: &view,
            turned: false,
            lines,
            arcs,
        };
        can_be_edges(&[&group], &of, sizes, &[], (6.0, false))
    }

    fn round(centre: P, radius: f64) -> Arc {
        Arc {
            centre,
            radius,
            from: 0.0,
            sweep: std::f64::consts::TAU,
            id: 0,
            other: None,
        }
    }

    fn square(s: f64) -> Vec<Line> {
        let p = [[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]].map(|[x, y]| [130.0 + x, 60.0 + y]);
        (0..4).map(|i| (p[i], p[(i + 1) % 4])).collect()
    }

    #[test]
    fn no_side_of_a_small_hole_is_too_short() {
        for s in [0.2, 1.4, 4.4, 5.8] {
            assert_eq!(left(&square(s), &[], &[]), 4, "{s}");
        }
        assert_eq!(left(&[], &[round([130.0, 60.0], 0.7)], &[]), 1);
    }

    #[test]
    fn a_leader_that_ends_just_inside_of_the_view_is_none_and_a_short_line_is() {
        let with = |line: Line| {
            let p = [[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]];
            let sides = (0..4).map(|i| (p[i], p[(i + 1) % 4])).collect();
            let view = View::new(sides, &[]);
            let lines = [line];
            let group = Group {
                lines: lines.to_vec(),
                ..Group::default()
            };
            let of = Known {
                arrows: &[[[196.0, 60.0], [195.0, 60.0]]],
                view: &view,
                turned: false,
                lines: &lines,
                arcs: &[],
            };
            can_be_edges(&[&group], &of, &[], &[], (6.0, false))
        };
        assert_eq!(with(([196.0, 60.0], [240.0, 60.0])), 0, "into the arrow");
        assert_eq!(with(([196.0, 50.0], [240.0, 50.0])), 1, "beside it");
        assert_eq!(with(([196.0, 60.0], [199.5, 60.0])), 1, "a short one");
    }

    #[test]
    fn a_small_line_that_is_something_else_is_none() {
        let again = ([20.0, 0.0], [24.0, 0.0]);
        assert_eq!(left(&[again], &[], &[]), 0, "a piece of an edge once more");
        let beside = ([220.0, 40.0], [224.0, 40.0]);
        assert_eq!(left(&[beside], &[], &[]), 0, "outside of the view");
        let width = Given {
            points: vec![[0.0, 50.0], [200.0, 50.0]],
            ..Given::new(0, Kind::Length)
        };
        let piece = ([100.0, 50.0], [104.0, 50.0]);
        assert_eq!(left(&[piece], &[], &[width]), 0, "of a dimension line");
        assert_eq!(left(&[piece], &[], &[]), 1, "without that size");
    }
}
