//! Cuts the chamfers around the mouths of holes (mouths.rs) from the part: each is a circle on the face, cut in as deep as the
//! chamfer is long, with sides that lean inwards. And where a hole begins, and whether its wide end has the hole in it.
//! Provenance: original code.

use super::chamfers::Chamfers;
use super::corners::{Side, spot};
use super::floors::{HOW_MANY, face_of};
use super::num::Num;
use super::page::{Arc, dist, near};
use super::places::Round;
use super::prism::Prism;
use super::sides::toward;
use super::steps::{Cut, HALF_RIGHT, How, Script};
use super::{Draft, Res, stop};

impl Prism<'_> {
    /// Where a hole begins, and the end of the part on that side.
    pub fn face(&self, view: usize, round: &Round) -> Res<[Num; 2]> {
        let name = || self.solver.sizes[round.given].name();
        let face = face_of(&self.solver, &self.loops, view, &round.arc)
            .ok_or_else(|| stop(HOW_MANY, &name()))?;
        let [low, high] = self.reach(view)?;
        let sign = toward(self.solver.views[view].role).1;
        let end = if sign > 0.0 { high } else { low };
        let top = match face {
            Some(face) => self.solver.place(face.view, face.k, face.at)?.1,
            None => end.clone(),
        };
        Ok([top, end])
    }

    /// The wide end of a counterbore has the hole in it.
    pub fn has_inner(&self, view: usize, round: &Round) -> Res<()> {
        let (given, arc) = (&self.solver.sizes[round.given], &round.arc);
        let inner =
            |c: &Arc| c.whole() && c.radius < arc.radius - 0.5 && dist(c.centre, arc.centre) < 1.0;
        if given.wider && !self.solver.views[view].arcs.iter().any(inner) {
            return Err(stop("a counterbore without the hole in it", &given.name()));
        }
        Ok(())
    }

    /// Cuts the chamfers and the countersinks around the mouths of the holes.
    pub fn mouths(
        &self,
        chamfers: &Chamfers,
        rounds: &[Vec<Round>],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<()> {
        for (n, m) in chamfers.mouths.iter().enumerate() {
            let v = &self.solver.views[m.view];
            let is = |r: &&Round| {
                r.arc.whole()
                    && dist(r.arc.centre, m.centre) < 0.3
                    && near(r.arc.radius, m.radius, 0.3)
            };
            let hole = rounds[m.view].iter().find(is);
            let hole = hole.ok_or_else(|| stop("a circle without a size", v.called()))?;
            let [top, _] = self.face(m.view, hole)?;
            let wide = hole.radius.add(&m.leg);
            let circle = Side::Circle(spot(&self.solver, m.view, hole.arc.centre)?, wide);
            let cut = Cut::Mouth {
                top,
                depth: m.leg.clone(),
                lean: HALF_RIGHT,
                sign: toward(v.role).1,
            };
            let name = format!("chamfer {} of a hole", n + 1);
            script.extrude(v.role, &[circle], &cut, How::Cut, &name);
            let hole = self.solver.sizes[hole.given].name();
            let leg = m.leg.text();
            draft
                .will
                .push(format!("{name}: {leg} x 45° around {hole}"));
        }
        self.sinks(&chamfers.sinks, rounds, script, draft)
    }
}
