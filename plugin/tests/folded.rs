//! The views of a part that could not be made, folded round one corner (#360). All sheets are made up, 4 points for a mm.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::sketches::{Called, Sketches};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, TAU};

/// A block of 100 x 60 x 20 with a step in its corner: the front view, what stands above or below it, and what stands at its right.
/// In the front view the step is at the upper left.
fn block(above: bool) -> Drawing {
    let edge = if above { 0.0 } else { 380.0 };
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(100.0, edge, 500.0, edge + 80.0),
        box_of(560.0, 100.0, 640.0, 340.0),
    ];
    // The step is 30 long and 24 deep: 120 and 96 points. Only a mark near one corner of each view says which way it lies.
    let marks = [
        [220.0, 100.0, 220.0, 196.0],
        [100.0, 196.0, 220.0, 196.0],
        [220.0, edge, 220.0, edge + 20.0],
        [100.0, edge + 20.0, 220.0, edge + 20.0],
        [560.0, 196.0, 580.0, 196.0],
        [580.0, 196.0, 580.0, 100.0],
    ];
    Drawing {
        solid: [views.concat(), marks.to_vec()].concat(),
        sizes: vec![
            across(100.0, 100.0, 500.0, 360.0),
            down(60.0, 100.0, 340.0, 60.0),
            across(20.0, 560.0, 640.0, 360.0),
        ],
        ..Drawing::new()
    }
}

fn sketches(sheet: &Drawing, projection: Option<&str>) -> Sketches {
    let mut file = sheet.file();
    file["drawing"]["projection"] = json!(projection);
    Sketches::new(&read(file.to_string().as_bytes()).ok().unwrap(), false).unwrap()
}

/// Of each sketch the name, the plane, and where its points begin and end along both ways.
fn placed(all: &Sketches) -> Vec<(String, String, [f64; 4])> {
    let one = |f: &Value| {
        let points = f["sketch"]["points"].as_array().unwrap();
        // The first one is the origin of the sketch.
        let at = |k: usize| {
            points[1..]
                .iter()
                .map(move |p| p["pos"][k].as_f64().unwrap())
        };
        let low = |k| at(k).fold(f64::MAX, f64::min);
        let high = |k| at(k).fold(f64::MIN, f64::max);
        let plane = &f["plane"];
        let plane = match plane["type"].as_str().unwrap() {
            "origin" => plane["name"].as_str().unwrap().to_string(),
            _ => format!(
                "{} + {}",
                plane["base"]["name"].as_str().unwrap(),
                plane["distance"].as_str().unwrap()
            ),
        };
        let name = f["name"].as_str().unwrap().to_string();
        (name, plane, [low(0), low(1), high(0), high(1)])
    };
    all.features(3).0.iter().map(one).collect()
}

fn is(one: &(String, String, [f64; 4]), name: &str, plane: &str, at: [f64; 4]) {
    assert!(
        one.0.contains(name) && one.0.ends_with("(no part)"),
        "{one:?}"
    );
    assert_eq!(one.1, plane, "{one:?}");
    let same = one.2.iter().zip(at).all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(same, "{one:?}, not {at:?}");
}

/// Whether a sketch has a point here.
fn has(all: &Sketches, n: usize, at: [f64; 2]) -> bool {
    let sketch = &all.features(3).0[n]["sketch"];
    let points = sketch["points"].as_array().unwrap();
    points[1..]
        .iter()
        .any(|p| (0..2).all(|k| (p["pos"][k].as_f64().unwrap() - at[k]).abs() < 1e-6))
}

#[test]
fn in_third_angle_projection_the_views_meet_at_one_corner() {
    let all = sketches(&block(true), Some("third"));
    let views = placed(&all);
    // From left to right and from above: the view from above is the first one. On XZ the second way is that of -Z.
    is(
        &views[0],
        "View 1, from above",
        "XY",
        [0.0, 0.0, 100.0, 20.0],
    );
    is(
        &views[1],
        "View 2, from the front",
        "XZ",
        [0.0, -60.0, 100.0, 0.0],
    );
    is(
        &views[2],
        "View 3, from the right",
        "YZ",
        [0.0, 0.0, 20.0, 60.0],
    );
    // The mark of each view: at the upper left on the front, at the back from above, at the front from the right.
    assert!(has(&all, 0, [30.0, 15.0]));
    assert!(has(&all, 1, [30.0, -36.0]));
    assert!(has(&all, 2, [5.0, 36.0]));
    assert_eq!(all.begins(), Some(0.0));
}

#[test]
fn in_first_angle_projection_they_are_seen_from_the_other_side() {
    let all = sketches(&block(false), Some("first"));
    let views = placed(&all);
    is(
        &views[0],
        "View 1, from the front",
        "XZ",
        [0.0, -60.0, 100.0, 0.0],
    );
    is(
        &views[1],
        "View 2, from above",
        "XY",
        [0.0, 0.0, 100.0, 20.0],
    );
    is(
        &views[2],
        "View 3, from the left",
        "YZ",
        [0.0, 0.0, 20.0, 60.0],
    );
    // From the left the back of the part is at the left of the paper.
    assert!(has(&all, 2, [15.0, 36.0]));
}

#[test]
fn a_projection_that_the_sheet_does_not_say_is_told() {
    let said = |projection| {
        let all = sketches(&block(false), projection);
        all.of_views()
            .iter()
            .map(|r| r[0].clone())
            .collect::<Vec<_>>()
    };
    let one = "The 3 views were taken as those of one part";
    assert_eq!(said(Some("first")), [one]);
    let assumed = "Assumed: first-angle projection, which the drawing does not say";
    assert_eq!(said(None), [one, assumed]);
}

/// The side that is drawn from the left and from the right stands at both ends of the part.
#[test]
fn two_opposite_sides_do_not_lie_on_each_other() {
    let mut sheet = block(true);
    sheet.solid.extend(box_of(0.0, 100.0, 80.0, 340.0));
    let views = placed(&sketches(&sheet, Some("third")));
    is(
        &views[0],
        "View 1, from the left",
        "YZ",
        [0.0, 0.0, 20.0, 60.0],
    );
    is(
        &views[3],
        "from the right",
        "YZ + 100 mm",
        [0.0, 0.0, 20.0, 60.0],
    );
}

/// Two plates that have nothing in common, each with its own sizes, and the first one with a side view.
#[test]
fn a_second_part_stands_beside_the_first_with_its_own_name() {
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(540.0, 100.0, 580.0, 340.0),
        box_of(200.0, 460.0, 400.0, 560.0),
    ];
    let sheet = Drawing {
        solid: views.concat(),
        sizes: vec![
            across(100.0, 100.0, 500.0, 80.0),
            down(60.0, 100.0, 340.0, 60.0),
            across(50.0, 200.0, 400.0, 580.0),
            down(25.0, 460.0, 560.0, 160.0),
        ],
        ..Drawing::new()
    };
    let all = sketches(&sheet, Some("third"));
    let views = placed(&all);
    is(
        &views[0],
        "Part 1, view 1, from the front",
        "XZ",
        [0.0, -60.0, 100.0, 0.0],
    );
    is(
        &views[1],
        "Part 2, view 2, from the front",
        "XZ",
        [120.0, -25.0, 170.0, 0.0],
    );
    assert!(
        views[2].0.contains("part 1, view 3") || views[2].0.contains("Part 1, view 3"),
        "{views:?}"
    );
    let row = &all.of_views()[0];
    assert_eq!(
        row[0],
        "The sheet seems to show 2 parts, each with its own sketches"
    );
    assert!(row[1].contains("each has its own sizes"), "{row:?}");
}

/// One view stays where it is on the sheet, so that it lies on the picture of the drawing.
#[test]
fn one_view_is_not_folded() {
    let sheet = Drawing {
        solid: box_of(100.0, 100.0, 500.0, 340.0).to_vec(),
        sizes: vec![across(100.0, 100.0, 500.0, 80.0)],
        ..Drawing::new()
    };
    let all = sketches(&sheet, None);
    assert_eq!(placed(&all)[0].1, "XY");
    assert_eq!(all.begins(), None);
    assert!(all.of_views().is_empty());
}

/// Hardly anybody draws a view from below.
#[test]
fn a_sheet_that_does_not_say_its_projection_shows_the_part_from_above() {
    for above in [true, false] {
        let all = sketches(&block(above), None);
        let plan = usize::from(!above);
        assert!(placed(&all)[plan].0.contains("from above"));
        let name = if above { "third" } else { "first" };
        assert!(all.of_views()[1][0].starts_with(&format!("Assumed: {name}-angle")));
    }
}

/// The dimensions of the drawing (#359) on the planes of the views: a size runs the right way on a view that is drawn turned round, what it
/// measures is as long as it says, and what stays is the corner that the views have in common.
#[test]
fn a_folded_view_has_its_sizes_and_keeps_the_common_corner() {
    for above in [true, false] {
        let mut sheet = block(above).file();
        sheet["drawing"]["projection"] = json!(if above { "third" } else { "first" });
        let file = read(sheet.to_string().as_bytes()).ok().unwrap();
        let names = (0..file.dimensions.len()).map(|i| Some(format!("size_{i}")));
        let called = Called {
            names: names.collect(),
            ..Called::default()
        };
        let all = Sketches::new(&file, false)
            .unwrap()
            .with_sizes(&file, called);
        assert_eq!(all.told().drives, 3, "all sizes drive");
        let mut long = Vec::new();
        for f in all.features(3).0 {
            let points = f["sketch"]["points"].as_array().unwrap();
            let at = |i: &Value, k: usize| {
                points[i.as_u64().unwrap() as usize]["pos"][k]
                    .as_f64()
                    .unwrap()
            };
            let corner = points[1..].iter().find(|p| {
                let is = |k: usize| p["pos"][k].as_f64().unwrap().abs() < 1e-6;
                is(0) && is(1)
            });
            assert_eq!(corner.expect("the common corner")["fixed"], true, "{f}");
            for c in f["sketch"]["constraints"].as_array().unwrap() {
                let k = match c["type"].as_str().unwrap() {
                    "distance_x" => 0,
                    "distance_y" => 1,
                    _ => continue,
                };
                let value = c["value"].as_f64().unwrap();
                assert!(
                    (at(&c["q"], k) - at(&c["p"], k) - value).abs() < 1e-6,
                    "{c}"
                );
                long.push(value);
            }
        }
        long.sort_by(f64::total_cmp);
        assert_eq!(long, [20.0, 60.0, 100.0]);
    }
}

/// A rounded corner whose lines end a little beside its arc, as each line of a picture does, with a hole on the same middle: SolidCraft marked
/// such a sketch as broken, because the ends of the arc were not as far from its middle.
#[test]
fn an_arc_round_a_hole_is_sound_on_each_plane() {
    for projection in ["third", "first"] {
        let mut sheet = block(true);
        // The upper right corner of the view from the side, which first-angle projection shows from the other side.
        sheet.solid.retain(|l| *l != [560.0, 100.0, 640.0, 100.0]);
        sheet.solid.retain(|l| *l != [640.0, 100.0, 640.0, 340.0]);
        sheet.solid.push([560.0, 100.0, 620.05, 100.04]);
        sheet.solid.push([640.0, 120.06, 640.0, 340.0]);
        let mut file = sheet.file();
        file["drawing"]["projection"] = json!(projection);
        let arcs = json!([
            [620.0, 120.0, 20.0, -FRAC_PI_2, FRAC_PI_2],
            [620.0, 120.0, 8.0, 0.0, TAU]
        ]);
        file["drawing"]["lines"][0]["arcs"] = arcs;
        let all = Sketches::new(&read(file.to_string().as_bytes()).ok().unwrap(), false).unwrap();
        let mut seen = 0;
        for f in all.features(3).0 {
            let points = f["sketch"]["points"].as_array().unwrap();
            let at = |i: &Value| {
                let pos = &points[i.as_u64().unwrap() as usize]["pos"];
                [0, 1].map(|k| pos[k].as_f64().unwrap())
            };
            let arcs = f["sketch"]["curves"].as_array().unwrap().iter();
            for c in arcs.filter(|c| c["type"] == "arc") {
                let [m, a, b] = ["c", "a", "b"].map(|e| at(&c[e]));
                let far = |p: [f64; 2]| (p[0] - m[0]).hypot(p[1] - m[1]);
                assert!((far(a) - far(b)).abs() < 1e-9, "{c}");
                // Counter-clockwise from its first end it is a quarter, and not the other three.
                let cross = (a[0] - m[0]) * (b[1] - m[1]) - (a[1] - m[1]) * (b[0] - m[0]);
                assert!(cross > 0.0, "{projection}: {c}");
                seen += 1;
            }
        }
        assert_eq!(seen, 1);
    }
}
