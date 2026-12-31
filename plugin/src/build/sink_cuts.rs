//! Cuts the cones of countersinks (sinks.rs) from the part, after all else: each is a circle as wide as the note says on the face, cut in
//! with sides that lean inwards by half of its angle, as deep as it takes to come to the hole. And at which side of the part it is.
//! Provenance: original code; plane geometry. The rule is docs/decisions/379-countersinks.md.

use super::axis_holes::outside;
use super::chamfers::Chamfers;
use super::corners::{Side as Curve, spot};
use super::diameters::Diameters;
use super::num::Num;
use super::page::{Group, View, dist, near};
use super::places::{AGREE, Round, Solver};
use super::prism::Prism;
use super::sides::{runs, toward};
use super::sinks::{ELSEWHERE, NOT_ITS_LINES, Sink};
use super::steps::{Cut, How, Script};
use super::{Draft, Given, Res, stop};

/// A hole that gets a cone: its radius, its middle, and the two faces of the part, that nearer to the eye first.
struct Hole {
    radius: Num,
    middle: [Num; 2],
    faces: [Num; 2],
    /// It does not go through.
    blind: bool,
}

impl Sink {
    /// Whether it is at the side of the eye that sees the hole, and at the other one.
    pub fn ends(&self, views: &[View]) -> Res<[bool; 2]> {
        let wrong = || stop(NOT_ITS_LINES, &self.given.name());
        let v = &views[self.view];
        let (axis, eye) = toward(v.role);
        let mut shown: Option<[bool; 2]> = None;
        for side in &self.sides {
            let (its, sign) = runs(views[side.view].role)[1 - side.k];
            let [low, high] = side.ends;
            let here = if sign == eye {
                [high, low]
            } else {
                [low, high]
            };
            if its != axis || shown.is_some_and(|s| s != here) {
                return Err(wrong());
            }
            shown = Some(here);
        }
        let ends = match (shown, self.seen) {
            (Some(ends), _) => ends,
            (None, Some(false)) => [false, true],
            (None, _) => [true, self.both],
        };
        // The second circle is a full line at the side of the eye, and a dashed one when it is at the other side alone.
        if self.seen.is_some_and(|full| full != ends[0]) || self.both && ends != [true, true] {
            return Err(wrong());
        }
        Ok(ends)
    }

    /// What of this the drawing does not say, or does not show.
    fn doubts(&self, v: &View, ends: [bool; 2], draft: &mut Draft) {
        let (name, view) = (self.given.name(), v.called());
        let shown = !self.sides.is_empty();
        if !shown && !self.both && (self.seen.is_none() || self.lacks) {
            let why = if self.seen.is_none() {
                "the other views do not say at which side it is"
            } else {
                "the view from the side does not show it"
            };
            let at = if ends[0] {
                "the side that"
            } else {
                "the side behind the one that"
            };
            let told =
                format!("the countersink {name} is taken to be at {at} {view} shows: {why}");
            draft.takes(false, told);
        } else if self.seen.is_none() {
            draft.takes(false, format!(
                "the second circle of the countersink {name} is not drawn in {view}: its size and the other lines say that it is there"
            ));
        }
        if ends == [true, true] && !self.both {
            draft.takes(false, format!(
                "the countersink {name} is taken to be on both sides: the lines show it there, and the drawing does not say it"
            ));
        }
    }

    fn cut(
        &self,
        n: usize,
        views: &[View],
        holes: &[Hole],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<[bool; 2]> {
        let ends = self.ends(views)?;
        let v = &views[self.view];
        self.doubts(v, ends, draft);
        let (eye, lean) = (toward(v.role).1, self.turn / 2.0);
        let wide = self.given.num().times(0.5);
        let many = ends.iter().filter(|e| **e).count() as f64;
        for hole in holes {
            let depth = wide.sub(&hole.radius);
            let depth = depth.times(1.0 / lean.to_radians().tan());
            let thick = (hole.faces[0].value - hole.faces[1].value).abs();
            if depth.value <= AGREE || depth.value * many > thick - AGREE || hole.blind && ends[1] {
                return Err(stop(ELSEWHERE, &self.given.name()));
            }
            for (i, face) in hole.faces.iter().enumerate().filter(|(i, _)| ends[*i]) {
                let cut = Cut::Mouth {
                    top: face.clone(),
                    depth: depth.clone(),
                    lean,
                    sign: if i == 0 { eye } else { -eye },
                };
                let circle = Curve::Circle(hole.middle.clone(), wide.clone());
                let name = format!("countersink {n}");
                script.extrude(v.role, &[circle], &cut, How::Cut, &name);
            }
        }
        draft.assumed.extend(self.told.iter().cloned());
        let role = format!("countersink_{n}_diameter");
        draft.roles.insert(self.given.size, role);
        let side = match ends {
            [true, true] => "on both sides".to_string(),
            [true, false] => format!("at the side that {} shows", v.called()),
            _ => format!("at the side behind {}", v.called()),
        };
        let times = match self.centres.len() {
            1 => String::new(),
            many => format!(", {many} times"),
        };
        draft.will.push(format!(
            "a countersink {} wide with an angle of {}°, {side}{times}",
            self.given.name(),
            self.turn
        ));
        Ok(ends)
    }
}

impl Prism<'_> {
    /// Cuts the cones from a plate or a block. Both faces have to be the ends of the part.
    pub fn sinks(
        &self,
        all: &[Sink],
        rounds: &[Vec<Round>],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<()> {
        let views = self.solver.views;
        for (n, sink) in (1..).zip(all) {
            let elsewhere = || stop(ELSEWHERE, &sink.given.name());
            let mut holes = Vec::new();
            for c in &sink.centres {
                let is = |r: &&Round| {
                    dist(r.arc.centre, *c) < 0.3 && near(r.arc.radius, sink.hole, 0.3)
                };
                let hole = rounds[sink.view].iter().find(is).ok_or_else(elsewhere)?;
                let [top, end] = self.face(sink.view, hole)?;
                if (top.value - end.value).abs() > AGREE {
                    return Err(elsewhere());
                }
                let [low, high] = self.reach(sink.view)?;
                let near_eye = toward(views[sink.view].role).1 > 0.0;
                let given: Option<&Given> = self.solver.sizes.get(hole.given);
                holes.push(Hole {
                    radius: hole.radius.clone(),
                    middle: spot(&self.solver, sink.view, hole.arc.centre)?,
                    faces: if near_eye { [high, low] } else { [low, high] },
                    blind: given.is_none_or(|g| g.depth.is_some()),
                });
            }
            sink.cut(n, views, &holes, script, draft)?;
        }
        Ok(())
    }
}

/// Cuts the cones from a turned part, whose view from the side has the number `at`: only at the ends of a hole along its axis.
pub fn turned_sinks(
    (groups, views, at): (&[Group], &[View], usize),
    edges: &Chamfers,
    sizes: &[Given],
    draft: &mut Draft,
) -> Res<()> {
    if edges.sinks.is_empty() {
        return Ok(());
    }
    let side = &views[at];
    let mut solver = Solver::new(std::slice::from_ref(side), sizes)?;
    for c in &edges.edges {
        c.step(&mut solver, &[0]);
    }
    solver.solve()?;
    let ends = [
        solver.place(0, 0, side.x0)?.1,
        solver.place(0, 0, side.x1)?.1,
    ];
    let known = Diameters::new(groups, views, at, sizes)?;
    let mut script = Script::new(sizes);
    for (n, sink) in (1..).zip(&edges.sinks) {
        let elsewhere = || stop(ELSEWHERE, &sink.given.name());
        let v = &views[sink.view];
        let middle = outside(v).filter(|_| sink.view != at);
        let (Some(middle), [c]) = (middle, sink.centres.as_slice()) else {
            return Err(elsewhere());
        };
        if dist(middle.centre, *c) > 0.3 {
            return Err(elsewhere());
        }
        let [left, right] = ends.clone();
        let from_right = toward(v.role).1 > 0.0;
        let radius = known.radius(sink.hole, &[side.x0, side.x1], true)?;
        let hole = Hole {
            radius,
            middle: [Num::zero(), Num::zero()],
            faces: if from_right {
                [right, left]
            } else {
                [left, right]
            },
            blind: false,
        };
        let there = sink.cut(n, views, &[hole], &mut script, draft)?;
        // An end view that no projection names is known by the circles that are seen there (which_end.rs).
        for (i, _) in there.iter().enumerate().filter(|(_, t)| **t) {
            let right = from_right == (i == 0);
            draft.ends[usize::from(right)].push(sink.given.value / 2.0);
        }
    }
    draft.steps.extend(script.steps);
    draft.tolerated.extend(script.tolerated);
    Ok(())
}
