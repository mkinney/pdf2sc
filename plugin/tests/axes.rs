//! Holes that are measured from the two axes of a view, and holes whose sizes outvote those of their thicker outline (#201).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, draw, loose, set, size, told};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const LEVEL: [f64; 4] = [80.0, 220.0, 520.0, 220.0];
const UPRIGHT: [f64; 4] = [260.0, 80.0, 260.0, 360.0];

/// A plate of 100 x 60, 4 points for a mm. Its axes cross at 40, 30, and its two holes are measured from there.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.chain = vec![LEVEL, UPRIGHT];
    let at = [0.3, 2.4, 4.5];
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(40.0, 100.0, 260.0, 400.0),
        down(30.0, 100.0, 220.0, 30.0),
        across(25.0, 160.0, 260.0, 160.0),
        across(45.0, 260.0, 440.0, 280.0),
        down(15.0, 160.0, 220.0, 160.0),
        down(15.0, 220.0, 280.0, 440.0),
        round("diameter", 10.0, [160.0, 160.0], 20.0, at),
        round("diameter", 12.0, [440.0, 280.0], 24.0, at),
    ]);
    d
}

/// The sheet with its holes in this width; the outline is 1.4 wide.
fn with(d: &Drawing, width: f64, holes: &[[f64; 3]]) -> Value {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    let holes: Vec<[f64; 5]> = holes.iter().map(|h| [h[0], h[1], h[2], 0.0, TAU]).collect();
    draw(&mut file, width, "none", &[], &holes);
    file
}

const HOLES: [[f64; 3]; 2] = [[160.0, 160.0, 20.0], [440.0, 280.0, 24.0]];

#[test]
fn holes_are_measured_from_the_axes_of_their_view() {
    let file = with(&plate(), 1.4, &HOLES);
    built(&file, "hole 2");
    assert!(told(&file).contains("the two middle lines across the whole of the front view"));
    // The place of the axes is a size like any other: without it nothing is guessed.
    let mut d = plate();
    d.sizes.remove(2);
    asked(&with(&d, 1.4, &HOLES), "a place without a size");
}

/// The level line runs through the middle of the view and has its reason. The other one has none when nothing is measured from it.
#[test]
fn a_line_that_nothing_is_measured_from_is_handed_on() {
    let mut d = plate();
    d.sizes[4] = across(15.0, 100.0, 160.0, 160.0);
    d.sizes[5] = across(85.0, 100.0, 440.0, 280.0);
    d.sizes.remove(2);
    assert_eq!(loose(&with(&d, 1.4, &HOLES)), 1);
    assert_eq!(loose(&with(&plate(), 1.4, &HOLES)), 0);
    // A third line across the view: then it is not known which ones are the axes.
    let mut d = plate();
    d.chain.push([350.0, 80.0, 350.0, 360.0]);
    let text = told(&with(&d, 1.4, &HOLES));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

/// Of 34 sizes 24 are diameters, and the holes are thinner than the outline.
#[test]
fn sized_holes_do_not_pass_for_the_outline() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(10.0, 100.0, 140.0, 360.0),
        down(10.0, 100.0, 140.0, 80.0),
    ]);
    let column = |i: usize| 140.0 + 60.0 * i as f64;
    let row = |k: usize| 140.0 + 50.0 * k as f64;
    d.sizes
        .extend((0..5).map(|i| across(15.0, column(i), column(i + 1), 360.0)));
    d.sizes
        .extend((0..3).map(|k| down(12.5, row(k), row(k + 1), 80.0)));
    let mut holes = Vec::new();
    for at in (0..6).flat_map(|i| (0..4).map(move |k| [column(i), row(k)])) {
        d.sizes
            .push(round("diameter", 5.0, at, 10.0, [0.3, 2.4, 4.5]));
        holes.push([at[0], at[1], 10.0]);
    }
    built(&with(&d, 1.0, &holes), "hole 24: ");
    // One circle lies outside: then they are no holes of it, and nothing is built without them.
    holes[23][0] = 700.0;
    let text = told(&with(&d, 1.0, &holes));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}
