//! How deep the drill of a tapped hole goes, and its point, when the views show it from the side (#371). A depth in the note is that of
//! the thread, unless the note says that it is the drill's. The drill's own depth comes from a size of the drawing, or else from the
//! lines, and then it is marked, as the angle of its point is.
//! Provenance: original code; plane geometry. The rule is docs/decisions/62-tap-drill.md.

use super::given::{Sizes, Turn};
use super::lack::{Lack, Lines, Open, with_lack};
use super::page::{Group, View, near};
use super::sides::roles;
use super::tap_lines::{Shown, holes_of, is_plain_through};
use super::tap_marks::without_marks;
use super::tap_words::{FLOOR_DRAWN, all_say_through, drawn_through, says_through};
use super::thread_note::{Note, UNCLEAR, at_rounds};
use super::threads::{Tap, Thread};
use super::turned::turned_roles;
use super::{Depth, Given, Res, Stop, stop};
use crate::file::{File, Kind};

pub const DEEPER: &str = "a drill that goes deeper than its thread, without a size";
pub const POINT: &str = "the point of a drill without its angle";

/// Points: a mark of a size at a place of the view, and how far the end of a line can be from where it belongs.
const MARK: f64 = 0.3;
const SLIP: f64 = 0.1;
/// Degrees: the point of a drill is not sharper and not blunter, and one that can be off by more is not measured.
const POINTS: [f64; 2] = [60.0, 160.0];
const COARSE: f64 = 5.0;

/// The drilled hole of a thread as a view shows it from the side.
#[derive(Clone, Debug, PartialEq)]
pub struct Drilled {
    /// The view, the paper's way along the hole, and where it begins and has its full width no more.
    pub view: usize,
    pub along: usize,
    pub mouth: f64,
    pub floor: f64,
    /// The angle of its point: which size, and how many degrees.
    pub point: Option<Depth>,
}

/// The views and the lines without the marks of the threads.
pub struct Clean {
    pub views: Vec<View>,
    pub groups: Vec<Group>,
    /// What is said about holes whose lines do not show what their notes say.
    pub told: Vec<String>,
}

/// Whether a hole can be the one of this note. `by`: how many mm of the part a point of the page is.
fn fits(note: &Note, tap: &Tap, one: &Shown, by: f64) -> bool {
    let [threaded, drilled, _] = one.deep();
    if one.through {
        return tap.through || tap.deep.is_none();
    }
    let slip = MARK * by;
    match (&note.depth, &tap.deep) {
        (Some(d), Some(its)) if its.of_drill => {
            near(drilled * by, d.value, slip.max(0.02 * d.value))
        }
        // The lines may count the threads that run out to the thread or not.
        (Some(d), Some(_)) => {
            let pitch = (tap.major - tap.core) / 1.082_532;
            let most = if one.is_even() { slip } else { slip.max(pitch) };
            near(threaded * by, d.value, most)
        }
        _ => true,
    }
}

/// The size of the drawing that says how deep the drill goes.
fn sized(one: &Shown, sizes: &[Given]) -> Option<Depth> {
    let ends = [one.mouth, one.end];
    let is = |s: &&Given| match s.points[..] {
        [p, q] => {
            let (p, q) = (p[one.along], q[one.along]);
            let at = |a: f64, b: f64| near(a, ends[0], MARK) && near(b, ends[1], MARK);
            s.kind == Kind::Length && (at(p, q) || at(q, p))
        }
        _ => false,
    };
    let its = sizes.iter().find(is)?;
    Some(Depth {
        size: its.size,
        value: its.value,
    })
}

/// How many degrees the point has, and by how much that can be off.
fn angle(one: &Shown) -> Option<[f64; 2]> {
    let [_, end, tip] = one.deep();
    let (r, long) = (one.half[0], tip - end);
    one.tip?;
    let off = 2.0 * SLIP * (r + long) / (r * r + long * long);
    Some([2.0 * (r / long).atan(), off].map(f64::to_degrees))
}

fn open(rule: &str, note: &Note, tap: &Tap, open: Open) -> Stop {
    Stop {
        open: Some(open.into()),
        ..stop(rule, &format!("{{{}}}, {}", note.size, tap.name))
    }
}

/// Gives the note the depth of its drill and the angle of its point, or says which of them is missing.
/// `holes`: the hole in each view that shows it from the side. They are alike, and its size can stand in any of them.
fn complete(note: &mut Note, tap: &Tap, holes: &[Shown], sizes: &[Given]) -> Res<()> {
    let Some(one) = holes.first() else {
        return Ok(());
    };
    let of_drill = tap.deep.as_ref().is_some_and(|d| d.of_drill);
    let is_said = of_drill || one.is_even() && note.depth.is_some();
    if !is_said && note.drill.is_none() {
        note.drill = holes.iter().find_map(|o| sized(o, sizes));
        if let (Some(drill), Some(thread)) = (&note.drill, &note.depth)
            && drill.value < thread.value - 1e-6
        {
            let about = format!("{{{}}}, and its drill {{{}}}", thread.size, drill.size);
            return Err(stop(UNCLEAR, &about));
        }
    }
    if !is_said && note.drill.is_none() {
        return Err(open(
            DEEPER,
            note,
            tap,
            Open::Drill {
                note: note.size,
                view: one.view,
                k: one.along,
                ends: [one.mouth, one.end],
            },
        ));
    }
    if let Some(drill) = &note.drill {
        note.depth = Some(drill.clone());
    }
    if let (Some([degrees, off]), None) = (angle(one), &note.point) {
        let view = one.view;
        return Err(open(
            POINT,
            note,
            tap,
            Open::Point {
                note: note.size,
                view,
                degrees,
                off,
            },
        ));
    }
    Ok(())
}

/// Finds the tapped holes of the notes in the views and gives the notes what belongs to their drills. None when no view shows one from
/// the side with more than the walls of its drill. `side`: the view of a turned part from its side. `first`: first-angle projection.
pub fn tapped_holes(
    (file, turn): (&File, &Turn),
    (views, groups): (&[View], &[Group]),
    all: &mut Sizes,
    (side, first, by): (Option<usize>, bool, Option<f64>),
) -> Res<Option<Clean>> {
    let Some(by) = by else { return Ok(None) };
    at_rounds(all, views, groups, by);
    let (mut clean, mut lines, mut told) = (views.to_vec(), None, Vec::new());
    match side {
        Some(i) => turned_roles(&mut clean, i, first),
        // Views that do not line up are a question of its own, later.
        None => _ = roles(&mut clean, first),
    }
    let mut notes = std::mem::take(&mut all.threads);
    // The threads of which one hole is known to go through by now.
    let (said, mut through) = (notes.clone(), Vec::new());
    for note in notes.iter_mut().filter(|n| n.confirmed) {
        let (Thread::Hole(tap) | Thread::NoDrill(tap)) = note.thread.clone() else {
            continue;
        };
        let here = |one: &Shown| side.is_none_or(|i| i == one.view);
        let known = (&tap, note.count);
        // Where words settle it, no line is asked how deep the hole goes.
        let settled = says_through(note, &said);
        let ask = settled.is_none() && !(all.noted && tap.deep.is_none());
        let its = |one: &Shown| here(one) && fits(note, &tap, one, by) && (one.through || ask);
        let Some(holes) = holes_of(&clean, known, &all.used, by, its) else {
            // Lines with a floor are drawn on only when no other hole can be meant.
            let Some(by_words) = settled.filter(|_| {
                !through.contains(&tap.name)
                    && all_say_through(&tap, &said)
                    && !is_plain_through(&clean, &tap, by)
            }) else {
                continue;
            };
            let floor = |one: &Shown| here(one) && !one.through;
            let holes = holes_of(&clean, known, &all.used, by, floor);
            let whole = |all: &Vec<Shown>| {
                let many = |view: usize| all.iter().filter(|o| o.view == view).count();
                all.iter().all(|o| many(o.view) == note.count as usize)
            };
            let Some(mut holes) = holes.filter(whole) else {
                continue;
            };
            let mut on_page = lines.clone().unwrap_or_else(|| groups.to_vec());
            let Some(has_floor) =
                drawn_through(&mut clean, &mut on_page, &mut holes, side.is_some())
            else {
                continue;
            };
            let size = by_words.size;
            let what = || format!("the hole {{{size}}} is cut through: {FLOOR_DRAWN}");
            told.extend(has_floor.then(what));
            without_marks(&mut clean, &mut on_page, &holes, &tap, by);
            lines = Some(on_page);
            through.push(tap.name);
            continue;
        };
        let one = &holes[0];
        if !one.through {
            let made = complete(note, &tap, &holes, &all.used);
            made.map_err(|why| with_lack(why, file, turn, &clean, all, side))?;
            note.drilled = Some(Drilled {
                view: one.view,
                along: one.along,
                mouth: one.mouth,
                floor: one.end,
                point: note.point.clone(),
            });
        }
        let lines = lines.get_or_insert_with(|| groups.to_vec());
        without_marks(&mut clean, lines, &holes, &tap, by);
        if one.through {
            through.push(tap.name);
        }
    }
    all.threads = notes;
    Ok(lines.map(|groups| Clean {
        views: clean,
        groups,
        told,
    }))
}

impl super::lack::Sheet<'_> {
    /// The angle of a point as it is drawn, in whole degrees. No scale says anything about it.
    pub(super) fn pointed(
        &self,
        view: &View,
        note: usize,
        degrees: f64,
        off: f64,
    ) -> Result<Lack, String> {
        if off > COARSE {
            return Err("the drawing is too small to measure on it".into());
        }
        if !(POINTS[0]..=POINTS[1]).contains(&degrees) {
            return Err("it is not as pointed as a drill".into());
        }
        let lines = Lines {
            points: Vec::new(),
            mm: degrees,
            off,
            way: format!("in {}", view.called()),
            width: None,
            more: String::new(),
        };
        Ok(Lack::Point(note, lines))
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::P;
    use super::super::tap_lines::tests::{BY, HOLE, found, side};
    use super::super::tap_words::tests::note;
    use super::*;

    /// The hole of `side`: 20 deep, its thread 14, from the right end at 60. All in mm.
    fn shown() -> Shown {
        let holes = found(&side(&HOLE[..4]), &[]).expect("a tapped hole");
        holes[0].clone()
    }

    /// A length of the drawing between two places in mm.
    fn length(value: f64, ends: [P; 2]) -> Given {
        let mut size = Given::new(1, Kind::Length);
        size.value = value;
        size.points = ends.map(|p| p.map(|n| n / BY)).to_vec();
        size
    }

    /// What the note `M10X1.5 14 DEEP` gets from the sizes at a hole that these views show.
    fn told(holes: &[Shown], sizes: &[Given]) -> Res<Option<f64>> {
        let mut note = note("M10X1.5 14 DEEP");
        note.depth = Some(Depth {
            size: 0,
            value: 14.0,
        });
        let Thread::Hole(tap) = note.thread.clone() else {
            panic!("{:?}", note.thread);
        };
        complete(&mut note, &tap, holes, sizes)?;
        Ok(note.drill.map(|d| d.value))
    }

    #[test]
    fn a_drill_that_is_less_deep_than_its_thread_is_a_question() {
        let at = [[40.0, 25.0], [60.0, 25.0]];
        for deep in [20.0, 14.0] {
            assert_eq!(told(&[shown()], &[length(deep, at)]).ok(), Some(Some(deep)));
        }
        for deep in [13.99, 13.0] {
            let why = told(&[shown()], &[length(deep, at)]).expect_err("a question");
            assert_eq!((why.rule.as_ref(), why.open.is_none()), (UNCLEAR, true));
        }
    }

    #[test]
    fn the_size_of_the_drill_can_stand_in_another_view() {
        // The second view shows the hole upright, from its mouth at 200 down to its floor at 180.
        let [mouth, end] = [200.0, 180.0].map(|n| n / BY);
        let other = Shown {
            view: 1,
            along: 1,
            mouth,
            end,
            ..shown()
        };
        let there = length(20.0, [[90.0, 200.0], [90.0, 180.0]]);
        let holes = [shown(), other];
        assert_eq!(told(&holes, &[there]).ok(), Some(Some(20.0)));
        // One that ends at another place is not that of the drill: its depth has to be measured.
        let beside = length(20.0, [[90.0, 200.0], [90.0, 170.0]]);
        let why = told(&holes, &[beside]).expect_err("a question");
        assert_eq!(why.rule, DEEPER);
    }
}
