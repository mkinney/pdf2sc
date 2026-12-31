//! Cuts the holes and the slot that go across the axis of a turned part (#378), each along its own axis, after the part is turned. The
//! view with the circle gives the place along the axis. THRU goes through both walls; a depth begins at the outside of the round body;
//! without a word the walls in another view say it, with a mark.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::corners::Side;
use super::cross_cuts::{CrossCuts, Slot, level};
use super::cross_sizes::{NOT_PLAIN, Sized};
use super::diameters::Diameters;
use super::given::Note;
use super::look_thread::shown_as;
use super::num::Num;
use super::page::{Arc, Group, Line, Role, TOUCH, View, dist, near};
use super::sides::{runs, toward};
use super::steps::{Cut, How, Script};
use super::thread_depth::deep_told;
use super::threads::{Thread, drill_told};
use super::unplaced::{marks, own, tapped};
use super::unseen::taken;
use super::walls::NO_DEPTH_AT_ALL;
use super::{Draft, Given, Res, stop};

impl CrossCuts {
    /// The drilled holes of threads: a note that fits one group of equal holes without a size. It is a note no longer then.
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
                let has = sizes
                    .iter()
                    .any(|s| own(side, s).is_some_and(|a| a.id == c.id));
                low - 0.1 < c.radius && c.radius < high + 0.1 && !has
            };
            let its: Vec<&Arc> = self.holes.iter().filter(free).collect();
            let near_one = |c: &&&Arc| {
                note.points
                    .iter()
                    .any(|p| dist(*p, c.centre) < c.radius + 1.0)
            };
            let hole = match its.as_slice() {
                [] => None,
                all if note.count as usize == all.len() => all.first(),
                all => all.iter().find(near_one).filter(|_| note.count == 1),
            };
            let Some(hole) = hole else {
                rest.push(note);
                continue;
            };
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

    /// Cuts them out of the turned part. `views`: without the cuts. `sizes`: without those of the cuts.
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
        let side = &views[self.side];
        for (n, (arc, given, along)) in (1..).zip(&sized.holes) {
            let body = Body::new(side, arc).ok_or_else(|| stop(NOT_PLAIN, &given.name()))?;
            let outer = known.radius(body.outer, &[arc.centre[0]], true)?;
            let (cut, how) = self.reach(arc, given, &body, &outer, draft)?;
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
        if let Some((slot, wide, [floor, end])) = &sized.slot {
            let half = wide.times(0.5);
            let outer = known.radius((side.y1 - side.y0) / 2.0, &[slot.end], true)?;
            let corner = |x: &Num, sign: f64| [x.clone(), half.times(sign)];
            let corners = [
                corner(floor, -1.0),
                corner(end, -1.0),
                corner(end, 1.0),
                corner(floor, 1.0),
            ];
            let line = |i: usize| Side::Line(corners[i].clone(), corners[(i + 1) % 4].clone());
            let sides: Vec<Side> = (0..4).map(line).collect();
            script.extrude(
                Role::Front,
                &sides,
                &through(&outer),
                How::Cut,
                "slot along the axis",
            );
            if let Some(size) = wide.only() {
                draft.roles.insert(size, "slot_width".into());
            }
            self.slot_goes_through(slot, wide, draft)?;
            draft.will.push(format!(
                "a slot {} wide along the axis, open at its end and through from side to side",
                wide.text()
            ));
        }
        draft.steps.extend(script.steps);
        draft.tolerated.extend(script.tolerated);
        Ok(())
    }

    /// The view of an end shows its two walls from side to side. Without that view the open end alone says it, with a mark.
    fn slot_goes_through(&self, slot: &Slot, wide: &Num, draft: &mut Draft) -> Res<()> {
        if self.drawn.len() == 1 {
            draft.takes(false, format!(
                "the slot {} goes through from side to side: the view from the side has no line at its open end, and no other view shows it",
                wide.text()
            ));
            return Ok(());
        }
        let shown = |i: usize| {
            let v = &self.drawn[i];
            let (y, half) = ((v.y0 + v.y1) / 2.0, (v.x1 - v.x0) / 2.0);
            let far = (half * half - slot.half * slot.half).max(0.0).sqrt();
            [-1.0, 1.0].iter().all(|sign| {
                let is = |(n, l): &(usize, Line)| {
                    let long = (l.0[0] - l.1[0]).abs();
                    *n == i
                        && near(l.0[1], y + sign * slot.half, TOUCH)
                        && near(long, 2.0 * far, 2.0 * TOUCH)
                };
                self.walls.iter().any(is)
            })
        };
        let all = (0..self.drawn.len()).filter(|i| *i != self.side).all(shown);
        let why = || {
            stop(
                "a slot that the view of the end does not show",
                &wide.text(),
            )
        };
        all.then_some(()).ok_or_else(why)
    }

    /// How far a hole goes, and that in words.
    fn reach(
        &self,
        arc: &Arc,
        given: &Given,
        body: &Body,
        outer: &Num,
        draft: &mut Draft,
    ) -> Res<(Cut, String)> {
        let sign = toward(Role::Front).1;
        let top = outer.times(sign);
        let name = given.name();
        if given.through && given.depth.is_some() {
            return Err(stop("a hole that is THRU and has a depth", &name));
        }
        if let Some(depth) = &given.depth {
            let how = format!("{} deep from the outside", depth.num().text());
            let depth = depth.num();
            if depth.value >= 2.0 * outer.value {
                return Err(stop("a depth that no hole of the part has", &name));
            }
            let end = top.clone();
            return Ok((
                Cut::Blind {
                    top,
                    depth,
                    sign,
                    end,
                },
                how,
            ));
        }
        let all = (through(outer), "through both sides".to_string());
        if given.is_through() {
            return Ok(all);
        }
        match self.shown(arc, body) {
            Shown::Both(view) => {
                draft.takes(given.noted, format!(
                    "the hole {name} goes through: the drawing does not say it, and {view} shows its walls from side to side"
                ));
                Ok(all)
            }
            Shown::Near(view) => {
                draft.takes(false, format!(
                    "the hole {name} goes through one wall only: the drawing does not say it, and {view} shows its walls in that one"
                ));
                let (end, depth) = (top.clone(), outer.clone());
                Ok((
                    Cut::Blind {
                        top,
                        depth,
                        sign,
                        end,
                    },
                    "through one wall".into(),
                ))
            }
            Shown::Nothing if self.is_bare() => {
                draft.takes(given.noted, taken(given));
                Ok(all)
            }
            Shown::Nothing | Shown::Other => Err(stop(NO_DEPTH_AT_ALL, &name)),
        }
    }

    /// Whether the sheet has no hidden line at all.
    fn is_bare(&self) -> bool {
        self.drawn.iter().all(|v| v.dashed.is_empty())
    }

    /// What the other views show of the walls of a hole.
    fn shown(&self, arc: &Arc, body: &Body) -> Shown {
        let side = &self.drawn[self.side];
        let y = (side.y0 + side.y1) / 2.0;
        let chord = |r: f64| (r * r - arc.radius * arc.radius).max(0.0).sqrt();
        let (far, inner) = (chord(body.outer), chord(body.inner));
        for (i, v) in self
            .drawn
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != self.side)
        {
            // Along which way of the paper the hole goes there, and its sign away from the eye of the view from the side.
            let Some(k) = (0..2).find(|k| runs(v.role)[*k].0 == toward(Role::Front).0) else {
                continue;
            };
            let middle = [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0][k];
            let across = if k == 0 { y } else { arc.centre[0] };
            let spans = |sign: f64| -> Vec<[f64; 2]> {
                let its = self.walls.iter().filter(|(n, l)| {
                    let at = across + sign * arc.radius;
                    *n == i && near(l.0[1 - k], at, TOUCH) && near(l.1[1 - k], at, TOUCH)
                });
                let along = |p: [f64; 2]| (p[k] - middle) * runs(v.role)[k].1;
                its.map(|(_, l)| [along(l.0).min(along(l.1)), along(l.0).max(along(l.1))])
                    .collect()
            };
            let walls = [spans(-1.0), spans(1.0)];
            if walls.iter().all(Vec::is_empty) {
                continue;
            }
            // A straight line may stand for the mouth: then the walls end at the outline.
            let covers = |low: f64, high: f64| {
                let one = |s: &[f64; 2]| s[0] < low + TOUCH && s[1] > high - TOUCH;
                walls.iter().all(|w| w.iter().any(one))
            };
            let has = |low: f64, high: f64| {
                walls
                    .iter()
                    .flatten()
                    .any(|s| s[0] < high - TOUCH && s[1] > low + TOUCH)
            };
            let view = v.called();
            return match (covers(-far, -inner), covers(inner, far)) {
                (true, true) => Shown::Both(view),
                (true, false) if inner > TOUCH && !has(-inner, far) => Shown::Near(view),
                _ => Shown::Other,
            };
        }
        Shown::Nothing
    }
}

enum Shown {
    Both(&'static str),
    /// Only in the wall on the side of the eye that sees the circle.
    Near(&'static str),
    Other,
    Nothing,
}

fn through(outer: &Num) -> Cut {
    Cut::Through([outer.times(-1.0), outer.clone()])
}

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
        let mut widths = Vec::new();
        for lines in [&side.lines, &side.dashed] {
            let its: Vec<&Line> = lines.iter().filter(here).collect();
            if !its.iter().all(|l| whole(l)) {
                return None;
            }
            widths.push(its.iter().map(|l| (l.0[1] - y).abs()).fold(0.0, f64::max));
        }
        let (outer, inner) = (widths[0], widths[1]);
        let fits = arc.radius < 0.99 * outer && (inner == 0.0 || arc.radius < 0.99 * inner);
        (fits && inner < outer - TOUCH).then_some(Body { outer, inner })
    }
}
