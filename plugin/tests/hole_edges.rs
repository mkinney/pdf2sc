//! A length that ends at the edge of a hole (#572): the middle is half the diameter farther, as a formula. Where the length is about the
//! middle, or can be about something else, nothing is added. All drawings are made up, and the right places worked out by hand.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use pdf2sc_plugin::build::hole_edges::SMALL;
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::plan::{Plan, plan};
use serde_json::Value;
use std::f64::consts::TAU;

/// The middles of the large hole and of the small one on the page, three points for a mm.
const C: [f64; 2] = [190.0, 210.0];
const B: [f64; 2] = [280.0, 210.0];

/// A plate of 80 x 40 x 10 mm with a hole at C whose radius is `r` points. Its sizes 0 to 2 are those of the plate, 3 is the diameter.
fn plate(r: f64, sizes: Vec<Said>) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    hole(&mut d, C, r);
    d.sizes.extend(sizes);
    d
}

fn hole(d: &mut Drawing, c: [f64; 2], r: f64) {
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
    let its = round("diameter", 2.0 * r / 3.0, c, r, [0.3, 0.8, 1.3]);
    d.sizes.push(its.words("THRU"));
}

/// The large hole of 20 mm and, as size 4, a small one of 10 mm 30 mm beside it. Both stand 20 mm high by size 5.
fn two(sizes: Vec<Said>) -> Drawing {
    let mut d = plate(30.0, Vec::new());
    hole(&mut d, B, 15.0);
    d.sizes.push(down(20.0, C[1], 270.0, 80.0));
    d.sizes.extend(sizes);
    d
}

fn planned(file: &Value) -> Result<Plan, String> {
    let file = pdf2sc_plugin::file::read(file.to_string().as_bytes())
        .ok()
        .unwrap();
    plan(&file).map_err(|why| why.rule)
}

/// How far from the left the middle of each hole stands, as the formula of the design.
fn from_left(d: &Drawing) -> Vec<String> {
    let plan = planned(&d.file()).unwrap();
    assert!(!said(&plan), "{:?}", plan.assumed);
    let circles = plan
        .steps
        .iter()
        .filter(|s| s.0 == "sketch.circle.center")
        .map(|s| s.1["center"][0].as_str().unwrap().to_owned());
    circles.collect()
}

fn said(plan: &Plan) -> bool {
    plan.assumed.iter().any(|t| t.ends_with(SMALL))
}

fn up() -> Said {
    down(20.0, C[1], 270.0, 80.0)
}

#[test]
fn a_length_to_the_edge_goes_on_by_half_the_diameter() {
    let near = across(20.0, 100.0, C[0] - 30.0, 130.0);
    assert_eq!(from_left(&plate(30.0, vec![near, up()])), ["{3} / 2 + {4}"]);
    let far = across(40.0, 100.0, C[0] + 30.0, 130.0);
    assert_eq!(from_left(&plate(30.0, vec![far, up()])), ["{4} - {3} / 2"]);
}

/// The two ends of a length may come in either order.
#[test]
fn the_order_of_its_ends_is_nothing() {
    let turned = across(20.0, C[0] - 30.0, 100.0, 130.0);
    assert_eq!(
        from_left(&plate(30.0, vec![turned, up()])),
        ["{3} / 2 + {4}"]
    );
}

#[test]
fn a_length_to_the_middle_stays_as_it_is() {
    let middle = across(30.0, 100.0, C[0], 130.0);
    assert_eq!(from_left(&plate(30.0, vec![middle, up()])), ["{4}"]);
}

#[test]
fn between_two_holes_each_end_has_its_own_radius() {
    let first = || across(30.0, 100.0, C[0], 130.0);
    let ways = [
        (15.0, C[0] + 30.0, B[0] - 15.0),
        (45.0, C[0] - 30.0, B[0] + 15.0),
        (25.0, C[0], B[0] - 15.0),
    ];
    for (mm, from, to) in ways {
        let d = two(vec![first(), across(mm, from, to, 140.0)]);
        let mut places = from_left(&d);
        // By hand: the second hole stands at 30 + 30 mm, and the sizes are 30, 20, 10 and this one.
        let value = |text: &str| {
            let mut sum = 0.0;
            for term in text.replace(" - ", " + -").split(" + ") {
                let (sign, term) = term.strip_prefix('-').map_or((1.0, term), |t| (-1.0, t));
                let (size, half) = term.strip_suffix(" / 2").map_or((term, 1.0), |t| (t, 0.5));
                let i: usize = size.trim_matches(['{', '}']).parse().unwrap();
                sum += sign * half * d.sizes[i].value;
            }
            sum
        };
        places.sort_by(|a, b| value(a).total_cmp(&value(b)));
        let values: Vec<f64> = places.iter().map(|p| value(p)).collect();
        assert_eq!(values, [30.0, 60.0], "{places:?}");
    }
}

/// An edge of the part, or a hidden one, stands where the edge of the hole does: the length can be about that.
#[test]
fn a_length_that_can_be_about_something_else_is_not_led_on() {
    let near = || vec![across(20.0, 100.0, C[0] - 30.0, 130.0), up()];
    let mut dashed = plate(30.0, near());
    dashed.dashed.push([C[0] - 30.0, 150.0, C[0] - 30.0, 270.0]);
    assert!(planned(&dashed.file()).is_err());
    let mut other = plate(30.0, near());
    hole(&mut other, [C[0] - 30.0, 255.0], 6.0);
    assert_eq!(planned(&other.file()).err().as_deref(), Some(NO_SIZE));
}

/// A hole so small that its edge is a hair from its middle: a mark with both places. At the edge, that one is taken.
#[test]
fn a_very_small_hole_has_a_mark_with_both_values() {
    let mark = |r: f64, mm: f64, to: f64| {
        let d = plate(r, vec![across(mm, 100.0, to, 130.0), up()]);
        let plan = planned(&d.file()).unwrap();
        plan.assumed.into_iter().find(|t| t.ends_with(SMALL))
    };
    let edge = mark(0.3, 29.9, C[0] - 0.3).unwrap();
    assert!(edge.contains("is taken to the edge"), "{edge}");
    assert!(edge.contains("it is 30 mm, and 29.9 mm when"), "{edge}");
    let unclear = mark(0.15, 30.0, C[0]).unwrap();
    assert!(unclear.contains("is taken to the middle"), "{unclear}");
    assert!(
        unclear.contains("it is 30 mm, and 30.05 mm when"),
        "{unclear}"
    );
    // The line stands at the middle. A reader can not tell that from the edge: it has the mark too.
    let middle = mark(0.3, 30.0, C[0]).unwrap();
    assert!(middle.contains("is taken to the middle"), "{middle}");
    assert!(middle.contains("it is 30 mm, and 30.1 mm when"), "{middle}");
    // In a hole of 0.8 points and more the two are apart.
    assert_eq!(mark(0.84, 30.0, C[0]), None);
    assert_eq!(mark(0.84, 29.72, C[0] - 0.84), None);
    // But not when the line stands halfway.
    let halfway = mark(0.84, 30.0, C[0] - 0.39).unwrap();
    assert!(halfway.contains("is taken to the middle"), "{halfway}");
}

/// A flat plate in one view goes by other code (flat.rs), and by the same rule.
#[test]
fn a_flat_plate_has_the_same_rule() {
    let text = include_str!("../../format/examples/flat-holes.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    let centres = |file: &Value| -> Vec<String> {
        let plan = planned(file).unwrap();
        assert!(!said(&plan), "{:?}", plan.assumed);
        let circles = plan.steps.iter().filter(|s| s.0 == "sketch.circle.center");
        circles
            .map(|s| s.1["center"][0].as_str().unwrap().to_owned())
            .collect()
    };
    assert!(centres(&file).contains(&"{1}".to_owned()));
    // The hole of 20 in the middle: 35 from the left to its edge in place of 45 to its middle.
    let size = &mut file["dimensions"][1];
    (size["value"], size["text"]) = (35.0.into(), "35".into());
    size["points"][1][0] = 469.874.into();
    let centres = centres(&file);
    assert!(centres.contains(&"{1} + {2} / 2".to_owned()), "{centres:?}");
}
