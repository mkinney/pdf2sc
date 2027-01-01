//! A hole so small that its edge and its middle are one place on paper (#572): a length there has the mark with both values, whatever
//! else stands there, and whatever was taken out of the view. All drawings are made up, and the right places worked out by hand.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::build::hole_edges::SMALL;
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const ALL: [f64; 3] = [0.3, 2.4, 4.5];

fn planned(d: &Drawing) -> Plan {
    of_file(&d.file())
}

fn of_file(file: &Value) -> Plan {
    let file = read(file.to_string().as_bytes()).expect("a file");
    plan(&file).unwrap_or_else(|why| panic!("{}: {}", why.rule, why.about))
}

/// How far from the left the rounds are, as the formulas of the design.
fn from_left(plan: &Plan) -> Vec<&str> {
    let circles = plan.steps.iter().filter(|s| s.0 == "sketch.circle.center");
    circles
        .map(|s| s.1["center"][0].as_str().unwrap())
        .collect()
}

/// The mark at this size.
fn mark(plan: &Plan, size: usize) -> &str {
    let its = format!("{{{size}}} ");
    let is = |t: &&String| t.starts_with(&its) && t.ends_with(SMALL);
    let found = plan.assumed.iter().find(is);
    found.unwrap_or_else(|| panic!("no mark at {size}: {:?}", plan.assumed))
}

/// A block of 60 x 40 x 20 mm from above and as a section, three points for a mm. Its hole of `r` points, 25 mm from the left, has a chamfer
/// of 1 mm at the mouth, which the builder takes out of the view before it looks for places. Size 5 goes to the edge of the hole, and
/// its line stands at `row`.
fn mouth(r: f64, row: f64) -> Drawing {
    let (x, y, top, low) = (100.0, 60.0, 240.0, 300.0);
    let c = [x + 75.0, y + 75.0];
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 180.0, y + 120.0));
    d.solid.extend(box_of(x, top, x + 180.0, low));
    d.arcs
        .extend([r, r + 3.0].map(|r| [c[0], c[1], r, 0.0, TAU]));
    for side in [-1.0, 1.0] {
        let half: [L; 2] = [[r, low, r, top + 3.0], [r, top + 3.0, r + 3.0, top]];
        d.solid
            .extend(half.map(|l| [c[0] + side * l[0], l[1], c[0] + side * l[2], l[3]]));
    }
    d.solid.push([c[0] - r, top + 3.0, c[0] + r, top + 3.0]);
    let hatch = |i: f64| [x + 6.0 * i, low - 2.0, x + 6.0 * i + 8.0, low - 10.0];
    d.thin.extend((1..6).map(|i| hatch(f64::from(i))));
    d.sizes.extend([
        across(60.0, x, x + 180.0, 340.0),
        down(20.0, top, low, 60.0),
        down(40.0, y, y + 120.0, 60.0),
        down(25.0, y, c[1], 80.0),
        round("diameter", 2.0 * r / 3.0, c, r, ALL).words("THRU"),
        across(25.0 - r / 3.0, x, c[0] - r, row),
    ]);
    d.notes
        .push(("1 X 45°", "other", [c[0] + r + 1.5, top + 1.5]));
    d
}

#[test]
fn its_own_chamfer_does_not_take_the_mark() {
    for (r, number) in [(0.3, "24.9"), (0.6, "24.8"), (0.75, "24.75")] {
        let plan = planned(&mouth(r, 40.0));
        let both =
            format!("to the edge of a small hole: to its middle it is 25 mm, and {number} mm");
        assert!(mark(&plan, 5).contains(&both), "{:?}", plan.assumed);
        let all = from_left(&plan);
        assert!(all.iter().all(|at| *at == "{4} / 2 + {5}"), "{r}: {all:?}");
    }
}

/// The line stands below the section, where the hole is two walls and no round.
#[test]
fn a_length_at_the_other_view_has_the_mark_too() {
    let plan = planned(&mouth(0.3, 320.0));
    let text = mark(&plan, 5);
    assert!(text.contains("it is 24.9 mm, and 25 mm when"), "{text}");
}

/// A plate of 80 x 40 x 10 mm, three points for a mm, with a hole of `r` points 30 mm from the left. Size 4 goes to its edge.
fn plate(r: f64) -> Drawing {
    let c = [190.0, 210.0];
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    hole(&mut d, c, r);
    d.sizes.extend([
        across(30.0 - r / 3.0, 100.0, c[0] - r, 130.0),
        down(20.0, c[1], 270.0, 80.0),
    ]);
    d
}

fn hole(d: &mut Drawing, c: [f64; 2], r: f64) {
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    d.sizes
        .push(round("diameter", 2.0 * r / 3.0, c, r, ALL).words("THRU"));
}

/// A hole of 6 mm elsewhere has its edge so many points from that of the hole of 0.2 mm. Where the builder can tell the two apart, the
/// edge is taken. Else the number stays where it stands.
#[test]
fn another_hole_beside_it_does_not_take_the_mark() {
    for (gap, taken) in [
        (
            0.6,
            "to the edge of a small hole: to its middle it is 30 mm, and 29.9 mm",
        ),
        (
            -0.6,
            "to the edge of a small hole: to its middle it is 30 mm, and 29.9 mm",
        ),
        (
            0.2,
            "to the middle of a small hole: to its middle it is 29.9 mm, and 30 mm",
        ),
        (
            0.0,
            "to the middle of a small hole: to its middle it is 29.9 mm, and 30 mm",
        ),
    ] {
        let mut d = plate(0.3);
        let other = [190.0 - 0.3 + gap - 9.0, 240.0];
        hole(&mut d, other, 9.0);
        d.sizes.push(down(10.0, other[1], 270.0, 90.0));
        d.sizes
            .push(across((other[0] - 100.0) / 3.0, 100.0, other[0], 290.0));
        let plan = planned(&d);
        assert!(mark(&plan, 4).contains(taken), "{gap}: {:?}", plan.assumed);
    }
}

/// A tapped hole has two rounds, so its edge is never led on. At one so small the number has the mark all the same.
#[test]
fn a_small_tapped_hole_has_the_mark() {
    // The drill of M8 is 6.8 mm wide: 0.1 points for a mm, and a plate of 2400 x 1200 x 300 mm.
    let (c, r) = ([190.0, 210.0], 0.34);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    d.dashed_arcs.push([c[0], c[1], 0.4, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    d.sizes.extend([
        across(2400.0, 100.0, 340.0, 300.0),
        down(1200.0, 150.0, 270.0, 60.0),
        across(300.0, 440.0, 470.0, 300.0),
        across(896.6, 100.0, c[0] - r, 130.0),
        down(600.0, c[1], 270.0, 80.0),
    ]);
    d.notes
        .push(("M8 THRU", "thread", [c[0] + 8.0, c[1] - 8.0]));
    let plan = planned(&d);
    let text = mark(&plan, 3);
    assert!(text.contains("it is 896.6 mm, and 900 mm when"), "{text}");
}

/// On a flat plate a length that ends at a corner stays there, also where a very small hole has its edge in line with it.
#[test]
fn a_step_of_a_flat_plate_keeps_its_length_and_gets_the_mark() {
    let text = include_str!("../../format/examples/flat-plate.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    // The step is 36 mm from the left. 9 pixels are one mm.
    let (c, r) = ([513.85 + 0.45, 430.0], 0.45);
    file["drawing"]["lines"][0]["arcs"] = json!([[c[0], c[1], r, 0, TAU]]);
    let n = file["dimensions"].as_array().unwrap().len();
    let first = file["dimensions"][2].clone();
    let mut more = |i: usize, kind: &str, mm: f64, points: Value, words: Value| {
        let mut one = first.clone();
        for (key, new) in [
            ("id", json!(format!("d{}", n + i + 1))),
            ("key", json!(format!("{:016x}", n + i + 1))),
            ("kind", json!(kind)),
            ("name", json!("hole")),
            ("text", json!(mm.to_string())),
            ("value", json!(mm)),
            ("points", points),
            ("words", words),
        ] {
            one[key] = new;
        }
        file["dimensions"].as_array_mut().unwrap().push(one);
    };
    let at = json!([[c[0] - r, c[1]], [c[0], c[1] - r], [c[0] + r, c[1]]]);
    more(0, "diameter", 0.1, at, json!("THRU"));
    let across = json!([[190.152, 800.0], [c[0], 800.0]]);
    more(1, "length", 36.05, across, json!(null));
    let down = json!([[1000.0, 190.15], [1000.0, c[1]]]);
    more(2, "length", 26.7, down, json!(null));
    let plan = of_file(&file);
    assert_eq!(from_left(&plan), [format!("{{{}}}", n + 1)]);
    let marks = plan.assumed.iter().filter(|t| t.ends_with(SMALL));
    let marks: Vec<&String> = marks.collect();
    // The one to the step, and the two of the hole.
    assert_eq!(marks.len(), 3, "{marks:?}");
    let beside = "is taken to the place beside a small hole";
    assert!(marks.iter().any(|t| t.contains(beside)), "{marks:?}");
}
