//! Which diameter a place of the side view of a turned part has. Two that are drawn equally large are told apart by where their
//! extension lines end (#107); when these do not say it, it is a question. And the thread of a bore, from its note.
//! Provenance: original code; plane geometry.

use super::axis_holes::is_at_a_hole;
use super::given::Note;
use super::lack::Open;
use super::look_thread::shown_as;
use super::num::Num;
use super::page::{Arc, Group, Line, P, TOUCH, View, circle, dist, near};
use super::round_sizes::ONLY_DASHED;
use super::thread_depth::deep_told;
use super::threads::{Thread, drill_told};
use super::unplaced::{marks, tapped};
use super::unseen::beside_an_end;
use super::{Given, Res, measured, stop};
use crate::file::Kind;
use std::cell::RefCell;
use std::f64::consts::TAU;

pub const TOO_CLOSE: &str = "two diameters too close to tell apart";

/// Points: an extension line begins so far beside the part, and goes on so far behind its dimension line.
const GAP: f64 = 7.0;
const BEHIND: f64 = 14.0;
/// Points: drawn radii that differ by less may be one.
const EQUAL: f64 = 0.12;

/// A diameter by its half width on the page.
pub struct Known<'a> {
    pub on_page: f64,
    pub given: &'a Given,
    /// Where its extension lines end at the part.
    ends: Vec<f64>,
}

pub struct Diameters<'a> {
    pub all: Vec<Known<'a>>,
    /// The number of the view from the side, and its middle.
    side: (usize, P),
    /// How far below its middle the lines there begin and end.
    below: Vec<f64>,
    /// The edges of the side view that go by one of them: which one, half of how wide they are drawn, and whether they run
    /// along the part.
    shown: RefCell<Vec<(usize, f64, bool)>>,
}

/// Where the extension lines of a diameter end: thin lines at both heights of its mark, away from its dimension line.
fn ends(groups: &[Group], view: &View, [x, y]: [f64; 2], r: f64) -> Vec<f64> {
    let level = |at: f64| {
        let lines = groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
        lines.filter(move |(a, b)| near(a[1], at, TOUCH) && near(b[1], at, TOUCH))
    };
    let far = |at: f64| -> Vec<f64> {
        let its = level(at).filter(|l| !view.lines.contains(l)).map(|(a, b)| {
            let (low, high) = (a[0].min(b[0]), a[0].max(b[0]));
            let here = low - BEHIND < x && x < high + BEHIND;
            (here, if x - low > high - x { low } else { high })
        });
        its.filter(|(here, e)| *here && (e - x).abs() > BEHIND)
            .map(|(_, e)| e)
            .collect()
    };
    let (up, down) = (far(y - r), far(y + r));
    let both = |e: &f64| down.iter().any(|d| near(*d, *e, 2.0 * GAP));
    up.into_iter().filter(both).collect()
}

/// The diameters of a turned part as lengths from edge to edge in the view from its side, wherever their dimension lines stand.
/// That view has no circle that proves its scale up and down, so these sizes have to.
pub fn from_edge_to_edge(views: &[View], at: usize, sizes: &[&Given]) -> Vec<Given> {
    let side = &views[at];
    let [x, y] = [(side.x0 + side.x1) / 2.0, (side.y0 + side.y1) / 2.0];
    let across = |s: &&Given| {
        let is_edge = s.kind == Kind::Diameter && s.bolt.is_none();
        let (c, r) = circle(&s.points).filter(|_| is_edge)?;
        let its = near(c[1], y, 1.0) || beside_an_end(views, at, c, r);
        (its && !is_at_a_hole(views, s)).then(|| Given {
            kind: Kind::Length,
            points: vec![[x, y - r], [x, y + r]],
            ..(*s).clone()
        })
    };
    sizes.iter().filter_map(across).collect()
}

impl<'a> Diameters<'a> {
    /// `at`: which of the views is the one from the side.
    pub fn new(groups: &[Group], views: &[View], at: usize, sizes: &'a [Given]) -> Res<Self> {
        let (side, alone) = (&views[at], views.len() == 1);
        let middle = (side.y0 + side.y1) / 2.0;
        // A plate with a hole from behind has no round edge either, and it is no turned part.
        let dashed = |s: &&Given| {
            let round = circle(&s.points).filter(|_| alone && s.kind == Kind::Diameter);
            round.is_some_and(|(c, r)| {
                let at = |a: &Arc| dist(a.centre, c) < TOUCH && near(a.radius, r, TOUCH);
                side.dashed_arcs.iter().any(|a| a.whole() && at(a))
            })
        };
        if let Some(s) = sizes.iter().find(dashed) {
            return Err(stop(ONLY_DASHED, &s.name()));
        }
        let mut all: Vec<Known> = Vec::new();
        for given in sizes.iter().filter(|s| s.kind == Kind::Diameter) {
            let its =
                |(c, r): &(P, f64)| near(c[1], middle, 1.0) || beside_an_end(views, at, *c, *r);
            let Some((c, on_page)) = circle(&given.points).filter(its) else {
                let rule = "a diameter off the middle of a turned part";
                return Err(stop(rule, &given.name()));
            };
            all.push(Known {
                on_page,
                given,
                ends: ends(groups, side, c, on_page),
            });
        }
        all.sort_by(|a, b| {
            let by = a.on_page.total_cmp(&b.on_page);
            by.then(a.given.value.total_cmp(&b.given.value))
        });
        if all.is_empty() {
            return Err(if alone {
                stop("no diameters, so it is no turned part", "")
            } else {
                stop("a diameter without a size", "")
            });
        }
        // Larger on the page and smaller by its number: one of the two is wrong.
        let wrong = |p: &&[Known]| {
            p[0].given.value > p[1].given.value + 1e-6 && p[1].on_page - p[0].on_page >= TOUCH
        };
        if let Some(p) = all.windows(2).find(wrong) {
            return Err(too_close(&p[0], &p[1]));
        }
        let shown = RefCell::default();
        let lines = side.lines.iter().chain(&side.dashed);
        let below = lines.flat_map(|(a, b)| [a[1] - middle, b[1] - middle]);
        Ok(Diameters {
            all,
            side: (at, [(side.x0 + side.x1) / 2.0, middle]),
            below: below.collect(),
            shown,
        })
    }

    /// The true radius of a side of the profile. `at`: its places along the axis. `level`: it is as wide from end to end.
    pub fn radius(&self, on_page: f64, at: &[f64], level: bool) -> Res<Num> {
        let off = |k: &Known| (k.on_page - on_page).abs();
        let mut close: Vec<usize> = (0..self.all.len())
            .filter(|i| off(&self.all[*i]) < TOUCH)
            .collect();
        close.sort_by(|a, b| off(&self.all[*a]).total_cmp(&off(&self.all[*b])));
        let Some(&best) = close.first() else {
            let about = format!("{} wide in the side view", measured(2.0 * on_page));
            let mut why = stop("a diameter without a size", &about);
            why.open = Some(Box::new(self.bare(on_page)));
            return Err(why);
        };
        let value = |i: usize| self.all[i].given.value;
        let other = |i: &usize, than: usize| (value(*i) - value(than)).abs() > 1e-6;
        let mut found = best;
        if let Some(&second) = close.iter().find(|i| other(i, best)) {
            let here = |i: &&usize| {
                let ends = &self.all[**i].ends;
                ends.iter().any(|e| at.iter().any(|x| near(*e, *x, GAP)))
            };
            let mut mine = close.iter().filter(here);
            match mine.next() {
                Some(&one) if mine.all(|i| !other(i, one)) => found = one,
                None if self.in_order(best, second) => {}
                _ => return Err(too_close(&self.all[best], &self.all[second])),
            }
        }
        self.shown.borrow_mut().push((found, on_page, level));
        Ok(self.all[found].given.num().times(0.5))
    }

    /// The round that has no size, for when its diameter may be measured from the side (lack.rs). It is marked in the middle of
    /// the view, away from the frame of the sheet, and it is as wide as from the edge above the middle to the one below.
    fn bare(&self, above: f64) -> Open {
        let off = |b: &&f64| (**b - above).abs();
        let same = self.below.iter().filter(|b| off(b) < TOUCH);
        let below = same.min_by(|a, b| off(a).total_cmp(&off(b)));
        let radius = (above + below.unwrap_or(&above)) / 2.0;
        let arc = Arc {
            centre: self.side.1,
            radius,
            from: 0.0,
            sweep: TAU,
            id: 0,
            other: None,
        };
        Open::Bare {
            view: self.side.0,
            arc,
        }
    }

    /// Whether the larger one of two is also drawn larger, and by more than the places of a file are rounded.
    fn in_order(&self, a: usize, b: usize) -> bool {
        let by = self.all[a].on_page - self.all[b].on_page;
        by.abs() > EQUAL && (by > 0.0) == (self.all[a].given.value > self.all[b].given.value)
    }

    /// Half of how wide each edge of the side view is drawn, with the size that it goes by, and whether it runs along the part.
    pub fn drawn(&self) -> Vec<(usize, f64, bool)> {
        let shown = self.shown.borrow();
        let size = |(i, r, level): &(usize, f64, bool)| (self.all[*i].given.size, *r, *level);
        shown.iter().map(size).collect()
    }

    /// The diameters that the side view does not show. Two sizes of one diameter show each other.
    pub fn not_shown(&self) -> Vec<&Known<'a>> {
        let shown = self.shown.borrow();
        let seen = |k: &&Known| {
            let mut all = shown.iter().map(|s| self.all[s.0].given.value);
            all.any(|value| value == k.given.value)
        };
        self.all.iter().filter(|k| !seen(k)).collect()
    }

    /// Every diameter has to be shown by the side view, but for the bore that only the ends show.
    pub fn all_shown(&self, but: Option<&Given>) -> Res<()> {
        let is = |k: &&Known| but.is_some_and(|b| b.value == k.given.value);
        match self.not_shown().into_iter().find(|k| !is(k)) {
            None => Ok(()),
            Some(k) => Err(stop(
                "a diameter that the side view does not show",
                &k.given.name(),
            )),
        }
    }

    /// Whether each of these dashed lines runs along the part, or across it from one such line to the other side, as wide as a diameter
    /// that the drawing gives: the sign says that they are the walls of a bore (#378).
    pub fn are_walls(&self, dashed: &[Line]) -> bool {
        let y = self.side.1[1];
        let at_one = |p: P| {
            let mut given = self.all.iter().filter(|k| !k.given.measured);
            given.any(|k| near((p[1] - y).abs(), k.on_page, TOUCH))
        };
        let is_wall = |(a, b): &Line| {
            let straight = near(a[0], b[0], 0.05) || near(a[1], b[1], 0.05);
            straight && at_one(*a) && at_one(*b)
        };
        dashed.iter().all(is_wall)
    }

    /// The outside of a thread is drawn beside its drilled wall: that is no wall of the part.
    pub fn is_outside(&self, on_page: f64, others: &[f64]) -> bool {
        self.all.iter().any(|k| {
            k.given.tap.as_ref().is_some_and(|t| {
                let outside = k.on_page * t.major / k.given.value;
                near(on_page, outside, TOUCH)
                    && !near(on_page, k.on_page, TOUCH)
                    && others.iter().any(|o| near(*o, k.on_page, TOUCH))
            })
        })
    }
}

fn too_close(a: &Known, b: &Known) -> super::Stop {
    let mut both = [a.given, b.given];
    both.sort_by_key(|s| s.size);
    stop(TOO_CLOSE, &both.map(Given::name).join(" and "))
}

/// The drilled holes of threads along the axis of a turned part: an end view shows each as a circle that no size has. A note
/// that fits none, or whose hole has its size, stays a note. Adds them to the sizes, and what was assumed to `told`.
pub fn threads_inside(
    notes: &[Note],
    views: &[View],
    side: usize,
    scale: Option<f64>,
    sizes: &mut Vec<Given>,
    told: &mut Vec<String>,
) -> Res<()> {
    let Some(scale) = scale else {
        return Ok(());
    };
    for note in notes {
        let Thread::Hole(tap) = &note.thread else {
            continue;
        };
        let [low, high] = shown_as(tap).map(|r| r / scale);
        let within = |r: f64| low - 0.1 < r && r < high + 0.1;
        let has_size = sizes
            .iter()
            .any(|s| circle(&s.points).is_some_and(|(_, r)| within(r)));
        let mut found: Vec<([f64; 2], f64)> = Vec::new();
        for (_, v) in views.iter().enumerate().filter(|(i, _)| *i != side) {
            let its = v.arcs.iter().filter(|c| c.whole() && within(c.radius));
            // Of the drill and the outside the smaller one is the wall.
            let its = its.min_by(|a, b| a.radius.total_cmp(&b.radius));
            found.extend(its.map(|c| (c.centre, c.radius)));
        }
        let Some(&(middle, radius)) = found.first() else {
            continue;
        };
        if has_size || note.count != 1 {
            continue;
        }
        if !note.confirmed {
            let name = format!("{{{}}}", note.size);
            return Err(stop("a size that nobody has confirmed", &name));
        }
        // Both ends may show it, and then it is one hole only when they show it alike.
        let same = |f: &([f64; 2], f64)| near(f.1, radius, 0.3) || dist(f.0, middle) < 1.0;
        if !found.iter().all(same) {
            continue;
        }
        let mut hole = tapped(note, tap);
        hole.points = marks(middle, radius);
        told.extend(drill_told(tap, &hole));
        told.extend(deep_told(note, &hole));
        sizes.push(hole);
    }
    Ok(())
}
