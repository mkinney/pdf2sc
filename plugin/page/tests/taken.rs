//! What a yes to "Take them all?" makes of each kind of size that the list can have (#201, #371): a length, a diameter, a radius, the
//! depth of a drill and the angle of its point. All drawings are made up.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{Drawing, L, across, box_of, down};
use common::{set, size};
use pdf2sc_page::make::{look, save};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// The left lower corner of the front view, and how many points a mm is.
const AT: [f64; 2] = [100.0, 150.0];
const MM: f64 = 3.0;

fn asked(file: &Value) -> Value {
    json!({"file": file, "unread": []})
}

fn said(file: &Value) -> Value {
    look(asked(file).to_string().as_bytes())
}

/// Lines of a hole at `middle` in mm, from its depth and its distance from the middle, in the two views from the side.
fn from_the_side(d: &mut Drawing, middle: [f64; 2], lines: &[L]) {
    let [x, y] = [0, 1].map(|k| AT[k] + MM * middle[k]);
    for [deep, off, to, end] in lines.iter().map(|l| l.map(|n| n * MM)) {
        for side in [-1.0, 1.0] {
            let (off, end) = (side * off, side * end);
            d.dashed.push([440.0 + deep, y + off, 440.0 + to, y + end]);
            d.dashed.push([x + off, 120.0 - deep, x + end, 120.0 - to]);
        }
    }
}

/// A block of 80 x 40 x 30 mm. A hole for this thread is 14 mm deep, its drill of 8.5 mm goes 20 mm deep and ends in a point of 118
/// degrees. A hole of 6 mm that goes through has a place and no size.
fn tapped(note: &'static str) -> Drawing {
    let mut d = Drawing::new();
    let [x, y] = AT;
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(440.0, y, 530.0, y + 120.0));
    d.solid.extend(box_of(x, 30.0, x + 240.0, 120.0));
    let (first, second) = ([25.0, 18.0], [60.0, 25.0]);
    for ([a, b], r) in [(first, 4.25), (second, 3.0)] {
        d.arcs.push([x + MM * a, y + MM * b, MM * r, 0.0, TAU]);
    }
    let tip = 20.0 + 4.25 / 59f64.to_radians().tan();
    let lines = [
        [0.0, 5.0, 14.0, 5.0],
        [14.0, 0.0, 14.0, 5.0],
        [0.0, 4.25, 20.0, 4.25],
        [20.0, 4.25, tip, 0.0],
    ];
    from_the_side(&mut d, first, &lines);
    from_the_side(&mut d, second, &[[0.0, 3.0, 30.0, 3.0]]);
    d.sizes.extend([
        across(80.0, x, x + 240.0, 310.0),
        down(40.0, y, y + 120.0, 50.0),
        across(30.0, 440.0, 530.0, 310.0),
        across(25.0, x, x + 75.0, 300.0),
        down(18.0, y, y + 54.0, 70.0),
        across(60.0, x, x + 180.0, 290.0),
        down(25.0, y, y + 75.0, 60.0),
    ]);
    d.notes.push((note, "thread", [230.0, 180.0]));
    d
}

/// The items of the question, and the file after a yes, as the page puts them into its work (web/page/make-ask.js): what `says`
/// something is only shown.
fn yes(file: &Value) -> (Vec<Value>, Value) {
    let asks = said(file);
    assert_eq!(asks["what"], "lengths", "{asks}");
    let items = asks["items"].as_array().unwrap().clone();
    let mut file = file.clone();
    for item in items.iter().filter(|i| i["says"].is_null()) {
        let n = size(&mut file, item["kind"].as_str().unwrap(), 1.0, &[], None);
        let by = json!({"read_by": {"who": "reader", "name": "measured from the lines"}, "confirmed": false});
        set(&mut file["dimensions"][n], by);
        for key in ["text", "value", "points"] {
            file["dimensions"][n][key] = item[key].clone();
        }
    }
    (items, file)
}

fn kinds(items: &[Value]) -> Vec<&str> {
    items.iter().filter_map(|i| i["kind"].as_str()).collect()
}

#[test]
fn the_depth_of_a_drill_and_its_point_come_with_the_part_after_a_yes() {
    let file = tapped("M10X1.5 14 DEEP").file();
    let (items, file) = yes(&file);
    // The person sees each of them before the yes.
    let mut all = kinds(&items);
    all.sort_unstable();
    assert_eq!(all, ["angle", "diameter", "note"], "{items:?}");
    let says: Vec<&str> = items.iter().filter_map(|i| i["says"].as_str()).collect();
    assert_eq!(
        says,
        ["a drill, 20 mm deep", "the point of a drill: 118\u{b0}"]
    );
    let can = said(&file);
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["measures"], "80 x 40 x 30 mm");
    let assumed = can["assumed"].to_string();
    for words in ["and not the drill.", "20 mm was taken", "and 118 was taken"] {
        assert!(assumed.contains(words), "{words}: {assumed}");
    }
    // Each has its mark in the saved design, the angle in degrees.
    let saved = save(asked(&file).to_string().as_bytes(), &[]);
    let saved = String::from_utf8_lossy(&saved);
    assert!(saved.contains("118 deg"), "the angle is one");
    for words in [
        "The note says how deep the thread goes",
        "the point of this drill",
    ] {
        let marks = saved.split("?? check this: ").skip(1);
        assert!(marks.into_iter().any(|m| m.contains(words)), "{words}");
    }
}

#[test]
fn a_hole_of_a_thread_that_no_table_has_and_a_radius_come_too() {
    // Nobody says the drill of M10x1.4: its hole is a diameter in the list. The corner has no radius.
    let mut d = tapped("M10X1.4 14 DEEP");
    let [x, y] = AT;
    d.solid
        .retain(|l| *l != [x, y, x + 240.0, y] && *l != [x + 240.0, y, x + 240.0, y + 120.0]);
    d.solid.push([x, y, x + 216.0, y]);
    d.solid.push([x + 240.0, y + 24.0, x + 240.0, y + 120.0]);
    d.arcs
        .push([x + 216.0, y + 24.0, 24.0, 0.75 * TAU, 0.25 * TAU]);
    let (items, file) = yes(&d.file());
    let all = kinds(&items);
    assert_eq!(
        all.iter().filter(|k| **k == "diameter").count(),
        2,
        "{items:?}"
    );
    assert!(all.contains(&"radius"), "{items:?}");
    let can = said(&file);
    assert_eq!(can["state"], "can", "{can}");
}
