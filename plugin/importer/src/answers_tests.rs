//! A plate that is drawn from one side, with what the person types into the form (#148, #188), and a file that the web page saved.
//! With SolidCraft itself: ci/test_import.py. Original code.

use crate::not_to_scale::part;
use crate::part::Built;
use crate::sizes::{Read, Source, read};
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, Doubt, tried};
use crate::{Opened, Want, open, saved};
use pdf2sc_plugin::mark::NAME;
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Doubt as Unsure, Kind, Sizes};
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_4;

/// The made-up sheets of the builder's tests.
#[path = "../../tests/common/mod.rs"]
pub mod common;

const THICK: f64 = 10.0;
const FILE: &[u8] = include_bytes!("../../../format/examples/plate-with-lines.pdf2sc.json");

fn plate() -> Vec<u8> {
    let path = "/../../tests/drawings/01-plate.pdf";
    std::fs::read(format!("{}{path}", env!("CARGO_MANIFEST_DIR"))).expect("the drawing")
}

/// 130 x 80, a hole of 32 and four of 9: the sizes on the sheet.
fn volume(thick: f64) -> f64 {
    thick * (130.0 * 80.0 - FRAC_PI_4 * (32.0 * 32.0 + 4.0 * 9.0 * 9.0))
}

/// The sheet as it is read, after this change to what the reader found.
fn as_read_with(change: impl FnOnce(&mut Sizes)) -> Read {
    let drawing = Drawing::open(plate()).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let mut sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    change(&mut sizes);
    let read = read(&page, &sizes, &source, None, crate::tried::Doubt::Build).map_err(|w| w.rule);
    read.expect("read")
}

pub fn as_read() -> Read {
    as_read_with(|_| ())
}

fn built(typed: Answers) -> Built {
    let made = tried(as_read(), typed, &[]).1.map_err(|w| w.rule);
    made.expect("a part").built
}

fn opened(want: Want, host: &mut StandIn) -> (Value, String, Vec<String>) {
    let Opened { design, report } = open(plate(), "x.pdf", want, host).expect("opened");
    said(&design, &report)
}

pub fn said(design: &str, report: &Value) -> (Value, String, Vec<String>) {
    let summary = report["summary"].as_str().expect("a line").to_string();
    let rows = report["items"].as_array().expect("rows").iter();
    let rows = rows.filter_map(|i| i["title"].as_str().map(String::from));
    let design = serde_json::from_str(design).expect("JSON");
    // SolidCraft opens no design with a longer first line.
    assert!(summary.chars().count() <= 240, "{summary}");
    (design, summary, rows.collect())
}

/// `guess`: "Build it, and mark each guess".
fn typed(thickness: Option<f64>, guess: bool) -> Want {
    let doubt = if guess { Doubt::Build } else { Doubt::Stop };
    let answers = Answers { thickness, doubt };
    Want { answers, ..MODEL }
}

#[test]
fn the_thickness_alone_gives_the_plate_with_its_guesses_marked() {
    let want = typed(Some(THICK), true);
    let built = built(want.answers);
    let got = built.solid.volume();
    assert!((got / volume(THICK) - 1.0).abs() < 1e-3, "{got}");
    let (design, summary, rows) = opened(want, &mut StandIn::new(&built.solid));
    let line = "Built, but 1 size was missing: it is measured from the lines. 1 place was missing: it is taken as in the middle.";
    assert!(summary.starts_with(line), "{summary}");
    assert_eq!(design["name"], "CHECK: x");
    for row in [
        "Guess: 1 size measured from the lines",
        "Guess: 1 place taken as in the middle",
    ] {
        assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    }
    assert_eq!(design["canvases"][0]["name"], NAME);
    assert_eq!(design["canvases"][0]["visible"], false);
    let params = design["params"].as_array().expect("parameters");
    let thick = params.iter().filter(|p| p["name"] == "thickness");
    assert_eq!(thick.count(), 1, "{params:#?}");
    // One view cannot show how deep a hole is, but the note ALL HOLES THROUGH does. It is used, so it has no row (#211).
    let asks = |r: &String| {
        let words = ["go through?", "goes through", "ALL HOLES"];
        words.iter().any(|w| r.contains(w))
    };
    assert!(!rows.iter().any(asks), "{rows:#?}");
    // Its original lies outside of the view that Fit makes, and nobody finds it alone.
    let row = "To see the drawing: press its eye, then Top, and zoom out";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    // Only some four letters of a comment are in sight.
    let marked = params.iter().filter_map(|p| p["comment"].as_str());
    assert!(marked.filter(|c| c.starts_with("?? ")).count() > 0);
    let find = |r: &String| r.starts_with("To find the doubtful sizes: ");
    assert!(rows.iter().any(find), "{rows:#?}");
    // The number may be left over: it stands before the questions.
    let at = |begin: &str| rows.iter().position(|r| r.starts_with(begin));
    assert!(at("Thickness 10 mm") < at("Check "), "{rows:#?}");
    // The number can be left over from another drawing, and the sheet is hidden.
    let row = "Thickness 10 mm: you typed it, no size says it";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
}

/// One text of the sheet that nobody understands: the holes are asked about, and that text has one row (#211).
#[test]
fn a_text_that_can_speak_against_all_holes_through_is_named_once() {
    const EDGES: &str = "1. BREAK SHARP EDGES 0.5 MAX";
    let want = typed(Some(THICK), true);
    let its = built(want.answers);
    for text in [EDGES, "WITH THE EXCEPTION OF 9", "QUERWAND ZU", "45\u{b0}"] {
        let mut bytes = plate();
        let old = |w: &[u8]| w == EDGES.as_bytes();
        let at = bytes.windows(EDGES.len()).position(old).expect("the text");
        // As the PDF writes it: each sign is one byte.
        let new: Vec<u8> = text.chars().map(|c| c as u8).collect();
        let long = at + EDGES.len();
        bytes[at..long].fill(b' ');
        bytes[at..at + new.len()].copy_from_slice(&new);
        let mut host = StandIn::new(&its.solid);
        let Opened { design, report } = open(bytes, "x.pdf", want, &mut host).expect("opened");
        let (_, summary, rows) = said(&design, &report);
        assert!(summary.starts_with("Built, but "), "{rows:#?}");
        let asks = rows.iter().any(|r| r.contains("go through?"));
        assert_eq!(asks, text != EDGES, "{rows:#?}");
        // A text that speaks against nothing is only left out, with the others behind their row.
        let named: Vec<&String> = rows.iter().filter(|r| r.contains(text)).collect();
        assert!(named.len() <= 1, "{rows:#?}");
        let end = "\", which can speak against ALL HOLES THROUGH";
        assert_eq!(named.iter().any(|r| r.ends_with(end)), asks, "{rows:#?}");
        let all = report["items"].to_string();
        assert!(all.contains(&text.replace('"', "\\\"")), "{all}");
    }
}

#[test]
fn a_missing_answer_is_named_with_what_to_do() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    for guess in [false, true] {
        let (want, next) = (typed(None, guess), "type its thickness.");
        let (design, summary, rows) = opened(want, &mut host);
        assert!(summary.contains(next), "{want:?}: {summary}");
        assert!(rows[0].starts_with("No part: "), "{rows:#?}");
        assert_eq!(design["canvases"][0]["visible"], true);
        assert_eq!(crate::tests::only_views(&design), 1);
        let sizes = crate::tests::sizes_there(&design);
        assert!(summary.contains(&format!("only sketches of 1 view and {sizes} sizes.")));
    }
}

/// Its side view says how thick it is. What was typed does not win silently, and is not dropped silently.
#[test]
fn a_thickness_that_is_not_needed_is_said() {
    let bytes = crate::tests::sheet();
    let mut host = StandIn::new(&crate::tests::built_from(bytes.clone()).solid);
    let want = typed(Some(25.4), false);
    let Opened { design, report } = open(bytes, "x.pdf", want, &mut host).expect("opened");
    let (_, summary, rows) = said(&design, &report);
    assert!(summary.starts_with("The part is built"), "{summary}");
    let row = "The thickness that you typed, 1 in, was not used";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
}

#[test]
fn a_saved_file_gives_the_part_without_a_sheet() {
    let sizes = pdf2sc_plugin::file::read(FILE).expect("a file");
    let read = crate::sizes::Read {
        file: sizes,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let built = part(read).map_err(|w| w.rule).expect("a part");
    let mut host = StandIn::new(&built.solid);
    let out = saved::open(FILE, "{}", &mut host).expect("opened");
    let (design, summary, _) = said(&out.design, &out.report);
    assert!(
        summary.starts_with("The part is built from the saved sizes."),
        "{summary}"
    );
    assert_eq!(design["canvases"], json!([]));
    assert_eq!(design["features"][1]["operation"], "new_body");
}

#[test]
fn a_file_that_is_not_ours_or_a_wrong_view_is_refused_in_words() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let mut why = |bytes: &[u8], options: &str| {
        let out = saved::open(bytes, options, &mut host).map(|_| ());
        out.expect_err("refused")
    };
    assert!(!why(b"{\"a\": 1}", "{}").is_empty());
    assert!(!why(b"no JSON", "{}").is_empty());
    assert!(why(FILE, r#"{"views": "front"}"#).contains("only the numbers"));
}

/// A part that cannot be built from a saved file: the sizes are there, for the person to draw with.
#[test]
fn a_saved_file_without_a_part_keeps_its_sizes() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let out = saved::open(FILE, r#"{"views": "9"}"#, &mut host).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    assert!(summary.starts_with("There is no part yet, but its sizes"));
    assert!(summary.ends_with("open this file again, and type which views to use."));
    assert!(design["params"].as_array().is_some_and(|p| !p.is_empty()));
    for row in [
        "On the sheet are 2",
        "View 2 in the middle, about 64 mm wide and about 48 mm high",
    ] {
        assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    }
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
}

/// The plate of the builder's tests, 100 x 60 with a hole of 10 that has this depth. `own`: a thickness among its sizes.
pub fn deep_file(depth: &str, own: Option<f64>) -> Vec<u8> {
    let mut sheet = common::sheet::one_view(200.0);
    let places = [
        (25.0, [[100.0, 60.0], [200.0, 60.0]]),
        (30.0, [[540.0, 100.0], [540.0, 220.0]]),
    ];
    for (value, points) in places {
        common::size(&mut sheet, "length", value, &points, None);
    }
    common::depth(&mut sheet, depth, 2);
    if let Some(mm) = own {
        let n = common::size(&mut sheet, "length", mm, &[], None);
        common::set(&mut sheet["dimensions"][n], json!({"name": "thickness"}));
    }
    sheet.to_string().into_bytes()
}

/// That plate with the typed thickness. Also its volume.
fn deep(depth: &str, thickness: f64) -> (Value, String, Vec<String>, f64) {
    let bytes = deep_file(depth, None);
    let read = crate::sizes::Read {
        file: pdf2sc_plugin::file::read(&bytes).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let answers = Answers {
        thickness: Some(thickness),
        ..Answers::default()
    };
    let solid = match tried(read, answers, &[]).1 {
        Ok(made) => made.built.solid,
        Err(_) => built(typed(Some(THICK), true).answers).solid,
    };
    let options = json!({"how_thick": thickness}).to_string();
    let out = saved::open(&bytes, &options, &mut StandIn::new(&solid)).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    (design, summary, rows, solid.volume())
}

/// The sheet and the typed number contradict each other: no part, and both are named.
#[test]
fn a_hole_deeper_than_the_typed_thickness_is_refused_with_both_numbers() {
    let (design, summary, rows, _) = deep("12 DEEP", 10.0);
    assert!(crate::tests::only_views(&design) > 0, "no part");
    assert!(summary.contains("check the thickness"), "{summary}");
    assert_eq!(
        rows[0],
        "No part: one hole is deeper than the part is thick."
    );
    let both = |r: &String| {
        r.starts_with("Look here: ") && r.contains("12 mm deep") && r.contains("10 mm thick")
    };
    assert!(rows.iter().any(both), "{rows:#?}");
}

/// As deep as the part is thick: it goes through, and the person is asked. Less deep: it has a floor, and nothing is asked.
#[test]
fn a_hole_as_deep_as_the_typed_thickness_is_a_question() {
    for (depth, long, is_asked) in [("10 DEEP", 10.0, true), ("9 DEEP", 9.0, false)] {
        let (_, summary, rows, volume) = deep(depth, 10.0);
        assert!(summary.starts_with("The part is built"), "{summary}");
        let asks = rows.iter().any(|r| r.contains("does it go through?"));
        assert_eq!(asks, is_asked, "{rows:#?}");
        let right = 100.0 * 60.0 * 10.0 - FRAC_PI_4 * 100.0 * long;
        assert!((volume / right - 1.0).abs() < 1e-4, "{volume}, not {right}");
    }
}

#[test]
fn a_thickness_below_zero_is_said() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let (_, summary, rows) = opened(typed(Some(-8.0), true), &mut host);
    assert!(
        summary.ends_with("type its thickness, above 0."),
        "{summary}"
    );
    assert_eq!(rows[0], "No part: the thickness that you typed is below 0.");
}

/// The hole of 32 is drawn in the middle, and no text says so. Nobody has to say yes to it (#201).
#[test]
fn what_is_drawn_in_the_middle_is_put_there_and_marked() {
    let typed = Answers {
        thickness: Some(THICK),
        doubt: Doubt::Stop,
    };
    let built = built(typed);
    assert!((built.solid.volume() / volume(THICK) - 1.0).abs() < 1e-3);
    let all = built.params.all.iter();
    let marks = all.filter_map(|p| p["comment"].as_str());
    let is =
        |c: &&str| c.starts_with("?? check this:") && c.contains("drawn in the middle of its view");
    assert_eq!(marks.filter(is).count(), 1);
    let mut rows = built.params.checks.iter();
    assert!(rows.any(|c| c.ask == "is it in the middle?"));
    // What else stands on the sheet reaches the rule: then it is the question that it was.
    let rules = [
        (typed.thickness, "places that are only drawn in the middle"),
        (
            None,
            "only one view, and places that are only drawn in the middle",
        ),
    ];
    for (thickness, rule) in rules {
        let mut read = as_read();
        read.file.texts.push("DO NOT SCALE".into());
        let typed = Answers { thickness, ..typed };
        let why = tried(read, typed, &[]).1.err().expect("a question");
        assert_eq!(why.rule, rule);
        assert!(why.about.contains("meant to be in the middle?"));
    }
    let line = [[1.0, 1.0], [9.0, 1.0]];
    let read = as_read_with(|s| s.bare.push(line));
    assert!(read.file.unread.is_some_and(|all| all.contains(&line)));
}

/// A size that no part can go by is named, and it reaches the rule too; also that the sheet counts a size, though it is there once.
#[test]
fn what_was_seen_and_not_used_reaches_the_rule() {
    assert!(as_read().file.unusable.is_empty());
    let lost = |near: &'static str, value: Option<f64>| {
        let read = as_read_with(|s| {
            let mut one = s.sizes.iter().find(|s| s.kind == Kind::Length).cloned();
            let one = one.as_mut().expect("a length");
            (one.text, one.value) = ("500".into(), value);
            one.doubts = vec![Unsure::NotJoined, Unsure::Near(near.into())];
            one.others.clear();
            one.points.clear();
            s.sizes.push(one.clone());
        });
        let last = read.file.unusable.last().expect("one");
        assert_eq!((last.text.as_str(), last.points.len()), ("500", 0));
        last.value
    };
    // Its number is sure when only a word stands beside it, and not when that can be a piece of it or its unit.
    assert_eq!(lost("DATE", Some(500.0)), Some(500.0));
    for near in ["5", ".", "MM", "PAGE 2"] {
        assert_eq!(lost(near, Some(500.0)), None, "{near}");
    }
    assert_eq!(lost("DATE", None), None);

    let counted = |yes: bool| {
        let read = as_read_with(|s| s.sizes.iter_mut().for_each(|s| s.counted = yes));
        !read.file.counted.is_empty()
    };
    assert!(counted(true) && !counted(false));
}
