//! Countersinks (#379): a cone at the mouth of a hole. The note gives how wide it is outside and the full angle of the cone. The view of
//! the hole shows it as a second circle, and a view from the side as two slanted lines. They are taken out of the views, so that the
//! part is built as if the hole were plain, and sink_cuts.rs cuts the cone last. What the note does not say comes from the lines, with a
//! mark; what they do not show either is a question.
//! Provenance: original code; plane geometry. The rule is docs/decisions/379-countersinks.md.

use super::given::Sizes;
use super::look_thread::shown_as;
use super::page::{Arc, Line, P, View, circle, dist, near};
use super::sides::{runs, toward};
use super::sink_cones::{Cone, OFF, SLIP, cones, in_line, lines, off, plain};
use super::sink_note::{Note, is_sink, note};
use super::threads::Thread;
use super::unplaced::marks;
use super::{Given, Res, stop};
use crate::file::Kind;
use std::f64::consts::TAU;

pub const NO_ANGLE: &str = "a countersink without an angle";
pub const NOT_ITS_LINES: &str = "a countersink that its lines do not fit";
pub const ELSEWHERE: &str = "a countersink at a place that is not known here";
const HOW_MANY: &str = "a countersink that counts more or fewer holes than the views show";

/// Where a view from the side has cones: its number, the paper's axis across the hole, and at which of its ends, the lower number
/// first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Side {
    pub view: usize,
    pub k: usize,
    pub ends: [bool; 2],
}

/// Equal countersinks, all from one note.
pub struct Sink {
    pub given: Given,
    /// The view with the circles of the holes, their middles, and how large they are drawn.
    pub view: usize,
    pub centres: Vec<P>,
    pub hole: f64,
    /// How large its mouth is drawn, and how deep it is there.
    pub drawn: [f64; 2],
    /// The full angle, in degrees.
    pub turn: f64,
    /// Whether the second circle is drawn in full lines. None when it is left out.
    pub seen: Option<bool>,
    pub sides: Vec<Side>,
    /// A view from the side has hidden lines and no cone.
    pub lacks: bool,
    pub both: bool,
    pub told: Vec<String>,
}

#[derive(Default)]
pub struct Sinks {
    pub all: Vec<Sink>,
    before: Vec<View>,
}

/// A cone with the view that has it, the paper's axis across it, and the middle of its hole there.
type Drawn = (usize, usize, f64, Cone);
/// A countersink, the number of the size of its hole, and its cones.
type Found = (Sink, Option<usize>, Vec<Drawn>);

/// Hidden lines and circles that the drawing leaves out, with the number of their view.
pub type LeftOut = (usize, Vec<Line>, Vec<Arc>);

fn whole(arcs: &[Arc], c: P) -> impl Iterator<Item = &Arc> {
    arcs.iter()
        .filter(move |a| a.whole() && dist(a.centre, c) < SLIP)
}

fn numbered(v: &mut View) {
    for arcs in [&mut v.arcs, &mut v.dashed_arcs] {
        for (id, arc) in arcs.iter_mut().enumerate() {
            arc.id = id;
        }
    }
}

impl Sinks {
    /// Takes them out of the views and out of the sizes. `by`: how many mm of the part a point of the page is.
    pub fn taken(views: &mut [View], sizes: &mut Sizes, by: Option<f64>) -> Res<Self> {
        let mut out = Sinks {
            all: Vec::new(),
            before: views.to_vec(),
        };
        let Some(by) = by.or_else(|| sizes.scale()) else {
            return Ok(out);
        };
        let mut at = 0;
        while let Some(given) = sizes.used.get(at).cloned() {
            let words = given.other.as_deref();
            let words = words.filter(|w| given.kind == Kind::Diameter && is_sink(w));
            let its = match words {
                Some(words) => note(words).ok_or_else(|| {
                    let about = format!("{}: {words}", given.name());
                    stop("a countersink whose words are not known", &about)
                })?,
                None if given.kind == Kind::Diameter && given.measured && given.other.is_none() => {
                    Note::default()
                }
                None => {
                    at += 1;
                    continue;
                }
            };
            let said = (&given, &its, words.is_some());
            let Some((sink, hole, cones)) = Sink::found(&out.before, sizes, said, by)? else {
                at += 1;
                continue;
            };
            sizes.used.remove(at);
            if let Some(middle) = its.middle {
                let hole = sizes.used.iter_mut().find(|s| Some(s.size) == hole);
                let hole = hole.filter(|s| s.count == 1 && s.centered.is_none());
                hole.ok_or_else(|| stop(ELSEWHERE, &given.name()))?.centered = Some(middle);
            }
            sink.out_of(views, &cones);
            out.all.push(sink);
        }
        Ok(out)
    }

    /// Puts the lines back. What else has changed in the views stays. A second circle that the drawing leaves out is drawn as well, and
    /// the hidden lines that it leaves out come back with the number of their view: that they are missing is told (sink_cuts.rs), and the
    /// look at the built part compares it with the whole views.
    pub fn restored(&self, views: &mut [View]) -> Vec<LeftOut> {
        let mut left_out = Vec::new();
        for sink in &self.all {
            for side in &sink.sides {
                let (w, before) = (&mut views[side.view], &self.before[side.view]);
                w.lines.clone_from(&before.lines);
                w.dashed.clone_from(&before.dashed);
            }
            let (v, before) = (&mut views[sink.view], &self.before[sink.view]);
            let is = |a: &&Arc| a.whole() && sink.is_wide(a);
            v.arcs.extend(before.arcs.iter().filter(is));
            v.dashed_arcs.extend(before.dashed_arcs.iter().filter(is));
            if let Ok(ends) = sink.ends(views) {
                left_out.extend(sink.completed(views, ends));
            }
            numbered(&mut views[sink.view]);
        }
        left_out
    }
}

impl Sink {
    fn is_wide(&self, a: &Arc) -> bool {
        let r = circle(&self.given.points).map_or(0.0, |c| c.1);
        near(a.radius, r, off(r)) && self.centres.iter().any(|c| dist(*c, a.centre) < SLIP)
    }

    /// `said`: a note calls it a countersink. Else it is one only at the hole of a thread, by its lines: then None is no trouble.
    fn found(
        views: &[View],
        sizes: &Sizes,
        (given, note, said): (&Given, &Note, bool),
        by: f64,
    ) -> Res<Option<Found>> {
        let refuse = |rule: &str| match said {
            true => Err(stop(rule, &given.name())),
            false => Ok(None),
        };
        let wide = given.value / 2.0 / by;
        let Some((c, marked)) = circle(&given.points) else {
            return refuse(ELSEWHERE);
        };
        let smaller = |v: &View| {
            let all = v.arcs.iter().filter(|a| a.whole());
            let all = all.filter(|a| dist(a.centre, c) < 1.0 && a.radius < wide - OFF);
            all.copied().min_by(|a, b| a.radius.total_cmp(&b.radius))
        };
        let hole = views.iter().enumerate();
        let Some((view, hole)) = hole.into_iter().find_map(|(i, v)| Some((i, smaller(v)?))) else {
            return refuse(ELSEWHERE);
        };
        let (v, r) = (&views[view], hole.radius);
        let its_thread = sizes.threads.iter().find_map(|n| match &n.thread {
            Thread::Hole(tap) => {
                let [low, high] = shown_as(tap).map(|r| r / by);
                (low - 0.1 < r && r < high + 0.1).then_some((n, high + 0.1))
            }
            _ => None,
        });
        let its_size = sizes.used.iter().find(|s| {
            let at = circle(&s.points).filter(|_| s.kind == Kind::Diameter && s.size != given.size);
            at.is_some_and(|(p, q)| dist(p, hole.centre) < 1.0 && near(q, r, OFF))
        });
        if !said && (its_thread.is_none() || its_size.is_some()) {
            return Ok(None);
        }
        // Its marks stand at the second circle, or where that one is left out at the hole.
        if !near(marked, r, off(r)) && !near(marked, wide, off(wide)) {
            return refuse(NOT_ITS_LINES);
        }
        let is_wide = |a: &Arc| near(a.radius, wide, off(wide));
        // A third circle within the mouth is a step of the hole, or the outside of its thread.
        let limit = its_thread.map_or(r, |t| t.1) + SLIP;
        let step = |a: &Arc| a.radius > limit && a.radius < wide && !is_wide(a);
        let mut within = whole(&v.arcs, hole.centre).chain(whole(&v.dashed_arcs, hole.centre));
        if within.any(step) {
            return refuse(ELSEWHERE);
        }
        let around = |arcs: &[Arc], c: P| whole(arcs, c).any(is_wide);
        let seen = if around(&v.arcs, hole.centre) {
            Some(true)
        } else {
            around(&v.dashed_arcs, hole.centre).then_some(false)
        };
        let has = |a: &&Arc| match seen {
            Some(true) => around(&v.arcs, a.centre),
            Some(false) => around(&v.dashed_arcs, a.centre),
            None => true,
        };
        let equal = |a: &&Arc| a.whole() && near(a.radius, r, SLIP);
        let equal = v.arcs.iter().filter(equal);
        let centres: Vec<P> = equal.filter(has).map(|a| a.centre).collect();
        let of_hole = its_size.map(|s| (s.count, s.typical));
        let of_hole = of_hole.or(its_thread.map(|t| (t.0.count, false)));
        let (count, typical) = of_hole.unwrap_or((1, false));
        let count = if given.count > 1 { given.count } else { count };
        if count as usize != centres.len() && !typical && !given.typical {
            return refuse(HOW_MANY);
        }
        let Some((sides, all, lacks)) = drawn(views, view, &centres, [r, wide]) else {
            return refuse(NOT_ITS_LINES);
        };
        let mut told = Vec::new();
        let turn = match (note.turn, all.first()) {
            (Some(turn), _) => turn,
            (None, Some((_, _, _, cone))) => {
                let turn = cone.turn(r).round();
                let name = given.name();
                told.push(if said {
                    format!("the countersink {name} has no angle in its note: its {turn}° are measured from the lines")
                } else {
                    format!("the countersink {name} has no size in a note: how wide it is and its angle of {turn}° are measured from the lines")
                });
                turn
            }
            (None, None) => return refuse(NO_ANGLE),
        };
        let deep = (wide - r) / (turn / 2.0).to_radians().tan();
        let fits = |d: &Drawn| near((d.3.floor - d.3.face).abs(), deep, off(deep));
        if !(10.0..=170.0).contains(&turn) || !all.iter().all(fits) {
            return refuse(NOT_ITS_LINES);
        }
        let given = Given {
            other: None,
            points: marks(hole.centre, wide),
            ..given.clone()
        };
        let sink = Sink {
            given,
            view,
            centres,
            hole: r,
            drawn: [wide, deep],
            turn,
            seen,
            sides,
            lacks,
            both: note.both,
            told,
        };
        Ok(Some((sink, its_size.map(|s| s.size), all)))
    }

    /// Draws the second circle, and gives the hidden lines that are missing: that circle when it is behind, and the cones in a view from the
    /// side that has other hidden lines.
    fn completed(&self, views: &mut [View], ends: [bool; 2]) -> Vec<LeftOut> {
        let mut left_out = Vec::new();
        let [wide, deep] = self.drawn;
        let eye = toward(views[self.view].role).1;
        if self.seen.is_none() {
            let circles = self.centres.iter().map(|c| Arc {
                centre: *c,
                radius: wide,
                from: 0.0,
                sweep: TAU,
                id: 0,
                other: None,
            });
            if ends[0] {
                views[self.view].arcs.extend(circles);
            } else {
                let arcs = circles.collect();
                left_out.push((self.view, Vec::new(), arcs));
            }
        }
        for i in (0..views.len()).filter(|i| *i != self.view) {
            let shown = self.sides.iter().any(|s| s.view == i) || !views[i].shows_hidden();
            let Some(k) = in_line(&views[self.view], &views[i]).filter(|_| !shown) else {
                continue;
            };
            let sign = runs(views[i].role)[1 - k].1;
            let mut hidden = Vec::new();
            for (n, _) in ends.iter().enumerate().filter(|(_, e)| **e) {
                let high = (sign == eye) == (n == 0);
                for c in &self.centres {
                    let cone = lines(&views[i], k, (c[k], high), [self.hole, wide, deep]);
                    hidden.extend(cone);
                }
            }
            left_out.push((i, hidden, Vec::new()));
        }
        left_out
    }

    fn out_of(&self, views: &mut [View], cones: &[Drawn]) {
        for (w, k, at, cone) in cones {
            plain(&mut views[*w], *k, *at, self.hole, cone);
        }
        let v = &mut views[self.view];
        v.arcs.retain(|a| !(a.whole() && self.is_wide(a)));
        v.dashed_arcs.retain(|a| !(a.whole() && self.is_wide(a)));
        numbered(v);
    }
}

/// The cones that the views in line with this one show, and whether one of them has hidden lines and no cone. None when the holes do not
/// all have them at the same ends.
fn drawn(
    views: &[View],
    view: usize,
    centres: &[P],
    radii: [f64; 2],
) -> Option<(Vec<Side>, Vec<Drawn>, bool)> {
    let (mut sides, mut all, mut lacks) = (Vec::new(), Vec::new(), false);
    for (i, w) in views.iter().enumerate().filter(|(i, _)| *i != view) {
        let Some(k) = in_line(&views[view], w) else {
            continue;
        };
        let found = |c: &P| (c[k], cones(w, k, c[k], radii));
        let found: Vec<(f64, Vec<Cone>)> = centres.iter().map(found).collect();
        let at = |all: &[Cone]| [false, true].map(|high| all.iter().any(|c| c.high == high));
        let ends = at(&found.first()?.1);
        let many = ends.iter().filter(|e| **e).count();
        if !found.iter().all(|f| at(&f.1) == ends && f.1.len() == many) {
            return None;
        }
        if many == 0 {
            lacks |= w.shows_hidden();
            continue;
        }
        sides.push(Side { view: i, k, ends });
        for (at, cones) in found {
            all.extend(cones.into_iter().map(|c| (i, k, at, c)));
        }
    }
    Some((sides, all, lacks))
}
