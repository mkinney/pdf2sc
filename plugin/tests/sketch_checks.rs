//! A size that contradicts the others is named in each view, also in one that stays as it is drawn (#359). The sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, P, Said, across, box_of, down, round};
use common::views::{knot, plate, seen, web};
use std::f64::consts::TAU;

/// The plate with 20 + 80 mm in a row, and this number for both.
fn row(notches: usize, whole: f64) -> Drawing {
    let mut out = plate(notches);
    out.sizes[0].value = whole;
    let parts = [
        across(20.0, 100.0, 180.0, 460.0),
        across(80.0, 180.0, 500.0, 460.0),
    ];
    out.sizes.splice(0..0, parts);
    out
}

/// A length between two places, along a slope too.
fn between(value: f64, p: P, q: P) -> Said {
    let mut out = across(value, 0.0, 1.0, 0.0);
    out.points = vec![p, q];
    out
}

fn triangle(corners: [P; 3]) -> Vec<[f64; 4]> {
    let next = |i: usize| corners[(i + 1) % 3];
    let line = |i: usize| [corners[i][0], corners[i][1], next(i)[0], next(i)[1]];
    (0..3).map(line).collect()
}

#[test]
fn a_whole_that_is_not_the_sum_is_named_however_many_places_there_are() {
    for notches in [10, 40] {
        let wrong = seen(&row(notches, 100.5));
        let checks = wrong.checks();
        assert_eq!(checks.len(), 1, "{notches}: {:?}", wrong.rows);
        assert!(checks[0].starts_with("Check 100.5 mm: the sketch has 100"));
        // It is not in the list of those that only measure.
        let mut others = wrong.rows.iter().filter(|r| !r[0].starts_with("Check"));
        assert!(!others.any(|r| r.concat().contains("100.5")), "{notches}");
        let right = seen(&row(notches, 100.0));
        assert!(right.checks().is_empty(), "{notches}: {:?}", right.rows);
    }
    // The dimension shows the length of the sketch, and its name asks to look.
    let wrong = seen(&row(40, 100.5));
    let all = wrong.sketches[0]["sketch"]["constraints"].as_array();
    let its = all.unwrap().iter().find(|c| c["driven_param"].is_string());
    let value = its.unwrap()["value"].as_f64().unwrap();
    assert!((value - 100.0).abs() < 0.2, "{value}");
}

/// The lines have the odd number too: only the other sizes show it.
#[test]
fn a_whole_that_is_drawn_as_it_is_written_is_named_too() {
    let mut sheet = row(40, 100.0);
    sheet.sizes[1].value = 79.5;
    let seen = seen(&sheet);
    let whole = "Check 100 mm: the other sizes say 99.5 mm";
    assert!(seen.checks().contains(&whole), "{:?}", seen.rows);
}

/// A plate of many places with this triangle in it, a slope of 50 over 40 and 30, and a circle of 10.
fn inside(slope: f64, radius: f64) -> Drawing {
    let mut out = plate(40);
    let corners = [[140.0, 380.0], [300.0, 380.0], [140.0, 260.0]];
    let (middle, at) = ([400.0, 300.0], [0.3, 2.4, 4.5]);
    out.solid.extend(triangle(corners));
    out.arcs.push([middle[0], middle[1], 20.0, 0.0, TAU]);
    out.sizes.extend([
        across(40.0, 140.0, 300.0, 460.0),
        down(30.0, 260.0, 380.0, 60.0),
        round("diameter", 10.0, middle, 20.0, at),
        between(slope, corners[2], corners[1]),
        round("radius", radius, middle, 20.0, at),
    ]);
    out
}

#[test]
fn a_slope_and_a_radius_that_contradict_the_others_are_named_there_too() {
    let right = seen(&inside(50.0, 5.0));
    assert!(right.checks().is_empty(), "{:?}", right.rows);
    let wrong = seen(&inside(50.4, 5.12));
    let rows = wrong.checks();
    assert_eq!(rows.len(), 2, "{:?}", wrong.rows);
    assert!(rows[0].starts_with("Check 50.4 mm: "), "{rows:?}");
    assert!(rows[1].starts_with("Check 5.12 mm: "), "{rows:?}");
}

/// Few places, and thousands of lines between them: the view stays because of the work.
#[test]
fn it_is_named_in_a_view_that_stays_because_of_the_work() {
    let sum = |more: f64| {
        let mut sheet = web(3900);
        let mut whole = sheet.sizes[0].clone();
        whole.value += more;
        let [left, right] = [0, 1].map(|i| whole.points[i][0]);
        let middle = knot(5)[0];
        let part = |from: f64, to: f64| across((to - from) / 4.0, from, to, 470.0);
        sheet.sizes = vec![part(left, middle), part(middle, right), whole];
        seen(&sheet)
    };
    let right = sum(0.0);
    assert!(right.says("View 1 stays"), "{:?}", right.rows);
    assert!(right.checks().is_empty(), "{:?}", right.rows);
    let wrong = sum(0.5);
    assert!(wrong.says("View 1 stays"), "{:?}", wrong.rows);
    assert_eq!(wrong.checks().len(), 1, "{:?}", wrong.rows);
}

/// A flat triangle: a base that is a little too long pulls its top far down, so its sizes are not taken.
#[test]
fn it_is_named_in_a_view_whose_sizes_do_not_come_together() {
    let top = 300.0 - 4.0 * (50.5_f64.powi(2) - 50.0_f64.powi(2)).sqrt();
    let corners = [[100.0, 300.0], [500.0, 300.0], [300.0, top]];
    let sheet = |base: f64| Drawing {
        solid: triangle(corners),
        sizes: vec![
            across(base, 100.0, 500.0, 340.0),
            between(50.5, corners[0], corners[2]),
            between(50.5, corners[2], corners[1]),
            down(7.1, top, 300.0, 60.0),
        ],
        ..Drawing::new()
    };
    let right = seen(&sheet(100.0));
    assert!(right.checks().is_empty(), "{:?}", right.rows);
    let wrong = seen(&sheet(100.9));
    assert!(wrong.says("View 1 stays"), "{:?}", wrong.rows);
    let row = "Check 7.1 mm: the other sizes say ";
    let mut checks = wrong.checks().into_iter();
    assert!(checks.any(|r| r.starts_with(row)), "{:?}", wrong.rows);
}

/// A detail that is drawn twice as large has no dimensions, and its sizes are compared all the same.
#[test]
fn it_is_named_in_a_view_of_another_scale() {
    let detail = |whole: f64| {
        let mut sheet = plate(10);
        sheet.solid.extend(box_of(620.0, 100.0, 700.0, 180.0));
        sheet.solid.extend(box_of(700.0, 100.0, 780.0, 180.0));
        sheet.sizes.extend([
            across(10.0, 620.0, 700.0, 80.0),
            across(10.0, 700.0, 780.0, 80.0),
            across(whole, 620.0, 780.0, 60.0),
        ]);
        seen(&sheet)
    };
    let right = detail(20.0);
    assert!(right.checks().is_empty(), "{:?}", right.rows);
    let wrong = detail(20.5);
    let row = ["Check 20.5 mm: the other sizes say 20 mm"];
    assert_eq!(wrong.checks(), row, "{:?}", wrong.rows);
}
