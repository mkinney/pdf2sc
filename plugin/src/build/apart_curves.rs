//! Lines that can be the curve at which a hole ends in a slanted face, in a groove or in another hole (#373). The builder knows no
//! such curve: it took one for a window, a pocket or a hidden edge, and there was no part. So when the sheet makes none, it is
//! planned once more without these lines, and then they are put back. Each has to lie at a hole that meets a slanted edge or
//! another round in some view; else the first answer stays (hole_ends.rs). The built part is compared with every line of the sheet all
//! the same (look.rs, look_curve.rs). Where nobody compares them, on a sheet that is not to scale, no line is set aside: it could be an edge,
//! and nothing would say that it is not in the part. An edge that runs over a hole, as the bottom of a groove does, is drawn in pieces from rim to
//! rim; for the plan it is one line.
//! Provenance: original code; plane geometry.

use super::given::{Turn, marks};
use super::hole_ends::{bent_ends, ends_there, holds};
use super::not_to_scale::no_witness;
use super::page::{Arc, Group, Line, P, dist, near, outlines};
use super::plan::{Plan, Which};
use super::sheet::{Lines, Shown};
use super::views::Chosen;
use super::which_end::of_chosen;
use super::work;
use crate::file::File;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Points: two ends that are one place.
const ONE: f64 = 0.3;
/// Radians: a curve in short pieces bends no more than this from one to the next.
const BEND: f64 = 0.6;
/// Radians: a round that runs into a side so is a rounded corner or the end of a slot.
const SMOOTH: f64 = 0.17;
/// Fewer pieces than this are edges.
const PIECES: usize = 4;
/// Each line is compared with each other one here. A sheet with more lines than this is not planned once more.
const MOST: usize = 1500;

/// The two ends of a line or an arc, each with the way that leads out of it; how long it is; and whether it is level or upright.
type Piece = ([(P, f64); 2], f64, bool);

/// The lines that are kept from the plan, and the ones that are only for it.
#[derive(Default)]
struct Apart {
    seen: Lines,
    hidden: Lines,
    bridges: Vec<Line>,
}

/// How much two ways differ, from 0 to half a turn.
fn turn(a: f64, b: f64) -> f64 {
    let by = (a - b).rem_euclid(TAU);
    by.min(TAU - by)
}

fn is_level(l: &Line) -> bool {
    (0..2).any(|k| near(l.0[k], l.1[k], 0.05))
}

/// The two ends of a line, each with the way that leads out of the line there.
fn ends((a, b): &Line) -> [(P, f64); 2] {
    let way = (b[1] - a[1]).atan2(b[0] - a[0]);
    [(*a, way + PI), (*b, way)]
}

fn ends_of_arc(c: &Arc) -> [(P, f64); 2] {
    let [a, b] = c.ends();
    [(a, c.from - FRAC_PI_2), (b, c.from + c.sweep + FRAC_PI_2)]
}

/// Which of the lines, and then of the open arcs, follow each other as the pieces of one curve do. Where it goes farthest a piece can
/// be level, but no straight edge is as short as those.
fn in_chains(lines: &[Line], arcs: &[Arc]) -> Vec<bool> {
    let mut all: Vec<Piece> = Vec::new();
    all.extend(lines.iter().map(|l| (ends(l), dist(l.0, l.1), is_level(l))));
    all.extend(
        arcs.iter()
            .map(|c| (ends_of_arc(c), c.radius * c.sweep, false)),
    );
    let follows = |(a, long, level): &([(P, f64); 2], f64, bool),
                   b: &([(P, f64); 2], f64, bool)| {
        if *level && b.2 || (*level || b.2) && long.max(b.1) > 3.0 * long.min(b.1) {
            return false;
        }
        let meets = |(p, way): &(P, f64)| {
            let is = |(q, back): &(P, f64)| dist(*p, *q) < ONE && turn(*way, back + PI) < BEND;
            b.0.iter().any(is)
        };
        a.iter().any(meets)
    };
    let mut heap: Vec<usize> = (0..all.len()).collect();
    for i in 0..all.len() {
        for k in 0..i {
            let (a, b) = (heap[i], heap[k]);
            if a != b && follows(&all[i], &all[k]) {
                heap.iter_mut().filter(|h| **h == a).for_each(|h| *h = b);
            }
        }
    }
    let is = |i: usize| heap.iter().filter(|h| **h == heap[i]).count() >= PIECES;
    (0..all.len()).map(is).collect()
}

/// Whether both ends of a round run smoothly into straight lines.
fn is_corner(c: &Arc, lines: &[Line]) -> bool {
    ends_of_arc(c).iter().all(|(p, way)| {
        let mut all = lines.iter().flat_map(ends);
        all.any(|(q, back)| dist(*p, q) < ONE && turn(*way, back + PI) < SMOOTH)
    })
}

/// A line whose two ends meet nothing else of its kind.
fn is_loose(n: usize, group: &Group) -> bool {
    let others = group.lines.iter().enumerate().filter(|(i, _)| *i != n);
    let others: Vec<Line> = others.map(|(_, l)| *l).collect();
    let free = |p: P| {
        let on_line = |l: &Line| {
            let long = dist(l.0, l.1).max(1e-9);
            dist(p, l.0) + dist(p, l.1) < long + 0.05
        };
        let on_arc = |c: &Arc| near(dist(p, c.centre), c.radius, ONE);
        !others.iter().any(on_line) && !group.arcs.iter().any(on_arc)
    };
    let (a, b) = group.lines[n];
    free(a) && free(b)
}

/// Whether a line goes from the end of one hidden wall to the end of another one, as the bottom of a hole does too.
fn from_wall_to_wall(l: &Line, hidden: &[Line]) -> bool {
    let Some(k) = (0..2).find(|k| near(l.0[*k], l.1[*k], 0.05)) else {
        return false;
    };
    let wall = |w: &&Line| near(w.0[1 - k], w.1[1 - k], 0.05) && dist(w.0, w.1) > ONE;
    let ends_at = |p: P| {
        let mut walls = hidden.iter().filter(wall);
        walls.any(|w| dist(w.0, p) < ONE || dist(w.1, p) < ONE)
    };
    ends_at(l.0) && ends_at(l.1)
}

/// The way across a circle where one straight line ends at its two sides. Few lines end at a circle, so only those are compared with
/// each other (#492).
fn bridges(group: &Group) -> Vec<Line> {
    let mut out = Vec::new();
    for c in group.arcs.iter().filter(|c| c.whole()) {
        let on = |(p, _): &(P, f64)| near(dist(*p, c.centre), c.radius, ONE);
        let at = |l: &Line| -> Vec<(P, f64)> { ends(l).into_iter().filter(on).collect() };
        let all: Vec<_> = group.lines.iter().map(at).collect();
        let all: Vec<_> = all.iter().filter(|ends| !ends.is_empty()).collect();
        for (n, one) in all.iter().enumerate() {
            work::compared(n);
            for other in &all[..n] {
                for &(p, way) in *one {
                    for &(q, back) in *other {
                        let across = (q[1] - p[1]).atan2(q[0] - p[0]);
                        let straight = turn(way, across) < 0.01 && turn(back + PI, across) < 0.01;
                        if dist(p, q) > ONE && straight {
                            out.push((p, q));
                        }
                    }
                }
            }
        }
    }
    out
}

/// The lines without those that can be such curves. `floors`: also the lines that could be the bottom of a hole.
/// `can`: whether what lies at these places may be one.
fn without(
    groups: &[Group],
    outline: &Group,
    floors: bool,
    can: &dyn Fn(&[P]) -> bool,
) -> (Vec<Group>, Apart) {
    let mut apart = Apart::default();
    let mut out = groups.to_vec();
    let hidden = groups.iter().filter(|g| g.dash && !g.chain);
    let hidden: Vec<Line> = hidden.flat_map(|g| g.lines.iter().copied()).collect();
    for g in &mut out {
        let is_outline = !g.dash && g.width == outline.width;
        if g.chain || !(g.dash || is_outline) {
            continue;
        }
        let into = if g.dash {
            &mut apart.hidden
        } else {
            &mut apart.seen
        };
        let (open, mut kept): (Vec<Arc>, Vec<Arc>) = g.arcs.iter().partition(|c| !c.whole());
        let chained = in_chains(&g.lines, &open);
        let gone = |i: usize| {
            let is = chained[i]
                || is_outline && is_loose(i, g)
                || floors && from_wall_to_wall(&g.lines[i], &hidden);
            is && can(&[g.lines[i].0, g.lines[i].1])
        };
        let gone: Vec<bool> = (0..g.lines.len()).map(gone).collect();
        for (c, chained) in open.iter().zip(&chained[g.lines.len()..]) {
            let is = g.dash || *chained || !is_corner(c, &g.lines);
            if is && can(&c.extremes()) {
                into.arcs.push(*c);
            } else {
                kept.push(*c);
            }
        }
        let all = g.lines.iter().zip(&gone);
        into.lines
            .extend(all.filter(|(_, gone)| **gone).map(|(l, _)| *l));
        let mut gone = gone.into_iter();
        g.lines.retain(|_| !gone.next().unwrap_or(false));
        g.arcs = kept;
        for (id, c) in g.arcs.iter_mut().enumerate() {
            c.id = id;
        }
        if is_outline {
            apart.bridges = bridges(g);
            g.lines.extend(&apart.bridges);
        }
    }
    (out, apart)
}

/// The lines, seen or hidden, of the view that holds these places.
fn in_view<'a>(views: &'a mut [Shown], spots: &[P], hidden: bool) -> Option<&'a mut Lines> {
    let view = views.iter_mut().find(|v| holds(v, spots))?;
    Some(if hidden {
        &mut view.hidden
    } else {
        &mut view.seen
    })
}

/// Whether places lie at a hole of this plan that can end in a curve.
fn at_ends(plan: &Plan) -> impl Fn(&[P]) -> bool + use<> {
    let views = plan.sheet.views.clone();
    let ends = bent_ends(&views);
    move |spots| ends_there(&views, &ends, spots)
}

impl Apart {
    fn is_empty(&self) -> bool {
        let none = |l: &Lines| l.lines.is_empty() && l.arcs.is_empty();
        none(&self.seen) && none(&self.hidden) && self.bridges.is_empty()
    }

    /// The plan with the lines of the sheet as they are. None when one of them is in no view, or not at the end of a hole.
    fn put_back(self, mut plan: Plan) -> Option<Plan> {
        // A turned part has its bores from the side, and no circle for a hole across it.
        if plan.sheet.side.is_some() {
            return None;
        }
        let can = at_ends(&plan);
        let all = || [&self.seen, &self.hidden].into_iter();
        let lines = all().flat_map(|l| &l.lines).all(|l| can(&[l.0, l.1]));
        if !lines || !all().flat_map(|l| &l.arcs).all(|c| can(&c.extremes())) {
            return None;
        }
        for b in &self.bridges {
            let is = |l: &Line| dist(l.0, b.0) < 0.05 && dist(l.1, b.1) < 0.05;
            let mut views = plan.sheet.views.iter_mut();
            views.find_map(|v| {
                let at = v.seen.lines.iter().position(is)?;
                v.seen.lines.remove(at);
                Some(())
            })?;
        }
        for (all, hidden) in [(self.seen, false), (self.hidden, true)] {
            let views = &mut plan.sheet.views;
            for l in all.lines {
                in_view(views, &[l.0, l.1], hidden)?.lines.push(l);
            }
            for c in all.arcs {
                in_view(views, &c.extremes(), hidden)?.arcs.push(c);
            }
        }
        Some(plan)
    }
}

/// The plan of a sheet whose lines make none as they stand, when it makes one without what can be the ends of holes.
pub(super) fn without_curves(file: &File, turn: &Turn, which: Which) -> Option<Plan> {
    let mut chosen = Chosen::new(file, turn).ok()?;
    let groups = chosen.groups.clone();
    let many = groups.iter().map(|g| g.lines.len() + g.arcs.len());
    if many.sum::<usize>() > MOST || no_witness(file).is_some() {
        return None;
    }
    let outline = outlines(&groups, &marks(file, turn)).ok()?;
    for floors in [false, true] {
        let (rest, apart) = without(&groups, outline, floors, &|_| true);
        if apart.is_empty() {
            continue;
        }
        chosen.groups = rest;
        let Ok(first) = of_chosen(file, &chosen, which) else {
            continue;
        };
        // Now it is known where the holes are. What is not at the end of one goes back into the plan.
        let (rest, apart) = without(&groups, outline, floors, &at_ends(&first));
        chosen.groups = rest;
        let plan = of_chosen(file, &chosen, which).ok();
        if let Some(plan) = plan.and_then(|plan| apart.put_back(plan)) {
            return Some(plan);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An edge over a hole, in two pieces from rim to rim; a line that ends at the rim and points elsewhere; and 200 lines that end
    /// at no circle.
    #[test]
    fn only_lines_that_end_at_a_circle_are_compared() {
        let rim = Arc {
            centre: [100.0, 50.0],
            radius: 10.0,
            from: 0.0,
            sweep: TAU,
            id: 0,
            other: None,
        };
        let far = (0..200).map(|i| ([0.0, 200.0 + f64::from(i)], [90.0, 200.0 + f64::from(i)]));
        let mut lines: Vec<Line> = far.collect();
        lines.insert(50, ([0.0, 50.0], [90.0, 50.0]));
        lines.insert(90, ([100.0, 0.0], [100.0, 40.0]));
        lines.insert(150, ([200.0, 50.0], [110.0, 50.0]));
        let group = Group {
            lines,
            arcs: vec![rim],
            ..Group::default()
        };
        let before = work::done().compared;
        assert_eq!(bridges(&group), [([110.0, 50.0], [90.0, 50.0])]);
        assert_eq!(work::done().compared - before, 3);
    }
}
