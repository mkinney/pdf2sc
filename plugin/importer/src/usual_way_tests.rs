//! A made-up sheet that does not name its projection, and whose lines fit both (#636).
//! With SolidCraft itself: ci/test_laid.py, the sheets of tests/sheets/usual.py.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::part::Why;
use crate::points::ROW;
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, Tried, tried};
use crate::usual_way::USUAL;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::Projection;
use serde_json::json;
use std::f64::consts::{FRAC_PI_4, TAU};

/// A block of 60 x 40 x 30 with a hole of 8 that goes down through it, 20 from the left and 12 from the front; 3 points for one. In the other
/// projection it is the mirror image.
fn block() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(200.0, 250.0, 380.0, 340.0));
    d.solid.extend(box_of(200.0, 100.0, 380.0, 220.0));
    d.solid.extend(box_of(430.0, 250.0, 550.0, 340.0));
    d.arcs.push([260.0, 184.0, 12.0, 0.0, TAU]);
    let wall = |x: f64| [x, 250.0, x, 340.0];
    d.dashed.extend([248.0, 272.0, 454.0, 478.0].map(wall));
    d.sizes.extend([
        across(60.0, 200.0, 380.0, 370.0),
        down(30.0, 250.0, 340.0, 170.0),
        across(40.0, 430.0, 550.0, 370.0),
        across(20.0, 200.0, 260.0, 80.0),
        down(12.0, 184.0, 220.0, 170.0),
        round("diameter", 8.0, [260.0, 184.0], 12.0, [2.2, 3.1, 4.0]),
    ]);
    d
}

/// What comes of the sheet in this unit, after this change to what was read.
fn made(
    d: &Drawing,
    unit: &str,
    doubt: Doubt,
    change: impl FnOnce(&mut Read),
) -> Result<Tried, Why> {
    let mut file = d.file();
    file["drawing"]["unit"] = json!(unit);
    file["drawing"]["projection"] = json!(null);
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
        size["unit"] = json!(unit);
    }
    let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let mut read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    change(&mut read);
    let thickness = None;
    tried(read, Answers { thickness, doubt }, &[]).1
}

fn says_it(made: &Tried) -> bool {
    made.built.assumed.iter().any(|t| t.starts_with(USUAL))
}

#[test]
fn an_inch_sheet_is_built_in_third_angle_and_says_so() {
    let usual = made(&block(), "inch", Doubt::Build, |_| ()).map_err(|w| w.rule);
    let usual = usual.expect("a part");
    let volume = 25.4_f64.powi(3) * 30.0 * (60.0 * 40.0 - FRAC_PI_4 * 64.0);
    let got = usual.built.solid.volume();
    assert!((got / volume - 1.0).abs() < 1e-3, "{got}, not {volume}");
    assert!(says_it(&usual), "{:?}", usual.built.assumed);
    assert!(!usual.guesses.is_sure(&usual.built), "the name says CHECK");
    let rows = usual.built.assumed.iter();
    let rows: Vec<String> = rows
        .filter_map(|t| assumed(t, &usual.built.params))
        .collect();
    let row = format!("Assumed: {USUAL}");
    assert!(
        rows.contains(&row) && row.chars().count() <= ROW,
        "{rows:?}"
    );
    // The design has it among its parameters.
    let mut design = json!({"params": []});
    usual.unit.put(&mut design);
    let its = &design["text_params"][1];
    assert_eq!(its["name"], "drawing_projection");
    assert_eq!(its["text"], "third angle");
    let note = its["comment"].as_str().expect("a note");
    assert!(note.starts_with("?? check this: third-angle"), "{note}");
}

#[test]
fn a_word_for_either_projection_wins_and_nothing_is_assumed() {
    let middle = |projection: Projection| {
        let put = |r: &mut Read| *r.file.drawing.projection = Some(projection);
        let made = made(&block(), "inch", Doubt::Build, put).map_err(|w| w.rule);
        let made = made.expect("a part");
        assert!(!says_it(&made));
        made.built.solid
    };
    let (third, first) = (middle(Projection::Third), middle(Projection::First));
    assert!(!crate::compare::are_one(&third, &first), "two parts");
    let usual = made(&block(), "inch", Doubt::Build, |_| ()).map_err(|w| w.rule);
    let usual = usual.expect("a part").built.solid;
    assert!(crate::compare::are_one(&usual, &third));
}

#[test]
fn what_is_no_silent_inch_sheet_stays_a_question() {
    let d = block();
    let mut cut = block();
    let hatch = [0.0, 8.0, 16.0, 24.0].map(|x| [600.0 + x, 90.0, 620.0 + x, 70.0]);
    cut.thin.extend(hatch);
    let all = [
        ("in mm", made(&d, "mm", Doubt::Build, |_| ())),
        ("stop", made(&d, "inch", Doubt::Stop, |_| ())),
        (
            "both are named",
            made(&d, "inch", Doubt::Build, |r| {
                r.guesses.names_both_angles = true
            }),
        ),
        (
            "a saved file",
            made(&d, "inch", Doubt::Build, |r| r.file.unread = None),
        ),
        ("a section", made(&cut, "inch", Doubt::Build, |_| ())),
    ];
    for (name, made) in all {
        let why = made.err().map(|why| why.rule);
        assert_eq!(why.as_deref(), Some(NO_PROJECTION), "{name}");
    }
}
