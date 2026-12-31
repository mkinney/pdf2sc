//! The sizes of the cuts across the axis of a turned part (#378): how wide each is, and where it is along the axis. The view with the
//! circle gives the place. They are taken out of the sizes, so that the part is turned without them.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::bent::unsized_round;
use super::cross_cuts::{CrossCuts, Slot};
use super::lack::Open;
use super::num::Num;
use super::page::{Arc, near, way_of};
use super::places::{NO_SIZE, Solver};
use super::round_sizes::ONE_OF_MORE;
use super::unplaced::{EQUAL, own};
use super::{Given, Res, Stop, stop};
use crate::file::Kind;

pub const NOT_PLAIN: &str = "a hole across a turned part that is not a plain one";
/// Points: a size is marked so near to the middle of its hole.
const MARK: f64 = 0.4;

/// The sizes of the cuts.
#[derive(Default)]
pub struct Sized {
    /// Each hole with its size, and its place along the axis.
    pub holes: Vec<(Arc, Given, Num)>,
    /// The slot with how wide it is, its floor and its end.
    pub slot: Option<(Slot, Num, [Num; 2])>,
    /// The sizes that are about the cuts alone.
    pub used: Vec<Given>,
}

impl CrossCuts {
    /// Takes the sizes of the cuts out of all sizes.
    pub fn sized(&self, sizes: &mut Vec<Given>) -> Res<Sized> {
        let side = &self.drawn[self.side];
        let mut out = Sized::default();
        let views = std::slice::from_ref(side);
        let all = sizes.clone();
        let mut solver = Solver::new(views, &all)?;
        solver.solve()?;
        solver.all_reached()?;
        let place = |x: f64| -> Res<Num> { Ok(solver.place(0, 0, x)?.1) };
        let is_at = |c: &Arc, s: &Given| {
            s.kind == Kind::Diameter && own(side, s).is_some_and(|a| a.id == c.id)
        };
        for hole in &self.holes {
            let equal = |s: &Given| {
                let same = |c: &&Arc| near(c.radius, hole.radius, EQUAL);
                let many = self.holes.iter().filter(same).count();
                (self.holes.iter().filter(same).any(|c| is_at(c, s)), many)
            };
            let mut its = all.iter().filter(|s| is_at(hole, s));
            let given = match (its.next(), its.next()) {
                (Some(one), None) => one,
                (Some(one), Some(two)) => {
                    let about = format!("{} and {}", one.name(), two.name());
                    return Err(stop("two sizes for one round", &about));
                }
                _ => match all.iter().find(|s| equal(s).0) {
                    Some(s) if s.count as usize == equal(s).1 => s,
                    Some(s) => return Err(stop(ONE_OF_MORE, &s.name())),
                    None => return Err(unsized_round(self.side, side, hole)),
                },
            };
            let plain = given.other.is_none() && !given.wider && given.centered.is_none();
            let counts = given.count == 1 || given.count as usize == equal(given).1;
            if !plain || !counts {
                return Err(stop(NOT_PLAIN, &given.name()));
            }
            out.holes
                .push((*hole, given.clone(), place(hole.centre[0])?));
        }
        if let Some(slot) = self.slot {
            out.slot = Some((
                slot,
                self.width(&all, &slot)?,
                [place(slot.floor)?, place(slot.end)?],
            ));
        }
        let ends_here = |x: f64| {
            let hole = self.holes.iter().any(|c| near(c.centre[0], x, MARK));
            hole || self.slot.is_some_and(|s| near(s.floor, x, MARK))
        };
        let is_ours = |s: &mut Given| match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) if way_of(p, q) == 0 => ends_here(p[0]) || ends_here(q[0]),
            (Kind::Length, _) => self.slot.is_some_and(|slot| self.is_width(s, &slot)),
            _ => self.holes.iter().any(|c| is_at(c, s)),
        };
        out.used = sizes.extract_if(.., is_ours).collect();
        Ok(out)
    }

    fn is_width(&self, s: &Given, slot: &Slot) -> bool {
        let side = &self.drawn[self.side];
        let y = (side.y0 + side.y1) / 2.0;
        let &[p, q] = s.points.as_slice() else {
            return false;
        };
        let far = [p[1] - y, q[1] - y];
        s.kind == Kind::Length
            && way_of(p, q) == 1
            && far.iter().all(|r| near(r.abs(), slot.half, MARK))
            && far[0] * far[1] < 0.0
    }

    /// How wide the slot is. Without a view of the end the size has to be there: a bore can look like it.
    fn width(&self, sizes: &[Given], slot: &Slot) -> Res<Num> {
        if let Some(s) = sizes.iter().find(|s| self.is_width(s, slot)) {
            return Ok(s.num());
        }
        let side = &self.drawn[self.side];
        let y = (side.y0 + side.y1) / 2.0;
        let open = Open::Place {
            view: self.side,
            k: 1,
            at: y + slot.half,
            from: Some(y - slot.half),
        };
        Err(Stop {
            open: (self.drawn.len() > 1).then(|| Box::new(open)),
            ..stop(NO_SIZE, "how wide the slot is")
        })
    }
}
