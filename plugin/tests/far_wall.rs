//! Through how many walls of a hollow part a hole goes that says `THRU` (#378): on a tube, a square tube and a block, by what the panel
//! says when it opens a saved file. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, round};
use common::tube::{ALL, Body, END, LEFT, M, THRU, TOP, hollow, hollow_with};
use common::{depth, told};
use pdf2sc_plugin::build::far_wall::{ONE_OR_BOTH, ONE_WALL};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::read;
use serde_json::Value;
use std::f64::consts::TAU;

/// How many holes say that it can be one wall or both.
fn asked(d: &Drawing) -> usize {
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{text}");
    text.matches(ONE_OR_BOTH).count()
}

#[test]
fn a_far_wall_that_no_view_shows_is_asked_about_on_each_way() {
    for body in [Body::Tube, Body::Square] {
        let hole = [(50.0, 2, THRU)];
        assert_eq!(asked(&hollow(body, &hole, false, false)), 1);
        assert_eq!(asked(&hollow(body, &hole, true, false)), 0);
        assert_eq!(asked(&hollow(body, &hole, true, true)), 0);
    }
}

#[test]
fn a_hole_as_wide_as_the_hollow_is_asked_about_too() {
    // The hollow is 24 mm wide.
    for wide in [23.7, 23.9, 24.0, 24.1, 26.0] {
        let hole = [(50.0, 2, THRU)];
        for body in [Body::Tube, Body::Square] {
            let of = |end, above| asked(&hollow_with(wide, body, &hole, end, above));
            assert_eq!(of(false, false), 1, "{wide}");
            assert_eq!(of(false, true), 0, "{wide}, shown from above");
        }
        // The edge of the window is at the height of the wall, and draws nothing in the far wall.
        let square = |holes: &[_]| asked(&hollow_with(wide, Body::Square, holes, true, false));
        assert_eq!(square(&hole), 0, "{wide}, shown from the end");
        // An equal hole does.
        let two = [(20.0, 2, THRU), (50.0, 1, THRU)];
        assert_eq!(square(&two), 2, "{wide}, two holes");
    }
}

#[test]
fn the_lines_of_an_equal_hole_do_not_show_the_far_wall() {
    for body in [Body::Tube, Body::Square] {
        // In the view of the end both draw the same lines, and one goes through one wall only.
        let two = [(20.0, 2, THRU), (50.0, 1, THRU)];
        assert_eq!(asked(&hollow(body, &two, true, false)), 2);
        // One size for both: then both are equally deep.
        let mut same = hollow(body, &[(20.0, 2, THRU), (50.0, 2, None)], true, false);
        let size = same.sizes.iter_mut().find(|s| s.words == THRU);
        size.unwrap().count = 2;
        assert_eq!(asked(&same), 0);
    }
}

#[test]
fn a_view_from_above_tells_two_equal_holes_apart() {
    let two = [(20.0, 2, THRU), (50.0, 1, THRU)];
    let sheet = hollow(Body::Tube, &two, true, true);
    let text = told(&sheet.file());
    assert_eq!(text.matches(ONE_WALL).count(), 1, "{text}");
    assert_eq!(asked(&sheet), 0);
}

#[test]
fn levels_ask_about_the_far_wall_too() {
    for (end, many) in [(false, 1), (true, 0)] {
        let sheet = hollow(Body::Square, &[(50.0, 2, THRU)], end, end);
        let mut file = read(sheet.file().to_string().as_bytes()).ok().unwrap();
        file.levels = Some(0);
        let plan = plan(&file).ok().unwrap();
        let asks = plan.assumed.iter().filter(|t| t.ends_with(ONE_OR_BOTH));
        assert_eq!(asks.count(), many, "{:?}", plan.assumed);
    }
}

#[test]
fn levels_build_no_hole_as_wide_as_the_hollow_in_silence() {
    for wide in [23.9, 24.0, 26.0] {
        let sheet = hollow_with(wide, Body::Square, &[(50.0, 2, THRU)], false, false);
        let mut file = read(sheet.file().to_string().as_bytes()).ok().unwrap();
        file.levels = Some(0);
        if let Ok(plan) = plan(&file) {
            let asks = plan.assumed.iter().filter(|t| t.ends_with(ONE_OR_BOTH));
            assert_eq!(asks.count(), 1, "{wide}: {:?}", plan.assumed);
        }
    }
}

/// A block of 80 x 40 x 40 mm with a round hole in the view of its right end, so many mm deep or through, and across it one of 6 mm
/// THRU, 50 mm from the left end. No view shows how far that one goes.
fn block(bore: f64, deep: Option<f64>) -> Value {
    let mut d = hollow(Body::Square, &[(50.0, 2, THRU)], false, false);
    d.solid.truncate(8);
    let (r, right) = (1.5 * bore, LEFT + 240.0);
    d.arcs.push([END, M, r, 0.0, TAU]);
    let floor = right - 3.0 * deep.unwrap_or(80.0);
    d.solid.extend(box_of(LEFT, TOP - 60.0, right, TOP + 60.0));
    d.dashed.clear();
    for middle in [M, TOP] {
        d.dashed
            .extend([-r, r].map(|y| [floor, middle + y, right, middle + y]));
        d.dashed
            .extend(deep.map(|_| [floor, middle - r, floor, middle + r]));
    }
    // The sizes of the window go.
    d.sizes.drain(3..7);
    d.sizes.push(across(20.0, END - 60.0, END, 290.0));
    let size = round("diameter", bore, [END, M], r, ALL);
    d.sizes.push(match deep {
        Some(_) => size,
        None => size.words("THRU"),
    });
    let mut file = d.file();
    if let Some(deep) = deep {
        depth(&mut file, &format!("{deep} DEEP"), d.sizes.len() - 1);
    }
    file
}

#[test]
fn only_what_reaches_the_hole_makes_the_part_hollow_however_wide_it_is() {
    // The hole of 6 mm lies 30 mm from the right end.
    for (bore, deep, many) in [
        (24.0, None, 1),
        (24.0, Some(40.0), 1),
        (24.0, Some(20.0), 0),
        (5.0, Some(20.0), 0),
        (5.0, None, 1),
        (6.0, None, 1),
    ] {
        let text = told(&block(bore, deep));
        assert!(
            text.starts_with("Will be built: "),
            "{bore} {deep:?}: {text}"
        );
        let found = text.matches(ONE_OR_BOTH).count();
        assert_eq!(found, many, "{bore} {deep:?}: {text}");
    }
}
