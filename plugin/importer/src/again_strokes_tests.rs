//! The end of a thread from the side, as CAD programs draw it (#371), is no difference for the check (again_strokes.rs), whatever pen
//! draws its dashes.
//! Provenance: original code.

use crate::again_tests::tried_from;
use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, tapped_plate};
use crate::tried::Doubt;
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

/// The file with each dash as a line of its own, in the thin pen of the dashes: 4 points long, with gaps of about 2. The check looks at no
/// place within 1.2 points of an end, so shorter dashes would show it nothing, and no test here would hold what it is for.
pub(crate) fn single(mut file: Value) -> Value {
    let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
    for kind in kinds.iter_mut().filter(|k| k["dash"] == "dash") {
        let all = kind["lines"].as_array().expect("lines").iter();
        let ends = all.map(|l| [0, 1, 2, 3].map(|i| l[i].as_f64().expect("a number")));
        let dashes = |[x, y, u, v]: [f64; 4]| {
            let long = (u - x).hypot(v - y);
            let n = (long / 6.0).round() as u32;
            let part = move |i: u32| f64::from(i) * (1.0 - 4.0 / long) / f64::from(n - 1);
            let at = move |t: f64| [x + (u - x) * t, y + (v - y) * t];
            (0..n).map(move |i| [at(part(i)), at(part(i) + 4.0 / long)])
        };
        let short: Vec<_> = ends
            .flat_map(dashes)
            .map(|[a, b]| [a[0], a[1], b[0], b[1]])
            .collect();
        kind["lines"] = json!(short);
        kind["dash"] = "none".into();
    }
    file
}

/// The pen of the dashes draws the line of a size as well: the builder has no hidden lines then, and nothing to compare.
fn with_the_line_of_a_size(mut file: Value) -> Value {
    let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
    let thin = kinds.last_mut().expect("the dashes");
    let all = thin["lines"].as_array_mut().expect("lines");
    all.push(json!([100.0, 320.0, 340.0, 320.0]));
    file
}

fn fits(file: Value) {
    let made = tried_from(file, None, Doubt::Stop).expect("a part");
    assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
}

/// M3 through 10 mm, 3 points for a mm. From the side its thread ends after 6 mm, with a line across: that is no edge of the part.
#[test]
fn the_end_of_a_thread_from_the_side_is_no_difference() {
    let mut d = tapped_plate(10.0, "M3 THRU");
    for y in [205.5, 214.5] {
        d.dashed.push([440.0, y, 458.0, y]);
    }
    d.dashed.push([458.0, 205.5, 458.0, 214.5]);
    fits(d.file());
    fits(single(d.file()));
    fits(with_the_line_of_a_size(single(d.file())));
    // The same line beside the hole is of no thread.
    d.dashed.push([458.0, 235.5, 458.0, 244.5]);
    assert!(tried_from(d.file(), None, Doubt::Stop).is_err());
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with M12 through it: its drill of 10.3, and its thread, which ends after 20 mm
/// with a line across.
pub(crate) fn block_with_m12() -> Drawing {
    let (drill, thread, c) = (15.45, 18.0, [190.0, 210.0]);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 530.0, 270.0));
    d.solid.extend(box_of(100.0, 30.0, 340.0, 120.0));
    d.arcs.push([c[0], c[1], drill, 0.0, TAU]);
    for w in [-1.0, 1.0] {
        let [(x, y), (u, v)] = [drill, thread].map(|r| (c[0] + w * r, c[1] + w * r));
        d.dashed.extend([[440.0, y, 530.0, y], [x, 120.0, x, 30.0]]);
        d.dashed.extend([[440.0, v, 500.0, v], [u, 120.0, u, 60.0]]);
    }
    d.dashed.push([500.0, c[1] - thread, 500.0, c[1] + thread]);
    d.dashed.push([c[0] - thread, 60.0, c[0] + thread, 60.0]);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(30.0, 100.0, c[0], 130.0),
        down(20.0, 150.0, c[1], 370.0),
        across(30.0, 440.0, 530.0, 300.0),
    ]);
    d.notes.push(("M12 THRU", "thread", [210.0, 200.0]));
    d
}

#[test]
fn the_end_of_a_large_thread_is_no_difference_in_whole_lines() {
    fits(block_with_m12().file());
}

/// Holds `solid && !is_full(s)` of `as_drilled`.
#[test]
fn the_end_of_a_large_thread_is_no_difference_in_dashes_of_their_own() {
    fits(single(block_with_m12().file()));
}

/// Holds `*bare && thin` of `as_drilled`.
#[test]
fn the_end_of_a_large_thread_is_no_difference_in_the_pen_of_the_sizes() {
    fits(with_the_line_of_a_size(single(block_with_m12().file())));
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with the turns of a thread of 24 mm in its right view, each drawn in 120 pieces in the
/// pen of the edges. The builder passes over them and says so; they are more than all the edges together, and lay no view.
#[test]
fn turns_that_the_builder_passes_over_are_no_difference() {
    let block = |turned: bool, deep: f64| {
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
        d.solid.extend(box_of(440.0, 150.0, 530.0, 270.0));
        d.solid.extend(box_of(100.0, 30.0, 340.0, 120.0));
        let at = |i: u32, k: u32| {
            let turn = PI * f64::from(k) / 120.0;
            let along = f64::from(i) + 0.25 + turn / TAU;
            [440.0 + 6.0 * along, 210.0 - 36.0 * turn.cos()]
        };
        if turned {
            let all = (0..14).flat_map(|i| (0..120).map(move |k| (i, k)));
            d.solid.extend(all.map(|(i, k)| {
                let ([x, y], [u, v]) = (at(i, k), at(i, k + 1));
                [x, y, u, v]
            }));
        }
        d.sizes.extend([
            across(80.0, 100.0, 340.0, 300.0),
            down(40.0, 150.0, 270.0, 60.0),
            across(deep, 440.0, 530.0, 300.0),
        ]);
        d
    };
    fits(block(false, 30.0).file());
    let made = tried_from(block(true, 30.0).file(), None, Doubt::Stop).expect("a part");
    assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
    let row = |t: &String| t.contains("1680 lines of the turns of a thread");
    assert!(made.built.not.iter().any(row), "{:?}", made.built.not);
    // A line that the builder has kept stays an edge, and the part lacks it.
    let mut more = block(true, 30.0);
    more.solid.push([440.0, 160.0, 530.0, 160.0]);
    assert!(tried_from(more.file(), None, Doubt::Stop).is_err());
}
