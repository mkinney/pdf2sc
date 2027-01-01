//! Which size each circle and arc of the views has: its own, or that of an equal one with a count.
//! Provenance: original code, the same rules as tools/roundtrip/places.py of this repository.

use super::alike::can_be_for;
use super::bent::{inside, unsized_round};
use super::lack::Open;
use super::page::{Arc, P, View, dist, near};
use super::places::{Round, Solver};
use super::slots::slots;
use super::unplaced::{EQUAL, own};
use super::{Given, Res, Stop, measured, stop};
use crate::file::Kind;

/// Nobody says whether the size is for all of them (#127). It is taken for them, and marked, when nothing speaks against it
/// (lack.rs).
pub const ONE_OF_MORE: &str = "a size at one of several equal rounds";
/// Also what the importer asks with "Stop and tell me" where a length could be its size (over_round.rs).
pub const BARE: &str = "a circle without a size";
pub const ONLY_DASHED: &str = "a diameter or radius of a round that only dashed lines show";

impl Solver<'_> {
    /// The size of each circle and arc of a view, and the arcs without one that go around one with a size (bent.rs).
    pub fn round_sizes(&mut self, view: usize) -> Res<(Vec<Round>, Vec<Arc>)> {
        let views = self.views;
        self.sized(view, &views[view], false)
    }

    /// `v`: the view with the rounds that are looked at, all seen or all `hidden`. A hidden one may be without a size.
    pub fn sized(&mut self, view: usize, v: &View, hidden: bool) -> Res<(Vec<Round>, Vec<Arc>)> {
        let mut given: Vec<(usize, usize)> = Vec::new(); // (arc, size)
        for (i, s) in self.sizes.iter().enumerate() {
            // What a view shows in full lines is not looked for among the hidden rounds.
            let seen = hidden && self.used.contains(&i);
            if seen || !matches!(s.kind, Kind::Diameter | Kind::Radius) {
                continue;
            }
            if let Some(arc) = own(v, s) {
                self.used.insert(i);
                given.push((arc.id, i));
            }
        }
        let like = |a: usize, b: usize| {
            let (a, b) = (&self.sizes[a], &self.sizes[b]);
            let deep = |s: &Given| s.depth.as_ref().map(|d| d.value);
            a.kind == b.kind
                && a.value == b.value
                && a.through == b.through
                && a.other == b.other
                && deep(a) == deep(b)
        };
        let ends = slots(v);
        let mut open: Vec<Arc> = Vec::new();
        let mut out: Vec<Round> = Vec::new();
        // (size, the middles of its rounds, each with the number of its arcs)
        let mut found: Vec<(usize, Vec<(P, usize)>)> = Vec::new();
        for a in &v.arcs {
            let fits = |g: &&(usize, usize)| {
                let its = &v.arcs[g.0];
                let same = given.iter().filter(|o| like(o.1, g.1));
                let same = same.filter(|o| v.arcs[o.0].whole() == its.whole());
                let count = same.map(|o| self.sizes[o.1].count).sum();
                can_be_for(v, its, count, a)
            };
            let mut fits: Vec<(usize, usize)> = given.iter().filter(fits).copied().collect();
            // A hole and a corner that both have a size: each goes by the one of its own kind.
            let one_kind = |g: &(usize, usize)| v.arcs[g.0].whole() == a.whole();
            if fits.iter().any(one_kind) {
                fits.retain(one_kind);
            }
            let own: Vec<(usize, usize)> = fits.iter().filter(|g| g.0 == a.id).copied().collect();
            let same = if own.is_empty() { fits } else { own };
            // Of two equal sizes the one that counts more than its own round: 2X Ø14, and Ø14 at a third one (#534).
            let counts = same.iter().find(|g| self.sizes[g.1].count > 1);
            let Some(&(arc, size)) = counts.or(same.first()) else {
                if let Some(round) = (!hidden).then(|| self.over_round(view, a)).flatten() {
                    self.join_ends(view, &round);
                    self.radii.push((view, round.clone()));
                    out.push(round);
                    continue;
                }
                if a.whole() && !hidden {
                    let at = format!("{}, {} in diameter", v.called(), measured(a.radius * 2.0));
                    return Err(Stop {
                        open: Some(Open::Bare { view, arc: *a }.into()),
                        ..stop(BARE, &at)
                    });
                }
                open.push(*a);
                continue;
            };
            if let Some(other) = same.iter().find(|g| !like(g.1, size)) {
                let both = [self.sizes[size].name(), self.sizes[other.1].name()].join(" and ");
                return Err(stop("two sizes for one round", &both));
            }
            let s = &self.sizes[size];
            // So do the two ends of one slot.
            if arc != a.id && s.count < 2 && ends.iter().any(|e| e.joins(arc, a.id)) {
                let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
                let (arc, radius) = (*a, s.num().times(by));
                out.push(Round {
                    arc,
                    radius,
                    given: size,
                });
                continue;
            }
            // Two arcs of one circle share its size.
            if arc != a.id && s.count < 2 && dist(v.arcs[arc].centre, a.centre) > 0.3 {
                let mut all: Vec<P> = Vec::new();
                for c in &v.arcs {
                    let equal = c.whole() == a.whole() && near(c.radius, a.radius, EQUAL);
                    if equal && all.iter().all(|p| dist(*p, c.centre) > 0.3) {
                        all.push(c.centre);
                    }
                }
                let many = format!("{} equal rounds in {}", all.len(), v.called());
                // Those that have a size of their own keep it.
                let its = |p: &&P| {
                    let mut others = same.iter().filter(|g| g.1 != size);
                    !others.any(|g| dist(v.arcs[g.0].centre, **p) < 0.3)
                };
                let open = Open::Rounds {
                    view,
                    size: s.size,
                    many: all.iter().filter(its).count(),
                    radius: a.radius,
                };
                return Err(Stop {
                    // lack.rs looks only at the full lines for what speaks against it.
                    open: (!hidden).then(|| open.into()),
                    ..stop(ONE_OF_MORE, &format!("{}, {many}", s.name()))
                });
            }
            let i = found.iter().position(|f| like(f.0, size));
            let i = i.unwrap_or_else(|| {
                found.push((size, Vec::new()));
                found.len() - 1
            });
            let spots = &mut found[i].1;
            match spots.iter_mut().find(|p| dist(a.centre, p.0) <= 0.3) {
                Some(spot) => spot.1 += 1,
                None => spots.push((a.centre, 1)),
            }
            let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
            let round = Round {
                arc: *a,
                radius: s.num().times(by),
                given: size,
            };
            out.push(round);
        }
        if !hidden {
            out.extend(self.round_ends(view, v, &mut open));
        }
        self.radii.extend(out.iter().map(|r| (view, r.clone())));
        let alone = open.iter().find(|a| inside(a, &out).is_none());
        if let Some(alone) = alone.filter(|_| !hidden) {
            return Err(unsized_round(view, v, alone));
        }
        for (size, spots) in found {
            let all = given.iter().filter(|g| like(g.1, size));
            let said: u32 = all.map(|g| self.sizes[g.1].count).sum();
            // Two slots around one middle, or the two ends of a disc with flats: 2X R can mean the two arcs of that circle. Only
            // for a radius, and only when each middle has as many arcs: else a round that was not found is made up for by an arc.
            let arcs: usize = spots.iter().map(|s| s.1).sum();
            let even = spots.iter().all(|s| s.1 == spots[0].1);
            let by_arcs = self.sizes[size].kind == Kind::Radius && even && said as usize == arcs;
            if said as usize != spots.len() && !by_arcs {
                let name = self.sizes[size].name();
                let about = format!(
                    "{name}: {said} times, and {} in {}",
                    spots.len(),
                    v.called()
                );
                return Err(stop(
                    "a round size that counts more or fewer rounds than the view shows",
                    &about,
                ));
            }
        }
        Ok((out, open))
    }
}
