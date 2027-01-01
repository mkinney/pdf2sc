//! What the drawing says of a missing length at another place: a size for reference that could not be used, and a dimension line or
//! a size at another view that shows the same axis of the part (#201, docs/decisions/201-assumed.md). Then nothing is measured. All
//! drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::unusable::Unusable;
use serde_json::{Value, json};

const ALL: [f64; 3] = [0.3, 2.4, 4.5];
const WHOLE: f64 = std::f64::consts::TAU;

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn says(mut file: File, words: &str) {
    let before = file.dimensions.len();
    let about = assume(&mut file, true).err().expect("a question").about;
    assert_eq!(file.dimensions.len(), before);
    let not = "it was not taken from the lines, because";
    assert!(about.contains(not) && about.contains(words), "{about}");
}

/// What was measured, in mm.
fn measured(mut file: File) -> Vec<f64> {
    let taken = assume(&mut file, true).map_err(|why| why.about).unwrap();
    let value = |size: usize| file.dimensions[size].value.unwrap();
    taken.iter().map(|t| value(t.size)).collect()
}

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with three holes of 6 mm: A at 26.67 from the left, B at 26.67 from A, and C
/// at this place, whose height is given.
fn three_holes(c: [f64; 2]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    for [x, y] in [[80.0, 30.0], [160.0, 30.0], c] {
        d.arcs.push([100.0 + x, 150.0 + y, 9.0, 0.0, WHOLE]);
        for wall in [y - 9.0, y + 9.0] {
            d.dashed.push([440.0, 150.0 + wall, 470.0, 150.0 + wall]);
        }
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [180.0, 180.0], 9.0, ALL).times(3),
        across(26.67, 100.0, 180.0, 130.0),
        across(26.67, 180.0, 260.0, 130.0),
        down(10.0, 150.0, 180.0, 370.0),
        down(c[1] / 3.0, 150.0, 150.0 + c[1], 380.0),
    ]);
    d
}

/// More lengths, each of them only for reference.
fn with_references(d: &Drawing, more: &[(f64, f64, f64)]) -> File {
    let mut json = d.file();
    for &(value, from, to) in more {
        let at = [[from, 120.0], [to, 120.0]];
        let n = common::size(&mut json, "length", value, &at, Some("REF"));
        let reference = json!({"role": "reference", "tolerance": null});
        common::set(&mut json["dimensions"][n], reference);
    }
    seen(&json)
}

#[test]
fn a_size_for_reference_that_leads_there_wins_also_when_another_one_does_not_add_up() {
    let d = three_holes([90.0, 90.0]);
    let (rounded, to_c) = ((53.3, 100.0, 260.0), (30.05, 100.0, 190.0));
    // Alone it is used, and without it the place is measured.
    assert!(measured(with_references(&d, &[to_c])).is_empty());
    assert_eq!(measured(with_references(&d, &[])), [30.0]);
    // 26.67 and 26.67 are 53.34. So none of the two is used, and the question names the one that leads there.
    let words = |n: usize| format!("this can follow from {{{n}}}, which is only for reference");
    says(with_references(&d, &[rounded, to_c]), &words(9));
    says(with_references(&d, &[to_c, rounded]), &words(8));
}

#[test]
fn a_hole_is_not_put_into_the_middle_when_a_size_for_reference_says_where_it_is() {
    // C is drawn in the middle of the plate and has a size of its own, and its height is not given.
    let mut d = three_holes([120.0, 60.0]);
    d.sizes.pop();
    d.sizes[3].count = 2;
    d.sizes
        .push(round("diameter", 6.0, [220.0, 210.0], 9.0, ALL));
    let (rounded, to_c) = ((53.3, 100.0, 260.0), (40.05, 100.0, 220.0));
    let mut file = with_references(&d, &[rounded]);
    let asks = assume(&mut file, true).unwrap();
    assert_eq!(asks[0].ask, "is it in the middle?");
    says(
        with_references(&d, &[rounded, to_c]),
        "this can follow from {9}, which is only for reference",
    );
}

/// A block of 80 x 40 x 20 mm in three views, 3 points for a mm: from the front, from above and from the right. A hole of 6 mm
/// goes through it, 7 mm from its back, and no text says that. It is round in the view from above, or in the one from the right.
fn block(from_above: bool) -> Drawing {
    let mut d = Drawing::new();
    let views = [
        (100.0, 150.0, 340.0, 270.0),
        (100.0, 40.0, 340.0, 100.0),
        (440.0, 150.0, 500.0, 270.0),
    ];
    for (x0, y0, x1, y1) in views {
        d.solid.extend(box_of(x0, y0, x1, y1));
    }
    let (above, right) = (61.0, 479.0);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 20.0),
        down(40.0, 150.0, 270.0, 530.0),
        across(20.0, 440.0, 500.0, 300.0),
    ]);
    if from_above {
        d.arcs.push([190.0, above, 9.0, 0.0, WHOLE]);
        for side in [-9.0, 9.0] {
            let (x, y) = (190.0 + side, right + side);
            d.dashed
                .extend([[x, 150.0, x, 270.0], [y, 150.0, y, 270.0]]);
        }
        d.sizes.extend([
            round("diameter", 6.0, [190.0, above], 9.0, ALL),
            across(30.0, 100.0, 190.0, 30.0),
        ]);
    } else {
        d.arcs.push([right, 190.0, 9.0, 0.0, WHOLE]);
        for side in [-9.0, 9.0] {
            let (y, z) = (above + side, 190.0 + side);
            d.dashed
                .extend([[100.0, y, 340.0, y], [100.0, z, 340.0, z]]);
        }
        d.sizes.extend([
            round("diameter", 6.0, [right, 190.0], 9.0, ALL),
            down(13.333, 150.0, 190.0, 520.0),
        ]);
    }
    d
}

#[test]
fn a_dimension_line_for_the_depth_is_heard_at_each_view_that_shows_the_depth() {
    // From the back to the hole, from the front to the hole, and all of the depth: at the view from above, and at the right one.
    let above = [[40.0, 61.0], [61.0, 100.0], [40.0, 100.0]];
    let right = [[479.0, 500.0], [440.0, 479.0], [440.0, 500.0]];
    // From beside the view to the hole.
    let beside = [
        [[80.0, 61.0], [80.0, 125.0]],
        [[425.0, 285.0], [479.0, 285.0]],
    ];
    for from_above in [true, false] {
        let file = || seen(&block(from_above).file());
        assert_eq!(measured(file()), [7.0], "{from_above}");
        let above = above.map(|[a, b]| [[80.0, a], [80.0, b]]);
        let right = right.map(|[a, b]| [[a, 285.0], [b, 285.0]]);
        for line in above.into_iter().chain(right).chain(beside) {
            let mut unread = file();
            unread.unread = Some(vec![line]);
            says(
                unread,
                "the number of a dimension line there could not be read",
            );
            let mut unusable = file();
            unusable.unusable.push(Unusable {
                kind: Kind::Length,
                text: "l3".into(),
                value: None,
                points: line.to_vec(),
                corners: None,
            });
            says(unusable, "the size \"l3\" can be about this");
        }
        // Lines for the width and for the height say nothing about it.
        let mut other = file();
        let wide = [[100.0, 285.0], [190.0, 285.0]];
        other.unread = Some(vec![wide, [[80.0, 150.0], [80.0, 190.0]]]);
        assert_eq!(measured(other), [7.0], "{from_above}");
    }
}
