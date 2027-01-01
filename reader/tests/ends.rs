//! Dimension lines with other ends than a filled arrow (#201): a head drawn as an outline, a V beyond the end of the line, a dot,
//! and half of a filled head on one side of its line (#188).
//! What only looks like one is none. Original code.

mod common;

use common::drawn::{one, others_are_sure, read, round};
use common::{text, with};
use pdf2sc_reader::sizes::{Kind, Sizes};

/// How one end is drawn at x, for a line that comes from the side `way` points away from. Then how far before x the line ends.
type End = fn(f64, f64, f64) -> (String, f64);

/// Three strokes, each its own path, `long` and `wide` points.
fn outline(x: f64, y: f64, way: f64, long: f64, wide: f64) -> String {
    let (foot, a, b) = (x - way * long, y + wide / 2.0, y - wide / 2.0);
    format!("{x} {y} m {foot} {a} l S\n{foot} {a} m {foot} {b} l S\n{foot} {b} m {x} {y} l S\n")
}

fn head(x: f64, y: f64, way: f64) -> (String, f64) {
    (outline(x, y, way, 4.3, 1.8), 4.3)
}

fn small_head(x: f64, y: f64, way: f64) -> (String, f64) {
    (outline(x, y, way, 1.4, 0.5), 1.4)
}

fn beyond(x: f64, y: f64, way: f64) -> (String, f64) {
    let far = x + way * 4.0;
    let leg = |v: f64| format!("{x} {y} m {far} {v} l S\n");
    (leg(y + 1.3) + &leg(y - 1.3), 0.0)
}

/// A filled round of 2.4 points.
fn dot(x: f64, y: f64, _: f64) -> (String, f64) {
    (round(x, y, 1.2).replace("c S\n", "c f\n"), 0.0)
}

/// Half of a head: from its foot on the line the back goes out to a corner that stands `back` points behind the tip.
fn half(x: f64, y: f64, way: f64, back: f64) -> (String, f64) {
    let (foot, corner) = (x - way * 4.7, x - way * back);
    let path = format!("{x} {y} m {corner} {} l {foot} {y} l h f\n", y + 1.4 * way);
    (path, 4.7)
}

fn slanted_half(x: f64, y: f64, way: f64) -> (String, f64) {
    half(x, y, way, 7.0)
}

fn square_half(x: f64, y: f64, way: f64) -> (String, f64) {
    half(x, y, way, 4.7)
}

/// `cut`: what the ends touch is drawn too.
fn length(number: &str, [x, y, long]: [f64; 3], end: End, cut: bool) -> String {
    let (left, a) = end(x, y, -1.0);
    let (right, b) = end(x + long, y, 1.0);
    let mut out = format!("{} {y} m {} {y} l S\n{left}{right}", x + a, x + long - b);
    if cut {
        for at in [x, x + long] {
            out += &format!("{at} {} m {at} {} l S\n", y - 30.0, y + 4.0);
        }
    }
    out + &text(number, x + long / 2.0 - 5.0, y + 3.0)
}

const ENDS: [(&str, End); 6] = [
    ("an outline", head),
    ("a small outline", small_head),
    ("a V beyond the end", beyond),
    ("a dot", dot),
    ("a slanted half head", slanted_half),
    ("a square half head", square_half),
];

fn is_at_a_line(all: &Sizes, number: &str) -> bool {
    all.sizes
        .iter()
        .any(|s| s.text == number && !s.points.is_empty())
}

#[test]
fn a_length_is_read_with_each_kind_of_end() {
    for (what, end) in ENDS {
        let all = read(&length("70", [60.0, 200.0, 140.0], end, true));
        others_are_sure(&all);
        let size = one(&all, "70");
        assert_eq!((size.kind, size.value), (Kind::Length, Some(70.0)));
        assert!(size.sure(), "{what}: {:?}", size.doubts);
        for x in [60.0, 200.0] {
            let there = size.points.iter().any(|p| (p[0] - x).abs() < 0.1);
            assert!(there, "{what}: {:?}", size.points);
        }
    }
}

/// In a narrow place the number leaves only a short piece of line at each dot, here 4.2 points at dots of 2.4. A shorter one, all but
/// hidden by its dot, is no dimension line.
#[test]
fn a_dot_with_a_short_piece_of_line_is_an_end() {
    let narrow = |piece: f64| {
        let ends = [60.0, 78.0].map(|x| dot(x, 200.0, 0.0).0).concat();
        let cuts = [60.0, 78.0]
            .map(|x| format!("{x} 170 m {x} 204 l S\n"))
            .concat();
        let (a, b) = (60.0 + piece, 78.0 - piece);
        let line = format!("60 200 m {a} 200 l S\n{b} 200 m 78 200 l S\n");
        read(&(line + &ends + &cuts + &text("9", 66.5, 196.8)))
    };
    let all = narrow(4.2);
    let size = one(&all, "9");
    assert_eq!((size.kind, size.value), (Kind::Length, Some(9.0)));
    assert_eq!(size.points.len(), 2, "{:?}", size.doubts);
    assert!(!is_at_a_line(&narrow(2.0), "9"));
}

/// Two arrows point at each other from outside, and the short tail of each is 1.6 degrees aslant, as a picture is traced: 1.1 points
/// beside the other tip. A PDF says exactly where its lines are, and there it is no pair.
#[test]
fn a_short_tail_on_a_picture_is_a_little_aslant() {
    let arrow = |x: f64, way: f64, up: f64| {
        let at = |on: f64, out: f64| format!("{} {}", x - way * on, 200.0 - up * on + out);
        let tail = format!("{} m {} l S\n", at(0.0, 0.0), at(12.0, 0.0));
        let head = [at(0.0, 0.0), at(7.0, 1.2), at(7.0, -1.2)];
        tail + &format!("{} m {} l {} l f\n", head[0], head[1], head[2])
    };
    let cuts = [60.0, 100.0].map(|x| format!("{x} 170 m {x} 204 l S\n"));
    let all = arrow(60.0, 1.0, 0.028) + &arrow(100.0, -1.0, 0.028) + &cuts.concat();
    let mut page = with(&(all + &text("20", 75.0, 196.5))).read().unwrap();
    assert!(!is_at_a_line(&page.sizes().unwrap(), "20"));
    page.scanned = true;
    assert!(is_at_a_line(&page.sizes().unwrap(), "20"));
}

/// Two sizes in a row share the dot or the head that stands between them.
#[test]
fn a_chain_with_other_ends_keeps_its_sizes_apart() {
    for (what, end) in ENDS {
        let first = length("30", [60.0, 200.0, 60.0], end, true);
        let all = read(&(first + &length("40", [120.0, 200.0, 80.0], end, true)));
        for (number, from, to) in [("30", 60.0, 120.0), ("40", 120.0, 200.0)] {
            let size = one(&all, number);
            assert!(size.sure(), "{what}: {number} {:?}", size.doubts);
            let mut at: Vec<f64> = size.points.iter().map(|p| p[0].round()).collect();
            at.sort_by(f64::total_cmp);
            assert_eq!(at, [from, to], "{what}: {number}");
        }
    }
}

/// Without a line that it touches, such a shape can be anything: a triangle, a dot on a face, a fork.
#[test]
fn a_shape_that_touches_nothing_is_no_end() {
    for (what, end) in ENDS {
        let all = read(&length("70", [60.0, 200.0, 140.0], end, false));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
        others_are_sure(&all);
    }
}

/// The line runs into the tip and not into the back: a datum triangle on an edge, and no arrow.
#[test]
fn a_triangle_that_stands_on_a_line_is_no_end() {
    let turned: End = |x, y, way| (outline(x - way * 4.3, y, -way, 4.3, 1.8), 4.3);
    let all = read(&length("70", [60.0, 200.0, 140.0], turned, true));
    assert!(!is_at_a_line(&all, "70"), "{all:#?}");
}

/// A leader with half a head points at its round, and the arrows of a narrow place stand outside of it.
#[test]
fn a_half_head_points_at_a_round_and_at_a_narrow_place() {
    let (head, back) = slanted_half(330.0, 200.0, -1.0);
    let leader = format!("{} 200 m 370 200 l S\n{head}", 330.0 + back);
    let mut more = round(300.0, 200.0, 30.0) + &leader + &text("R15", 373.0, 196.5);
    // 10 wide, with the number behind the line of the right arrow.
    for (x, way) in [(100.0, 1.0), (120.0, -1.0)] {
        let (head, back) = slanted_half(x, 150.0, way);
        let line = format!("{} 150 m {} 150 l S\n", x - way * back, x - way * 20.0);
        more += &(head + &line + &format!("{x} 120 m {x} 154 l S\n"));
    }
    let all = read(&(more + &text("10", 143.0, 146.5)));
    others_are_sure(&all);
    let (round, narrow) = (one(&all, "R15"), one(&all, "10"));
    assert_eq!((round.kind, round.fits), (Kind::Radius, Some(true)));
    assert_eq!((narrow.kind, narrow.fits), (Kind::Length, Some(true)));
    assert!(round.sure() && narrow.sure(), "{all:#?}");
}

/// A filled wedge as long as it is high, such as the sign of a weld, lies on a line too.
#[test]
fn a_filled_wedge_on_a_line_is_no_end() {
    let wedge: End = |x, y, way| {
        let foot = x - way * 4.7;
        let path = format!("{x} {y} m {foot} {} l {foot} {y} l h f\n", y + 4.7);
        (path, 4.7)
    };
    let all = read(&length("70", [60.0, 200.0, 140.0], wedge, true));
    assert!(!is_at_a_line(&all, "70"), "{all:#?}");
}

/// Pieces of a filled shape lie on lines too: one that is thinner than any head, and one that runs far back past its foot.
#[test]
fn a_filled_sliver_on_a_line_is_no_end() {
    let thin: End = |x, y, way| {
        let (foot, corner) = (x - way * 4.7, x - way * 6.5);
        let path = format!("{x} {y} m {corner} {} l {foot} {y} l h f\n", y + 0.45);
        (path, 4.7)
    };
    let swept: End = |x, y, way| half(x, y, way, 10.5);
    for end in [thin, swept] {
        let all = read(&length("70", [60.0, 200.0, 140.0], end, true));
        assert!(!is_at_a_line(&all, "70"), "{all:#?}");
    }
}

/// A hole that is painted black is no dot,however a line ends in its middle.
#[test]
fn a_large_filled_round_is_no_end() {
    let hole: End = |x, y, _| (round(x, y, 6.0).replace("c S\n", "c f\n"), 0.0);
    let all = read(&length("70", [60.0, 200.0, 140.0], hole, true));
    assert!(!is_at_a_line(&all, "70"), "{all:#?}");
}
