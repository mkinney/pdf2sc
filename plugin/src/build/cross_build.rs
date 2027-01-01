//! Cuts the holes across a turned part (#378), each along its own axis, after the part is turned. THRU goes through both walls; a
//! depth begins at the outside of the round body; without a word the walls in another view say it, with a mark. On a hollow part the
//! word THRU alone does not say whether it is one wall or both: that is marked too.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::corners::Side;
use super::cross_holes::{CrossHoles, level};
use super::cross_sizes::{NOT_PLAIN, Sized};
use super::diameters::Diameters;
use super::far_wall::{Across, ONE_WALL, Shown, in_doubt};
use super::num::Num;
use super::page::{Arc, Group, Line, Role, TOUCH, View};
use super::places::{Round, Solver};
use super::sides::{runs, toward};
use super::steps::{Cut, How, Script};
use super::unseen::taken;
use super::walls::NO_DEPTH_AT_ALL;
use super::{Draft, Given, Res, stop};

/// The round body where a hole goes through it, on the page: from the axis to the outside, and to the wall of a bore.
struct Body {
    outer: f64,
    inner: f64,
}

impl Body {
    /// None when it is not as wide from one side of the hole to the other, or when the hole is as wide as the body or the bore: such an
    /// edge is not known here.
    fn new(side: &View, arc: &Arc) -> Option<Self> {
        let y = (side.y0 + side.y1) / 2.0;
        let [low, high] = [arc.centre[0] - arc.radius, arc.centre[0] + arc.radius];
        let ends = |l: &Line| [l.0[0].min(l.1[0]), l.0[0].max(l.1[0])];
        let here = |l: &&Line| ends(l)[1] > low - TOUCH && ends(l)[0] < high + TOUCH;
        let whole = |l: &Line| level(l) && ends(l)[0] < low && ends(l)[1] > high;
        let mut widths = [0.0, 0.0];
        for (lines, width) in [&side.lines, &side.dashed].into_iter().zip(&mut widths) {
            let its: Vec<&Line> = lines.iter().filter(here).collect();
            if !its.iter().all(|l| whole(l)) {
                return None;
            }
            *width = its.iter().map(|l| (l.0[1] - y).abs()).fold(0.0, f64::max);
        }
        let [outer, inner] = widths;
        let fits = arc.radius < 0.99 * outer && (inner == 0.0 || arc.radius < 0.99 * inner);
        (fits && inner < outer - TOUCH).then_some(Body { outer, inner })
    }
}

impl CrossHoles {
    /// Cuts them out of the turned part. `views`: without the holes. `sizes`: without those of the holes.
    pub fn cut(
        &self,
        (groups, views): (&[Group], &[View]),
        sized: &Sized,
        sizes: &[Given],
        draft: &mut Draft,
    ) -> Res<()> {
        let all: Vec<Given> = sizes.iter().chain(&sized.used).cloned().collect();
        let mut script = Script::new(&all);
        let known = Diameters::new(groups, views, self.side, sizes)?;
        for (n, (arc, given, along)) in (1..).zip(&sized.holes) {
            let body = Body::new(&views[self.side], arc);
            let body = body.ok_or_else(|| stop(NOT_PLAIN, &given.name()))?;
            let outer = known.radius(body.outer, &[arc.centre[0]], true)?;
            let (cut, how) = self.reach((arc, given), &body, &outer, &sized.holes, draft)?;
            let centre = [along.clone(), Num::zero()];
            let round = Side::Circle(centre, given.num().times(0.5));
            let name = format!("hole {n} across the axis");
            script.extrude(Role::Front, &[round], &cut, How::Cut, &name);
            let role = given.tap.as_ref().map(|t| t.role());
            let role = role.unwrap_or_else(|| format!("cross_hole_{n}_diameter"));
            draft.roles.insert(given.size, role);
            if let Some(size) = along.only() {
                draft.roles.insert(size, format!("cross_hole_{n}_from_end"));
            }
            draft.will.push(format!(
                "a hole {} across the axis, {how}, {} from the left end",
                given.name(),
                along.text()
            ));
        }
        draft.steps.extend(script.steps);
        draft.tolerated.extend(script.tolerated);
        Ok(())
    }

    /// How far a hole goes, and that in words.
    fn reach(
        &self,
        (arc, given): (&Arc, &Given),
        body: &Body,
        outer: &Num,
        holes: &[(Arc, Given, Num)],
        draft: &mut Draft,
    ) -> Res<(Cut, String)> {
        let (name, sign) = (given.name(), toward(Role::Front).1);
        let blind = |depth: Num| {
            let top = outer.times(sign);
            let end = top.clone();
            Cut::Blind {
                top,
                depth,
                sign,
                end,
            }
        };
        let both = || {
            let ends = [outer.times(-1.0), outer.clone()];
            (Cut::Through(ends), "through both sides".to_string())
        };
        if given.through && given.depth.is_some() {
            return Err(stop("a hole that is THRU and has a depth", &name));
        }
        if let Some(depth) = &given.depth {
            let depth = depth.num();
            if depth.value >= 2.0 * outer.value {
                return Err(stop("a depth that no hole of the part has", &name));
            }
            let how = format!("{} deep from the outside", depth.text());
            return Ok((blind(depth), how));
        }
        let hollow = body.inner > TOUCH || self.unseen;
        if given.is_through() && !hollow {
            return Ok(both());
        }
        let is_bare = || self.drawn.iter().all(|v| !v.shows_hidden());
        let shown = self.shown((arc, body), hollow, holes)?;
        match shown {
            Shown::Near(view) => {
                draft.takes(
                    false,
                    format!("the hole {name} {ONE_WALL}: {view} shows its walls in that one"),
                );
                return Ok((blind(outer.clone()), "through one wall".into()));
            }
            Shown::Both { by, own } if own || !hollow => {
                if !given.through {
                    draft.takes(given.noted, format!(
                        "the hole {name} goes through: the drawing does not say it, and {by} shows its walls from side to side"
                    ));
                }
            }
            // Of the 3D parts that were looked at one had it through one wall, and the sheet said THRU (#378).
            _ if hollow && (given.is_through() || matches!(shown, Shown::Both { .. })) => {
                if let Some(told) = in_doubt(given, shown) {
                    draft.takes(false, told);
                }
            }
            Shown::Nothing if is_bare() && !hollow => draft.takes(given.noted, taken(given)),
            _ => return Err(stop(NO_DEPTH_AT_ALL, &name)),
        }
        Ok(both())
    }

    /// What the other views show of the walls of a hole. `holes`: all holes across the axis, with their sizes.
    fn shown(
        &self,
        (arc, body): (&Arc, &Body),
        hollow: bool,
        holes: &[(Arc, Given, Num)],
    ) -> Res<Shown> {
        let sizes: Vec<Given> = holes.iter().map(|h| h.1.clone()).collect();
        let round = |(n, (arc, given, _)): (usize, &(Arc, Given, Num))| Round {
            arc: *arc,
            radius: given.num().times(0.5),
            // Equal holes with one size are equally deep.
            given: sizes.iter().position(|s| s.size == given.size).unwrap_or(n),
        };
        let rounds: Vec<Round> = holes.iter().enumerate().map(round).collect();
        let mut solver = Solver::new(&self.drawn, &sizes)?;
        let all = rounds.iter().map(|r| (self.side, r.clone()));
        solver.radii = all.collect();
        let Some(round) = rounds.iter().find(|r| r.arc == *arc) else {
            return Ok(Shown::Nothing);
        };
        let lines = |i: usize| {
            let its = self.walls.iter().filter(|(n, _)| *n == i);
            its.map(|(_, l)| *l).collect()
        };
        let middle = self.drawn[self.side].size()[1] / 2.0;
        let pieces = |i: usize, at: f64| {
            // Along the axis the walls of the hole stand at the middle of the round body, across it beside that.
            let up = runs(Role::Front)[1].0;
            let beside = runs(self.drawn[i].role).iter().any(|r| r.0 == up);
            let off = if beside { at - middle } else { 0.0 };
            let chord = |r: f64| (r * r - off * off).max(0.0).sqrt();
            let (far, near) = (chord(body.outer), chord(body.inner));
            let whole = [middle - far, middle + far];
            if hollow {
                vec![[whole[0], middle - near], [middle + near, whole[1]]]
            } else {
                vec![whole]
            }
        };
        let across = Across {
            solver: &solver,
            view: self.side,
            round,
            lines: &lines,
            pieces: &pieces,
            sides: &|_, _| Vec::new(),
        };
        Ok(across.shown())
    }
}
