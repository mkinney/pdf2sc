//! What else stands where the edge of a hole is, and how far that is on paper (#572): a step of a flat plate, the mouth of another hole, and
//! a sheet that is looked at larger. All drawings are made up, and the right places worked out by hand.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::build::hole_edges::SMALL;
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::build::small_sides::small;
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const ALL: [f64; 3] = [0.3, 2.4, 4.5];

fn opened(file: &Value) -> File {
    read(file.to_string().as_bytes()).expect("a file")
}

fn planned(file: &File) -> Plan {
    plan(file).unwrap_or_else(|why| panic!("{}: {}", why.rule, why.about))
}

/// Why there is no part, or where its rounds are.
fn asked(file: &File) -> String {
    plan(file).map_or_else(|why| why.rule, |plan| format!("{:?}", middles(&plan)))
}

/// The middle of each round, as the formulas of the design.
fn middles(plan: &Plan) -> Vec<[String; 2]> {
    let circles = plan.steps.iter().filter(|s| s.0 == "sketch.circle.center");
    let text = |v: &Value| v.as_str().unwrap().to_owned();
    circles
        .map(|s| [0, 1].map(|k| text(&s.1["center"][k])))
        .collect()
}

fn marks(plan: &Plan) -> Vec<&String> {
    plan.assumed.iter().filter(|t| t.ends_with(SMALL)).collect()
}

/// The size that the person has typed for a flat plate.
fn thick(file: &mut Value) {
    let all = file["dimensions"].as_array_mut().unwrap();
    let mut one = all[0].clone();
    for (key, new) in [
        ("id", json!("d99")),
        ("key", json!("0000000000000099")),
        ("kind", json!("length")),
        ("name", json!("thickness")),
        ("text", json!("10")),
        ("value", json!(10)),
        ("words", json!(null)),
        ("points", json!([])),
    ] {
        one[key] = new;
    }
    all.push(one);
}

/// A flat plate of 80 x 60 mm, 5 points for a mm, with a step 40 mm from the left and 20 mm deep. The hole of 20 mm has its middle 50 mm
/// from the left, so its edge is in line with the step. `turned`: x and y of the paper change places.
fn stepped(turned: bool) -> Value {
    let to = |[x, y]: [f64; 2]| {
        let [x, y] = [100.0 + 5.0 * x, 100.0 + 5.0 * y];
        if turned { [y, x] } else { [x, y] }
    };
    let corners = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 20.0],
        [80.0, 20.0],
        [80.0, 60.0],
        [0.0, 60.0],
    ]
    .map(to);
    let mut d = Drawing::new();
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    let c = to([50.0, 42.0]);
    d.arcs.push([c[0], c[1], 50.0, 0.0, TAU]);
    // From the corner at the left and above, along the paper's x and then along its y.
    let along = |mm: f64, row: f64, over: bool| {
        let [from, to] = [100.0, 100.0 + 5.0 * mm];
        if over != turned {
            across(mm, from, to, row)
        } else {
            down(mm, from, to, row)
        }
    };
    d.sizes.extend([
        along(80.0, 40.0, true),
        along(60.0, 40.0, false),
        along(40.0, 60.0, true),
        along(20.0, 60.0, false),
        along(50.0, 50.0, true),
        along(42.0, 50.0, false),
        round("diameter", 20.0, c, 50.0, ALL).words("THRU"),
    ]);
    let mut file = d.file();
    thick(&mut file);
    file
}

#[test]
fn a_size_to_the_step_of_a_flat_plate_stays_at_the_step() {
    for turned in [false, true] {
        let plan = planned(&opened(&stepped(turned)));
        let all = middles(&plan);
        let k = usize::from(turned);
        assert_eq!(all.len(), 1, "{all:?}");
        // Up and down the design counts from the lower side of the part.
        let its = ["{4}", "{4} - {0}"][k];
        assert_eq!(all[0][k], its, "{turned}: {all:?}");
        assert!(marks(&plan).is_empty(), "{:?}", plan.assumed);
    }
}

/// The plate of the web page (web/tests/flat-paint.mjs), 80 x 58 mm with a step 36 mm from the left and 14 mm deep. 8.997 and 9 pixels are
/// one mm there, as the page reads them. A hole of 10 mm with an edge in line with the step: along x and along y.
#[test]
fn the_flat_file_of_the_page_keeps_its_step_too() {
    let text = include_str!("../../format/examples/flat-plate.pdf2sc.json");
    let by = 9.0;
    for (k, c) in [
        (0, [513.85 + 5.0 * by, 430.0]),
        (1, [350.0, 316.15 + 5.0 * by]),
    ] {
        let mut file: Value = serde_json::from_str(text).unwrap();
        file["drawing"]["lines"][0]["arcs"] = json!([[c[0], c[1], 5.0 * by, 0, TAU]]);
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
        let r = 5.0 * by;
        let at = json!([[c[0] - r, c[1]], [c[0], c[1] - r], [c[0] + r, c[1]]]);
        more(0, "diameter", 10.0, at, json!("THRU"));
        // By hand: 36 + 5 mm and 14 + 5 mm. The other way the hole is 26.7 and 17.8 mm in.
        let mm = [[41.0, 26.7], [17.8, 19.0]][k];
        let across = json!([[190.152, 800.0], [c[0], 800.0]]);
        let down = json!([[1000.0, 190.15], [1000.0, c[1]]]);
        more(1, "length", mm[0], across, json!(null));
        more(2, "length", mm[1], down, json!(null));
        let plan = planned(&opened(&file));
        let all = middles(&plan);
        let its = [format!("{{{}}}", n + 1), format!("{{{}}} - {{6}}", n + 2)];
        assert_eq!(all.len(), 1, "{all:?}");
        assert_eq!(all[0][k], its[k], "{all:?}");
        assert!(marks(&plan).is_empty(), "{:?}", plan.assumed);
    }
}

/// A plate of 80 x 40 x 10 mm, three points for a mm, with a hole of `r` points 30 mm from the left. Its upper right corner is cut off by
/// 0.1 mm, which is 0.3 points: the sheet is looked at larger for it. `mm`: the length to the hole, and where it ends. `more`: what else
/// the sheet shows.
fn tiny(r: f64, mm: f64, to: f64, more: impl FnOnce(&mut Drawing)) -> File {
    let (c, cut) = ([190.0, 210.0], 0.3);
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, 150.0, 340.0 - cut, 150.0],
        [340.0 - cut, 150.0, 340.0, 150.0 + cut],
        [340.0, 150.0 + cut, 340.0, 270.0],
        [340.0, 270.0, 100.0, 270.0],
        [100.0, 270.0, 100.0, 150.0],
    ]);
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.solid.push([440.0, 150.0 + cut, 470.0, 150.0 + cut]);
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 2.0 * r / 3.0, c, r, ALL).words("THRU"),
        across(mm, 100.0, to, 130.0),
        down(20.0, c[1], 270.0, 80.0),
        across(79.9, 100.0, 340.0 - cut, 120.0),
        down(39.9, 150.0 + cut, 270.0, 360.0),
    ]);
    more(&mut d);
    let file = opened(&d.file());
    let larger = small(&file).and_then(|s| s.larger(&file));
    let larger = larger.expect("a small side, and all views show the same");
    assert!(larger.drawing.larger.is_some_and(|by| by > 4.0));
    larger
}

/// What decides is the distance on paper, however large the sheet is looked at.
#[test]
fn a_very_small_hole_keeps_its_mark_on_a_sheet_that_is_looked_at_larger() {
    let plan = planned(&tiny(0.3, 29.9, 190.0 - 0.3, |_| ()));
    let all = marks(&plan);
    // The one from the left, and the one up and down, which goes to the middle.
    assert_eq!(all.len(), 2, "{:?}", plan.assumed);
    assert!(all[0].contains("is taken to the edge"), "{all:?}");
    assert!(all[0].contains("it is 30 mm, and 29.9 mm when"), "{all:?}");
    assert_eq!(middles(&plan)[0][0], "{3} / 2 + {4}");
}

/// Both fit on paper, and on the larger sheet the line stands beside the middle: the middle still gets its place.
#[test]
fn a_line_that_fits_both_gives_the_middle_its_place_on_a_larger_sheet() {
    let plan = planned(&tiny(0.15, 30.0, 190.0 - 0.15, |_| ()));
    let all = marks(&plan);
    // The length up and down ends at the hole too.
    assert_eq!(all.len(), 2, "{:?}", plan.assumed);
    assert!(all[0].starts_with("{4} is taken to the edge"), "{all:?}");
    assert_eq!(middles(&plan)[0][0], "{3} / 2 + {4}");
}

/// The edge of another hole 0.6 points beside that of the hole is so near on paper that the length can be about it, on the larger sheet too.
#[test]
fn what_stands_beside_the_edge_is_as_near_on_a_larger_sheet() {
    let file = tiny(30.0, 20.0, 160.0, |d| {
        let (c, r) = ([166.6, 255.0], 6.0);
        d.arcs.push([c[0], c[1], r, 0.0, TAU]);
        for off in [-r, r] {
            d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
        }
        d.sizes.extend([
            round("diameter", 4.0, c, r, ALL).words("THRU"),
            across(22.2, 100.0, c[0], 290.0),
            down(5.0, c[1], 270.0, 90.0),
        ]);
    });
    assert_eq!(asked(&file), NO_SIZE);
}

/// On a sheet in inches both values are in inches, as the number on the drawing is.
#[test]
fn the_mark_has_the_unit_of_the_sheet() {
    let mut d = Drawing::new();
    let (c, r) = ([190.0, 210.0], 0.3);
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    // 60 points for an inch.
    d.sizes.extend([
        across(4.0, 100.0, 340.0, 300.0),
        down(2.0, 150.0, 270.0, 60.0),
        across(0.5, 440.0, 470.0, 300.0),
        round("diameter", 0.01, c, r, ALL).words("THRU"),
        across(1.495, 100.0, c[0] - r, 130.0),
        down(1.0, c[1], 270.0, 80.0),
    ]);
    let mut file = d.file();
    file["drawing"]["unit"] = json!("inch");
    for one in file["dimensions"].as_array_mut().unwrap() {
        one["unit"] = json!("inch");
    }
    let plan = planned(&opened(&file));
    let all = marks(&plan);
    assert_eq!(all.len(), 2, "{:?}", plan.assumed);
    assert!(
        all[0].contains("it is 1.5 in, and 1.495 in when"),
        "{all:?}"
    );
}

/// A block of 60 x 40 x 20 mm from above and as a section, three points for a mm. Its hole of 20 mm has a chamfer of 1 mm at the mouth,
/// which the builder takes out of the view before it looks for places. In line with the mouth a hole of 6 mm has its edge.
fn mouth() -> Value {
    let (x, y, top, low) = (100.0, 60.0, 240.0, 300.0);
    let (seat, hole) = ([175.0, y + 75.0], [175.0 + 33.0 + 9.0, y + 15.0]);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 180.0, y + 120.0));
    d.solid.extend(box_of(x, top, x + 180.0, low));
    d.arcs
        .extend([30.0, 33.0].map(|r| [seat[0], seat[1], r, 0.0, TAU]));
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, TAU]);
    for side in [-1.0, 1.0] {
        let half: [L; 2] = [[30.0, low, 30.0, top + 3.0], [30.0, top + 3.0, 33.0, top]];
        d.solid
            .extend(half.map(|l| [seat[0] + side * l[0], l[1], seat[0] + side * l[2], l[3]]));
        let wall = hole[0] + side * 9.0;
        d.dashed.push([wall, top, wall, low]);
    }
    d.solid
        .push([seat[0] - 30.0, top + 3.0, seat[0] + 30.0, top + 3.0]);
    let hatch = |i: f64| [x + 6.0 * i, low - 2.0, x + 6.0 * i + 8.0, low - 10.0];
    d.thin.extend((1..6).map(|i| hatch(f64::from(i))));
    d.sizes.extend([
        across(60.0, x, x + 180.0, 340.0),
        down(20.0, top, low, 60.0),
        down(40.0, y, y + 120.0, 60.0),
        across(25.0, x, seat[0], 40.0),
        down(25.0, y, seat[1], 80.0),
        down(5.0, y, hole[1], 300.0),
        round("diameter", 20.0, seat, 30.0, ALL).words("THRU"),
        round("diameter", 6.0, hole, 9.0, ALL).words("THRU"),
        // To the outermost point of the mouth, which is that of the small hole too.
        across(36.0, x, 208.0, 50.0),
    ]);
    d.notes.push(("1 X 45°", "other", [206.0, top + 1.0]));
    d.file()
}

#[test]
fn a_size_at_the_mouth_of_another_hole_is_not_led_on() {
    assert_eq!(asked(&opened(&mouth())), NO_SIZE);
}

/// A hole of M8 whose dashed sign has its outermost point where the edge of the hole of 20 mm is. Its drill ends 1.8 points beside it.
#[test]
fn a_size_at_the_sign_of_a_thread_is_not_led_on() {
    let sheet = |signed: bool| {
        let (c, tap) = ([190.0, 210.0], [172.0, 255.0]);
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
        d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
        for (at, r) in [(c, 30.0), (tap, 10.2)] {
            d.arcs.push([at[0], at[1], r, 0.0, TAU]);
            for off in [-r, r] {
                d.dashed.push([440.0, at[1] + off, 470.0, at[1] + off]);
            }
        }
        if signed {
            d.dashed_arcs.push([tap[0], tap[1], 12.0, 0.0, TAU]);
        }
        d.sizes.extend([
            across(80.0, 100.0, 340.0, 300.0),
            down(40.0, 150.0, 270.0, 60.0),
            across(10.0, 440.0, 470.0, 300.0),
            round("diameter", 20.0, c, 30.0, ALL).words("THRU"),
            across(20.0, 100.0, 160.0, 130.0),
            down(20.0, c[1], 270.0, 80.0),
            across(24.0, 100.0, tap[0], 290.0),
            down(5.0, tap[1], 270.0, 90.0),
        ]);
        d.notes
            .push(("M8 THRU", "thread", [tap[0] + 8.0, tap[1] - 8.0]));
        asked(&opened(&d.file()))
    };
    assert!(sheet(false).contains("{3} / 2 + {4}"), "{}", sheet(false));
    assert_eq!(sheet(true), NO_SIZE);
}
