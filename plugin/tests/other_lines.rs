//! Views that are drawn in other widths of line than the others (#78): a question also when edges start in the middle of a
//! side, and named when they line up with nothing. And the depth of a bore that is not through.
//! Provenance: original code.

mod common;

use common::{asked, built, depth, draw, lines_of, plate_with_lines as plate, shaft};
use common::{sheet, size, told};
use serde_json::Value;

type L = [f64; 4];

const OTHER: &str = "a view in another kind of line";

/// The end of the shaft as a hexagon, and that of the plate as an L with its corner at (880, 348.661).
fn hexagon() -> Vec<L> {
    lines_of(&[
        [600.0, 300.0],
        [625.0, 250.0],
        [675.0, 250.0],
        [700.0, 300.0],
        [675.0, 350.0],
        [625.0, 350.0],
    ])
}

fn corner() -> Vec<L> {
    lines_of(&[
        [840.0, 212.598],
        [880.0, 212.598],
        [880.0, 348.661],
        [919.0, 348.661],
        [919.0, 484.724],
        [840.0, 484.724],
    ])
}

fn with(mut file: Value, width: f64, dash: &str, lines: &[L]) -> Value {
    draw(&mut file, width, dash, lines, &[]);
    file
}

#[test]
fn an_edge_that_starts_at_a_corner_hides_no_view() {
    for (width, dash) in [(0.7, "none"), (2.0, "none"), (0.7, "dash")] {
        // To its middle, from side to side, and one edge that goes on from another.
        for more in [
            vec![[600.0, 300.0, 650.0, 300.0]],
            vec![[600.0, 300.0, 700.0, 300.0]],
            vec![[650.0, 250.0, 650.0, 350.0]],
            vec![
                [600.0, 300.0, 650.0, 300.0],
                [650.0, 300.0, 660.0, 320.0],
                [660.0, 320.0, 655.0, 330.0],
            ],
        ] {
            let end = [hexagon(), more].concat();
            asked(&with(shaft(), width, dash, &end), OTHER);
        }
        let edge = vec![[880.0, 348.661, 840.0, 348.661]];
        let end = [corner(), edge].concat();
        asked(&with(plate(), width, dash, &end), OTHER);
    }
}

#[test]
fn a_view_whose_sides_and_edges_are_one_line_is_seen_too() {
    // The L again: its upright side goes on down to the foot, and the lower one starts at the middle of it.
    let one = [
        [840.0, 212.598, 880.0, 212.598],
        [880.0, 212.598, 880.0, 484.724],
        [880.0, 348.661, 919.0, 348.661],
        [919.0, 348.661, 919.0, 484.724],
        [919.0, 484.724, 840.0, 484.724],
        [840.0, 484.724, 840.0, 212.598],
    ];
    asked(&with(plate(), 0.7, "none", &one), OTHER);
    // A rib on a base: the upper side of the base is one line, and the rib stands on the middle of it. So no end of the
    // upper half is an end of the lower one.
    let rib = [
        [860.0, 348.661, 860.0, 212.598],
        [860.0, 212.598, 890.0, 212.598],
        [890.0, 212.598, 890.0, 348.661],
        [840.0, 348.661, 919.0, 348.661],
        [919.0, 348.661, 919.0, 484.724],
        [919.0, 484.724, 840.0, 484.724],
        [840.0, 484.724, 840.0, 348.661],
    ];
    asked(&with(plate(), 0.7, "none", &rib), OTHER);
}

#[test]
fn a_view_in_two_other_widths_is_one_view() {
    let (thin, thick) = (&corner()[..3], &corner()[3..]);
    let file = with(plate(), 0.7, "none", thin);
    asked(&with(file, 0.5, "none", thick), OTHER);
    // One half as wide as the edges of the other views: the builder sees a view that is not closed.
    let file = with(plate(), 0.7, "none", thin);
    let text = told(&with(file, 1.42, "none", thick));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_closed_shape_in_line_with_nothing_is_named() {
    // An end view that stands 3 points too low, and a triangle anywhere.
    let low = [[840.0, 215.598], [919.0, 487.724], [840.0, 487.724]];
    let anywhere = [[900.0, 100.0], [1000.0, 100.0], [900.0, 190.0]];
    let one = with(shaft(), 0.7, "none", &lines_of(&anywhere));
    built(
        &one,
        "1 closed shape in another kind of line, in line with no view, such as a table or a symbol (it is in the upper right, 100 points of the page wide and 90 points of the page high; ",
    );
    // Without one there is no word about it.
    assert!(!told(&shaft()).contains("closed shape"));
    // The example has a frame, which is named apart, and the sign of its projection. A shape beside them is one more, and the largest is named.
    built(
        &plate(),
        "3 closed shapes in other kinds of lines, in line with no view, such as the sign of the projection (",
    );
    let more = with(plate(), 0.7, "none", &lines_of(&low));
    built(
        &more,
        "4 closed shapes in other kinds of lines, in line with no view, such as a table or a symbol (the largest is at the right, about 13.9 mm wide and about 48 mm high; ",
    );
}

#[test]
fn a_frame_is_named_as_what_it_is_and_nothing_else_is_taken_for_one() {
    const FRAME: &str =
        "Taken for the sheet and not for the part: its frame, with what stands on it";
    // The page of the shaft is as large as that of the plate.
    let page = &shaft()["drawing"]["page"];
    let [wide, high] = ["width", "height"].map(|k| page[k].as_f64().unwrap());
    let edge = common::rectangle(20.0, 20.0, wide - 20.0, high - 20.0);
    let table = [
        [wide - 220.0, high - 20.0, wide - 220.0, high - 90.0],
        [wide - 220.0, high - 90.0, wide - 20.0, high - 90.0],
    ];
    // Alone, and with a title block on it. What hangs on it can be a view: that is said too.
    for lines in [edge.clone(), [edge.clone(), table.to_vec()].concat()] {
        let text = told(&with(shaft(), 0.7, "none", &lines));
        for words in [FRAME, "If a view hangs on it, this is not the whole part"] {
            assert!(text.contains(words), "{words}: {text}");
        }
        assert!(!text.contains("closed shape"), "{text}");
    }
    // In line with a view it stays a question.
    let end = [
        [600.0, 250.0, wide - 20.0, 250.0],
        [600.0, 250.0, 600.0, 350.0],
        [600.0, 350.0, wide - 20.0, 350.0],
    ];
    let hangs = [edge.clone(), end.to_vec()].concat();
    asked(&with(shaft(), 0.7, "none", &hangs), OTHER);
    // A shape around the views that is not along the edges of the page is no frame, and stands in the list of what is not built.
    let around = common::rectangle(190.0, 240.0, 520.0, 400.0);
    let inner = common::rectangle(34.0, 34.0, wide - 34.0, high - 34.0);
    let other = lines_of(&[[900.0, 100.0], [1000.0, 100.0], [900.0, 190.0]]);
    let text = told(&with(shaft(), 0.7, "none", &around));
    assert!(!text.contains(FRAME), "{text}");
    assert!(text.contains("Not built: 1 closed shape"), "{text}");
    // A frame of two lines is one frame (#358). Another shape beside it is not hidden by it.
    let text = told(&with(shaft(), 0.7, "none", &[edge.clone(), inner].concat()));
    assert!(
        text.contains(FRAME) && !text.contains("closed shape"),
        "{text}"
    );
    let text = told(&with(shaft(), 0.7, "none", &[edge, other].concat()));
    assert!(text.contains(FRAME), "{text}");
    assert!(text.contains("Not built: 1 closed shape"), "{text}");
}

/// Ø44 x 38 as a section, 5 points for a mm, with a bore of Ø20 that is 14 deep, and in its floor one of Ø10 down to 30.
/// The note belongs to this one of the sizes: 38, 14, 30, Ø44, Ø20, Ø10. `turned`: the bore is open at the right.
fn blind(turned: bool, note: &str, of: usize) -> Value {
    let mut file = sheet();
    let x = |mm: f64| {
        if turned {
            390.0 - 5.0 * mm
        } else {
            200.0 + 5.0 * mm
        }
    };
    let line =
        |a: f64, b: f64, r: f64| [-r, r].map(|r| [x(a), 300.0 + 5.0 * r, x(b), 300.0 + 5.0 * r]);
    let across = |a: f64, r: f64| [x(a), 300.0 - 5.0 * r, x(a), 300.0 + 5.0 * r];
    let mut edges = [
        line(0.0, 38.0, 22.0),
        line(0.0, 14.0, 10.0),
        line(14.0, 30.0, 5.0),
    ]
    .concat();
    edges.extend([
        across(0.0, 22.0),
        across(38.0, 22.0),
        across(14.0, 10.0),
        across(30.0, 5.0),
    ]);
    draw(&mut file, 1.4, "none", &edges, &[]);
    let hatch = [240.0, 280.0, 320.0].map(|x| [x, 205.0, x + 20.0, 225.0]);
    draw(&mut file, 0.5, "none", &hatch, &[]);
    for (mm, y) in [(38.0, 450.0), (14.0, 430.0), (30.0, 440.0)] {
        size(&mut file, "length", mm, &[[x(0.0), y], [x(mm), y]], None);
    }
    for mm in [44.0, 20.0, 10.0] {
        let r = 2.5 * mm;
        let round = [[300.0 + r, 300.0], [300.0, 300.0 + r], [300.0 - r, 300.0]];
        size(&mut file, "diameter", mm, &round, None);
    }
    depth(&mut file, note, of);
    file
}

#[test]
fn the_depth_of_a_bore_is_its_length() {
    let refused = "a depth that no hole of the part has";
    for turned in [false, true] {
        for (note, of) in [("x 14 DEEP", 4), ("x 30 DEEP", 5)] {
            let file = blind(turned, note, of);
            built(&file, "a turned part");
            built(&file, "a bore, with the diameters");
            // The part goes by the length, and the panel says so.
            built(&file, "that follows from the other sizes");
        }
        // Another number, that of the other bore, from the wrong end, from the floor of the first one, and at the outside.
        for (note, of) in [
            ("x 9 DEEP", 4),
            ("x 30 DEEP", 4),
            ("x 14 DEEP", 5),
            ("x 24 DEEP", 4),
            ("x 16 DEEP", 5),
            ("x 38 DEEP", 3),
        ] {
            asked(&blind(turned, note, of), refused);
        }
    }
}

#[test]
fn a_view_that_the_lines_of_its_size_touch_is_seen_too() {
    // Extension lines that begin at the corners and end at the dimension line close a larger shape together with the view.
    let (left, right, low, high) = (840.0, 919.0, 212.598, 484.724);
    let below = [
        [left, high, left, 505.0],
        [right, high, right, 505.0],
        [left, 505.0, right, 505.0],
    ];
    let above = below.map(|[a, b, c, d]| [a, low + high - b, c, low + high - d]);
    let beside = [
        [right, 348.661, 940.0, 348.661],
        [right, high, 940.0, high],
        [940.0, 348.661, 940.0, high],
    ];
    let edge = [[880.0, 348.661, 840.0, 348.661]];
    let mut above_too = corner();
    above_too[4] = [right, high, left, high];
    // At the upper side the L goes only as far as 880.
    let short = above.map(|l| l.map(|v| if v == right { 880.0 } else { v }));
    for more in [
        vec![&below[..]],
        vec![&short],
        vec![&beside],
        vec![&below, &beside],
        vec![&below, &short, &beside, &edge],
    ] {
        let end = [corner(), more.concat()].concat();
        asked(&with(plate(), 0.7, "none", &end), OTHER);
        // The size in a width of its own.
        let file = with(plate(), 0.7, "none", &corner());
        asked(&with(file, 0.5, "none", &more.concat()), OTHER);
    }
    // One line for a side and the extension line behind it.
    let mut one = corner();
    one.remove(5);
    one.push([left, low, left, 505.0]);
    one.extend(&below[1..]);
    asked(&with(plate(), 0.7, "none", &one), OTHER);
    // The end of the shaft, with a size over its whole width.
    let size = [
        [600.0, 300.0, 600.0, 400.0],
        [700.0, 300.0, 700.0, 400.0],
        [600.0, 400.0, 700.0, 400.0],
    ];
    let end = [hexagon(), size.to_vec()].concat();
    asked(&with(shaft(), 0.7, "none", &end), OTHER);
    // Marks between the two lines of a frame, two of them in line with the plate, are no view.
    let mut frame = common::rectangle(10.0, 10.0, 1180.0, 830.0);
    frame.extend(common::rectangle(24.0, 24.0, 1166.0, 816.0));
    frame.extend([413.8, 776.0].map(|x| [x, 816.0, x, 830.0]));
    frame.extend([212.9, 484.4].map(|y| [10.0, y, 24.0, y]));
    built(&with(plate(), 0.7, "none", &frame), "a plate of");
    let end = [corner(), below.to_vec(), frame].concat();
    asked(&with(plate(), 0.7, "none", &end), OTHER);
    // The same three lines without a view in them close nothing.
    built(&with(plate(), 0.7, "none", &below), "a plate of");
}
