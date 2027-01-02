//! What is missing, measured from the lines or asked for (#201, #188), on the made-up plate of one_plate_tests.rs without some
//! of its sizes.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::one_plate_tests::{changed, sheet, volume};
use crate::part::{Built, Why};
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, tried};
use pdf2sc_plugin::file::read;
use std::f64::consts::{FRAC_PI_2, PI};

/// The places of the hole and of the window are missing, and how large the hole is: nothing measures a round by itself. The size at the
/// thin line of the third view is gone too, or that would be the first reason.
fn as_read(told: &str) -> Read {
    let mut file = read(&sheet()).expect("a file");
    file.unread = Some(Vec::new());
    file.texts.push(told.into());
    for i in [10, 8, 7, 6, 5, 4, 3, 2] {
        file.dimensions.remove(i);
    }
    Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    }
}

fn made(typed: Answers, told: &str) -> Result<Built, Why> {
    tried(as_read(told), typed, &[]).1.map(|t| t.built)
}

const BUILD: Answers = Answers {
    thickness: Some(10.0),
    doubt: Doubt::Build,
};
const STOP: Answers = Answers {
    thickness: Some(10.0),
    doubt: Doubt::Stop,
};

/// The plate is asked about first: what is missing in it counts only when it is one.
#[test]
fn with_stop_the_plate_is_the_question() {
    let why = made(STOP, "").err().expect("a question");
    let rule =
        "views that make no part, and one of them could be a flat plate that says how thick it is";
    assert_eq!(why.rule, rule);
}

#[test]
fn with_build_they_are_in_the_part_and_each_is_marked() {
    let built = made(BUILD, "").map_err(|w| w.rule).expect("a part");
    assert!((built.solid.volume() / volume(10.0) - 1.0).abs() < 1e-3);
    let all = built.params.all.iter();
    let marked = all.filter_map(|p| p["comment"].as_str());
    let is = |c: &&str| c.starts_with("?? check this:") && c.contains("measured from the lines");
    assert_eq!(marked.filter(is).count(), 7);
    let asks = built.params.checks.iter();
    let asks = asks.filter(|c| c.ask.starts_with("measured "));
    assert_eq!(asks.count(), 7);
}

#[test]
fn nothing_is_measured_on_a_sheet_that_forbids_it() {
    let (rows, made) = tried(as_read("DO NOT SCALE DRAWING"), BUILD, &[]);
    let why = made.err().expect("no part");
    assert_eq!(why.rule, "a circle without a size");
    let end =
        "it was not taken from the lines, because on the drawing stands \"DO NOT SCALE DRAWING\".";
    assert!(why.about.ends_with(end), "{}", why.about);
    // Of what was typed there is a row, and none of what was not measured.
    assert_eq!(rows.len(), 1, "{rows:#?}");
}

/// The round end of a slot that is open at one side is half as large as the slot is wide (#420). That is no measuring, so the sheet
/// can forbid it, and the report says what was taken.
#[test]
fn the_end_of_an_open_slot_is_named_as_half_of_its_width() {
    // 90 x 55 x 12 mm, 3 points for a mm. The slot is 10 wide and begins 50 mm from the left.
    let [x, y, right, low] = [100.0, 100.0, 370.0, 265.0];
    let [c, a, b] = [265.0, 167.5, 197.5];
    let mut d = Drawing::new();
    d.solid.extend([
        [x, y, right, y],
        [x, low, right, low],
        [x, y, x, low],
        [right, y, right, a],
        [right, b, right, low],
        [c, a, right, a],
        [c, b, right, b],
        [480.0, a, 516.0, a],
        [480.0, b, 516.0, b],
    ]);
    d.solid.extend(box_of(480.0, y, 516.0, low));
    d.arcs.push([c, 182.5, 15.0, FRAC_PI_2, PI]);
    d.sizes.extend([
        across(90.0, x, right, 310.0),
        down(55.0, y, low, 60.0),
        across(12.0, 480.0, 516.0, 310.0),
        across(55.0, x, c, 290.0),
        down(27.5, y, 182.5, 80.0),
        down(10.0, a, b, 420.0),
    ]);
    let bytes = changed(&d, |_| {});
    for words in ["", "DO NOT SCALE DRAWING"] {
        let mut its = as_read("");
        its.file = read(&bytes).expect("a file");
        its.file.unread = Some(Vec::new());
        its.file.texts.push(words.into());
        let made = tried(its, Answers::default(), &[]).1;
        let made = made.map_err(|w| w.about).expect("a part");
        let slot = 35.0 * 10.0 + 25.0 * FRAC_PI_2;
        let right = 12.0 * (90.0 * 55.0 - slot);
        assert!((made.built.solid.volume() / right - 1.0).abs() < 1e-3);
        let line = made.guesses.line(None, 240).expect("a guess");
        let is = "Built, but 1 radius was missing: it is taken as half of a width.";
        assert_eq!(line, is);
        let rows = made.guesses.rows(None).items();
        let row = "Guess: 1 radius taken as half of a width";
        assert!(rows.iter().any(|r| r["title"] == row), "{rows:#?}");
    }
}

/// All that is missing is said at once.
#[test]
fn a_thickness_that_is_missing_too_is_said_with_the_list() {
    // 100 x 60 mm, 3 points for a mm, with a hole of 10 mm. Of two smaller ones no text says anything.
    let mut d = Drawing::new();
    let whole = std::f64::consts::TAU;
    d.solid.extend(box_of(100.0, 100.0, 400.0, 280.0));
    for [x, y, r] in [
        [160.0, 130.0, 15.0],
        [340.0, 145.0, 9.0],
        [190.0, 250.0, 9.0],
    ] {
        d.arcs.push([x, y, r, 0.0, whole]);
    }
    d.thin.push([100.0, 320.0, 400.0, 320.0]);
    d.sizes.extend([
        across(100.0, 100.0, 400.0, 320.0),
        down(60.0, 100.0, 280.0, 60.0),
        round("diameter", 10.0, [160.0, 130.0], 15.0, [0.3, 2.4, 4.5]),
        across(20.0, 100.0, 160.0, 340.0),
        down(10.0, 100.0, 130.0, 40.0),
    ]);
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let ask = |thickness: Option<f64>| {
        let mut read = as_read("");
        read.file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
        read.file.unread = Some(Vec::new());
        let typed = Answers {
            thickness,
            doubt: Doubt::Stop,
        };
        let (rows, made) = tried(read, typed, &[]);
        (rows, made.err().expect("a question"))
    };
    let (_, why) = ask(None);
    let rule = "sizes that no text gives, and the lines of the drawing show them";
    assert_eq!(why.rule, rule);
    let too = "How thick it is was not found either: type it too. ";
    assert!(why.about.starts_with(too), "{}", why.about);
    let (rows, why) = ask(Some(5.0));
    assert!(!why.about.contains("How thick"), "{}", why.about);
    let row = "The thickness that you typed, 5 mm: type it again then";
    assert!(rows.iter().any(|r| r[0] == row), "{rows:#?}");
}
