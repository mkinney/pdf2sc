//! A slot with round ends (#301): two equal half circles that open towards each other, and the two straight sides between them. It is
//! as wide as each of its ends, so its width says their radius, or the radius of one end says all the rest of it. A length can go to
//! the outermost point of an end, where no line stands. A slot that is open at one side has one such end, and its width says that
//! radius too, but only with a mark (#420).
//! Provenance: original code; plane geometry.

use super::Given;
use super::from_lines::on_round;
use super::lack::{Lack, Lines};
use super::num::Num;
use super::page::{Arc, P, View, near};
use super::places::{Round, Solver};
use super::unplaced::EQUAL;
use super::windows::covered;
use crate::file::Kind;
use std::f64::consts::PI;

/// Radians: how far a half circle may be from half a turn.
const HALF: f64 = 0.02;
/// Points: two places that are one, and the place of a size.
const SAME: f64 = 0.3;
const SPOT: f64 = 0.4;

pub struct Slot {
    /// Its two ends, from the left to the right or from above to below.
    pub ends: [Arc; 2],
    /// The paper's way across it: 1 for a slot that lies level.
    pub k: usize,
}

impl Slot {
    fn has(&self, id: usize) -> bool {
        self.ends.iter().any(|e| e.id == id)
    }

    /// Whether these two arcs are its two ends.
    pub fn joins(&self, a: usize, b: usize) -> bool {
        a != b && self.has(a) && self.has(b)
    }

    /// Where its straight sides are along the paper's k.
    fn sides(&self) -> [f64; 2] {
        let (at, r) = (self.ends[0].centre[self.k], self.ends[0].radius);
        [at - r, at + r]
    }

    /// Where it begins and ends along the other way.
    fn tips(&self) -> [f64; 2] {
        let [a, b] = &self.ends;
        let j = 1 - self.k;
        [a.centre[j] - a.radius, b.centre[j] + b.radius]
    }
}

fn slot(v: &View, a: &Arc, b: &Arc) -> Option<Slot> {
    let level = |k: &usize| near(a.centre[*k], b.centre[*k], SAME);
    let k = (0..2).find(level).filter(|k| !level(&(1 - k)))?;
    let j = 1 - k;
    let ends = if a.centre[j] < b.centre[j] {
        [*a, *b]
    } else {
        [*b, *a]
    };
    let slot = Slot { ends, k };
    // Each end turns away from the other one.
    let mut tips = slot.ends.iter().zip(slot.tips());
    let turned = tips.all(|(c, tip)| near(c.at(c.sweep / 2.0)[j], tip, SAME));
    let [from, to] = slot.ends.map(|e| e.centre[j]);
    let sides = slot.sides();
    let mut sides = sides.iter().map(|s| covered(&v.lines, k, *s, from, to));
    (turned && near(a.radius, b.radius, EQUAL) && sides.all(|s| s)).then_some(slot)
}

/// The slots of a view, and the parts of it that look like one, such as the outline of a link.
pub fn slots(v: &View) -> Vec<Slot> {
    let half: Vec<&Arc> = v.arcs.iter().filter(|a| near(a.sweep, PI, HALF)).collect();
    let pairs = half.iter().enumerate();
    let pairs = pairs.flat_map(|(i, a)| half[i + 1..].iter().map(move |b| (a, b)));
    pairs.filter_map(|(a, b)| slot(v, a, b)).collect()
}

/// Whether a slot of this view begins or ends at this place along the paper's k.
pub fn ends_at(v: &View, k: usize, value: f64) -> bool {
    let along = slots(v).into_iter().filter(|s| s.k != k);
    along.flat_map(|s| s.tips()).any(|t| near(t, value, SPOT))
}

/// The paper's way across a round end and where its two sides are: a half circle into which two straight sides run that lead away
/// from it, as in a slot that is open on its other side.
fn round_end(v: &View, arc: &Arc) -> Option<(usize, [f64; 2])> {
    let (c, tip) = (arc.centre, arc.at(arc.sweep / 2.0));
    let k = (0..2).find(|k| near(tip[*k], c[*k], SAME))?;
    let j = 1 - k;
    let away = (c[j] - tip[j]).signum();
    let side = |s: f64| {
        let begins = |p: &P, q: &P| {
            let on = near(p[k], s, SAME) && near(q[k], s, SAME);
            on && near(p[j], c[j], SAME) && (q[j] - p[j]) * away > SAME
        };
        v.lines.iter().any(|(a, b)| begins(a, b) || begins(b, a))
    };
    let sides = [c[k] - arc.radius, c[k] + arc.radius];
    (near(arc.sweep, PI, HALF) && sides.into_iter().all(side)).then_some((k, sides))
}

/// The size that the drawing gives across a round end, in mm. One that could not be used with the others, `aside`, says nothing here.
fn width_of_end(v: &View, arc: &Arc, sizes: &[&Given], aside: &[&Given]) -> Option<f64> {
    let (k, [a, b]) = round_end(v, arc)?;
    let is = |s: &&&Given| match s.points[..] {
        [p, q] => {
            let ends = |p: P, q: P| near(p[k], a, SPOT) && near(q[k], b, SPOT);
            let level = near(p[1 - k], q[1 - k], SAME) && (ends(p, q) || ends(q, p));
            level && s.kind == Kind::Length && !s.measured
        }
        _ => false,
    };
    let used = sizes
        .iter()
        .filter(|s| aside.iter().all(|a| a.size != s.size));
    used.copied().find(|s| is(&s)).map(|s| s.value)
}

/// The radius of a round end whose sides have a size between them: half of it (#420). Nothing is measured for it, so neither the scale
/// nor a text about it speaks against it.
pub fn half(v: &View, arc: &Arc, sizes: &[&Given], aside: &[&Given]) -> Option<Lack> {
    let width = width_of_end(v, arc, sizes, aside)?;
    let lines = Lines {
        width: Some(width),
        ..on_round(v, arc, [width / 2.0, 0.0])
    };
    Some(Lack::Round(Kind::Radius, lines))
}

/// Whether a text only says that the end of a slot is a half circle, which its lines show.
pub fn is_full_round(text: &str) -> bool {
    let words = text.to_uppercase().replace(['.', '(', ')'], " ");
    let mut words: Vec<&str> = words.split_whitespace().collect();
    if words.first().is_some_and(|w| ["2X", "4X"].contains(w)) {
        words.remove(0);
    }
    matches!(words[..], ["FULL", "R" | "RAD" | "RADIUS"])
}

impl Solver<'_> {
    /// The two ends of a length: the axis that it runs along, and where on it.
    fn runs_from(&self, s: &Given) -> Option<(usize, [f64; 2])> {
        let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
            return None;
        };
        let level = |k: &usize| near(p[1 - k], q[1 - k], SAME);
        let k = (0..2).find(level)?;
        let view = self.view_of(p, q, k)?;
        let (axis, a) = self.on(view, k, p[k]);
        Some((axis, [a, self.on(view, k, q[k]).1]))
    }

    /// The number of the size that says how wide a slot is, in whichever view.
    fn width(&self, view: usize, slot: &Slot) -> Option<usize> {
        let [(axis, a), (_, b)] = slot.sides().map(|s| self.on(view, slot.k, s));
        let is = |s: &Given| {
            self.runs_from(s).is_some_and(|(its, [p, q])| {
                let ends = |p: f64, q: f64| near(p, a, SPOT) && near(q, b, SPOT);
                its == axis && (ends(p, q) || ends(q, p))
            })
        };
        self.sizes.iter().position(is)
    }

    /// The rounds of the slots whose ends have no size of their own and whose width has one, taken out of `open`. A width that
    /// counts for so many is also that of the other equal slots.
    pub fn round_ends(&self, view: usize, v: &View, open: &mut Vec<Arc>) -> Vec<Round> {
        let all = slots(v);
        let is_open = |s: &&Slot| s.ends.iter().all(|e| open.iter().any(|o| o.id == e.id));
        let mut out = Vec::new();
        for slot in all.iter().filter(is_open) {
            let like =
                |s: &&Slot| s.k == slot.k && near(s.ends[0].radius, slot.ends[0].radius, EQUAL);
            let equal: Vec<&Slot> = all.iter().filter(like).collect();
            let counts = |i: &usize| self.sizes[*i].count as usize == equal.len();
            let mut others = equal.iter().filter_map(|s| self.width(view, s));
            let own = self.width(view, slot).or_else(|| others.find(counts));
            let Some(given) = own else { continue };
            out.extend(slot.ends.map(|arc| Round {
                arc,
                radius: self.sizes[given].num().times(0.5),
                given,
            }));
        }
        open.retain(|o| !out.iter().any(|r: &Round| r.arc.id == o.id));
        out
    }

    /// A size that goes to where a slot begins or ends: from there it is one radius to the middle of its round.
    pub fn slot_tips(&mut self, view: usize) {
        for slot in slots(&self.views[view]) {
            for (end, tip) in slot.ends.iter().zip(slot.tips()) {
                let j = 1 - slot.k;
                let (axis, tip) = self.on(view, j, tip);
                let (_, middle) = self.on(view, j, end.centre[j]);
                let is = |s: &Given| {
                    let its = self.runs_from(s).filter(|(its, _)| *its == axis);
                    its.is_some_and(|(_, ends)| ends.iter().any(|e| near(*e, tip, SPOT)))
                };
                let round = |(n, r): &&(usize, Round)| *n == view && r.arc.id == end.id;
                let radius: Option<Num> = self.radii.iter().find(round).map(|r| r.1.radius.clone());
                if let Some(radius) = radius.filter(|_| self.sizes.iter().any(is)) {
                    self.step(axis, tip, middle, radius.times((middle - tip).signum()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_end_has_two_sides_that_lead_away_from_it() {
        // It opens to the right: 10 across, its middle at [20, 30].
        let arc = Arc {
            centre: [20.0, 30.0],
            radius: 5.0,
            from: PI / 2.0,
            sweep: PI,
            id: 0,
            other: None,
        };
        let size = |measured: bool, at: [f64; 2]| Given {
            value: 7.0,
            points: at.map(|y| [60.0, y]).to_vec(),
            measured,
            ..Given::new(0, Kind::Length)
        };
        let sides = vec![
            ([20.0, 25.0], [50.0, 25.0]),
            ([50.0, 35.0], [20.0, 35.0]),
            ([0.0, 0.0], [0.0, 60.0]),
        ];
        let width = |lines: &[super::super::page::Line], arc: Arc, size: &Given| {
            width_of_end(&View::new(lines.to_vec(), &[arc]), &arc, &[size], &[])
        };
        let (given, across) = (size(false, [35.0, 25.0]), [25.0, 35.0]);
        assert_eq!(width(&sides, arc, &given), Some(7.0));
        assert_eq!(width(&sides, arc, &size(false, across)), Some(7.0));
        // Only measured itself, or from another place.
        assert_eq!(width(&sides, arc, &size(true, across)), None);
        assert_eq!(width(&sides, arc, &size(false, [25.0, 36.0])), None);
        // One side alone, sides on the other side of the round, and less than a half circle.
        assert_eq!(width(&sides[1..], arc, &given), None);
        let other_way = Arc {
            from: -PI / 2.0,
            ..arc
        };
        assert_eq!(width(&sides, other_way, &given), None);
        let short = Arc {
            from: PI / 2.0 + 0.2,
            sweep: PI - 0.4,
            ..arc
        };
        assert_eq!(width(&sides, short, &given), None);
        // One for reference that could not be used with the others.
        let v = View::new(sides, &[arc]);
        assert_eq!(width_of_end(&v, &arc, &[&given], &[&given]), None);
    }

    #[test]
    fn full_r_says_nothing_but_that_the_end_is_round() {
        for text in ["FULL R", "2X FULL R", "Full Rad.", "(FULL RADIUS)"] {
            assert!(is_full_round(text), "{text}");
        }
        for text in ["R", "FULL", "FULL R 7", "3X FULL R BOTH SIDES"] {
            assert!(!is_full_round(text), "{text}");
        }
    }
}
