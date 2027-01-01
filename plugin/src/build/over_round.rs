//! A round whose size is written as a plain length: from its middle to its outermost point, or from one outermost point to the opposite one.
//! It is taken so only where nothing else can be meant, and says so at the size and in the report. All else stays the question about
//! a round without a size (lack.rs).
//! Provenance: original code.

use super::Given;
use super::page::{Arc, P, View, dist, near};
use super::places::{Round, Solver};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_2, TAU};

/// What was taken, behind the size and the view: for the row of the report and the mark at the size.
pub const OVER_ROUND: &str =
    ": it ends at the outermost points of the round, which has no size of its own";
/// Points: so near to an end of the length something else can be what the length is about.
pub const BESIDE: f64 = 0.8;

/// The places along x (k = 0) or y (k = 1) of the paper where a round goes farthest to a side.
pub fn outermost(c: &Arc, k: usize) -> impl Iterator<Item = f64> + use<> {
    let c = *c;
    [1.0, -1.0].into_iter().filter_map(move |sign| {
        let angle = FRAC_PI_2 * (k as f64 + 1.0 - sign);
        let has = (angle - c.from).rem_euclid(TAU) <= c.sweep + 0.01;
        has.then_some(c.centre[k] + sign * c.radius)
    })
}

/// Whether a round of this view goes farthest to a side here.
pub fn ends_at(v: &View, k: usize, value: f64) -> bool {
    let is = |c: &Arc| outermost(c, k).any(|at| near(at, value, 0.4));
    v.arcs.iter().any(is)
}

/// Along which way of the paper a length runs, and from where to where.
fn along(s: &Given) -> Option<(usize, P)> {
    let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
        return None;
    };
    let k = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3))?;
    Some((k, [p[k].min(q[k]), p[k].max(q[k])]))
}

/// Whether something else than the round stands where the length ends: a straight side, a middle line, a hidden line, the end of a
/// slanted one, or the middle or the outermost point of another round. Then the length can be about that. `its`: the rounds that are seen
/// and are its own. `but`: what stands just at this place is its own too, and then hidden rounds of `its` are (hole_edges.rs). `within`:
/// so near, in points of the page. `larger`: how many times as large as the sheet the page is.
pub fn other_there(
    v: &View,
    (k, value): (usize, f64),
    its: impl Fn(&Arc) -> bool,
    but: Option<f64>,
    (within, larger): (f64, f64),
) -> bool {
    let same = 0.05 * larger;
    let there = |at: f64| near(at, value, within) && !but.is_some_and(|own| near(at, own, same));
    let here = |(a, b): &(P, P)| {
        let along = near(a[1 - k], b[1 - k], same);
        !along && [a, b].iter().any(|p| there(p[k]))
    };
    let lines = v.lines.iter().chain(&v.dashed).chain(&v.middles);
    let other = |c: &&Arc| !its(c);
    let hidden = |c: &&Arc| but.is_none() || !its(c);
    let round = |c: &Arc| there(c.centre[k]) || outermost(c, k).any(there);
    lines.chain(&v.axes).any(here)
        || v.arcs.iter().filter(other).any(round)
        || v.dashed_arcs.iter().filter(hidden).any(round)
}

impl Solver<'_> {
    /// The round with the size that a length gives it, when its own is not on the drawing. Only when the length is surely about this
    /// round: it belongs to this view, the round is drawn as the edges are, and nothing else stands where the length ends.
    pub fn over_round(&self, view: usize, arc: &Arc) -> Option<Round> {
        let v = &self.views[view];
        // Other lines can break the round into arcs: a length goes from one of them to another.
        let same = |c: &&Arc| dist(c.centre, arc.centre) < 0.3 && near(c.radius, arc.radius, 0.3);
        let its: Vec<&Arc> = v.arcs.iter().filter(same).collect();
        let is_its = |c: &Arc| its.iter().any(|i| i.id == c.id);
        // Another width of line can be only a mark (docs/decisions/201-drawn-holes.md).
        if its.iter().any(|c| c.other.is_some()) {
            return None;
        }
        // Its own middle lines cross in its middle. Another round that has its middle there can be meant as well.
        let apart = |c: &&Arc| dist(c.centre, arc.centre) >= 0.3;
        let others: Vec<&Arc> = v.arcs.iter().chain(&v.dashed_arcs).filter(apart).collect();
        self.sizes.iter().enumerate().find_map(|(given, s)| {
            let (k, [low, high]) = along(s)?;
            let ends: Vec<f64> = its.iter().flat_map(|c| outermost(c, k)).collect();
            let is_end = |at: f64| {
                ends.iter().any(|e| near(*e, at, 0.4))
                    && !other_there(v, (k, at), is_its, None, (BESIDE, 1.0))
            };
            let alone = |at: f64| !others.iter().any(|c| near(c.centre[k], at, BESIDE));
            let is_middle = |at: f64| near(arc.centre[k], at, 0.4) && alone(at);
            let by = if is_end(low) && is_end(high) {
                0.5
            } else if is_end(low) && is_middle(high) || is_middle(low) && is_end(high) {
                1.0
            } else {
                return None;
            };
            let mine = self.view_of(s.points[0], s.points[1], k) == Some(view);
            mine.then(|| Round {
                arc: *arc,
                radius: s.num().times(by),
                given,
            })
        })
    }

    /// Joins the outermost points of such a round to its middle: another length can end there. And says what was taken.
    pub fn join_ends(&mut self, view: usize, round: &Round) {
        for k in 0..2 {
            let (axis, middle) = self.on(view, k, round.arc.centre[k]);
            for end in outermost(&round.arc, k) {
                let (_, end) = self.on(view, k, end);
                let sign = if end > middle { 1.0 } else { -1.0 };
                self.step(axis, middle, end, round.radius.times(sign));
            }
        }
        let (name, called) = (self.sizes[round.given].name(), self.views[view].called());
        let told = format!("{name} is taken as the size of a round in {called}{OVER_ROUND}");
        if !self.taken.contains(&told) {
            self.taken.push(told);
        }
    }
}
