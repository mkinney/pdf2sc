//! A view that is as wide as the page, and the frame of the sheet (#385): the one has sizes on it, the other one has none and stands
//! around everything else. The sheets are made up, 5 points for a mm, on a page of 1190.551 x 841.89 points.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use common::{asked, built, set, size};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::sketches::Sketches;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const WIDE: &str = "a shape as wide as the page";

/// How wide and high the lines of each sketch are, in mm.
fn sketched(file: &Value) -> Vec<[f64; 2]> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let Some(all) = Sketches::new(&file, false) else {
        return Vec::new();
    };
    let long = |sketch: &Value| {
        let spots = sketch["points"].as_array().unwrap();
        let curves = sketch["curves"].as_array().unwrap().iter();
        let lines = curves.filter(|c| c["type"] == "line");
        let ends: Vec<&Value> = lines
            .flat_map(|l| [&l["a"], &l["b"]])
            .map(|n| &spots[n.as_u64().unwrap() as usize]["pos"])
            .collect();
        [0, 1].map(|k| {
            let all = ends.iter().map(|p| p[k].as_f64().unwrap());
            (all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)).round()
        })
    };
    let all = all.features(5).0;
    all.iter().map(|f| long(&f["sketch"])).collect()
}

/// A plate of 222 x 130 mm with a step and a hole, which fills the page.
fn plate() -> Drawing {
    let step: [L; 6] = [
        [40.0, 90.0, 640.0, 90.0],
        [640.0, 90.0, 640.0, 240.0],
        [640.0, 240.0, 1150.0, 240.0],
        [1150.0, 240.0, 1150.0, 740.0],
        [1150.0, 740.0, 40.0, 740.0],
        [40.0, 740.0, 40.0, 90.0],
    ];
    Drawing {
        solid: step.to_vec(),
        arcs: vec![[340.0, 440.0, 50.0, 0.0, TAU]],
        sizes: vec![
            across(222.0, 40.0, 1150.0, 770.0),
            down(130.0, 90.0, 740.0, 30.0),
            across(120.0, 40.0, 640.0, 70.0),
            down(100.0, 240.0, 740.0, 1165.0),
            across(60.0, 40.0, 340.0, 780.0),
            down(60.0, 440.0, 740.0, 20.0),
            round("diameter", 20.0, [340.0, 440.0], 50.0, [0.5, 2.5, 4.5]),
        ],
        ..Drawing::new()
    }
}

fn frame() -> [L; 4] {
    box_of(12.0, 12.0, 1178.0, 829.0)
}

/// Three lines that stand on the lower right corner of the frame.
fn title_block() -> [L; 3] {
    [
        [900.0, 829.0, 900.0, 790.0],
        [900.0, 790.0, 1178.0, 790.0],
        [1040.0, 829.0, 1040.0, 790.0],
    ]
}

#[test]
fn a_shape_with_sizes_on_it_is_a_view_however_wide_it_is() {
    let none = plate();
    let mut framed = plate();
    framed.solid.extend(frame());
    let mut titled = framed.clone();
    titled.solid.extend(title_block());
    for sheet in [none, framed, titled] {
        let file = sheet.file();
        assert_eq!(sketched(&file), [[222.0, 130.0]]);
        asked(&file, "only one view");
    }
    // A flat plate is built from a file that has its outline and no frame.
    let mut file = plate().file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    built(&file, "a flat plate of");
}

/// The lines that lead to a size close nothing: they stand at the place of a hole, or of a view in the frame, and give the shape
/// around it no place there.
#[test]
fn the_lines_that_lead_to_a_size_are_no_places_of_a_shape() {
    let mut sheet = plate();
    sheet.solid.push([340.0, 444.0, 340.0, 735.0]);
    assert_eq!(sketched(&sheet.file()), [[222.0, 130.0]]);
    sheet.solid = [&frame()[..], &box_of(300.0, 300.0, 700.0, 500.0)[..]].concat();
    sheet.solid.push([300.0, 504.0, 300.0, 545.0]);
    sheet.solid.push([700.0, 504.0, 700.0, 545.0]);
    sheet.arcs.clear();
    sheet.sizes = vec![
        across(80.0, 300.0, 700.0, 540.0),
        across(233.2, 12.0, 1178.0, 835.0),
    ];
    asked(&sheet.file(), WIDE);
}

/// Each end can have its place by another size, and a round end by its radius.
#[test]
fn several_sizes_can_reach_from_end_to_end() {
    let mut chain = plate();
    chain.sizes.remove(0);
    chain.sizes.push(across(102.0, 640.0, 1150.0, 770.0));
    assert_eq!(sketched(&chain.file()), [[222.0, 130.0]]);
    let mut slot = Drawing::new();
    slot.solid = vec![[190.0, 300.0, 1000.0, 300.0], [190.0, 600.0, 1000.0, 600.0]];
    slot.arcs = vec![
        [190.0, 450.0, 150.0, TAU / 4.0, TAU / 2.0],
        [1000.0, 450.0, 150.0, -TAU / 4.0, TAU / 2.0],
    ];
    slot.sizes = vec![
        across(162.0, 190.0, 1000.0, 650.0),
        round("radius", 30.0, [190.0, 450.0], 150.0, [2.5, 3.0, 3.5]),
        round("radius", 30.0, [1000.0, 450.0], 150.0, [-0.5, 0.0, 0.5]),
    ];
    assert_eq!(sketched(&slot.file()).len(), 1);
}

#[test]
fn a_frame_is_no_view() {
    // Nothing is in it, and nothing says how large it is.
    let mut empty = plate();
    empty.solid = [&frame()[..], &title_block()[..]].concat();
    empty.arcs.clear();
    let mut file = empty.file();
    file["dimensions"] = json!([]);
    assert!(sketched(&file).is_empty());
    // A view stands in it.
    let mut one = plate();
    one.solid = [&frame()[..], &box_of(300.0, 300.0, 700.0, 500.0)[..]].concat();
    one.arcs.clear();
    one.sizes = vec![
        across(80.0, 300.0, 700.0, 540.0),
        down(40.0, 300.0, 500.0, 260.0),
    ];
    assert_eq!(sketched(&one.file()), [[80.0, 40.0]]);
}

/// A size was read at the frame: then nobody can tell, for what is inside has sizes of its own and no place on it.
#[test]
fn a_frame_with_a_size_at_it_around_a_view_stays_a_question() {
    let mut sheet = plate();
    sheet.solid = [&frame()[..], &box_of(300.0, 300.0, 700.0, 500.0)[..]].concat();
    sheet.arcs = vec![[500.0, 400.0, 50.0, 0.0, TAU]];
    sheet.sizes = vec![
        across(80.0, 300.0, 700.0, 540.0),
        down(40.0, 300.0, 500.0, 260.0),
        across(40.0, 300.0, 500.0, 560.0),
        round("diameter", 20.0, [500.0, 400.0], 50.0, [0.5, 2.5, 4.5]),
        across(233.2, 12.0, 1178.0, 835.0),
    ];
    let file = sheet.file();
    asked(&file, WIDE);
    assert!(!sketched(&file).contains(&[233.0, 163.0]));
    // The ring is an end view: its size alone does the same.
    sheet.solid = frame().to_vec();
    sheet.sizes.drain(..3);
    sheet.sizes.reverse();
    asked(&sheet.file(), WIDE);
}

#[test]
fn without_a_size_from_end_to_end_nobody_can_tell() {
    let mut sheet = plate();
    sheet.sizes.remove(0);
    sheet.sizes.remove(0);
    sheet.sizes.truncate(1);
    asked(&sheet.file(), WIDE);
}
