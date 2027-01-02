//! Places that follow from a middle line in the middle of the outline (#383), and lines and holes a little beside it.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, set, size, told};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::Kind;
use pdf2sc_plugin::unusable::Unusable;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const AT: [f64; 3] = [0.3, 2.4, 4.5];
const NO_PLACE: &str = "a place without a size";

/// A plate of 100 x 60, 4 points for a mm, with an upright middle line at `x`; 300 is the middle. `holes`: x, y, radius.
fn plate(x: f64, holes: &[[f64; 3]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.chain.push([x, 80.0, x, 360.0]);
    d.arcs
        .extend(holes.iter().map(|h| [h[0], h[1], h[2], 0.0, TAU]));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
    ]);
    d
}

/// It is 8 mm thick.
fn file(d: &Drawing) -> Value {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

/// Two unlike holes with their sizes from the line.
fn from_line(x: f64) -> Drawing {
    let mut d = plate(x, &[[x - 100.0, 160.0, 20.0], [x + 140.0, 280.0, 24.0]]);
    d.sizes.extend([
        across(25.0, x - 100.0, x, 160.0),
        across(35.0, x, x + 140.0, 280.0),
        down(15.0, 100.0, 160.0, 160.0),
        down(15.0, 280.0, 340.0, 440.0),
        round("diameter", 10.0, [x - 100.0, 160.0], 20.0, AT),
        round("diameter", 12.0, [x + 140.0, 280.0], 24.0, AT),
    ]);
    d
}

/// Two holes at one height with one size between them, 50 mm.
fn between(shift: f64, radii: [f64; 2]) -> Drawing {
    let [a, b] = [200.0 + shift, 400.0 + shift];
    let mut d = plate(300.0, &[[a, 160.0, radii[0]], [b, 160.0, radii[1]]]);
    d.sizes.extend([
        across(50.0, a, b, 160.0),
        down(15.0, 100.0, 160.0, 160.0),
        round("diameter", radii[0] / 2.0, [a, 160.0], radii[0], AT)
            .times(if radii[0] == radii[1] { 2 } else { 1 }),
    ]);
    if radii[0] != radii[1] {
        let other = round("diameter", radii[1] / 2.0, [b, 160.0], radii[1], AT);
        d.sizes.push(other);
    }
    d
}

#[test]
fn holes_are_measured_from_a_line_in_the_middle() {
    let made = file(&from_line(300.0));
    built(&made, "hole 2");
    assert!(told(&made).contains("the middle line of the front view lies in its middle"));
}

/// 0.3 mm are 1.2 points here.
#[test]
fn a_line_a_little_beside_the_middle_is_not_used() {
    for off in [-1.2, 0.3, 1.2, 4.0] {
        let text = told(&file(&from_line(300.0 + off)));
        assert!(
            text.starts_with("The part cannot be built: "),
            "{off}: {text}"
        );
    }
}

#[test]
fn a_hole_on_the_line_needs_no_size_and_one_beside_it_does() {
    let with_hole = |x: f64| {
        let mut d = plate(300.0, &[[x, 160.0, 20.0]]);
        d.sizes.extend([
            down(15.0, 100.0, 160.0, 160.0),
            round("diameter", 10.0, [x, 160.0], 20.0, AT),
        ]);
        file(&d)
    };
    built(&with_hole(300.0), "hole 1");
    // So close that the solver takes both for one place, and a little further.
    for off in [0.3, 1.2] {
        asked(&with_hole(300.0 + off), NO_PLACE);
    }
}

#[test]
fn equal_holes_on_both_sides_lie_evenly() {
    let made = file(&between(0.0, [20.0, 20.0]));
    built(&made, "hole 1 (2 times)");
    assert!(told(&made).contains("lies evenly about the middle line of the front view"));
    // Not when they lie beside it, and not when they are unlike.
    asked(&file(&between(1.2, [20.0, 20.0])), NO_PLACE);
    asked(&file(&between(0.0, [20.0, 24.0])), NO_PLACE);
}

#[test]
fn a_short_cross_is_no_middle_line_of_the_outline() {
    let mut d = between(0.0, [20.0, 20.0]);
    d.chain = vec![[300.0, 180.0, 300.0, 260.0]];
    let text = told(&file(&d));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

/// A plate with one size from its middle line to its right end. The views from the right and from above say how thick it is.
fn half() -> Drawing {
    let mut d = plate(300.0, &[]);
    d.sizes[0] = across(50.0, 300.0, 500.0, 380.0);
    d.solid.extend(box_of(100.0, 20.0, 500.0, 52.0));
    d.solid.extend(box_of(560.0, 100.0, 592.0, 340.0));
    d.sizes.push(across(8.0, 560.0, 592.0, 380.0));
    d
}

/// Whether it is a part with these dimension lines without a number and these sizes that no part can go by.
fn made(unread: Vec<[[f64; 2]; 2]>, unusable: Vec<Unusable>) -> Result<(), String> {
    let bytes = half().file().to_string();
    let mut file = pdf2sc_plugin::file::read(bytes.as_bytes()).ok().unwrap();
    (file.unread, file.unusable) = (Some(unread), unusable);
    plan(&file).map(|_| ()).map_err(|why| why.rule)
}

/// A dimension line across the whole plate, and nobody could read its number: it can say something else than twice the half.
#[test]
fn a_length_that_could_not_be_read_speaks_against_the_line() {
    let with = |line| made(vec![line], Vec::new());
    assert_eq!(made(Vec::new(), Vec::new()), Ok(()));
    assert_eq!(
        with([[100.0, 400.0], [500.0, 400.0]]),
        Err(NO_PLACE.to_string())
    );
    // One that runs the other way says nothing about it.
    assert_eq!(with([[40.0, 100.0], [40.0, 340.0]]), Ok(()));
}

/// A size whose line was not found can be the one across the whole plate, unless it is no length or larger than the whole view, which is
/// 116.6 mm from corner to corner.
#[test]
fn a_length_without_its_line_speaks_against_the_line() {
    let made = |kind, value| {
        let one = Unusable {
            kind,
            text: "101".into(),
            value,
            points: Vec::new(),
            corners: None,
        };
        made(Vec::new(), vec![one])
    };
    for value in [Some(101.0), Some(25.4), None] {
        let why = made(Kind::Length, value);
        assert_eq!(why, Err(NO_PLACE.to_string()), "{value:?}");
    }
    assert_eq!(made(Kind::Length, Some(120.0)), Ok(()));
    assert_eq!(made(Kind::Diameter, Some(25.4)), Ok(()));
}
