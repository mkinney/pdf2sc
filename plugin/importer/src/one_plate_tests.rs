//! One flat plate as the importer takes it by itself, or asks (#201, #188), on a made-up sheet. With SolidCraft itself: ci/asked.py.
//! Provenance: original code.

use crate::answers_tests::{common, said};
use crate::saved;
use crate::tests::StandIn;
use crate::tried::{Answers, Doubt, STOP, tried};
use common::sheet::{Drawing, across, plate_among_views, round_corner, step_in_lines};
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_4;

/// `plate_among_views`, with all sizes confirmed.
pub fn sheet() -> Vec<u8> {
    let mut file = plate_among_views().file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file.to_string().into_bytes()
}

pub fn volume(thick: f64) -> f64 {
    thick * (80.0 * 40.0 - 20.0 * 12.0 - FRAC_PI_4 * 36.0)
}

/// The sheet with all sizes confirmed, after this change to its JSON.
pub fn changed(d: &Drawing, change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    change(&mut file);
    file.to_string().into_bytes()
}

fn opened(options: Value) -> (Value, String, Vec<String>, Option<f64>) {
    opened_from(&sheet(), options)
}

pub fn opened_from(bytes: &[u8], options: Value) -> (Value, String, Vec<String>, Option<f64>) {
    let read = crate::sizes::Read {
        file: pdf2sc_plugin::file::read(bytes).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let made = tried(read, Answers::new(&options), &[]).1;
    let solid = made.ok().map(|t| t.built.solid);
    let volume = solid.as_ref().map(|s| s.volume());
    let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
    let out = saved::open(bytes, &options.to_string(), &mut host).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    (design, summary, rows, volume)
}

/// What a parameter says of the thickness.
fn comment(design: &Value) -> &str {
    let mut all = design["params"].as_array().expect("parameters").iter();
    let thick = all.find(|p| p["name"] == "thickness");
    let comment = thick.expect("the thickness")["comment"].as_str();
    comment.unwrap_or_default()
}

#[test]
fn with_stop_there_is_no_part_and_the_report_asks() {
    let (_, summary, rows, volume) = opened(json!({"how_thick": 10.0, "if_missing": STOP}));
    assert!(volume.is_none());
    let asks = "Next: is it a flat plate? Then open this file again, choose \"Build it, and mark each guess\", and leave the thickness empty.";
    assert!(summary.ends_with(asks), "{summary}");
    let first = "No part: it could be a flat plate, but the drawing does not say so.";
    assert_eq!(rows[0], first);
    let why = |r: &String| r == "Look here: One length stands at no view of the part";
    assert!(rows.iter().any(why), "{rows:#?}");
}

/// The number that is missing stands on the sheet, and nobody could read it: that is what to look at first.
#[test]
fn beside_a_number_that_cannot_be_read_the_report_does_not_ask() {
    let mut file = pdf2sc_plugin::file::read(&sheet()).expect("a file");
    // Without the size at the thin line of the third view, which would be the first reason.
    file.dimensions.pop();
    file.unusable.push(pdf2sc_plugin::unusable::Unusable {
        kind: pdf2sc_plugin::file::Kind::Length,
        text: "8?".into(),
        value: None,
        points: Vec::new(),
        corners: None,
    });
    let read = crate::sizes::Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let why = tried(read, Answers::default(), &[]).1.err();
    assert_eq!(why.expect("no part").rule, "a place without a size");
}

#[test]
fn the_plate_is_made_and_the_report_has_what_the_other_views_show() {
    let (design, summary, rows, got) = opened(json!({"how_thick": 8.0}));
    let line = "Built as one flat plate, 8 mm thick. Its views alone make no part: ";
    assert!(summary.starts_with(line), "{summary}");
    assert_eq!(design["name"], "CHECK: part");
    assert!((got.expect("a part") / volume(8.0) - 1.0).abs() < 1e-3);
    // Each view is a row, and the sizes that only they have are one.
    for row in [
        "View 3 in the upper middle, about 10 mm wide and about 40 mm high",
        "Compare the sizes 10 mm, 4 mm: they are not at the plate",
    ] {
        assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    }
    assert!(design["features"].as_array().is_some_and(|f| !f.is_empty()));
}

#[test]
fn a_thickness_from_the_edge_is_used_and_marked() {
    let (design, _, rows, got) = opened(json!({}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let asks = |r: &String| r == "Check 10 mm: is it how thick the plate is?";
    assert!(rows.iter().any(asks), "{rows:#?}");
    // The sheet has dashed lines, in the view that was left out.
    assert!(rows.iter().all(|r| !r.contains("no dashed lines")));
    let all = design["params"].as_array().expect("parameters").iter();
    let mut all = all;
    let thick = all.find(|p| p["name"] == "thickness");
    let comment = thick.expect("the thickness")["comment"].as_str();
    assert!(comment.is_some_and(|c| c.starts_with("?? check this: ")));
}

/// What was typed counts, and nobody has to find out alone that the drawing has another number.
#[test]
fn a_typed_thickness_that_differs_from_the_edge_is_marked_with_both_numbers() {
    let (design, _, rows, got) = opened(json!({"how_thick": 8.0}));
    assert!((got.expect("a part") / volume(8.0) - 1.0).abs() < 1e-3);
    let row = "Thickness 8 mm: you typed it, and the edge of the plate says 10 mm";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    let check = "Check 8 mm: is it so thick? The edge of the plate says 10 mm";
    assert!(rows.iter().any(|r| r == check), "{rows:#?}");
    let its = comment(&design);
    assert!(
        its.starts_with("?? check this: ") && its.contains("10 mm"),
        "{its}"
    );
    assert!(rows.iter().all(|r| !r.contains("no size says it")));
}

#[test]
fn a_typed_thickness_that_the_edge_has_too_is_no_question() {
    let (design, _, rows, got) = opened(json!({"how_thick": 10.0}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let row = "Thickness 10 mm: you typed it, and the edge of the plate says it too";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    assert!(rows.iter().all(|r| !r.contains("no size says it")));
    // That it is a plate at all is still a guess, and this size is the one that says so.
    let its = comment(&design);
    let asks = "?? check this: The part was made as one flat plate, cut right through";
    assert!(its.starts_with(asks), "{its}");
}

/// Two sizes at the edge that contradict each other: none is offered, and both are named.
#[test]
fn two_numbers_at_the_edge_are_both_named() {
    let mut d = plate_among_views();
    d.sizes.push(across(12.0, 440.0, 470.0, 320.0));
    let bytes = changed(&d, |_| ());
    let (_, summary, rows, _) = opened_from(&bytes, json!({}));
    let row = "The edge of the plate says 10 mm and 12 mm: type the right one";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    assert!(
        summary.ends_with("open this file again and type its thickness."),
        "{summary}"
    );
    let (design, _, _, got) = opened_from(&bytes, json!({"how_thick": 10.0}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let its = comment(&design);
    assert!(
        its.starts_with("?? check this: ") && its.contains("12 mm"),
        "{its}"
    );
}

#[test]
fn the_question_names_the_thickness_at_the_edge_and_what_was_typed() {
    let (_, summary, rows, _) = opened(json!({"how_thick": 8.0, "if_missing": STOP}));
    for row in [
        "The edge of the plate says 10 mm, and you typed 8 mm",
        "Thickness: leave it empty for 10 mm, or type 8 mm again",
    ] {
        assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    }
    let last = "and leave the thickness empty, or type your own again.";
    assert!(summary.ends_with(last), "{summary}");
    let about = |rows: &[String]| {
        let is = |r: &&String| r.contains("leave") || r.contains("type ");
        rows.iter().filter(is).count()
    };
    assert_eq!(about(&rows), 1, "{rows:#?}");
    // The same number as at the edge, and one that no thickness can be: leave it empty, and no row says to type it.
    for mm in [10.0, -5.0] {
        let (_, summary, rows, _) = opened(json!({"how_thick": mm, "if_missing": STOP}));
        assert!(
            summary.ends_with("and leave the thickness empty."),
            "{summary}"
        );
        assert_eq!(about(&rows), 1, "{rows:#?}");
    }
}

/// The first lines and the rows say the same about the thickness, whatever the sheet has: leave it empty, or type it (#211).
#[test]
fn there_is_one_word_about_the_thickness() {
    let without = |n: usize| {
        let mut d = plate_among_views();
        // The size at the edge of the plate is the last but one.
        d.sizes.remove(d.sizes.len() - 2);
        d.sizes.extend(
            (0..n).map(|i| across(10.0 + 2.0 * i as f64, 440.0, 470.0, 320.0 + 20.0 * i as f64)),
        );
        let (_, summary, rows, got) =
            opened_from(&changed(&d, |_| ()), json!({"if_missing": STOP}));
        assert!(got.is_none());
        (summary, rows.join("; "))
    };
    for (n, first, row) in [
        (
            0,
            "and type its thickness.",
            "No size says how thick it is: type it",
        ),
        (
            1,
            "and leave the thickness empty.",
            "says 10 mm: leave the thickness empty",
        ),
        (2, "and type the right thickness.", "type the right one"),
    ] {
        let (summary, rows) = without(n);
        assert!(summary.ends_with(first), "{n}: {summary}");
        assert!(rows.contains(row), "{n}: {rows}");
        let all = format!("{summary} {rows}");
        let is_empty = all.contains("leave the thickness empty");
        assert_eq!(is_empty, n == 1, "{all}");
        assert!(!(is_empty && all.contains("type i")), "{all}");
    }
}

/// The third view of a sheet can show a step. Then nobody may read that no other view shows one (#211).
#[test]
fn a_step_that_one_view_shows_is_said_as_it_is() {
    let said =
        crate::words::plain("lines inside a view: a pocket, a rib or a step that no outline shows");
    assert_eq!(
        said.0,
        "one view has a pocket, rib or step that no other shows"
    );
}

/// The importer makes no part of this step in either projection: so it names the step, and does not ask for the projection first (#375).
/// It is no flat plate either.
#[test]
fn a_step_that_no_projection_makes_is_named_and_not_a_plate() {
    let bytes = changed(&step_in_lines(), |f| {
        f["drawing"]["projection"] = Value::Null
    });
    let (_, summary, rows, got) = opened_from(&bytes, json!({}));
    assert!(got.is_none());
    assert_eq!(
        rows[0],
        "No part: one view has a pocket, rib or step that no other shows."
    );
    assert!(!summary.contains("flat plate"), "{summary}");
}

#[test]
fn a_round_corner_that_the_lines_show_is_asked_for_and_not_a_plate() {
    let bytes = changed(&round_corner(), |_| ());
    let mut file = pdf2sc_plugin::file::read(&bytes).expect("a file");
    file.unread = Some(Vec::new());
    let read = crate::sizes::Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let ask = Answers {
        doubt: Doubt::Stop,
        ..Answers::default()
    };
    let why = tried(read.clone(), ask, &[]).1.err();
    let why = why.expect("a question");
    let rule = "sizes that no text gives, and the lines of the drawing show them";
    assert_eq!(why.rule, rule);
    let is = "1 size was not found. The lines show the radius R8 mm.";
    assert_eq!(why.about, is);
    let made = tried(read, Answers::default(), &[]).1.map_err(|w| w.rule);
    let guesses = made.expect("a part").guesses;
    assert_eq!((guesses.measured, guesses.plate), (1, None));
}
