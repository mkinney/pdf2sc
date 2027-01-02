//! A made-up sheet that does not name its projection, and whose lines fit both (#636).
//! With SolidCraft itself: ci/test_laid.py, the sheets of tests/sheets/usual.py.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::ask::Question;
use crate::named_tests::by_symbols;
use crate::part::Why;
use crate::points::ROW;
use crate::report::Report;
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tests::read_from;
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
    // The design has it among its parameters.
    let mut design = json!({"params": []});
    usual.unit.put(&mut design);
    let its = &design["text_params"][1];
    assert_eq!(its["name"], "drawing_projection");
    assert_eq!(its["text"], "third angle");
    let note = its["comment"].as_str().expect("a note");
    assert!(note.starts_with("?? check this: third-angle"), "{note}");
}

/// It can turn the whole part into its mirror image, so the first line begins with it and the first row is its own, also when a size is
/// doubtful. It is there once.
#[test]
fn the_first_line_and_the_first_row_say_it() {
    let doubt = |r: &mut Read| {
        let ask = Question::new("is it 20?", "The number is not clear.");
        r.doubts.insert(3, vec![ask]);
    };
    for is_doubtful in [false, true] {
        let change = |r: &mut Read| {
            if is_doubtful {
                doubt(r)
            }
        };
        let usual = made(&block(), "inch", Doubt::Build, change).map_err(|w| w.rule);
        let usual = usual.expect("a part");
        assert_eq!(usual.built.params.asked.len(), usize::from(is_doubtful));
        let mut report = Report::of_a_file();
        report.part(&usual);
        let out = report.json();
        let line = out["summary"].as_str().expect("a line");
        let begins = format!("Built in {USUAL}. Next: check the points below");
        assert!(line.starts_with(&begins), "{line}");
        let rows = out["items"].as_array().expect("rows").iter();
        let rows: Vec<&str> = rows.filter_map(|i| i["title"].as_str()).collect();
        let row = format!("Assumed: {USUAL}");
        assert!(row.chars().count() <= ROW && rows[0] == row, "{rows:?}");
        assert_eq!(rows.iter().filter(|r| r.contains(USUAL)).count(), 1);
        assert_eq!(rows.iter().any(|r| r.contains("is it 20?")), is_doubtful);
        let again = |t: &String| assumed(t, &usual.built.params);
        assert!(
            !usual
                .built
                .assumed
                .iter()
                .filter_map(again)
                .any(|r| r == row)
        );
    }
}

/// Through the reader: one symbol is an answer, and both are none, one over the other or side by side.
#[test]
fn a_sheet_with_the_symbols_of_both_angles_names_both() {
    let (at, over, beside) = ([700.0, 510.0], [730.0, 550.0], [750.0, 510.0]);
    for (all, names_both) in [
        (vec![(at, true)], false),
        (vec![(at, true), (over, true)], false),
        (vec![(at, true), (over, false)], true),
        (vec![(at, true), (beside, false)], true),
    ] {
        let read = read_from(by_symbols(&all));
        assert_eq!(read.guesses.names_both_angles, names_both, "{all:?}");
        let has_one = read.file.drawing.projection.is_some();
        assert_eq!(has_one, !names_both, "{all:?}");
    }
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
