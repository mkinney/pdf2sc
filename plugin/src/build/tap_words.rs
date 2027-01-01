//! When the words of a note settle how deep a tapped hole goes (#371): THRU, THRU ALL and DRILL THRU. Then nothing is measured, and no
//! scale is needed. Lines that show a floor all the same are drawn on to the far face, and the hole is marked.
//! Provenance: original code; plane geometry. The rule is docs/decisions/62-tap-drill.md.

use super::page::{Group, Line, View, dist, near};
use super::tap_lines::{APART, SAME, Shown, is_face};
use super::tap_marks::is_floor;
use super::thread_note::Note;
use super::thread_note::SAME_ROUND;
use super::threads::{Tap, Thread};

/// How a text of `assumed` ends about a hole whose note and lines do not say the same.
pub const FLOOR_DRAWN: &str = "its note says so, and the lines show a floor in it";

/// Points: the last dash of a line can end so far before the line does. That is no floor.
const DASH: f64 = 3.0;

fn tap_of(note: &Note) -> Option<&Tap> {
    match &note.thread {
        Thread::Hole(tap) | Thread::NoDrill(tap) => Some(tap),
        Thread::Outside(_) | Thread::Open(..) => None,
    }
}

/// The note that says that this hole goes through: this one, or another row about it, as `1/2-13 UNC THRU ALL` over `1/2-13`. Both are
/// at one round, or neither is at any. When only one is, or one can be at several, nobody knows that they are about one hole.
pub fn says_through<'a>(note: &'a Note, all: &'a [Note]) -> Option<&'a Note> {
    let tap = tap_of(note)?;
    let one_round = |o: &Note| match (note.rounds.as_slice(), o.rounds.as_slice()) {
        ([], []) => true,
        ([a], [b]) => dist(*a, *b) < SAME_ROUND,
        _ => false,
    };
    let says = |o: &Note| tap_of(o).is_some_and(|t| t.through && t.name == tap.name);
    if tap.through {
        return Some(note);
    }
    let mut others = all
        .iter()
        .filter(|o| o.confirmed && says(o) && one_round(o));
    others.next().filter(|_| tap.deep.is_none())
}

/// Whether another note says all that this one says, and THRU. When only one hole fits, both are about it.
pub fn is_said_again(note: &Note, all: &[Note]) -> bool {
    let plain = tap_of(note).is_some_and(|t| !t.through && !t.typical && t.assumed);
    let other = says_through(note, all).filter(|o| o.count == note.count);
    plain && note.confirmed && note.count == 1 && other.is_some()
}

/// Whether each note about this thread says THRU. When one does not, a hole with a floor can be its hole.
pub fn all_say_through(tap: &Tap, all: &[Note]) -> bool {
    let same = |n: &&Note| tap_of(n).is_some_and(|t| t.name == tap.name);
    all.iter()
        .filter(same)
        .all(|n| says_through(n, all).is_some())
}

/// The only face behind the end of the hole. `turned`: the last one, because the edge of each shoulder crosses the view of a turned part.
fn far_face(v: &View, one: &Shown, turned: bool) -> Option<f64> {
    let [_, end, _] = one.deep();
    let sides = [one.middle - one.half[1], one.middle + one.half[1]];
    let lines = v.lines.iter().chain(&v.dashed);
    let level = lines.filter(|(a, b)| near(a[one.along], b[one.along], SAME));
    let behind = level.filter(|l| one.from(l.0)[0] > end - SAME);
    let faces = behind.map(|l| l.0[one.along]);
    let faces: Vec<f64> = faces
        .filter(|at| is_face(v, one.along, *at, sides))
        .collect();
    let far = |at: &f64| (at - one.mouth).abs();
    let last = *faces.iter().max_by(|a, b| far(a).total_cmp(&far(b)))?;
    (turned || faces.iter().all(|at| near(*at, last, SAME))).then_some(last)
}

/// Draws the walls of these drills on to the far face and takes away what closes them. Some(true) when the lines show a floor there, and
/// not only a last dash that ends early. None, and nothing is changed, when a view does not show one far face.
pub fn drawn_through(
    views: &mut [View],
    groups: &mut [Group],
    holes: &mut [Shown],
    turned: bool,
) -> Option<bool> {
    let far = |one: &Shown| far_face(&views[one.view], one, turned);
    let faces: Vec<f64> = holes.iter().map(far).collect::<Option<_>>()?;
    let mut has_floor = false;
    for (one, face) in holes.iter_mut().zip(faces) {
        let old = one.clone();
        let closes = |l: &Line| {
            old.is_point(l) || is_floor(l, &old, old.half[0]) || is_floor(l, &old, old.half[1])
        };
        let onward = |l: &mut Line| {
            let wall = |p: &[f64; 2]| near(old.from(*p)[1].abs(), old.half[0], APART);
            if wall(&l.0) && wall(&l.1) {
                for p in [&mut l.0, &mut l.1] {
                    if near(p[old.along], old.end, SAME) {
                        p[old.along] = face;
                    }
                }
            }
        };
        let v = &mut views[old.view];
        has_floor |= v.dashed.iter().any(closes) || (face - old.end).abs() > DASH;
        for g in groups.iter_mut().filter(|g| g.dash && !g.chain) {
            let inside = |l: &Line| v.holds(&l.0) && v.holds(&l.1);
            g.lines.retain(|l| !(inside(l) && closes(l)));
            g.lines.iter_mut().filter(|l| inside(l)).for_each(onward);
        }
        v.dashed.retain(|l| !closes(l));
        v.dashed.iter_mut().for_each(onward);
        (one.end, one.tip, one.through) = (face, None, true);
    }
    Some(has_floor)
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tap_lines::tests::{BY, HOLE, found, side};
    use super::super::threads::thread;
    use super::*;
    use crate::file::Unit;

    pub fn note(text: &str) -> Note {
        Note {
            size: 0,
            count: 1,
            counted: false,
            confirmed: true,
            thread: thread(text, Unit::Mm),
            points: Vec::new(),
            rounds: Vec::new(),
            depth: None,
            drill: None,
            point: None,
            drilled: None,
        }
    }

    fn is_through(rows: &[&str]) -> bool {
        let all: Vec<Note> = rows.iter().map(|r| note(r)).collect();
        says_through(&all[0], &all).is_some()
    }

    #[test]
    fn thru_in_a_note_or_in_the_other_row_settles_it() {
        for rows in [
            &["M10X1.5 THRU ALL"][..],
            &["M10X1.5 THRU"],
            &["M10X1.5", "M10X1.5 THRU ALL"],
        ] {
            assert!(is_through(rows), "{rows:?}");
        }
        // Another thread says it, a depth stands there, or THRU is what must not be.
        for rows in [
            &["M10X1.5"][..],
            &["M10X1.5", "M8X1.25 THRU ALL"],
            &["M10X1.5 14 DEEP", "M10X1.5 THRU ALL"],
            &["M10X1.5 DO NOT DRILL THRU"],
            &["M10X1.5", "M10X1.5 DO NOT DRILL THRU"],
        ] {
            assert!(!is_through(rows), "{rows:?}");
        }
    }

    #[test]
    fn a_row_that_nobody_confirmed_or_at_another_round_settles_nothing() {
        let mut all = [note("M10X1.5"), note("M10X1.5 THRU ALL")];
        assert!(is_said_again(&all[0], &all));
        assert!(!is_said_again(&all[1], &all));
        all[1].confirmed = false;
        assert!(says_through(&all[0], &all).is_none());
        all[1].confirmed = true;
        let (one, two) = ([0.0, 0.0], [40.0, 0.0]);
        for (plain, says, same) in [
            (vec![one], vec![one], true),
            (vec![], vec![], true),
            (vec![one], vec![two], false),
            // Only one of them has a place, or one can be at both.
            (vec![one], vec![], false),
            (vec![], vec![one], false),
            (vec![one, two], vec![one], false),
            (vec![one], vec![one, two], false),
        ] {
            (all[0].rounds, all[1].rounds) = (plain, says);
            for order in [[0, 1], [1, 0]] {
                let rows = order.map(|i| all[i].clone());
                let its = &rows[order[0]];
                assert_eq!(says_through(its, &rows).is_some(), same);
                assert_eq!(is_said_again(its, &rows), same);
            }
        }
    }

    #[test]
    fn a_floor_is_drawn_on_to_the_far_face_and_named() {
        let mut views = [side(&HOLE)];
        let mut holes = found(&views[0], &[]).expect("a tapped hole");
        let floor = drawn_through(&mut views, &mut [], &mut holes, true);
        assert_eq!(floor, Some(true));
        assert!(holes[0].through && near(holes[0].end * BY, 0.0, 0.01));
        // The walls of the drill go from face to face, and no point is left.
        let long = |l: &&Line| near(dist(l.0, l.1) * BY, 60.0, 0.01);
        assert_eq!(views[0].dashed.iter().filter(long).count(), 2);
        assert!(
            !views[0]
                .dashed
                .iter()
                .any(|l| near(l.0[1], 0.0, 0.01) && l.0[0] * BY < 40.0
                    || near(l.1[1], 0.0, 0.01) && l.1[0] * BY < 40.0)
        );
    }

    #[test]
    fn a_last_dash_that_ends_early_is_no_floor() {
        let early = [[46.0, 5.0, 60.0, 5.0], [0.3, 4.25, 60.0, 4.25]];
        let mut views = [side(&early)];
        let mut holes = found(&views[0], &[]).expect("a tapped hole");
        assert!(!holes[0].through);
        let floor = drawn_through(&mut views, &mut [], &mut holes, true);
        assert_eq!(floor, Some(false));
        assert!(holes[0].through);
    }
}
