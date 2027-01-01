//! One leader at rings on one middle, with a note that gives a size to each of them (#301). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{arm, head, one, round, sizes_of, two};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Size, Sizes};

const AT: [f64; 2] = [200.0, 200.0];

/// A counterbore as strokes, before a text that begins at x.
fn bore(x: f64, y: f64) -> String {
    let (a, b) = (x - 9.0, x - 2.0);
    format!(
        "{a} {} m {a} {y} l {b} {y} l {b} {} l S\n",
        y + 5.0,
        y + 5.0
    )
}

/// The leader ends at the ring `outer`, and its note has two rows: a hole, and its counterbore.
fn note(outer: f64, hole: &str, wide: &str) -> String {
    let [x, y] = AT;
    let (u, v) = (x + outer + 43.0, y - 3.5);
    arm(x, y, outer)
        + &text(hole, u, v)
        + &bore(u + 11.0, v - 15.0)
        + &text(wide, u + 11.0, v - 15.0)
}

fn read(content: &str) -> Sizes {
    sizes_of(&with(content))
}

/// How large the circle is at which a size stands.
fn radius(size: &Size) -> f64 {
    let [x, y] = size.points[0];
    (x - AT[0]).hypot(y - (400.0 - AT[1]))
}

fn is_at(all: &Sizes, text: &str, r: f64) {
    let size = one(all, text);
    let own = radius(size);
    assert!((own - r).abs() < 0.1, "{text} stands at a radius of {own}");
}

const HOLE: &str = "\\330.281 THRU";
const WIDE: &str = "\\330.500";

/// No line of the sheet has a length: the rings are as large to each other as the two sizes are.
#[test]
fn each_size_of_a_counterbore_stands_at_its_own_ring() {
    let [x, y] = AT;
    let all = read(&(note(50.0, HOLE, WIDE) + &round(x, y, 28.1)));
    is_at(&all, "Ø.281", 28.1);
    is_at(&all, "Ø.500", 50.0);
    for text in ["Ø.281", "Ø.500"] {
        assert!(one(&all, text).doubts.is_empty(), "{:?}", one(&all, text));
    }
}

/// The dashed ring of a thread stands between the two and has no size in the note.
#[test]
fn a_third_ring_takes_no_size() {
    let [x, y] = AT;
    let thread = format!("[4 2] 0 d\n{}[] 0 d\n", round(x, y, 37.5));
    let all = read(&(note(56.3, "\\330.312", "\\330.563") + &round(x, y, 31.2) + &thread));
    is_at(&all, "Ø.312", 31.2);
    is_at(&all, "Ø.563", 56.3);
    assert!(one(&all, "Ø.312").doubts.is_empty());
}

/// Rings of other sizes, or one circle for both: nobody can tell, so both ask.
#[test]
fn rings_that_do_not_tell_are_asked_about() {
    let [x, y] = AT;
    for more in [round(x, y, 40.0), String::new()] {
        let all = read(&(note(50.0, HOLE, WIDE) + &more));
        for text in ["Ø.281", "Ø.500"] {
            let doubts = &one(&all, text).doubts;
            assert!(doubts.contains(&Doubt::WhichCircle), "{text}: {doubts:?}");
        }
    }
}

/// The title block names the scale: the one circle is as large as the counterbore, so only the hole is asked about.
#[test]
fn the_named_scale_says_which_size_is_drawn() {
    let words = text("ALL DIMENSIONS IN INCHES", 60.0, 60.0) + &text("SCALE 1:1", 60.0, 40.0);
    let all = read(&(note(18.0, HOLE, WIDE) + &words));
    assert!(one(&all, "Ø.500").doubts.is_empty());
    assert_eq!(one(&all, "Ø.281").doubts, [Doubt::WhichCircle]);
}

/// The paper of a picture has no known size, so there the same title block does not say it, and both are asked about.
#[test]
fn the_named_scale_says_nothing_on_a_picture() {
    let words = text("ALL DIMENSIONS IN INCHES", 60.0, 60.0) + &text("SCALE 1:1", 60.0, 40.0);
    let mut page = with(&(note(18.0, HOLE, WIDE) + &words)).read().unwrap();
    page.scanned = true;
    let all = page.sizes().unwrap();
    for text in ["Ø.281", "Ø.500"] {
        let doubts = &one(&all, text).doubts;
        assert_eq!(*doubts, [Doubt::WhichCircle, Doubt::Picture], "{text}");
    }
}

/// Four holes with one note: the count of the hole holds for its counterbore too, and is no reason to ask.
#[test]
fn a_count_holds_for_all_rings_of_the_note() {
    let mut sheet = note(20.0, "4X \\330.281 THRU", WIDE);
    let [x, y] = AT;
    for [u, v] in [
        [x, y],
        [x - 100.0, y],
        [x, y - 100.0],
        [x - 100.0, y - 100.0],
    ] {
        sheet += &round(u, v, 11.24);
        if [u, v] != AT {
            sheet += &round(u, v, 20.0);
        }
    }
    let all = read(&sheet);
    is_at(&all, "Ø.281", 11.24);
    for text in ["Ø.281", "Ø.500"] {
        let size = one(&all, text);
        assert!(size.doubts.is_empty(), "{text}: {:?}", size.doubts);
        assert_eq!(size.alike.len(), 3, "{text}");
    }
}

/// The left third of a round of 12 points, with the rim through its two ends: a bite whose middle lies beside the part. Its leader ends
/// at that middle.
fn bite() -> String {
    let [x, y] = AT;
    corner() + &round(x - 6.0 - 792.0_f64.sqrt(), y, 30.0)
}

/// The same third without a rim, as at a round corner.
fn corner() -> String {
    let ([x, y], r) = (AT, 12.0);
    let (c, s) = (-r * 0.5, r * 0.75_f64.sqrt());
    let k = 4.0 / 3.0 * (std::f64::consts::PI / 6.0).tan();
    let (u, v) = (k * s, k * c);
    let (up, low) = (y + s, y - s);
    format!(
        "{} {up} m {} {} {} {} {} {low} c S\n{x} {y} m {} {y} l S\n",
        x + c,
        x + c - u,
        up + v,
        x + c - u,
        low - v,
        x + c,
        x + 40.0,
    ) + &head(x, y, -1.0)
}

/// Three rows: the count in the last one is that of the bites, and not of the circle on which they stand (#475).
fn rows() -> String {
    let [x, y] = [AT[0] + 43.0, AT[1] - 3.5];
    text("\\33012 THRU", x, y)
        + &text("EQ SP ON \\33064 B.C.", x, y - 15.0)
        + &text("8 PLCS", x, y - 30.0)
}

#[test]
fn a_count_below_the_bolt_circle_is_that_of_the_holes() {
    let all = read(&(two() + &bite() + &rows()));
    let (holes, circle) = (one(&all, "Ø12"), one(&all, "Ø64"));
    assert_eq!((holes.count, circle.count), (8, 1));
    is_at(&all, "Ø12", 12.0);
    assert!(circle.points.is_empty(), "{circle:?}");
}

/// Two arcs about one middle: nobody can tell which one the leader means.
#[test]
fn a_leader_to_the_middle_of_two_arcs_has_no_place() {
    let wide = format!("q 2 0 0 2 {} {} cm\n{}Q\n", -AT[0], -AT[1], bite());
    let all = read(&(two() + &wide + &bite() + &rows()));
    assert!(one(&all, "Ø12").points.is_empty(), "{all:?}");
}

/// Only a bite is meant by its middle: an arrow that ends at the middle of a round corner says nothing about the corner.
#[test]
fn a_leader_to_the_middle_of_a_round_corner_has_no_place() {
    let all = read(&(two() + &corner() + &rows()));
    assert!(one(&all, "Ø12").points.is_empty(), "{all:?}");
}

/// The circle through the middles of the holes is no ring of one hole.
#[test]
fn a_bolt_circle_is_not_asked_for_a_ring() {
    let all = read(&note(20.0, "6X \\330.18", "ON \\3301.10 B.C."));
    for size in &all.sizes {
        assert!(!size.doubts.contains(&Doubt::WhichCircle), "{size:?}");
    }
    assert!(all.sizes.iter().any(|s| s.value == Some(1.1)), "{all:?}");
}
