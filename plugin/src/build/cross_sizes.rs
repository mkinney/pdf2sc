//! The sizes of the holes across a turned part (#378): how wide each is, and where it is along the axis. They are taken out of the
//! sizes, so that the part is turned without them. And the drill of a thread, from its note.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::bent::unsized_round;
use super::cross_holes::{CrossHoles, level};
use super::look_thread::{EITHER, shown_as, with_size};
use super::num::Num;
use super::page::{Arc, Line, TOUCH, View, circle, dist, near, way_of};
use super::places::Solver;
use super::round_sizes::ONE_OF_MORE;
use super::thread_depth::deep_told;
use super::thread_note::Note;
use super::threads::{Thread, drill_told};
use super::unplaced::{EQUAL, marks, own, tapped};
use super::{Given, Res, stop};
use crate::file::Kind;

pub const NOT_PLAIN: &str = "a hole across a turned part that is not a plain one";
/// Points: a size is marked so near to the middle of its hole.
const MARK: f64 = 0.4;
/// Points: the leader of a note ends so near to its round.
const LED: f64 = 1.0;

/// The holes with their sizes.
pub struct Sized {
    /// Each hole with its size, and its place along the axis.
    pub holes: Vec<(Arc, Given, Num)>,
    /// The sizes that are about the holes alone.
    pub used: Vec<Given>,
}

fn is_at(side: &View, c: &Arc, s: &Given) -> bool {
    s.kind == Kind::Diameter && own(side, s).is_some_and(|a| a.id == c.id)
}

/// Whether a diameter is one of the outside of the part: the view from the side has an edge so far from the axis, and nothing hidden
/// there. No thread of a hole is about it.
fn is_outside(side: &View, s: &Given) -> bool {
    let axis = (side.y0 + side.y1) / 2.0;
    circle(&s.points).is_some_and(|(_, r)| {
        let at = |l: &Line| level(l) && near((l.0[1] - axis).abs(), r, TOUCH);
        side.lines.iter().any(at) && !side.dashed.iter().any(at)
    })
}

impl CrossHoles {
    /// The drilled holes of threads: a note that fits the equal holes without a size. It is a note no longer then. `scale`: how many
    /// mm of the part a point of the page is.
    pub fn taps(
        &self,
        notes: &mut Vec<Note>,
        scale: Option<f64>,
        sizes: &mut Vec<Given>,
        told: &mut Vec<String>,
    ) -> Res<()> {
        let (side, Some(scale)) = (&self.drawn[self.side], scale) else {
            return Ok(());
        };
        let mut rest = Vec::new();
        for note in notes.drain(..) {
            let Thread::Hole(tap) = &note.thread else {
                rest.push(note);
                continue;
            };
            let [low, high] = shown_as(tap).map(|r| r / scale);
            let free = |c: &&Arc| {
                let has = sizes.iter().any(|s| is_at(side, c, s));
                low - 0.1 < c.radius && c.radius < high + 0.1 && !has
            };
            let its: Vec<&Arc> = self.holes.iter().filter(free).collect();
            let led = |c: &&&Arc| {
                let mut all = note.points.iter();
                all.any(|p| dist(*p, c.centre) < c.radius + LED)
            };
            let hole = match its.as_slice() {
                [] => None,
                all if note.count as usize == all.len() => all.first(),
                all => all.iter().find(led).filter(|_| note.count == 1),
            };
            let Some(hole) = hole else {
                rest.push(note);
                continue;
            };
            // A bore or another hole that has its size can be the one of this note, as in unplaced.rs.
            let can: Vec<Given> = sizes
                .iter()
                .filter(|s| !is_outside(side, s))
                .cloned()
                .collect();
            if let Some(s) = with_size(&can, &note, tap) {
                let about = format!("{{{}}}, {}", note.size, s.name());
                return Err(stop(EITHER, &about));
            }
            if !note.confirmed {
                let name = format!("{{{}}}", note.size);
                return Err(stop("a size that nobody has confirmed", &name));
            }
            let mut given = tapped(&note, tap);
            given.points = marks(hole.centre, hole.radius);
            told.extend(drill_told(tap, &given));
            told.extend(deep_told(&note, &given));
            sizes.push(given);
        }
        *notes = rest;
        Ok(())
    }

    /// Takes the sizes of the holes out of all sizes.
    pub fn sized(&self, sizes: &mut Vec<Given>) -> Res<Sized> {
        let side = &self.drawn[self.side];
        let all = sizes.clone();
        let mut solver = Solver::new(std::slice::from_ref(side), &all)?;
        solver.solve()?;
        let mut holes = Vec::new();
        for hole in &self.holes {
            let equal = |c: &&Arc| near(c.radius, hole.radius, EQUAL);
            let many = self.holes.iter().filter(equal).count();
            let mut its = all.iter().filter(|s| is_at(side, hole, s));
            let given = match (its.next(), its.next()) {
                (Some(one), None) => one,
                (Some(one), Some(two)) => {
                    let about = format!("{} and {}", one.name(), two.name());
                    return Err(stop("two sizes for one round", &about));
                }
                _ => {
                    let at_equal =
                        |s: &&Given| self.holes.iter().filter(equal).any(|c| is_at(side, c, s));
                    match all.iter().find(at_equal) {
                        Some(s) if s.count as usize == many => s,
                        Some(s) => return Err(stop(ONE_OF_MORE, &s.name())),
                        None => return Err(unsized_round(self.side, side, hole)),
                    }
                }
            };
            let plain = given.other.is_none() && !given.wider && given.centered.is_none();
            if !plain || given.count != 1 && given.count as usize != many {
                return Err(stop(NOT_PLAIN, &given.name()));
            }
            let along = solver.place(0, 0, hole.centre[0])?.1;
            holes.push((*hole, given.clone(), along));
        }
        let is_ours = |s: &mut Given| match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) if way_of(p, q) == 0 => {
                let ends = |c: &Arc| [p, q].iter().any(|e| near(c.centre[0], e[0], MARK));
                self.holes.iter().any(ends)
            }
            (Kind::Length, _) => false,
            _ => self.holes.iter().any(|c| is_at(side, c, s)),
        };
        let used = sizes.extract_if(.., is_ours).collect();
        Ok(Sized { holes, used })
    }
}
