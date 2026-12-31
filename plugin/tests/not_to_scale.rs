//! What the sheet calls not to scale (#301): one size, or all of it. Parts from such sheets, also with a wrong size beside it, are
//! in importer/src/sane. Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, pin, round};
use pdf2sc_plugin::build::not_to_scale::{ALONE, NOT_COMPARED, as_drawn, sizes, whole};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::build::sane::odd;
use pdf2sc_plugin::build::sheet::Shown;
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

const DEEP: usize = 2;

/// A block with a step, 100 x 30 x 40 mm, from the front and from above, 3 points for a mm.
fn block() -> Value {
    let mut d = Drawing::new();
    let outline = [
        [100.0, 450.0],
        [100.0, 390.0],
        [250.0, 390.0],
        [250.0, 330.0],
        [400.0, 330.0],
        [400.0, 450.0],
    ];
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    d.solid.extend(box_of(100.0, 200.0, 400.0, 290.0));
    d.solid.push([250.0, 200.0, 250.0, 290.0]);
    d.sizes.push(across(100.0, 100.0, 400.0, 500.0));
    d.sizes.push(across(50.0, 100.0, 250.0, 480.0));
    d.sizes.push(down(30.0, 200.0, 290.0, 440.0));
    d.sizes.push(down(20.0, 390.0, 450.0, 80.0));
    d.sizes.push(down(40.0, 330.0, 450.0, 440.0));
    d.file()
}

fn file(mut from: Value) -> File {
    for size in from["dimensions"].as_array_mut().unwrap() {
        size["confirmed"] = json!(true);
    }
    let Ok(file) = read(from.to_string().as_bytes()) else {
        panic!("the file is refused")
    };
    file
}

fn deep(value: f64) -> Value {
    let mut out = block();
    out["dimensions"][DEEP]["value"] = json!(value);
    out["dimensions"][DEEP]["text"] = json!(value.to_string());
    out
}

fn is_uncompared(file: &File) -> bool {
    let plan = plan(file).expect("a plan");
    let said = plan.assumed.iter().any(|a| a.ends_with(NOT_COMPARED));
    assert_eq!(
        plan.sheet.no_witness, said,
        "it is never done without a word"
    );
    said
}

#[test]
fn a_sheet_not_to_scale_goes_by_its_sizes_and_says_so() {
    let mut drawing = deep(25.0);
    assert!(!is_uncompared(&file(drawing.clone())));
    drawing["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
    assert!(is_uncompared(&file(drawing)));
    let mut noted = file(deep(25.0));
    noted.texts = vec!["DRAWING NOT TO SCALE".into()];
    assert!(is_uncompared(&noted));
}

#[test]
fn when_all_sizes_fit_the_lines_these_stay_a_witness() {
    let mut drawing = block();
    drawing["drawing"]["title_block"]["scale"] = json!("NTS");
    assert!(!is_uncompared(&file(drawing)));
}

#[test]
fn what_forbids_to_measure_or_is_about_one_view_does_not_call_the_sheet_so() {
    let mut one = file(deep(25.0));
    for text in [
        "DO NOT SCALE DRAWING",
        "DETAIL A NOT TO SCALE",
        "ISOMETRIC VIEW NTS",
        "SCALE 1:2",
    ] {
        one.texts = vec![text.into()];
        assert!(whole(&one).is_none(), "{text}");
        assert!(!is_uncompared(&one), "{text}");
    }
}

#[test]
fn a_size_that_is_called_so_is_no_wrong_one_and_others_still_are() {
    let mut drawing = deep(25.0);
    assert_eq!(odd(&file(drawing.clone())).len(), 1);
    drawing["dimensions"][DEEP]["words"] = json!("NTS");
    let one = file(drawing.clone());
    assert_eq!(sizes(&one).into_iter().collect::<Vec<_>>(), [DEEP]);
    assert!(odd(&one).is_empty());
    assert!(!is_uncompared(&one), "only this size is not to scale");
    let drawn = as_drawn(&one, &sizes(&one)).expect("a scale");
    let long = drawn.dimensions[DEEP].value.expect("a value");
    assert!((long - 30.0).abs() < 0.1, "as long as its line: {long}");
    // By a line under it, as the importer says it.
    let mut under = file(deep(25.0));
    under.not_to_scale.insert(DEEP);
    assert!(odd(&under).is_empty());
}

/// A pin with three sizes, one of them not to scale: nothing is left that could contradict its length, right or wrong.
#[test]
fn a_size_that_nothing_can_contradict_is_named() {
    let said = |from: Value| {
        let plan = plan(&file(from)).expect("a plan");
        let its = plan.assumed.into_iter().filter(|a| a.ends_with(ALONE));
        its.collect::<Vec<_>>()
    };
    let mut one = pin(Some("2 X 45\u{b0}")).file();
    assert!(said(one.clone()).is_empty(), "two sizes agree");
    one["dimensions"][1]["words"] = json!("NTS");
    for long in [40.0, 48.0] {
        one["dimensions"][0]["value"] = json!(long);
        one["dimensions"][0]["text"] = json!(long.to_string());
        assert_eq!(said(one.clone()), [format!("{{0}}{ALONE}")]);
    }
    let mut block = block();
    block["dimensions"][DEEP]["words"] = json!("NTS");
    assert!(said(block).is_empty(), "the others still speak");
}

/// A block of 70 x 40 x 35 mm whose upper right corner is cut off aslant, and a hole down through the slanted face, 3 points for a mm. In
/// the view from the front stands a narrow slot between the walls of the hole. No size says anything of it.
fn slot_over_a_hole(deep: f64) -> Value {
    let mut d = Drawing::new();
    let outline = [
        [100.0, 405.0],
        [310.0, 405.0],
        [310.0, 360.0],
        [220.0, 300.0],
        [100.0, 300.0],
    ];
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    // The walls go up to the slanted face, which falls by 2 for each 3.
    d.dashed.push([250.0, 405.0, 250.0, 320.0]);
    d.dashed.push([280.0, 405.0, 280.0, 340.0]);
    d.solid.push([261.0, 390.0, 261.0, 370.0]);
    d.solid.push([269.0, 390.0, 269.0, 370.0]);
    d.arcs.push([265.0, 390.0, 4.0, 0.0, PI]);
    d.arcs.push([265.0, 370.0, 4.0, PI, PI]);
    d.solid.extend(box_of(100.0, 100.0, 310.0, 220.0));
    d.solid.push([220.0, 100.0, 220.0, 220.0]);
    d.arcs.push([265.0, 166.0, 15.0, 0.0, TAU]);
    d.sizes.push(across(70.0, 100.0, 310.0, 450.0));
    d.sizes.push(across(40.0, 100.0, 220.0, 280.0));
    d.sizes.push(down(deep, 100.0, 220.0, 80.0));
    d.sizes.push(down(35.0, 300.0, 405.0, 80.0));
    d.sizes.push(down(15.0, 360.0, 405.0, 340.0));
    d.sizes.push(across(55.0, 100.0, 265.0, 240.0));
    d.sizes.push(down(18.0, 166.0, 220.0, 60.0));
    let hole = round("diameter", 10.0, [265.0, 166.0], 15.0, [0.0, 2.0, 4.0]);
    d.sizes.push(hole.words("THRU"));
    d.file()
}

/// Lines that can be the end of a hole are set aside only where the part is compared with them afterwards (#373).
#[test]
fn no_line_is_set_aside_on_a_sheet_that_nobody_compares() {
    let to_scale = plan(&file(slot_over_a_hole(40.0)));
    let to_scale = to_scale.unwrap_or_else(|why| panic!("{}: {}", why.rule, why.about));
    let views = &to_scale.sheet.views;
    let rounds = |v: &Shown| v.seen.arcs.iter().filter(|c| !c.whole()).count();
    assert_eq!(views.iter().map(rounds).sum::<usize>(), 2, "for the look");
    let mut drawing = slot_over_a_hole(50.0);
    drawing["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
    let why = plan(&file(drawing))
        .err()
        .expect("the slot is no part of it");
    assert!(why.rule.contains("without a size"), "{}", why.rule);
}
