//! How far a middle line goes on past its round. Its dashes and the middle that it goes through say what it is, not its length
//! (#301), but for the one that can be the axis of the whole view: that one ends soon after its round. A clean picture of a drawing
//! is measured in pixels, and a finer one has more of them (#163), so there it is as many more. On a page in points it is not.
//! All drawings are made up. Provenance: original code.

mod common;

use common::block::{Hole, block, hole, looks};
use common::depth;
use pdf2sc_plugin::build::look_chain::Stray;
use serde_json::{Value, json};

const SMALL: [Hole; 1] = [hole(20.0, 20.0, 6.0, 30.0)];
/// In a block that is as deep as it is wide: without a view of its end it could be a round one.
const LARGE: [Hole; 1] = [hole(40.0, 20.0, 32.6, 80.0)];
/// The second one goes through, so that the view from the side is that of a block.
const BLIND: [Hole; 2] = [hole(20.0, 10.0, 6.0, 10.0), hole(60.0, 28.0, 8.0, 30.0)];

/// It looks like its drawing and nothing is said about a middle line, or one has no round.
fn is_right(said: &Result<Vec<Stray>, String>, right: bool) -> bool {
    match said {
        Ok(said) => said.is_empty() == right,
        Err(why) => !right && why.contains("a middle line where the part has no round"),
    }
}

fn times(value: &mut Value, by: f64, most: usize) {
    if let Some(list) = value.as_array_mut() {
        for v in list.iter_mut().take(most) {
            times(v, by, usize::MAX);
        }
    } else if let Some(n) = value.as_f64() {
        *value = json!(n * by);
    }
}

/// The block with a large hole, whose upright middle line goes `past` it, on a page with so many times more units. Farther at one
/// side: one that is even about the hole can be an arm of a long cross, which may go farther (#188).
fn block_on(unit: &str, by: f64, past: f64) -> Value {
    let middle = [320.0, 261.1 - past, 320.0, 363.3];
    let mut file = block(&LARGE, &[middle], 80.0).file();
    let drawing = &mut file["drawing"];
    drawing["page"]["unit"] = json!(unit);
    for side in ["width", "height"] {
        times(&mut drawing["page"][side], by, 0);
    }
    for end in ["from", "to"] {
        times(&mut drawing["scale"][end], by, 2);
    }
    for kind in drawing["lines"].as_array_mut().unwrap() {
        times(&mut kind["lines"], by, usize::MAX);
        for arc in kind["arcs"].as_array_mut().unwrap() {
            times(arc, by, 3); // its angles stay
        }
    }
    for size in file["dimensions"].as_array_mut().unwrap() {
        times(&mut size["points"], by, usize::MAX);
    }
    file
}

#[test]
fn an_axis_goes_past_its_round_by_more_pixels_on_a_finer_picture() {
    for (unit, by, past, right) in [
        ("pt", 1.0, 6.5, true),
        ("pt", 1.0, 11.0, false),
        ("px", 3.0, 6.5, true),
        ("px", 3.0, 11.0, false),
        ("pt", 3.0, 6.5, false),
    ] {
        let said = looks(&block_on(unit, by, past), &LARGE, 80.0);
        assert!(
            is_right(&said, right),
            "{unit} x {by}, {past} past: {said:?}"
        );
    }
}

#[test]
fn a_long_middle_line_belongs_to_the_round_that_it_goes_through() {
    for (line, right) in [
        ([245.0, 310.0, 275.0, 310.0], true),
        ([230.0, 310.0, 290.0, 310.0], true),
        // Far to one side, as to the size at the edge.
        ([203.0, 310.0, 280.0, 310.0], true),
        ([240.0, 310.0, 420.0, 310.0], true),
        ([260.0, 253.0, 260.0, 367.0], true),
        // It ends before the middle, or runs beside it.
        ([266.0, 310.0, 330.0, 310.0], false),
        ([230.0, 313.0, 290.0, 313.0], false),
        // In the middle of the view and along all of it: the view from the side shows that the part is no round one.
        ([206.0, 310.0, 434.0, 310.0], true),
    ] {
        let said = looks(&block(&SMALL, &[line], 30.0).file(), &SMALL, 30.0);
        assert!(is_right(&said, right), "{line:?}: {said:?}");
    }
}

#[test]
fn from_the_side_it_goes_on_past_the_floor_of_its_hole() {
    let (short, long) = ([501.0, 280.0, 535.0, 280.0], [501.0, 280.0, 570.0, 280.0]);
    for (line, right) in [
        (short, true),
        (long, true),
        // It touches no wall of the hole.
        ([540.0, 280.0, 580.0, 280.0], false),
    ] {
        let mut file = block(&BLIND, &[line], 30.0).file();
        depth(&mut file, "x 10 DEEP", 3);
        let said = looks(&file, &BLIND, 30.0);
        assert!(is_right(&said, right), "{line:?}: {said:?}");
    }
}
