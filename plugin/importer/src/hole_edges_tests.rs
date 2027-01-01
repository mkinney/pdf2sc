//! A length at a hole so small that its edge and its middle are one place on paper (#572): the size asks which of the two it is, with both
//! values, and "Stop and tell me" stops there.
//! Provenance: original code, on a made-up plate.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::over_round_tests::with;
use crate::tried::Doubt;
use serde_json::Value;
use std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm, three points for a mm, with a hole of 0.2 mm, 30 mm from the left: 29.9 mm to its edge. `cut`: so many
/// points of its upper right corner are cut off.
fn plate(cut: f64) -> Value {
    let (c, r) = ([190.0, 210.0], 0.3);
    let mut d = Drawing::new();
    if cut > 0.0 {
        d.solid.extend([
            [100.0, 150.0, 340.0 - cut, 150.0],
            [340.0 - cut, 150.0, 340.0, 150.0 + cut],
            [340.0, 150.0 + cut, 340.0, 270.0],
            [340.0, 270.0, 100.0, 270.0],
            [100.0, 270.0, 100.0, 150.0],
            [440.0, 150.0 + cut, 470.0, 150.0 + cut],
        ]);
    } else {
        d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    }
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 0.2, c, r, [0.3, 0.8, 1.3]).words("THRU"),
        across(29.9, 100.0, c[0] - r, 130.0),
        down(20.0, c[1], 270.0, 80.0),
    ]);
    if cut > 0.0 {
        d.sizes.extend([
            across(80.0 - cut / 3.0, 100.0, 340.0 - cut, 120.0),
            down(40.0 - cut / 3.0, 150.0 + cut, 270.0, 360.0),
        ]);
    }
    d.file()
}

#[test]
fn the_size_asks_for_the_edge_or_the_middle_with_both_values() {
    asks_for_both(0.0);
}

/// For a corner that is cut off by 0.1 mm the sheet is looked at larger, and the hole is as small on paper as before.
#[test]
fn beside_a_very_small_side_it_asks_too() {
    asks_for_both(0.3);
    assert!(with(plate(0.3), Doubt::Stop).is_err());
}

fn asks_for_both(cut: f64) {
    let built = with(plate(cut), Doubt::Build).expect("a part");
    let all = built.params.all.iter();
    let marks = all.filter_map(|p| p["comment"].as_str());
    let marks: Vec<&str> = marks.filter(|c| c.contains("taken to the edge")).collect();
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks[0].starts_with("?? check this:"), "{marks:?}");
    assert!(marks[0].contains("30 mm, and 29.9 mm"), "{marks:?}");
    let checks = &built.params.checks;
    let asks = |c: &str| c.ends_with("to the edge or the middle of the hole?");
    assert!(checks.iter().any(|c| asks(&c.row())), "{checks:?}");
}

#[test]
fn with_stop_there_is_no_part() {
    let why = with(plate(0.0), Doubt::Stop).err().expect("a question");
    assert!(why.about.contains("29.9"), "{}", why.about);
    assert!(
        why.about.contains("at its edge, or at its middle?"),
        "{}",
        why.about
    );
}
