//! The lengths for reference are heard before a middle line is (#383): one that says how far apart two places are, of which the line
//! gives one, has to agree with it. When it does not, the number of the drawing wins: the part is made with the lengths for reference,
//! and when these do not fit either, without the line, as if it were not there (reference.rs).
//! Provenance: original code; plane geometry.

use super::diagonal::{aslant, between_holes};
use super::follows::{Long, long, step};
use super::given::Sizes;
use super::num::Num;
use super::page::{Heard, P, View};
use super::places::{AGREE, Solver};
use super::sane::rounded;
use super::{Res, stop};
use crate::file::{File, Kind};

/// Nobody reads it: the part is made in another way then.
pub const HEARD: &str = "a place by the middle line, and a length for reference says another one";
/// mm: a number with few decimals can be off by more, and then it is no rounding any more (apart.rs).
pub const MOST: f64 = 0.05;

/// Leaves with each view the lengths for reference that are about it. Comes back with the ends of those that stand at no place, and
/// whether one lies aslant between nothing that is known.
pub fn listen(views: &mut [View], file: &File, sizes: &Sizes) -> Res<(Vec<[P; 2]>, bool)> {
    let (mut found, mut astray, mut slanted) = (Vec::new(), Vec::new(), false);
    let solver = Solver::new(views, &[])?;
    for (s, _) in &sizes.aside {
        // One without a number or without a line is among those that no part can go by (unusable.rs).
        let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
            continue;
        };
        if s.value <= 0.0 {
            continue;
        }
        let one = |ends, k| Heard {
            size: s.size,
            ends,
            k,
            mm: s.value,
            slack: rounded(file, s.size).clamp(AGREE, MOST) + 1e-6,
            unsure: !s.one_reading,
        };
        if aslant(s).is_some() {
            match between_holes(views, s) {
                Some((view, ends)) => found.push((view, one(ends, None))),
                None => slanted = true,
            }
        } else if let Some(Long { view, k, .. }) = long(&solver, s) {
            found.push((view, one([p, q], Some(k))));
        } else {
            astray.push([p, q]);
        }
    }
    views.iter_mut().for_each(|v| v.heard.clear());
    for (view, heard) in found {
        views[view].heard.push(heard);
    }
    Ok((astray, slanted))
}

impl Heard {
    /// How far apart its ends are, when both have a place.
    fn far(&self, solver: &Solver, view: usize) -> Option<f64> {
        let place = |k: usize, at: f64| solver.place(view, k, at).ok().map(|p| p.1.value);
        let [p, q] = self.ends;
        let along = |k: usize| Some(place(k, q[k])? - place(k, p[k])?);
        match self.k {
            Some(k) => along(k).map(f64::abs),
            None => Some(along(0)?.hypot(along(1)?)),
        }
    }
}

/// Those about places that the numbers alone do not give: what a middle line would say about them is compared later.
pub fn open(solver: &Solver) -> Vec<(usize, Heard)> {
    let views = solver.views.iter().enumerate();
    let all = views.flat_map(|(i, v)| v.heard.iter().map(move |h| (i, h.clone())));
    all.filter(|(view, h)| h.far(solver, *view).is_none())
        .collect()
}

/// Whether all of these say the same as the places that were found, also when two of them lead to one place together.
pub fn agree(solver: &Solver, mut open: Vec<(usize, Heard)>) -> Res<()> {
    let (mut solver, mut slack) = (solver.clone(), 0.0);
    loop {
        for (view, h) in &open {
            let off = h.far(&solver, *view).map(|far| (far - h.mm).abs());
            if off.is_some_and(|off| off > h.slack + slack || h.unsure) {
                return Err(stop(HEARD, &format!("{{{}}}", h.size)));
            }
        }
        open.retain(|(view, h)| h.far(&solver, *view).is_none());
        // One with a place at one end gives the other end, and so what the next one is compared with.
        let next = open.iter().position(|(view, h)| {
            let has = |p: &P| h.k.is_some_and(|k| solver.place(*view, k, p[k]).is_ok());
            h.ends.iter().any(has)
        });
        let Some((view, h)) = next.map(|i| open.remove(i)) else {
            return Ok(());
        };
        let k = h.k.unwrap_or(0);
        let [a, b] = h.ends.map(|p| p[k]);
        let by = Num::plain(h.mm);
        step(&mut solver, view, k, [a.min(b), a.max(b)], &by);
        solver
            .solve()
            .map_err(|_| stop(HEARD, &format!("{{{}}}", h.size)))?;
        slack += h.slack;
    }
}
