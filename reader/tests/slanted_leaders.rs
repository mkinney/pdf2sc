//! A leader belongs to the round that its tip touches, from whatever side it comes (#501). Where the tip touches more than that, the
//! number has to say which round is meant; where it cannot, the size asks. All sheets are made up, and their answers worked out by hand.
//! Provenance: original code; plane geometry.

mod common;

use common::page::{arc, blank, head, line, one, rect, scaled, text};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::{Point, distance};
use pdf2sc_reader::sizes::{Doubt, Size, Sizes};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The sheets of `scaled` have half a mm for each point: a round of this radius in points has the same number as its diameter in mm.
const HOLE: f64 = 30.0;
const MIDDLE: Point = [300.0, 230.0];

fn on(centre: Point, radius: f64, degrees: f64) -> Point {
    let a = degrees.to_radians();
    [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()]
}

fn ring(page: &mut Page, centre: Point, radius: f64) {
    arc(page, centre, radius, 0.0, TAU);
}

/// An arrow at `tip` with a line of 50 points that leaves it at this angle, a short level piece, and the words behind it.
fn leader(page: &mut Page, tip: Point, degrees: f64, said: &str) {
    let bend = on(tip, 50.0, degrees);
    let side = if bend[0] < tip[0] { -1.0 } else { 1.0 };
    let end = [bend[0] + 8.0 * side, bend[1]];
    line(page, tip, bend);
    line(page, bend, end);
    head(page, tip, on([0.0, 0.0], 1.0, degrees + 180.0));
    let wide = 5.6 * said.chars().count() as f64;
    let from = if side > 0.0 { 3.0 } else { -3.0 - wide };
    text(page, said, [end[0] + from, end[1] + 3.5], 10.0);
}

fn read(page: &Page) -> Sizes {
    page.sizes().unwrap()
}

fn is_at(size: &Size, centre: Point, radius: f64) -> bool {
    let on = |p: &Point| (distance(*p, centre) - radius).abs() < 0.1;
    size.points.len() == 3 && size.points.iter().all(on)
}

/// It stands at this round, and nothing asks.
fn joined(all: &Sizes, said: &str, centre: Point, radius: f64, what: &str) {
    let size = one(all, said);
    assert!(is_at(size, centre, radius), "{what}: {size:?}");
    assert!(size.sure(), "{what}: {:?}", size.doubts);
}

/// It stands at no round, and says so.
fn asks(all: &Sizes, said: &str, what: &str) {
    let size = one(all, said);
    assert!(size.points.is_empty(), "{what}: {size:?}");
    assert!(size.doubts.contains(&Doubt::NotJoined), "{what}: {size:?}");
}

/// A block with a round corner at its upper right; gives the middle of the round.
fn corner(page: &mut Page, radius: f64) -> Point {
    let [left, top, right, low] = [180.0, 180.0, 320.0, 290.0];
    line(page, [left, top], [right - radius, top]);
    line(page, [right, top + radius], [right, low]);
    line(page, [right, low], [left, low]);
    line(page, [left, low], [left, top]);
    let middle = [right - radius, top + radius];
    arc(page, middle, radius, -FRAC_PI_2, FRAC_PI_2);
    middle
}

#[test]
fn a_leader_at_any_slant_belongs_to_the_hole_that_it_touches() {
    let sheet = |mut page: Page, slant: f64| {
        ring(&mut page, MIDDLE, HOLE);
        leader(&mut page, on(MIDDLE, HOLE, -50.0), slant - 50.0, "Ø30");
        read(&page)
    };
    for slant in [0.0, 30.0, 45.0, 60.0, -30.0, -45.0, -60.0] {
        let what = format!("{slant} degrees");
        joined(&sheet(scaled(), slant), "Ø30", MIDDLE, HOLE, &what);
        // Nothing says the scale, and the tip touches this one round only.
        let all = sheet(blank(), slant);
        let size = one(&all, "Ø30");
        assert!(is_at(size, MIDDLE, HOLE), "{what}, no scale: {size:?}");
        assert!(size.doubts.is_empty(), "{what}, no scale: {size:?}");
    }
}

#[test]
fn a_leader_at_any_slant_belongs_to_the_outer_corner_that_it_touches() {
    for slant in [0.0, 30.0, 45.0, 60.0, -30.0, -45.0] {
        let mut page = scaled();
        let middle = corner(&mut page, 40.0);
        leader(&mut page, on(middle, 40.0, -45.0), slant - 45.0, "R20");
        joined(&read(&page), "R20", middle, 40.0, &format!("{slant}"));
    }
}

#[test]
fn of_two_circles_about_one_middle_it_is_the_one_at_the_tip() {
    for (radius, said) in [(18.0, "Ø18"), (HOLE, "Ø30")] {
        let mut page = scaled();
        ring(&mut page, MIDDLE, 18.0);
        ring(&mut page, MIDDLE, HOLE);
        // To the inner one it crosses the outer one on its way.
        leader(&mut page, on(MIDDLE, radius, -50.0), -5.0, said);
        joined(&read(&page), said, MIDDLE, radius, said);
    }
    // The tip says the outer one, the number the inner one.
    let mut page = scaled();
    ring(&mut page, MIDDLE, 18.0);
    ring(&mut page, MIDDLE, HOLE);
    leader(&mut page, on(MIDDLE, HOLE, -50.0), -5.0, "Ø18");
    let all = read(&page);
    let size = one(&all, "Ø18");
    assert!(size.doubts.contains(&Doubt::OtherCircle), "{size:?}");
}

#[test]
fn a_round_that_the_leader_only_crosses_is_not_meant() {
    let mut page = scaled();
    ring(&mut page, MIDDLE, HOLE);
    let tip = on(MIDDLE, HOLE, -50.0);
    ring(&mut page, on(tip, 25.0, -5.0), 9.0);
    leader(&mut page, tip, -5.0, "Ø30");
    joined(&read(&page), "Ø30", MIDDLE, HOLE, "crossed");
}

#[test]
fn a_tip_at_a_straight_edge_beside_a_round_needs_the_number() {
    // The edge runs 0.2 points to the right of the round: on paper the tip touches both.
    let sheet = |said: &str, off: f64| {
        let mut page = scaled();
        ring(&mut page, MIDDLE, HOLE);
        let x = MIDDLE[0] + HOLE + off;
        rect(&mut page, x - 130.0, MIDDLE[1] - 60.0, x, MIDDLE[1] + 50.0);
        leader(&mut page, [x, MIDDLE[1]], -50.0, said);
        read(&page)
    };
    joined(&sheet("Ø30", 0.2), "Ø30", MIDDLE, HOLE, "fits");
    asks(&sheet("Ø12", 0.2), "Ø12", "fits no round");
    asks(&sheet("Ø30", 4.0), "Ø30", "only beside it");
}

#[test]
fn a_fillet_beside_a_hole_keeps_its_own_leader() {
    for (at_hole, said) in [(false, "R20"), (true, "Ø16")] {
        let mut page = scaled();
        let middle = corner(&mut page, 40.0);
        // The hole ends 4 points inside of the round corner.
        let hole = on(middle, 20.0, -45.0);
        ring(&mut page, hole, 16.0);
        let (centre, radius) = if at_hole {
            (hole, 16.0)
        } else {
            (middle, 40.0)
        };
        leader(&mut page, on(centre, radius, -45.0), 5.0, said);
        joined(&read(&page), said, centre, radius, said);
    }
}

/// Two rounds that touch each other, and the tip is where they do.
fn touching(mut page: Page, other: f64, said: &str) -> Sizes {
    ring(&mut page, MIDDLE, HOLE);
    let tip = on(MIDDLE, HOLE, 0.0);
    ring(&mut page, [tip[0] + other, tip[1]], other);
    leader(&mut page, tip, -60.0, said);
    read(&page)
}

#[test]
fn of_two_rounds_at_the_tip_only_the_number_says_which() {
    joined(
        &touching(scaled(), 15.0, "Ø30"),
        "Ø30",
        MIDDLE,
        HOLE,
        "the large one",
    );
    let small = [MIDDLE[0] + HOLE + 15.0, MIDDLE[1]];
    joined(
        &touching(scaled(), 15.0, "Ø15"),
        "Ø15",
        small,
        15.0,
        "the small one",
    );
    asks(&touching(scaled(), HOLE, "Ø30"), "Ø30", "both fit");
    asks(&touching(scaled(), 15.0, "Ø22"), "Ø22", "none fits");
    asks(&touching(blank(), 15.0, "Ø30"), "Ø30", "no scale");
}

#[test]
fn a_round_that_is_drawn_twice_is_one_round() {
    // A hole from above and the dashed edge of the same hole below it.
    for (slant, dashed_first) in [(30.0, false), (45.0, true), (60.0, false)] {
        let mut page = scaled();
        for dashed in [dashed_first, !dashed_first] {
            ring(&mut page, MIDDLE, HOLE);
            if dashed && let Some((_, pen)) = page.arcs.last_mut() {
                pen.dash = "dash";
            }
        }
        leader(&mut page, on(MIDDLE, HOLE, -50.0), slant - 50.0, "Ø30");
        joined(&read(&page), "Ø30", MIDDLE, HOLE, &format!("{slant}"));
    }
}

#[test]
fn a_tip_inside_of_a_hole_touches_nothing() {
    let mut page = scaled();
    ring(&mut page, MIDDLE, HOLE);
    leader(&mut page, on(MIDDLE, HOLE - 6.0, -50.0), -5.0, "Ø30");
    asks(&read(&page), "Ø30", "inside");
}

/// The middle of a bite at a rim can be meant as well as the rim on which it lies (#475): the number says which.
#[test]
fn a_tip_at_the_middle_of_a_bite_on_its_rim_needs_the_number() {
    let (rim, bite) = (60.0, 15.0);
    let middle = on(MIDDLE, rim, -50.0);
    // Seen from the middle of the rim, half of the bite; and seen from the middle of the bite, half of its arc.
    let gap = 2.0 * (bite / (2.0 * rim)).asin();
    let half = (bite / (2.0 * rim)).acos();
    let way = |degrees: f64| degrees.to_radians();
    for (said, centre, radius) in [("Ø15", middle, bite), ("Ø60", MIDDLE, rim)] {
        let mut page = scaled();
        arc(&mut page, MIDDLE, rim, way(-50.0) + gap, TAU - 2.0 * gap);
        arc(&mut page, middle, bite, way(130.0) - half, 2.0 * half);
        leader(&mut page, middle, -5.0, said);
        joined(&read(&page), said, centre, radius, said);
    }
}

#[test]
fn a_note_at_a_slanted_leader_is_no_size() {
    for said in ["SEE NOTE 4", "DEBURR", "POLISH 3 SIDES"] {
        let mut page = scaled();
        ring(&mut page, MIDDLE, HOLE);
        leader(&mut page, on(MIDDLE, HOLE, -50.0), -5.0, said);
        let all = read(&page);
        let found: Vec<&str> = all.sizes.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(found, ["100", "50"], "{said}");
    }
}

#[test]
fn a_tip_where_an_arc_runs_into_its_edge_needs_the_number() {
    let sheet = |said: &str| {
        let mut page = scaled();
        let middle = corner(&mut page, 40.0);
        // Where the round ends and the level edge begins.
        leader(&mut page, on(middle, 40.0, -90.0), -40.0, said);
        (read(&page), middle)
    };
    let (all, middle) = sheet("R20");
    joined(&all, "R20", middle, 40.0, "the round");
    asks(&sheet("R7").0, "R7", "another number");
}

#[test]
fn a_line_along_the_edge_of_a_round_points_at_nothing() {
    let mut page = scaled();
    ring(&mut page, MIDDLE, HOLE);
    leader(&mut page, on(MIDDLE, HOLE, -90.0), -3.0, "Ø30");
    asks(&read(&page), "Ø30", "along the edge");
}
