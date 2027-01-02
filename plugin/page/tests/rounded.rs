//! One wrong number on a sheet in whole mm is not taken for a rounded one (#641), also on the page, which has no second check.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_page::make::look;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A bar of 200 x 25 x 12 mm at 1:2, with two holes of 10 mm, 20 mm from the left and 120 mm farther. Every line is exact, and the whole
/// length says this number.
fn bar(whole: f64) -> Value {
    let mm = 72.0 / 25.4 / 2.0;
    let (x, above, front) = (100.0, 150.0, 260.0);
    let (right, near) = (x + 200.0 * mm, above + 25.0 * mm);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, above, right, near));
    d.solid.extend(box_of(x, front, right, front + 12.0 * mm));
    let (y, r) = (near - 10.0 * mm, 5.0 * mm);
    let [one, two] = [20.0, 140.0].map(|at| x + at * mm);
    for middle in [one, two] {
        d.arcs.push([middle, y, r, 0.0, TAU]);
        for wall in [middle - r, middle + r] {
            d.dashed.push([wall, front, wall, front + 12.0 * mm]);
        }
    }
    let hole = round("diameter", 10.0, [two, y], r, [0.3, 2.4, 4.5]);
    d.sizes.extend([
        across(whole, x, right, 100.0),
        down(25.0, above, near, 60.0),
        down(12.0, front, front + 12.0 * mm, 60.0),
        across(20.0, x, one, 130.0),
        across(120.0, one, two, 130.0),
        down(10.0, y, near, 80.0),
        hole.words("THRU").times(2),
    ]);
    d.file()
}

fn said(whole: f64) -> Value {
    look(json!({"file": bar(whole)}).to_string().as_bytes())
}

/// Without 201, or without 120, all others fit one scale: nobody knows which one is wrong.
#[test]
fn one_wrong_whole_number_gives_no_part_without_a_mark() {
    let right = said(200.0);
    assert_eq!(right["state"], "can", "{right}");
    assert_eq!(right["check"], json!([]), "{right}");
    for whole in [199.0, 201.0] {
        let wrong = said(whole);
        let marks = wrong["check"].as_array();
        let is_marked = marks.is_some_and(|all| all.iter().any(|c| c["size"] == 0));
        assert!(wrong["state"] != "can" || is_marked, "{whole}: {wrong}");
    }
}
