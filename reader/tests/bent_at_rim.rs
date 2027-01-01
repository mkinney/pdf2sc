//! The line of a Ø or R that leaves its round with a small bend, to the side of a level text (#583). All sheets are made up, and their
//! answers worked out by hand.
//! Provenance: original code; plane geometry.

mod common;

use common::page::{arc, head, line, one, scaled, text};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::{Point, distance};
use pdf2sc_reader::sizes::{Doubt, Size};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The sheets of `scaled` have half a mm for each point.
const MIDDLE: Point = [260.0, 260.0];
const RADIUS: f64 = 30.0;
/// Where the line of the size leaves the round, in degrees.
const TURN: f64 = -20.0;

fn way(degrees: f64) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos, sin]
}

fn from(p: Point, degrees: f64, long: f64) -> Point {
    let [x, y] = way(degrees);
    [p[0] + long * x, p[1] + long * y]
}

/// A line from `begin` over the tip at the rim, where its arrow is, and on to `end` from there; the words begin right behind it.
fn call(page: &mut Page, begin: Point, degrees: f64, end: Point, said: &str) {
    let tip = from(MIDDLE, degrees, RADIUS);
    line(page, begin, tip);
    line(page, tip, end);
    head(page, tip, way(degrees));
    text(page, said, [end[0] + 3.0, end[1] + 3.5], 10.0);
}

/// A hole with its diameter; outside, the line turns by so many degrees.
fn hole(bend: f64) -> Page {
    let mut page = scaled();
    arc(&mut page, MIDDLE, RADIUS, 0.0, TAU);
    let far = from(MIDDLE, TURN + 180.0, RADIUS);
    let end = from(from(MIDDLE, TURN, RADIUS), TURN + bend, 90.0);
    call(&mut page, far, TURN, end, "Ø30");
    head(&mut page, far, way(TURN + 180.0));
    page
}

fn is_at(size: &Size) -> bool {
    let at = |p: &Point| (distance(*p, MIDDLE) - RADIUS).abs() < 0.1;
    size.points.len() == 3 && size.points.iter().all(at)
}

/// Straight on, and with a bend of some degrees to each side.
#[test]
fn a_diameter_is_joined_over_a_bend_at_the_rim() {
    for bend in [-20.0, -6.0, -2.0, 0.0, 2.0, 6.0, 20.0_f64] {
        let all = hole(bend).sizes().unwrap();
        let size = one(&all, "Ø30");
        assert!(is_at(size) && size.sure(), "{bend}: {size:?}");
    }
}

/// The line of a radius begins at the middle of its arc.
#[test]
fn a_radius_is_joined_over_a_bend_at_the_rim() {
    let mut page = scaled();
    arc(&mut page, MIDDLE, RADIUS, -FRAC_PI_2, FRAC_PI_2);
    line(&mut page, [160.0, 230.0], [260.0, 230.0]);
    line(&mut page, [290.0, 260.0], [290.0, 320.0]);
    let end = from(from(MIDDLE, -40.0, RADIUS), -32.0, 70.0);
    call(&mut page, MIDDLE, -40.0, end, "R15");
    let all = page.sizes().unwrap();
    let size = one(&all, "R15");
    assert!(is_at(size) && size.sure(), "{size:?}");
}

/// A line that turns off at the rim is another line, such as an edge that runs along the round there.
#[test]
fn a_line_that_turns_off_at_the_rim_is_not_followed() {
    for bend in [-90.0, -50.0, 50.0, 90.0_f64] {
        let all = hole(bend).sizes().unwrap();
        let size = one(&all, "Ø30");
        assert!(size.points.is_empty(), "{bend}: {size:?}");
        assert!(size.doubts.contains(&Doubt::NotJoined), "{bend}: {size:?}");
    }
}

/// Two lines go on from the same tip: nobody can tell which of them is meant.
#[test]
fn two_lines_that_go_on_are_not_followed() {
    let mut page = hole(6.0);
    let tip = from(MIDDLE, TURN, RADIUS);
    line(&mut page, tip, from(tip, TURN - 15.0, 90.0));
    let all = page.sizes().unwrap();
    let size = one(&all, "Ø30");
    assert!(size.doubts.contains(&Doubt::NotJoined), "{size:?}");
}
