//! The hollows of a plate or a block that a hole crosses: another hole, or a window such as the inside of a square tube, that
//! lies across the middle of it, be it wider or narrower. Then THRU can mean one wall or both, and far_wall.rs says which, or that
//! nobody knows it (#378).
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::Draft;
use super::far_wall::{Across, in_doubt, without};
use super::outer::{Corner, Loop};
use super::page::{TOUCH, View};
use super::places::Round;
use super::prism::Prism;
use super::side_holes::SideHole;
use super::sides::{page_at, runs, toward};
use super::steps::Cut;
use super::windows::crossings;

/// A hole that was cut: the view that shows its circle, and how far it goes.
pub struct Bored {
    pub view: usize,
    pub round: Round,
    pub cut: Cut,
}

/// What is hollow along one axis.
enum Hollow<'a> {
    /// Its middle on each axis; along its own it says nothing.
    Round {
        axis: usize,
        middle: [f64; 3],
        radius: f64,
    },
    /// The outline of a window of this view.
    Window(usize, &'a Loop),
}

/// The axis along which a view looks.
fn deep(v: &View) -> usize {
    toward(v.role).0
}

impl Hollow<'_> {
    fn axis(&self, views: &[View]) -> usize {
        match self {
            Hollow::Round { axis, .. } => *axis,
            Hollow::Window(view, _) => deep(&views[*view]),
        }
    }

    /// From where to where along the axis `along` it goes, so far along the axis that runs across both.
    fn ends(&self, part: &Prism, along: usize, at: f64) -> Option<[f64; 2]> {
        let (low, high) = match self {
            Hollow::Round {
                axis,
                middle,
                radius,
            } => {
                let off = at - middle[3 - axis - along];
                let half = (radius * radius - off * off).max(0.0).sqrt();
                (middle[along] - half, middle[along] + half)
            }
            Hollow::Window(view, outline) => {
                let v = &part.solver.views[*view];
                let k = (0..2).find(|k| runs(v.role)[*k].0 != along)?;
                let all = crossings(outline, k, page_at(v, k, at));
                let all = all.iter().map(|p| part.solver.on(*view, 1 - k, *p).1);
                all.fold((f64::MAX, f64::MIN), |e, p| (e.0.min(p), e.1.max(p)))
            }
        };
        (high - low > TOUCH).then_some([low, high])
    }

    /// Where its sides are on an axis across it.
    fn sides(&self, part: &Prism, axis: usize) -> Vec<f64> {
        match self {
            Hollow::Round { middle, radius, .. } => {
                vec![middle[axis] - radius, middle[axis] + radius]
            }
            Hollow::Window(view, outline) => {
                let v = &part.solver.views[*view];
                let k = (0..2).find(|k| runs(v.role)[*k].0 == axis);
                let on = |k| move |c: &Corner| part.solver.on(*view, k, c.at[k]).1;
                let all = k.map(|k| outline.corners().iter().map(on(k)).collect());
                all.unwrap_or_default()
            }
        }
    }
}

/// What far_wall.rs asks about a view: `pieces` and `sides` of `Across`.
type Around<'a> = (
    &'a dyn Fn(usize, f64) -> Vec<[f64; 2]>,
    &'a dyn Fn(usize, usize) -> Vec<f64>,
);

impl Prism<'_> {
    /// The middle of a round of a view on each axis; 0 on the one along which the view looks.
    fn middle_of(&self, view: usize, round: &Round) -> [f64; 3] {
        let mut out = [0.0; 3];
        for (k, at) in round.arc.centre.iter().enumerate() {
            let (axis, at) = self.solver.on(view, k, *at);
            out[axis] = at;
        }
        out
    }

    /// Whether a hole that ends inside goes so deep that it meets this one, which runs across it. Also when no size says it.
    fn meets(&self, other: &Bored, hole: &Bored) -> bool {
        let Cut::Blind {
            top, depth, sign, ..
        } = &other.cut
        else {
            return true;
        };
        let (v, axis) = (
            &self.solver.views[hole.view],
            deep(&self.solver.views[other.view]),
        );
        let k = (0..2).find(|k| runs(v.role)[*k].0 == axis);
        let place = k.and_then(|k| {
            let at = self.solver.place(hole.view, k, hole.round.arc.centre[k]);
            at.ok()
        });
        place.is_none_or(|(_, at)| {
            (top.value - at.value) * sign < depth.value + hole.round.radius.value
        })
    }

    /// The hollows that lie across the middle of this hole, however wide it is: one that is as wide as the hollow, or wider, has a far
    /// wall too.
    fn hollows_across<'w>(
        &self,
        hole: &Bored,
        all: &[Bored],
        side: &[SideHole],
        windows: &'w [(usize, Loop)],
    ) -> Vec<Hollow<'w>> {
        let views = self.solver.views;
        let own = deep(&views[hole.view]);
        let bored = all.iter().filter(|b| self.meets(b, hole));
        let bored = bored.map(|b| Hollow::Round {
            axis: deep(&views[b.view]),
            middle: self.middle_of(b.view, &b.round),
            radius: b.round.arc.radius,
        });
        let from_side = side.iter().map(|h| {
            let mut middle = [0.0; 3];
            for s in &h.sides {
                middle[s.trans_axis] = self.solver.on(s.view, s.across_k, s.middle).1;
            }
            Hollow::Round {
                axis: h.axis,
                middle,
                radius: h.drawn,
            }
        });
        let windows = windows.iter().map(|(view, its)| Hollow::Window(*view, its));
        let middle = self.middle_of(hole.view, &hole.round);
        let across = |h: &Hollow| {
            let axis = h.axis(views);
            axis != own && h.ends(self, own, middle[3 - axis - own]).is_some()
        };
        let all = bored.chain(from_side).chain(windows);
        all.filter(across).collect()
    }

    /// Where there is material along the hole, as the outline of each view has it, without these hollows. `axis`, `at`: the place of a
    /// wall of the hole on an axis across it; on the other one it is the middle of the hole.
    fn pieces(&self, hole: &Bored, hollows: &[Hollow], axis: usize, at: f64) -> Vec<[f64; 2]> {
        let views = self.solver.views;
        let own = deep(&views[hole.view]);
        let middle = self.middle_of(hole.view, &hole.round);
        let mut place = middle;
        place[axis] = at;
        let mut out = vec![[f64::MIN, f64::MAX]];
        for (i, v) in views.iter().enumerate() {
            let Some(k) = (0..2).find(|k| runs(v.role)[1 - k].0 == own) else {
                continue;
            };
            let there = page_at(v, k, place[runs(v.role)[k].0]);
            let ends = crossings(&self.loops[i], k, there);
            let mut ends: Vec<f64> = ends
                .iter()
                .map(|p| self.solver.on(i, 1 - k, *p).1)
                .collect();
            ends.sort_by(f64::total_cmp);
            let (first, last) = (ends.first().copied(), ends.last().copied());
            out = without(out, [f64::MIN, first.unwrap_or(f64::MAX)]);
            out = without(out, [last.unwrap_or(f64::MAX), f64::MAX]);
            for gap in ends.get(1..).unwrap_or_default().as_chunks::<2>().0 {
                out = without(out, *gap);
            }
        }
        for h in hollows {
            let across = 3 - h.axis(views) - own;
            // The wall of a hole that is as wide as the hollow stands at its side: there it counts as just inside.
            let inside = place[across] + TOUCH * (middle[across] - place[across]).signum();
            let ends = h.ends(self, own, place[across]);
            if let Some(ends) = ends.or_else(|| h.ends(self, own, inside)) {
                out = without(out, ends);
            }
        }
        out
    }

    /// Says at each hole that is cut through a hollow part, and that no view shows in the far wall, that it can be one wall or both.
    /// `bored`: all holes that were cut. `side`: those that are seen only from the side. Their walls are drawn in two views from face to
    /// face, or they were a question, so they are only hollows here. `windows`: the outlines of the windows, with their views.
    pub fn far_walls(
        &self,
        bored: &[Bored],
        side: &[SideHole],
        windows: &[(usize, Loop)],
        draft: &mut Draft,
    ) {
        if self.thick.is_some() {
            return; // One view shows no hollow across a hole.
        }
        for hole in bored.iter().filter(|b| matches!(b.cut, Cut::Through(_))) {
            let hollows = self.hollows_across(hole, bored, side, windows);
            if hollows.is_empty() {
                continue;
            }
            let views = self.solver.views;
            let pieces = |i: usize, at: f64| {
                let [a, b] = runs(views[i].role).map(|r| r.0);
                let axis = if a == deep(&views[hole.view]) { b } else { a };
                self.pieces(hole, &hollows, axis, at)
            };
            let sides = |i: usize, axis: usize| {
                let along = hollows.iter().filter(|h| h.axis(views) == deep(&views[i]));
                along.flat_map(|h| h.sides(self, axis)).collect()
            };
            self.says(hole, (&pieces, &sides), draft);
        }
    }

    /// The same when it is known where the material is along this hole (levels/).
    pub fn says(&self, hole: &Bored, (pieces, sides): Around, draft: &mut Draft) {
        let lines = |i: usize| {
            let v = &self.solver.views[i];
            let cut = v.lines.iter().filter(|_| self.hatched == Some(i));
            v.dashed.iter().chain(cut).copied().collect()
        };
        let across = Across {
            solver: &self.solver,
            view: hole.view,
            round: &hole.round,
            lines: &lines,
            pieces,
            sides,
        };
        let given = &self.solver.sizes[hole.round.given];
        if let Some(told) = in_doubt(given, across.shown()) {
            draft.takes(false, told);
        }
    }
}
