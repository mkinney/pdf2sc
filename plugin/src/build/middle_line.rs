//! Places that follow from a middle line (#383): a long chain line in the middle of the outline of its view says that the outline
//! lies evenly about it. So the line has its place, half of the whole from each end; what lies on it needs no size of its own; two
//! places that are drawn alike on both sides lie evenly with one size between them, or with the size of one of them. Nothing is said by
//! a line that is not in the middle, nor where the sheet has a length that could not be read: what lacks a size stays a question.
//! Provenance: original code; plane geometry. The lines of the page only say which places are meant, never how far apart.

use super::about::{About, Run, is_about, too_large};
use super::axes::{EXACT, middle_of};
use super::follows::{EQUAL, Long, long, reach, step, tell};
use super::given::{Sizes, Turn};
use super::heard::{HEARD, MOST, listen};
use super::num::{Num, sizes_in};
use super::page::{P, View, dist, near};
use super::places::{AGREE, Solver};
use super::sides::{page_at, runs};
use super::{Given, Res, stop};
use crate::file::{File, Kind};
use crate::unusable::unusable;

/// Points: the solver takes two places that are closer for one (places.rs).
const ONE_PLACE: f64 = 0.6;

/// Notes at each view along which way the sheet has a length that could not be read, such as a letter whose number stands in a table.
/// It can be the one that would follow from the middle line, and it can say something else. So can a length whose line was not found,
/// unless it is larger than the view: the same rule as where a size is missing (lack.rs). So can a length for reference that leads to no
/// place; one that does is compared later (heard.rs). A note with a number stops no line: it marks what the line gives (open_notes.rs).
pub fn unread_lengths(views: &mut [View], file: &File, turn: &Turn, sizes: &Sizes) -> Res<()> {
    let (astray, slanted) = listen(views, file, sizes)?;
    let any = sizes.no_middle || slanted;
    let lines = file.unread.iter().flatten();
    let lines = lines.map(|l| l.map(|p| turn.at(p)));
    let lengths = unusable(file, turn).into_iter();
    let lengths = lengths.filter(|u| u.kind == Kind::Length);
    let (lost, placed): (Vec<_>, Vec<_>) = lengths.partition(|u| u.points.is_empty());
    let placed = placed
        .into_iter()
        .filter_map(|u| <[P; 2]>::try_from(u.points).ok());
    let all: Vec<[P; 2]> = lines.chain(placed).chain(astray).collect();
    let aside = sizes.aside.iter().map(|a| &a.0);
    let sizes: Vec<&Given> = sizes.used.iter().chain(aside).collect();
    for v in views {
        for k in 0..2 {
            let ends = reach(v, k);
            let whole = |at: f64| About::Along(vec![Run { k, ends, at }]);
            let is = |l: &[P; 2]| ends.iter().any(|at| is_about(l, &whole(*at), v));
            v.unread[k] = all.iter().any(is);
        }
        v.lost = any || lost.iter().any(|u| !too_large(u, v, &sizes));
    }
    Ok(())
}

/// Whether such a length can be about the line of this view: it runs along the same axis as the paper's k of it, in any view, or its line
/// was not found.
fn says_more(solver: &Solver, view: usize, k: usize) -> bool {
    let axis = |v: &View, k: usize| runs(v.role)[k].0;
    let own = axis(&solver.views[view], k);
    let mut all = solver.views.iter().flat_map(|v| [(v, 0), (v, 1)]);
    solver.views[view].lost || all.any(|(v, j)| v.unread[j] && axis(v, j) == own)
}

/// Whether something of any view lies so close beside the line that the solver would take it for a place on the line.
fn crowded(solver: &Solver, view: usize, k: usize, at: f64) -> bool {
    let (axis, line) = solver.on(view, k, at);
    let beside = |w: usize, j: usize, value: f64| {
        let (other, there) = solver.on(w, j, value);
        other == axis && near(there, line, ONE_PLACE) && !near(there, line, EXACT)
    };
    solver.views.iter().enumerate().any(|(w, v)| {
        let ends = v.lines.iter().chain(&v.dashed).flat_map(|l| [l.0, l.1]);
        let middles = v.arcs.iter().chain(&v.dashed_arcs).map(|c| c.centre);
        ends.chain(middles)
            .any(|p| (0..2).any(|j| beside(w, j, p[j])))
    })
}

/// Whether all that a view shows at one place is at the other one too, as in a mirror: the ends of its lines, and whole circles
/// with an equal size. With a round that is no whole circle they are not alike. None: it shows nothing at both.
fn alike(solver: &Solver, view: usize, k: usize, [a, b]: [f64; 2]) -> Option<bool> {
    let v = &solver.views[view];
    let ends = |at: f64| {
        let all = v.lines.iter().flat_map(|l| [l.0, l.1]);
        let here = all.filter(|p| near(p[k], at, EQUAL)).map(|p| p[1 - k]);
        let mut here: Vec<f64> = here.collect();
        here.sort_by(f64::total_cmp);
        here
    };
    let rounds = |at: f64| -> Option<Vec<[f64; 3]>> {
        let here = v.arcs.iter().filter(|c| near(c.centre[k], at, EQUAL));
        let one = |c: &super::page::Arc| {
            let mut sized = solver.radii.iter().filter(|r| r.0 == view);
            let its = sized.find(|(_, r)| {
                dist(r.arc.centre, c.centre) < EQUAL && near(r.arc.radius, c.radius, EQUAL)
            })?;
            c.whole()
                .then_some([c.centre[1 - k], c.radius, its.1.radius.value])
        };
        let mut all: Vec<[f64; 3]> = here.map(one).collect::<Option<_>>()?;
        all.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
        Some(all)
    };
    let (lines, others) = (ends(a), ends(b));
    let (Some(circles), Some(more)) = (rounds(a), rounds(b)) else {
        return Some(false);
    };
    if lines.len() + others.len() + circles.len() + more.len() == 0 {
        return None;
    }
    let same = |p: &[f64; 3], q: &[f64; 3]| {
        near(p[0], q[0], EQUAL) && near(p[1], q[1], EQUAL) && near(p[2], q[2], 1e-6)
    };
    let is = lines.len() == others.len()
        && circles.len() == more.len()
        && lines.iter().zip(&others).all(|(p, q)| near(*p, *q, EQUAL))
        && circles.iter().zip(&more).all(|(p, q)| same(p, q));
    Some(is)
}

/// A middle line and the view that it is in.
struct Middle {
    view: usize,
    k: usize,
    at: f64,
    ends: [f64; 2],
}

impl Middle {
    fn place(&self, solver: &Solver, at: f64) -> Option<Num> {
        solver.place(self.view, self.k, at).ok().map(|p| p.1)
    }

    /// From one place to another, higher on the page, as the sizes say, when they lead to both.
    fn between(&self, solver: &Solver, a: f64, b: f64) -> Option<Num> {
        let far = self.place(solver, b)?.sub(&self.place(solver, a)?);
        Some(far.times(runs(solver.views[self.view].role)[self.k].1))
    }

    /// A plain length with these two ends. It can be there though nothing leads to it.
    fn size(&self, solver: &Solver, a: f64, b: f64) -> Option<Num> {
        let is = |s: &&Given| {
            let its = long(solver, s).filter(|l| l.view == self.view && l.k == self.k);
            s.count <= 1
                && its.is_some_and(|l| near(l.ends[0], a, EQUAL) && near(l.ends[1], b, EQUAL))
        };
        solver.sizes.iter().find(is).map(Given::num)
    }

    fn joined(&self, solver: &Solver, a: f64, b: f64) -> bool {
        let (axis, from) = solver.on(self.view, self.k, a);
        solver.joined(axis, from, solver.on(self.view, self.k, b).1)
    }

    fn step(&self, solver: &mut Solver, a: f64, b: f64, by: &Num) -> Res<()> {
        step(solver, self.view, self.k, [a, b], by);
        solver.even.extend(sizes_in(&by.text()));
        solver.solve()
    }

    /// The first size for reference among these numbers. None when something of the part lies at the line, because then they can be
    /// about that, and it does not have to be in the middle.
    fn by_reference(&self, solver: &Solver, off: &Num) -> Option<String> {
        let v = &solver.views[self.view];
        let ends = v.lines.iter().chain(&v.dashed).flat_map(|l| [l.0, l.1]);
        let rounds = v.arcs.iter().chain(&v.dashed_arcs).map(|c| c.centre);
        if ends
            .chain(rounds)
            .any(|p| near(p[self.k], self.at, ONE_PLACE))
        {
            return None;
        }
        let is = |i: &usize| {
            let its = solver.sizes.iter().find(|s| s.size == *i);
            its.is_some_and(|s| s.reference)
        };
        let first = sizes_in(&off.text()).find(is);
        first.map(|i| format!("{{{i}}}"))
    }

    /// The line and the two ends of the view: two of them give the third. False when the line cannot be used.
    fn halves(&self, solver: &mut Solver, told: &mut Vec<String>) -> Res<bool> {
        let ([low, high], at) = (self.ends, self.at);
        let half = |solver: &Solver, a: f64, b: f64| {
            self.between(solver, a, b)
                .or_else(|| self.size(solver, a, b))
        };
        let whole = half(solver, low, high);
        let (left, right) = (half(solver, low, at), half(solver, at, high));
        let step = match (whole, left, right) {
            // The numbers say it already, or they say something else: then they win, and the line is not used.
            (_, Some(a), Some(b)) => {
                let off = a.sub(&b).times(0.5);
                if off.value.abs() > MOST
                    && let Some(name) = self.by_reference(solver, &off)
                {
                    return Err(stop(HEARD, &name));
                }
                return Ok(2.0 * off.value.abs() <= AGREE);
            }
            (_, Some(a), None) => (at, high, a),
            (_, None, Some(b)) => (low, at, b),
            (Some(all), None, None) => (low, at, all.times(0.5)),
            (None, None, None) => return Ok(false),
        };
        let name = solver.views[self.view].called();
        tell(
            told,
            format!("the middle line of {name} lies in its middle"),
        );
        self.step(solver, step.0, step.1, &step.2)?;
        Ok(true)
    }

    /// What is drawn alike on both sides of the line, and has one size.
    fn sides(&self, solver: &mut Solver, told: &mut Vec<String>) -> Res<()> {
        let name = solver.views[self.view].called();
        let mirror = |a: f64| 2.0 * self.at - a;
        for s in solver.sizes {
            let Some(Long { view, k, ends }) = long(solver, s) else {
                continue;
            };
            // It can stand at another view that shows the same places.
            let on = ends.map(|e| solver.on(view, k, e));
            let own = &solver.views[self.view];
            let mut here = on.map(|o| page_at(own, self.k, o.1));
            here.sort_by(f64::total_cmp);
            let even = near(mirror(here[0]), here[1], 2.0 * EXACT);
            let mine = on[0].0 == runs(own.role)[self.k].0 && s.count <= 1 && even;
            if !mine
                || self.joined(solver, self.at, here[0])
                || alike(solver, view, k, ends) != Some(true)
                || alike(solver, self.view, self.k, here) == Some(false)
            {
                continue;
            }
            let text = format!("{} lies evenly about the middle line of {name}", s.name());
            tell(told, text);
            self.step(solver, self.at, here[1], &s.num().times(0.5))?;
        }
        let v = &solver.views[self.view];
        let lines = v.lines.iter().flat_map(|l| [l.0[self.k], l.1[self.k]]);
        let mut places: Vec<f64> = lines
            .chain(v.arcs.iter().map(|c| c.centre[self.k]))
            .collect();
        places.sort_by(f64::total_cmp);
        places.dedup_by(|a, b| near(*a, *b, EQUAL));
        for a in places.iter().copied().filter(|a| !near(*a, self.at, 1.0)) {
            let other = places
                .iter()
                .copied()
                .find(|b| near(mirror(a), *b, 2.0 * EXACT));
            let Some(b) = other else {
                continue;
            };
            if self.place(solver, a).is_none()
                || self.place(solver, b).is_some()
                || alike(solver, self.view, self.k, [a, b]) != Some(true)
            {
                continue;
            }
            // The size of the one side holds for the other: from the line as far, the other way.
            let (low, high) = (a.min(self.at), a.max(self.at));
            let Some(by) = self.between(solver, low, high) else {
                continue;
            };
            tell(
                told,
                format!("both sides of the middle line of {name} are alike"),
            );
            self.step(solver, b.min(self.at), b.max(self.at), &by)?;
        }
        Ok(())
    }
}

/// Finds the places that follow from the middle lines of all views. `cut`: as in `middle_of`.
pub fn from_middle_lines(solver: &mut Solver, cut: bool, told: &mut Vec<String>) -> Res<()> {
    for view in 0..solver.views.len() {
        for k in 0..2 {
            let v = &solver.views[view];
            let Some(at) = middle_of(v, k, cut)
                .filter(|at| !crowded(solver, view, k, *at) && !says_more(solver, view, k))
            else {
                continue;
            };
            let ends = reach(v, k);
            let line = Middle { view, k, at, ends };
            if line.halves(solver, told)? && line.place(solver, at).is_some() {
                line.sides(solver, told)?;
            }
        }
    }
    Ok(())
}
