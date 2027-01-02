//! True places from the confirmed sizes: each line and middle of the views gets its place along x, y or z
//! only from them, walking from one to the next. The scale of the paper is never used for a size here: what lines measure comes
//! from assume.rs, as a size with a mark.
//! Provenance: original code, the same rules as tools/roundtrip/places.py of this repository.

mod axis;

use super::lack::Open;
use super::num::{Num, sizes_in};
use super::over_round;
use super::page::{Arc, P, View, dist, near, way_of};
use super::sides::{place_on, runs};
use super::slots::ends_at;
use super::{Gap, Given, Res, Stop, measured, stop};
use crate::file::Kind;
use axis::{Axis, Step};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

/// mm: two ways to one place may differ by this, from rounding on the sheet.
pub const AGREE: f64 = 0.004;

/// Points of the page: nearer places along an axis are one place.
pub const ONE_PLACE: f64 = 0.5;

pub const NO_SIZE: &str = "a place without a size";
/// A circle or an arc of a view with its size.
#[derive(Clone)]
pub struct Round {
    pub arc: Arc,
    pub radius: Num,
    /// The size that it has.
    pub given: usize,
}

#[derive(Clone)]
pub struct Solver<'a> {
    pub views: &'a [View],
    pub sizes: &'a [Given],
    axes: [Axis; 3],
    /// (number of the view, round) of the arcs whose size was read.
    pub radii: Vec<(usize, Round)>,
    /// The same of the circles that only dashed lines show (behind.rs). They are in `radii` too.
    pub hidden: Vec<(usize, Round)>,
    /// The sizes of rounds that belong to an arc of a view.
    pub used: BTreeSet<usize>,
    /// What the sheet says about a place without a size of its own, and why that is not clear (follows.rs): the axis and
    /// how far along it.
    pub doubts: Vec<(usize, f64, Stop)>,
    /// What was taken for the slanted lengths (diagonal.rs), and for a round whose size is a length (over_round.rs).
    pub taken: Vec<String>,
    /// The sizes by which the places go that follow from a middle line (middle_line.rs).
    pub even: BTreeSet<usize>,
}

impl<'a> Solver<'a> {
    pub fn new(views: &'a [View], sizes: &'a [Given]) -> Res<Self> {
        let mut solver = Solver {
            views,
            sizes,
            axes: Default::default(),
            radii: Vec::new(),
            hidden: Vec::new(),
            used: BTreeSet::new(),
            doubts: Vec::new(),
            taken: Vec::new(),
            even: BTreeSet::new(),
        };
        for s in sizes {
            let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
                continue;
            };
            if solver.aslant(s)? {
                continue;
            }
            let k = way_of(p, q);
            let view = solver
                .view_of(p, q, k)
                .ok_or_else(|| stop("a length that belongs to no view", &s.name()))?;
            let (axis, a) = solver.on(view, k, p[k]);
            let (_, b) = solver.on(view, k, q[k]);
            let by = s.num().times(if b > a { 1.0 } else { -1.0 });
            solver.step(axis, a, b, by);
            if let Some(step) = solver.axes[axis].steps.last_mut() {
                step.size = Some(s.size);
            }
        }
        Ok(solver)
    }

    /// From one place of an axis to another one it is so far.
    pub fn step(&mut self, axis: usize, a: f64, b: f64, by: Num) {
        let axis = &mut self.axes[axis];
        let (from, to) = (axis.mark(a), axis.mark(b));
        axis.steps.push(Step {
            from,
            to,
            by,
            size: None,
        });
    }

    /// The first or the last end of this length stands at the edge of a hole: it goes on to the middle, which is `by` from there
    /// (hole_edges.rs).
    pub fn lead_on(&mut self, size: usize, last: bool, axis: usize, middle: f64, by: &Num) {
        let axis = &mut self.axes[axis];
        let middle = axis.mark(middle);
        for s in axis.steps.iter_mut().filter(|s| s.size == Some(size)) {
            if last {
                (s.to, s.by) = (middle, s.by.add(by));
            } else {
                (s.from, s.by) = (middle, s.by.sub(by));
            }
        }
    }

    /// A place on the page along the paper's x (k = 0) or y (k = 1) of a view: (axis, how far along it).
    pub fn on(&self, view: usize, k: usize, value: f64) -> (usize, f64) {
        place_on(&self.views[view], k, value)
    }

    /// The view that a length belongs to: both of its ends stand at a line or a middle of it, or else where a slot ends, or else at
    /// the outermost point of a round (over_round.rs).
    pub fn view_of(&self, p: P, q: P, k: usize) -> Option<usize> {
        let found = self.view_at(p, q, k, false);
        found.or_else(|| self.view_at(p, q, k, true))
    }

    /// `rounds`: only by the outermost points of rounds, else without them.
    pub fn view_at(&self, p: P, q: P, k: usize, rounds: bool) -> Option<usize> {
        let has = |v: &View, value: f64| {
            let straight = |(a, b): &(P, P)| near(a[k], b[k], 0.05) && near(a[k], value, 0.4);
            let arc = |c: &Arc| near(c.centre[k], value, 0.4);
            v.lines
                .iter()
                .chain(&v.dashed)
                .chain(&v.middles)
                .chain(&v.axes)
                .any(straight)
                || v.arcs.iter().chain(&v.dashed_arcs).any(arc)
                || v.lines
                    .iter()
                    .any(|(a, b)| near(a[k], value, 0.4) || near(b[k], value, 0.4))
                || super::side_drill::between_dashed(v, k, value)
        };
        let away = |v: &View| {
            let (low, high, at) = if k == 0 {
                (v.y0, v.y1, p[1])
            } else {
                (v.x0, v.x1, p[0])
            };
            (low - at).max(at - high).max(0.0)
        };
        let nearest = |also: fn(&View, usize, f64) -> bool| {
            let there = |v: &View, at: f64| has(v, at) || also(v, k, at);
            let fits = |i: &usize| [p, q].iter().all(|e| there(&self.views[*i], e[k]));
            let fits = (0..self.views.len()).filter(fits);
            fits.min_by(|a, b| away(&self.views[*a]).total_cmp(&away(&self.views[*b])))
        };
        if rounds {
            return nearest(over_round::ends_at);
        }
        nearest(|_, _, _| false).or_else(|| nearest(ends_at))
    }

    /// The straight sides of a view that an arc runs into smoothly: along which way of the paper, and where.
    pub fn sides_at(&self, view: usize, c: &Arc) -> Vec<(usize, f64)> {
        let mut out = Vec::new();
        for (a, b) in &self.views[view].lines {
            for k in 0..2 {
                if !near(a[k], b[k], 0.05) || !near((a[k] - c.centre[k]).abs(), c.radius, 0.3) {
                    continue;
                }
                let ends = c.ends();
                if ends
                    .iter()
                    .any(|e| dist(*e, *a) < 0.8 || dist(*e, *b) < 0.8)
                {
                    out.push((k, a[k]));
                }
            }
        }
        out
    }

    /// A round that runs smoothly into a straight side: its middle lies one radius beside it.
    pub fn touch(&mut self, view: usize, round: &Round) {
        for (k, side) in self.sides_at(view, &round.arc) {
            let (axis, side) = self.on(view, k, side);
            let (_, middle) = self.on(view, k, round.arc.centre[k]);
            let sign = if middle > side { 1.0 } else { -1.0 };
            self.step(axis, side, middle, round.radius.times(sign));
        }
    }

    pub fn solve(&mut self) -> Res<()> {
        // Where no size runs along an axis, the part lies evenly about one middle, and that is the place to
        // count from. A round with another middle still has no size then.
        for (view, round) in &self.radii {
            for (k, at) in round.arc.centre.iter().enumerate() {
                let (axis, value) = place_on(&self.views[*view], k, *at);
                if self.axes[axis].marks.is_empty() {
                    self.axes[axis].mark(value);
                }
            }
        }
        self.axes.iter_mut().try_for_each(Axis::solve)
    }

    pub fn known(&self, axis: usize, value: f64) -> Option<&Num> {
        let axis = &self.axes[axis];
        let fits = |i: &usize| near(axis.marks[*i], value, 0.5);
        (0..axis.marks.len())
            .filter(fits)
            .find_map(|i| axis.place(i))
    }

    /// Whether sizes say how far these two places of an axis are apart.
    pub fn joined(&self, axis: usize, a: f64, b: f64) -> bool {
        let axis = &self.axes[axis];
        let marks = |value: f64| {
            let fits = move |i: &usize| near(axis.marks[*i], value, 0.5);
            (0..axis.marks.len()).filter(fits)
        };
        marks(a).any(|i| {
            let all = axis.joined(i);
            marks(b).any(|k| all.contains(&k))
        })
    }

    /// The outermost point of a round whose middle has a place: how far along the axis the middle is, and from there to here.
    fn outermost(&self, axis: usize, value: f64) -> Option<(f64, Num)> {
        for (v, round) in &self.radii {
            let c = &round.arc;
            for (j, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                let angle = FRAC_PI_2 * (j as f64 + if sign > 0.0 { 0.0 } else { 2.0 });
                let (along, way) = runs(self.views[*v].role)[j];
                let there = self.on(*v, j, c.centre[j] + sign * c.radius).1;
                if along != axis
                    || (angle - c.from).rem_euclid(TAU) > c.sweep + 0.01
                    || !near(there, value, 0.5)
                {
                    continue;
                }
                let middle = self.on(*v, j, c.centre[j]).1;
                if self.known(axis, middle).is_some() {
                    return Some((middle, round.radius.times(sign * way)));
                }
            }
        }
        None
    }

    /// Joins the outermost point of a round to its middle, so that a step can begin there: `place` finds it, but no size
    /// leads there.
    pub fn join_round(&mut self, axis: usize, value: f64) {
        if self.known(axis, value).is_none()
            && let Some((middle, by)) = self.outermost(axis, value)
        {
            self.step(axis, middle, value, by);
        }
    }

    /// How many places the sizes lead to.
    pub fn reached(&self) -> usize {
        let all = self.axes.iter().flat_map(|a| &a.at);
        all.filter(|at| at.is_some()).count()
    }

    /// The axis and the true place of a place on the page, when a size leads there.
    pub fn place(&self, view: usize, k: usize, on_page: f64) -> Res<(usize, Num)> {
        let (axis, value) = self.on(view, k, on_page);
        if let Some(at) = self.known(axis, value) {
            return Ok((axis, at.clone()));
        }
        if let Some((middle, by)) = self.outermost(axis, value)
            && let Some(at) = self.known(axis, middle)
        {
            return Ok((axis, at.add(&by)));
        }
        let here = |d: &&(usize, f64, Stop)| d.0 == axis && near(d.1, value, 0.5);
        if let Some((.., why)) = self.doubts.iter().find(here) {
            return Err(why.clone());
        }
        let v = &self.views[view];
        let from = if k == 0 { v.x0 } else { v.y0 };
        let side = ["its left end", "its upper end"][k];
        let away = measured((on_page - from).abs());
        let about = format!("{}, {away} from {side}", v.called());
        let gap = self.gap(view, k, on_page);
        let end = gap.as_ref().map(|g| g.from[k]);
        let open = Open::Place {
            view,
            k,
            at: on_page,
            from: end.or_else(|| self.beside(view, k, on_page)),
        };
        Err(Stop {
            open: Some(open.into()),
            gap,
            ..stop(NO_SIZE, &about)
        })
    }

    /// The length that would give this place: from the nearer end of its view that has a place.
    fn gap(&self, view: usize, k: usize, on_page: f64) -> Option<Gap> {
        let v = &self.views[view];
        let ends = [
            [(v.x0, "left"), (v.x1, "right")],
            [(v.y0, "upper"), (v.y1, "lower")],
        ][k];
        let known = |end: &(f64, &str)| {
            let (axis, value) = self.on(view, k, end.0);
            !near(end.0, on_page, 0.5) && self.known(axis, value).is_some()
        };
        let away = |end: &(f64, &str)| (end.0 - on_page).abs();
        let known = ends.into_iter().filter(known);
        let (end, name) = known.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        // Drawn through the round that has no place, or else through the middle of the view.
        let round = v.arcs.iter().find(|c| near(c.centre[k], on_page, 0.5));
        let middle = [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0];
        let mut from = round.map_or(middle, |c| c.centre);
        let mut to = from;
        (from[k], to[k]) = (end, on_page);
        let end = format!("the {name} edge of {}", v.called());
        Some(Gap { from, to, end })
    }

    /// Every length has to lead to a place that the part goes by, or say once more how far two of them are apart.
    pub fn all_reached(&self) -> Res<()> {
        for axis in &self.axes {
            let lost = |s: &&Step| axis.place(s.from).is_none() || axis.place(s.to).is_none();
            if let Some(step) = axis.steps.iter().find(lost) {
                let by = step.by.text();
                let names = sizes_in(&by).map(|i| format!("{{{i}}}"));
                let names: Vec<String> = names.collect();
                return Err(stop(
                    "a size that no place of the part goes by",
                    &names.join(", "),
                ));
            }
        }
        Ok(())
    }
}
