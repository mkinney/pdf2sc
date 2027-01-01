//! Builds what lies behind the part (far_side.rs): a boss on the far side, or a hole that begins there (#110).
//! Provenance: original code.

use super::corners::{Side, outline, spot};
use super::explain::Floor;
use super::far_side::{Boss, question};
use super::floors::{Face, fits};
use super::hollows::Bored;
use super::num::Num;
use super::places::Round;
use super::prism::{Hole, Prism};
use super::sides::toward;
use super::steps::{Cut, How, Script};
use super::{Depth, Draft, Res};

impl Prism<'_> {
    /// Builds what lies behind the part, before any other hole is drilled. Comes back with the faces that bosses stand on.
    /// `rounds`: the sized ones of each view. `floors`: gets those of the holes.
    pub fn behind(
        &self,
        rounds: &[Vec<Round>],
        floors: &mut Vec<Floor>,
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<Vec<Floor>> {
        let (bosses, holes) = self.told_apart()?;
        let mut faces = Vec::new();
        for (view, sized) in rounds.iter().enumerate() {
            let mine: Vec<&Boss> = bosses.iter().filter(|b| b.view == view).collect();
            if !mine.is_empty() {
                faces.push(self.stand(view, &mine, sized, script, draft)?);
            }
        }
        for (view, round, face) in &holes {
            let hole = self.blind(*view, round, face, floors)?;
            draft.bored.push(Bored {
                view: *view,
                round: (*round).clone(),
                cut: hole.cut.clone(),
            });
            draft.noted(self.solver.views, &self.solver.sizes[round.given], floors);
            let v = &self.solver.views[*view];
            self.drill_on(v.role, hole, script, draft);
            if let Some(told) = draft.will.last_mut() {
                *told += &format!(", from the far side of {}", v.called());
            }
        }
        Ok(faces)
    }

    fn share(&self, view: usize, at: &Num) -> Res<Floor> {
        let [low, high] = self.reach(view)?;
        let share = (at.value - low.value) / (high.value - low.value);
        Ok(Floor { view, share })
    }

    /// Bosses: all that stands behind their face is cut away, and each is put there as a round one.
    fn stand(
        &self,
        view: usize,
        bosses: &[&Boss],
        rounds: &[Round],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<Floor> {
        let v = &self.solver.views[view];
        let sign = toward(v.role).1;
        let given = |b: &Boss| &self.solver.sizes[b.round.given];
        if !self.stand_alone(view, bosses) {
            let why = "something else stands on the far side too";
            return Err(question(given(bosses[0]), why));
        }
        let back = self.true_place(&bosses[0].back)?;
        let between = |to: Num| {
            Cut::Between(if sign > 0.0 {
                [to, back.clone()]
            } else {
                [back.clone(), to]
            })
        };
        let [low, high] = self.reach(view)?;
        let far = if sign > 0.0 { low } else { high };
        let sides = outline(&self.solver, view, &self.loops[view], rounds)?;
        let name = format!("room behind {}", v.called());
        script.extrude(v.role, &sides, &between(far), How::Cut, &name);
        let mut made: Vec<(usize, Num, Vec<Side>)> = Vec::new();
        for b in bosses.iter().copied() {
            let given = given(b);
            self.known_words(given)?;
            if given.through || given.wider || given.depth.is_some() {
                let why = "the words beside it are those of a hole, and the outline shows a boss";
                return Err(question(given, why));
            }
            let end = self.true_place(&b.end)?;
            let centre = spot(&self.solver, view, b.round.arc.centre)?;
            let circle = Side::Circle(centre, b.round.radius.clone());
            match made.iter_mut().find(|m| m.0 == b.round.given && m.1 == end) {
                Some(m) => m.2.push(circle),
                None => made.push((b.round.given, end, vec![circle])),
            }
        }
        for (given, end, circles) in made {
            let given = &self.solver.sizes[given];
            let n = draft.next_boss();
            let name = format!("boss {n}");
            let high = back.sub(&end).times(sign);
            script.extrude(v.role, &circles, &between(end), How::Join, &name);
            let many = match circles.len() {
                1 => String::new(),
                many => format!(" ({many} times)"),
            };
            draft.will.push(format!(
                "{name}{many}: {}, {} high, on the far side of {}",
                given.name(),
                high.text(),
                v.called()
            ));
            let role = |what: &str| format!("boss_{n}_{what}");
            draft.roles.entry(given.size).or_insert(role(given.what()));
            if let Some(size) = high.only() {
                draft.roles.entry(size).or_insert(role("height"));
            }
        }
        self.share(view, &back)
    }

    fn blind(&self, view: usize, round: &Round, face: &Face, floors: &mut Vec<Floor>) -> Res<Hole> {
        let given = &self.solver.sizes[round.given];
        self.known_words(given)?;
        self.has_inner(view, round)?;
        if given.through {
            let why = "a hole that is THRU is seen from both sides";
            return Err(question(given, why));
        }
        // Away from the eye.
        let sign = -toward(self.solver.views[view].role).1;
        let top = self.true_place(face)?;
        let depth = match &given.depth {
            Some(said) => Depth::num(said),
            None => {
                let floor = self.floor_behind(view, round, face);
                let floor = floor.ok_or_else(|| question(given, "no view shows how deep it is"))?;
                top.sub(&self.true_place(&floor)?).times(sign)
            }
        };
        let [near_face, _] = self.face(view, round)?;
        let room = top.sub(&near_face).times(sign);
        if fits(given, [&depth, &room], false)?.is_some() {
            let why = "it is as deep as the part is thick there, and would be seen from both sides";
            return Err(question(given, why));
        }
        floors.push(self.share(view, &top.sub(&depth.times(sign)))?);
        let [low, high] = self.reach(view)?;
        let end = if sign > 0.0 { high } else { low };
        let centre = spot(&self.solver, view, round.arc.centre)?;
        Ok(Hole {
            given: round.given,
            cut: Cut::Blind {
                top,
                depth,
                sign,
                end,
            },
            circles: vec![Side::Circle(centre, round.radius.clone())],
        })
    }
}
