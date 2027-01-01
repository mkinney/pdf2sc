//! Nothing of the drawing is left out without a word (#78): a small view is a view, a side that no view shows is a
//! question, and so is each line and each size that the part does not go by. Whether the built part is the right one is
//! tested in SolidCraft: tools/roundtrip/test_small_views.py.
//! Provenance: original code.

mod common;

use common::loose;
use common::{
    asked, built, depth, draw, lines_of, plate_with_lines as plate, rectangle, shaft, sheet, size,
    told,
};
use serde_json::{Value, json};
use std::f64::consts::TAU;

type P = [f64; 2];

/// The front view of a bar begins here, and 1 mm is so many points.
const X: f64 = 200.0;
const Y: f64 = 300.0;
const MM: f64 = 5.0;
const LONG: f64 = 80.0;

/// A bar of 80 mm and `wide` x `wide` from the front and from above, all sides straight.
fn bar(wide: f64) -> Value {
    let mut file = sheet();
    let (long, w) = (LONG * MM, wide * MM);
    let front = rectangle(X, Y, X + long, Y + w);
    let above = rectangle(X, Y - 60.0 - w, X + long, Y - 60.0);
    draw(&mut file, 1.4, "none", &[front, above].concat(), &[]);
    let (low, left) = (Y + w + 30.0, X - 30.0);
    size(
        &mut file,
        "length",
        LONG,
        &[[X, low], [X + long, low]],
        None,
    );
    size(&mut file, "length", wide, &[[left, Y], [left, Y + w]], None);
    let (from, to) = (Y - 60.0 - w, Y - 60.0);
    size(&mut file, "length", wide, &[[left, from], [left, to]], None);
    file
}

/// The same bar with this view of its end, its corners as shares of the width: from the left, and from above.
fn with_end(wide: f64, width: f64, corners: &[P]) -> Value {
    let mut file = bar(wide);
    let w = wide * MM;
    let at = |p: &P| [X + LONG * MM + 60.0 + p[0] * w, Y + p[1] * w];
    let corners: Vec<P> = corners.iter().map(at).collect();
    draw(&mut file, width, "none", &lines_of(&corners), &[]);
    file
}

const TRIANGLE: [P; 3] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];

#[test]
fn a_small_end_view_is_a_view_at_every_size() {
    for wide in [1.0, 2.0, 3.0, 4.0, 6.0, 12.0] {
        built(
            &with_end(wide, 1.4, &TRIANGLE),
            "cut to the outlines of the other views",
        );
        let corner = [
            [0.0, 0.0],
            [0.4, 0.0],
            [0.4, 0.6],
            [1.0, 0.6],
            [1.0, 1.0],
            [0.0, 1.0],
        ];
        // Its two legs have no size here, and the step shows in no other view: a question in any case.
        let text = told(&with_end(wide, 1.4, &corner));
        assert!(
            text.starts_with("The part cannot be built: "),
            "{wide}: {text}"
        );
    }
}

#[test]
fn a_side_that_no_view_shows_is_a_question() {
    for wide in [2.0, 12.0] {
        asked(&bar(wide), "a side that no view shows");
        asked(&bar(wide), "from the right");
    }
    // With the view it is answered, also when it shows nothing but a square.
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    built(&with_end(2.0, 1.4, &square), "a plate of");
    // A hole that goes through with straight walls shows that the plate is as thick there.
    built(&plate(), "a plate of");
}

#[test]
fn a_hole_that_is_not_through_says_nothing_about_the_back() {
    // The plate without its hole of 5.5: behind the floor of the other one the back could be slanted.
    let mut file = plate();
    for group in file["drawing"]["lines"].as_array_mut().unwrap() {
        let near = |v: &Value| (700.0..740.0).contains(&v[0].as_f64().unwrap());
        let is_inside = |v: &Value| near(v) && v[1].as_f64().unwrap() < 440.0;
        for kind in ["lines", "arcs"] {
            group[kind]
                .as_array_mut()
                .unwrap()
                .retain(|l| !is_inside(l));
        }
    }
    let all = file["dimensions"].as_array_mut().unwrap();
    all.retain(|d| !["d4", "d6", "d8"].contains(&d["id"].as_str().unwrap()));
    asked(&file, "a side that no view shows (from the right");
}

#[test]
fn one_end_of_a_stepped_bar_can_be_open_too() {
    // Two pieces that a line parts from each other in both views: a step would show, a slanted side would not.
    let mut file = bar(12.0);
    let (x, w) = (X + 30.0 * MM, 12.0 * MM);
    let across = [[x, Y, x, Y + w], [x, Y - 60.0 - w, x, Y - 60.0]];
    draw(&mut file, 1.4, "none", &across, &[]);
    let low = Y + w + 45.0;
    size(&mut file, "length", 30.0, &[[X, low], [x, low]], None);
    let text = told(&file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_small_shape_that_lines_up_with_nothing_is_a_question_and_a_mark_is_named() {
    let mut file = plate();
    draw(
        &mut file,
        1.42,
        "none",
        &lines_of(&[[900.0, 520.0], [912.0, 520.0], [900.0, 532.0]]),
        &[],
    );
    asked(&file, "a small shape that lines up with no view");
    asked(&file, "(at the right, about 2.1 mm wide");
    let mut file = plate();
    draw(
        &mut file,
        1.42,
        "none",
        &[],
        &[[900.0, 520.0, 6.0, 0.0, TAU]],
    );
    asked(&file, "a small shape that lines up with no view");
    // An arrow at the end of a section line closes nothing.
    let mut file = plate();
    let arrow = [[900.0, 520.0, 900.0, 535.0], [900.0, 520.0, 912.0, 520.0]];
    draw(&mut file, 1.42, "none", &arrow, &[]);
    built(&file, "2 lines in small marks beside the views");
}

#[test]
fn a_shape_as_wide_as_the_page_is_a_question() {
    let mut file = plate();
    let strip = rectangle(30.0, 600.0, 1160.0, 640.0);
    // No frame: then nothing says that this belongs to the sheet.
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.retain(|g| !(g["width"] == 1.98 || g["width"] == 0.99));
    draw(&mut file, 1.42, "none", &strip, &[]);
    asked(&file, "a shape as wide as the page");
}

#[test]
fn a_view_in_another_kind_of_line_is_a_question() {
    for (width, dash) in [(0.7, "none"), (2.0, "none"), (0.7, "dash")] {
        let mut file = plate();
        // The end of the plate, from the right: it would show a slanted side.
        let end = lines_of(&[[840.0, 212.598], [919.0, 484.724], [840.0, 484.724]]);
        draw(&mut file, width, dash, &end, &[]);
        asked(&file, "a view in another kind of line");
    }
    // A circle beside a shaft.
    let mut file = shaft();
    draw(
        &mut file,
        0.7,
        "none",
        &[],
        &[[700.0, 300.0, 50.0, 0.0, TAU]],
    );
    asked(&file, "a view in another kind of line");
}

#[test]
fn a_view_that_touches_the_frame_is_a_question() {
    let mut file = plate();
    let (l, t, r, b) = (28.0, 28.0, 1162.0, 813.0);
    draw(&mut file, 1.42, "none", &rectangle(l, t, r, b), &[]);
    // Its four sides, and four thin marks of the example that stand on them.
    built(&file, "8 lines of the sheet (its frame");
    let end = lines_of(&[[r - 79.0, 212.598], [r, 484.724], [r - 79.0, 484.724]]);
    draw(&mut file, 1.42, "none", &end, &[]);
    asked(&file, "a view that touches the frame of the sheet");
}

#[test]
fn a_line_that_leaves_its_view_is_a_question() {
    let mut file = plate();
    draw(
        &mut file,
        0.71,
        "dash",
        &[[650.0, 100.0, 650.0, 190.0]],
        &[],
    );
    asked(&file, "a dashed line that goes on beyond its view");
    // A middle line goes on beyond the view of its hole. Where no round is, a hole can be missing: look_chain.rs says so.
    let mut file = plate();
    draw(
        &mut file,
        0.71,
        "chain",
        &[[650.0, 80.0, 650.0, 175.0]],
        &[],
    );
    assert_eq!(loose(&file), 1);
    // The middle of the plate itself is no round, and it is often drawn.
    let mut file = plate();
    let middle = (413.575 + 776.409) / 2.0;
    draw(
        &mut file,
        0.71,
        "chain",
        &[[middle, 80.0, middle, 175.0]],
        &[],
    );
    built(&file, "a plate of");
}

#[test]
fn short_lines_inside_of_a_small_view_are_named_too() {
    let mut file = with_end(2.0, 1.4, &TRIANGLE);
    let x = X + LONG * MM + 60.0;
    draw(
        &mut file,
        0.7,
        "none",
        &[[x + 1.0, Y + 6.0, x + 5.0, Y + 6.0]],
        &[],
    );
    built(&file, "1 line inside of the view from the right");
}

#[test]
fn each_size_of_a_turned_part_is_used_or_a_question() {
    built(&shaft(), "a turned part");
    let mut file = shaft();
    let beside = [[610.0, 200.0], [600.0, 210.0], [590.0, 200.0]];
    size(&mut file, "diameter", 4.0, &beside, None);
    asked(&file, "a diameter off the middle of a turned part");
    let mut file = shaft();
    depth(&mut file, "x 9 DEEP", 1);
    asked(&file, "a depth that no hole of the part has");
    let mut file = shaft();
    file["dimensions"][1]["words"] = json!("THRU");
    asked(
        &file,
        "THRU at a turned part without a bore from end to end",
    );
}

#[test]
fn a_size_that_nothing_goes_by_is_a_question() {
    // Between two middle lines that belong to no other size.
    let mut file = plate();
    let marks = [[600.0, 90.0, 600.0, 100.0], [650.0, 90.0, 650.0, 100.0]];
    draw(&mut file, 0.71, "dash", &marks, &[]);
    size(
        &mut file,
        "length",
        8.82,
        &[[600.0, 60.0], [650.0, 60.0]],
        None,
    );
    let text = told(&file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    // At places that the part does have, but that no size ties to the rest.
    let mut file = plate();
    let marks = [[600.0, 80.0, 600.0, 95.0], [650.0, 80.0, 650.0, 95.0]];
    draw(&mut file, 0.5, "chain", &marks, &[]);
    let edges = [[600.0, 87.874, 600.0, 88.0], [650.0, 87.874, 650.0, 88.0]];
    draw(&mut file, 1.42, "none", &edges, &[]);
    size(
        &mut file,
        "length",
        8.82,
        &[[600.0, 60.0], [650.0, 60.0]],
        None,
    );
    let text = told(&file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_depth_at_a_round_of_the_outline_is_a_question() {
    let mut file: Value =
        serde_json::from_str(include_str!("../../format/examples/shop-sheet.pdf2sc.json")).unwrap();
    let all = file["dimensions"].as_array().unwrap();
    let round = all.iter().position(|d| d["kind"] == "radius").unwrap();
    depth(&mut file, "x .1 DEEP", round);
    asked(&file, "a depth that no hole of the part has");
}

#[test]
fn what_stands_beside_a_length_or_a_size_for_reference_is_named() {
    let mut file = plate();
    file["dimensions"][8]["words"] = json!("THRU");
    built(&file, "\"THRU\" beside total_width");
    let mut file = plate();
    let n = size(
        &mut file,
        "diameter",
        22.0,
        &[[493.0, 351.32], [584.16, 293.38], [588.76, 401.29]],
        Some("for reference"),
    );
    depth(&mut file, "x 5 DEEP", n);
    built(&file, "a depth of diameter_");
}
