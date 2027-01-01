//! A broken view and an enlarged detail (#301), from a file of the web page to the part: the part is right, and a row says how the
//! sheet was read. The rules themselves: plugin/tests/broken.rs and enlarged.rs. The sheets are made up. Original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::as_drawn::GAP;
use crate::one_or_several;
use crate::part::Built;
use crate::points::ROW;
use crate::saved;
use crate::tests::read_from;
use crate::tried::{Answers, tried};
use serde_json::json;
use std::f64::consts::{PI, TAU};

/// A bar of 100 x 40 x 10 mm with a hole of 12 mm, 3 points for a mm. `right`: where it ends on the page; `side`: where the view
/// from the side begins. How thick it is has no size yet.
fn bar(right: f64, side: f64) -> Drawing {
    let mut d = Drawing::new();
    let c = [136.0, 160.0];
    d.arcs.push([c[0], c[1], 18.0, 0.0, TAU]);
    d.solid.extend(box_of(side, 100.0, side + 30.0, 220.0));
    for y in [142.0, 178.0] {
        d.dashed.push([side, y, side + 30.0, y]);
    }
    d.sizes.extend([
        down(40.0, 100.0, 220.0, 60.0),
        across(100.0, 100.0, right, 300.0),
        across(12.0, 100.0, c[0], 280.0),
        down(20.0, 100.0, c[1], 80.0),
        round("diameter", 12.0, c, 18.0, [0.3, 2.4, 4.5]).words("THRU"),
    ]);
    d
}

fn broken() -> Drawing {
    let mut d = bar(247.0, 320.0);
    for y in [100.0, 220.0] {
        d.solid.extend([[100.0, y, 170.0, y], [177.0, y, 247.0, y]]);
    }
    d.solid.extend([100.0, 247.0].map(|x| [x, 100.0, x, 220.0]));
    d.thin.extend([170.0, 177.0].map(|x| [x, 96.0, x, 224.0]));
    d.sizes.push(across(10.0, 320.0, 350.0, 300.0));
    d
}

/// The lower end of the view from the side, twice as large.
fn with_detail() -> Drawing {
    let mut d = bar(400.0, 480.0);
    d.solid.extend(box_of(100.0, 100.0, 400.0, 220.0));
    let up = 2.0 * (28.0_f64 * 28.0 - 225.0).sqrt();
    d.solid.extend([
        [600.0, 350.0, 660.0, 350.0],
        [600.0, 350.0, 600.0, 350.0 - up],
        [660.0, 350.0, 660.0, 350.0 - up],
    ]);
    d.thin_arcs.extend([
        [495.0, 220.0, 28.0, 0.0, TAU],
        [630.0, 350.0, 56.0, 0.0, TAU],
    ]);
    d.sizes.push(across(10.0, 600.0, 660.0, 430.0));
    d
}

/// The part, and the rows about the sheet.
fn made(d: &Drawing) -> (Built, Vec<String>) {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    let (read, numbers) = saved::read(file.to_string().as_bytes(), &json!({})).expect("a file");
    // The person can still say which views are the part.
    assert!(numbers.is_some());
    let rows = read.about.iter().map(|a| a.row[0].clone()).collect();
    let part = tried(read, Answers::default(), &[]).1.map(|t| t.built);
    (part.unwrap_or_else(|why| panic!("{}", why.about)), rows)
}

#[test]
fn the_part_is_right_and_a_row_says_how_the_sheet_was_read() {
    for (d, is) in [
        (broken(), "A view with a break in it was taken as one view"),
        (
            with_detail(),
            "The view in a circle was taken as an enlarged detail",
        ),
    ] {
        let (part, rows) = made(&d);
        let volume = part.solid.volume();
        let right = 10.0 * (100.0 * 40.0 - PI * 36.0);
        assert!((volume / right - 1.0).abs() < 1e-3, "{is}: {volume}");
        assert_eq!(rows, [is]);
        assert!(is.chars().count() <= ROW);
    }
}

/// What a file of the web page says about its sheet, and whether that is a guess, which the name of the part then says (#360).
fn said(d: &Drawing) -> (Vec<String>, bool) {
    let (read, _) = saved::read(d.file().to_string().as_bytes(), &json!({})).expect("a file");
    let rows = read.about.iter().map(|a| a.row[0].clone()).collect();
    (rows, read.guesses.of_the_sheet)
}

/// The upper and lower edge of the front view stop for 1 mm, as where a number stood on them.
#[test]
fn a_closed_gap_is_a_guess_in_a_file_of_the_web_page_too() {
    let mut d = bar(400.0, 480.0);
    for y in [100.0, 220.0] {
        d.solid.extend([[100.0, y, 250.0, y], [253.0, y, 400.0, y]]);
    }
    d.solid.extend([100.0, 400.0].map(|x| [x, 100.0, x, 220.0]));
    d.sizes.push(across(10.0, 480.0, 510.0, 300.0));
    assert_eq!(said(&d), (vec![GAP.to_string()], true));
}

/// Two plates of one height beside each other, each with its own sizes and its own hole.
#[test]
fn views_that_may_be_of_two_parts_are_a_guess_there_too() {
    let mut d = bar(400.0, 480.0);
    d.solid.extend(box_of(100.0, 100.0, 400.0, 220.0));
    d.sizes.push(across(10.0, 480.0, 510.0, 300.0));
    assert_eq!(said(&d), (vec![], false), "one part");
    let mut two = Drawing::new();
    for (x, wide, hole) in [
        (100.0, 240.0, [160.0, 142.0]),
        (460.0, 180.0, [560.0, 175.0]),
    ] {
        two.solid.extend(box_of(x, 100.0, x + wide, 220.0));
        two.arcs.push([hole[0], hole[1], 15.0, 0.0, TAU]);
        two.sizes.extend([
            down(40.0, 100.0, 220.0, x - 40.0),
            across(wide / 3.0, x, x + wide, 300.0),
            round("diameter", 10.0, hole, 15.0, [0.3, 2.4, 4.5]).words("THRU"),
        ]);
    }
    let (rows, is_guess) = said(&two);
    assert!(is_guess && rows == [one_or_several::ROW], "{rows:?}");
}

/// The same on a drawing that is opened in SolidCraft: two plates of one height, each with that height (tests/one-or-several).
#[test]
fn two_plates_on_a_drawing_are_a_guess() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/one-or-several/14b-two-plates-same-width.pdf"
    );
    let read = read_from(std::fs::read(path).expect("the drawing"));
    let its = read.about.iter().find(|a| a.row[0] == one_or_several::ROW);
    assert!(its.is_some_and(|a| a.is_assumed), "the row is missing");
    assert!(read.guesses.of_the_sheet, "the name says CHECK");
}
