//! The areas of a part with places of different height as features (#362): each with its own sketch, and with lengths and heights that are
//! formulas of the sizes. So a person can change one wall alone.
//! Provenance: original code.

use super::super::apart::apart;
use super::super::corners::{Side, outline};
use super::super::num::{Num, sizes_in};
use super::super::outer::Loop;
use super::super::page::Arc;
use super::super::places::{AGREE, Round};
use super::super::prism::{Hole, Prism};
use super::super::sides::runs;
use super::super::steps::{Cut, How, Script};
use super::super::walls::through;
use super::super::{Depth, Draft, Res, stop};
use super::edge::{cut_off, edge};
use super::fit::Boxes;
use super::grid::{Look, Net};
use super::shape::{Act, Cells, ROOTS, Shape, What};
use std::collections::BTreeSet;

/// A feature that was made: what it is called, and the sizes that say how high or how deep it is.
pub struct Named {
    pub act: Act,
    pub name: String,
    pub sizes: BTreeSet<usize>,
    /// A round hole that goes through, or whose depth is in its note: of that the person is asked elsewhere, or knows it.
    is_told: bool,
}

impl Named {
    /// It goes through.
    pub fn is_open(&self) -> bool {
        matches!(self.act.what, What::Through | What::Lower { to: 0, .. })
    }

    /// Whether no line shows where this area ends: no view from the side has hidden lines, and none sees its floor or its top. The height
    /// that it has is then that of something else.
    pub fn ends_unseen(&self, net: &Net, full: &Boxes) -> bool {
        let look = &net.looks[self.act.view];
        // The box beside the end: of a hollow the last empty one, of what is raised the last full one.
        let (to, is_full) = match self.act.what {
            What::Body { .. } => return false,
            What::Raise { to, .. } => (to.saturating_sub(1), true),
            What::Lower { to, .. } => (to, false),
            What::Through => (0, false),
        };
        let cells = Cells(net.cells(self.act.view));
        let own = cells.all().filter(|c| self.act.cells[cells.at(*c)]);
        let ends = own.filter_map(|c| {
            let row = net.row(self.act.view, c);
            row.iter().rev().nth(to).copied()
        });
        let ends: Vec<usize> = ends.filter(|b| full[*b] == is_full).collect();
        let shown = |(view, l): (usize, &Look)| {
            let sees = |c: [usize; 2]| {
                let row = net.row(view, c);
                let first = row.iter().position(|b| full[*b]).unwrap_or(row.len());
                let seen = row.len().min(first + usize::from(is_full));
                row[..seen].iter().any(|b| ends.contains(b))
            };
            l.deep != look.deep && (l.shows_hidden || Cells(net.cells(view)).all().any(sees))
        };
        !self.is_told && !net.looks.iter().enumerate().any(shown)
    }
}

pub struct Body<'a> {
    pub net: &'a Net,
    pub part: &'a Prism<'a>,
    pub rounds: &'a [Vec<Round>],
    /// The boxes of this part.
    pub full: &'a Boxes,
}

/// Counts the features of each kind.
#[derive(Default)]
struct Counts(Vec<String>);

impl Counts {
    fn next(&mut self, what: &str) -> String {
        self.0.push(what.into());
        let n = self.0.iter().filter(|w| *w == what).count();
        format!("{what} {n}")
    }
}

impl Body<'_> {
    /// The true place at a height over a view.
    fn level(&self, view: usize, height: usize) -> Res<Num> {
        let look = &self.net.looks[view];
        let n = self.net.n[look.deep];
        let place = if look.sign > 0.0 { height } else { n - height };
        let solver = &self.part.solver;
        let mut why = None;
        for (i, v) in solver.views.iter().enumerate() {
            for k in (0..2).filter(|k| runs(v.role)[*k].0 == look.deep) {
                match solver.place(i, k, self.net.on_page(i, v, k, place)) {
                    Ok((_, at)) => return Ok(at),
                    Err(new) => why = why.or(Some(new)),
                }
            }
        }
        Err(why.unwrap_or_else(|| stop("a direction that no view shows", "")))
    }

    /// From where to where the part goes along the way that a view looks.
    fn reach(&self, view: usize) -> Res<[Num; 2]> {
        let far = self.net.n[self.net.looks[view].deep];
        self.between(view, 0, far)
    }

    fn between(&self, view: usize, from: usize, to: usize) -> Res<[Num; 2]> {
        let (a, b) = (self.level(view, from)?, self.level(view, to)?);
        Ok(if a.value < b.value { [a, b] } else { [b, a] })
    }

    fn round(&self, view: usize, arc: &Arc) -> Res<&Round> {
        let mut its = self.rounds[view].iter();
        let known = its.find(|r| r.arc.id == arc.id);
        known.ok_or_else(|| stop("a round without a size", ""))
    }

    /// All features of this shape.
    pub fn make(&self, shape: Shape, script: &mut Script, draft: &mut Draft) -> Res<Vec<Named>> {
        let views = self.part.solver.views;
        let (mut counts, mut used, mut out) = (Counts::default(), Vec::new(), Vec::new());
        let hull = shape
            .acts
            .iter()
            .find(|a| matches!(a.what, What::Body { .. }));
        let hull = hull.map(|a| a.cells.clone()).unwrap_or_default();
        for act in shape.acts {
            let outer = matches!(act.what, What::Lower { .. }).then_some(hull.as_slice());
            let v = &views[act.view];
            let its = edge((self.net, v, act.view), &act.cells, outer, &mut used)?;
            let (name, height) = self.act(&act, &its, &mut counts, script, draft)?;
            let sizes = height.map_or_else(BTreeSet::new, |h| sizes_in(&h.text()).collect());
            let is_open = matches!(act.what, What::Through | What::Lower { to: 0, .. });
            let is_told = match &its {
                Loop::Circle(arc) if !matches!(act.what, What::Raise { .. }) => {
                    let given = self.round(act.view, arc)?.given;
                    is_open || self.part.solver.sizes[given].depth.is_some()
                }
                _ => false,
            };
            out.push(Named {
                act,
                name,
                sizes,
                is_told,
            });
        }
        for i in shape.corners {
            let c = &self.net.corners[i];
            let v = &views[c.view];
            let sides = outline(
                &self.part.solver,
                c.view,
                &cut_off(self.net, v, i),
                &self.rounds[c.view],
            )?;
            let what = if c.arc.is_some() {
                "round corner"
            } else {
                "cut corner"
            };
            let name = format!("{} in {}", counts.next(what), v.called());
            let cut = Cut::Through(self.reach(c.view)?);
            script.extrude(v.role, &sides, &cut, How::Cut, &name);
            draft.will.push(format!("{name}, through"));
            used.push(i);
        }
        // Another view shows the same corner once more, or it was made there.
        let same = |a: usize, b: usize| {
            let (c, d) = (&self.net.corners[a], &self.net.corners[b]);
            let deep = |i: usize| self.net.looks[i].deep;
            (deep(c.view), c.at, c.cell) == (deep(d.view), d.at, d.cell)
        };
        let is_made = |i: usize| used.iter().any(|u| same(*u, i));
        if !(0..self.net.corners.len()).all(is_made) {
            return Err(stop(ROOTS, ""));
        }
        Ok(out)
    }

    /// One feature. Also what it is called, and how high or how deep it is.
    fn act(
        &self,
        act: &Act,
        its: &Loop,
        counts: &mut Counts,
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<(String, Option<Num>)> {
        let (view, v) = (act.view, &self.part.solver.views[act.view]);
        let circle = match its {
            Loop::Circle(arc) => Some(self.round(view, arc)?),
            Loop::Corners(_) => None,
        };
        let sides = outline(&self.part.solver, view, its, &self.rounds[view])?;
        let called = |name: String| format!("{name} in {}", v.called());
        match act.what {
            What::Body { to } => {
                let ends = self.between(view, 0, to)?;
                let high = ends[1].sub(&ends[0]);
                let name = format!("outline of {}", v.called());
                draft.will.push(format!(
                    "a {} from the {name}, {} high towards the eye",
                    draft.kind,
                    high.text()
                ));
                script.extrude(v.role, &sides, &Cut::Between(ends), How::New, &name);
                Ok((name, Some(high)))
            }
            What::Raise { from, to } => {
                let ends = self.between(view, from, to)?;
                let high = ends[1].sub(&ends[0]);
                let name = counts.next(if circle.is_some() { "boss" } else { "pad" });
                let plain = name.replace(' ', "_");
                if let Some(size) = high.only() {
                    let role = format!("{plain}_height");
                    draft.roles.entry(size).or_insert(role);
                }
                if let Some(round) = circle {
                    let given = &self.part.solver.sizes[round.given];
                    self.part.known_words(given)?;
                    let role = format!("{plain}_{}", given.what());
                    draft.roles.entry(given.size).or_insert(role);
                }
                let name = called(name);
                draft.will.push(format!("{name}: {} high", high.text()));
                script.extrude(v.role, &sides, &Cut::Between(ends), How::Join, &name);
                Ok((name, Some(high)))
            }
            What::Lower { from, to } => match circle {
                Some(round) => self.hole(act, round, [from, to], script, draft),
                None => self.lower(act, &sides, [from, to], counts, script, draft),
            },
            What::Through => match circle {
                Some(round) => {
                    let far = self.net.n[self.net.looks[view].deep];
                    self.hole(act, round, [far, 0], script, draft)
                }
                None => {
                    let name = called(counts.next("opening"));
                    let cut = Cut::Through(self.reach(view)?);
                    script.extrude(v.role, &sides, &cut, How::Cut, &name);
                    draft.will.push(format!("{name}, through"));
                    Ok((name, None))
                }
            },
        }
    }

    /// From the height `from` down to `to`, which lies inside of the part.
    fn blind(&self, view: usize, [from, to]: [usize; 2]) -> Res<(Num, Num, f64)> {
        let sign = self.net.looks[view].sign;
        let top = self.level(view, from)?;
        let depth = top.sub(&self.level(view, to)?).times(sign);
        Ok((top, depth, sign))
    }

    fn lower(
        &self,
        act: &Act,
        sides: &[Side],
        heights: [usize; 2],
        counts: &mut Counts,
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<(String, Option<Num>)> {
        let v = &self.part.solver.views[act.view];
        if heights[1] == 0 {
            let name = format!("{} in {}", counts.next("window"), v.called());
            let cut = Cut::Through(self.reach(act.view)?);
            script.extrude(v.role, sides, &cut, How::Cut, &name);
            draft.will.push(format!("{name}, through"));
            return Ok((name, None));
        }
        let (top, depth, sign) = self.blind(act.view, heights)?;
        let name = counts.next("lower area");
        if let Some(size) = depth.only() {
            let role = format!("{}_depth", name.replace(' ', "_"));
            draft.roles.entry(size).or_insert(role);
        }
        let name = format!("{name} in {}", v.called());
        draft.will.push(format!("{name}: {} deep", depth.text()));
        let cut = Cut::Blind {
            end: top.clone(),
            top,
            depth: depth.clone(),
            sign,
        };
        script.extrude(v.role, sides, &cut, How::Cut, &name);
        Ok((name, Some(depth)))
    }

    /// A round hole: what stands beside its diameter has to agree with what the views show.
    fn hole(
        &self,
        act: &Act,
        round: &Round,
        [from, to]: [usize; 2],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<(String, Option<Num>)> {
        let (part, view) = (self.part, act.view);
        let given = &part.solver.sizes[round.given];
        part.known_words(given)?;
        if given.through && given.depth.is_some() {
            return Err(stop("a hole that is THRU and has a depth", &given.name()));
        }
        // The lines of a thread are no lines of the part.
        if given.tap.is_some() {
            return Err(stop(
                "a thread beside places of different height",
                &given.name(),
            ));
        }
        let mut deep = None;
        let cut = if to == 0 {
            if given.depth.is_some() {
                let about = given.name();
                return Err(stop(
                    "a hole with a depth that the views show going through",
                    &about,
                ));
            }
            if !given.through {
                let told = through(&part.solver, &part.loops, None, view, round)?;
                draft.takes(given.noted, told);
            }
            let cut = Cut::Through(self.reach(view)?);
            self.says_walls(act, round, &cut, draft);
            cut
        } else {
            if given.is_through() {
                let about = given.name();
                return Err(stop(
                    "a hole that is THRU and that the views show ending inside",
                    &about,
                ));
            }
            let shown = self.blind(view, [from, to]);
            let said = given.depth.as_ref().map(Depth::num);
            let (top, depth, sign) = match (shown, said) {
                (Ok((top, shown, sign)), Some(said)) => {
                    if (shown.value - said.value).abs() > AGREE {
                        return Err(apart(&shown.sub(&said)));
                    }
                    (top, said, sign)
                }
                (Err(_), Some(said)) => {
                    let sign = self.net.looks[view].sign;
                    (self.level(view, from)?, said, sign)
                }
                (shown, None) => shown?,
            };
            deep = Some(depth.clone());
            Cut::Blind {
                end: top.clone(),
                top,
                depth,
                sign,
            }
        };
        let circle = Side::Circle(
            super::super::corners::spot(&part.solver, view, round.arc.centre)?,
            round.radius.clone(),
        );
        let hole = Hole {
            given: round.given,
            cut,
            circles: vec![circle],
        };
        part.drill_on(part.solver.views[view].role, hole, script, draft);
        let name = format!("the hole {}", given.name());
        Ok((name, deep))
    }
}
