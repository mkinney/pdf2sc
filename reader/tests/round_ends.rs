//! Dots at the ends of dimension lines that are drawn with many curves (#558). What only looks like one is none: a dot on a face, a
//! letter, a balloon, and an open circle, which can be a small hole (#559, #596), also when it is filled with white. Original code.

mod common;

use common::drawn::{one, others_are_sure, read, round};
use common::{Sheet, text};
use pdf2sc_reader::sizes::{Kind, Sizes};
use std::f64::consts::TAU;

/// A filled round of eight curves, as SolidCraft draws it: 64 corners.
fn dot(x: f64, y: f64, r: f64) -> String {
    let step = TAU / 8.0;
    // How far along its tangent a curve has its points of control.
    let k = 4.0 / 3.0 * (step / 4.0).tan() * r;
    let mut out = format!("{} {y} m\n", x + r);
    for i in 0..8 {
        let (a, b) = (step * f64::from(i), step * f64::from(i + 1));
        let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
        for p in [
            [x + r * ca - k * sa, y + r * sa + k * ca],
            [x + r * cb + k * sb, y + r * sb - k * cb],
            [x + r * cb, y + r * sb],
        ] {
            out += &format!("{:.4} {:.4} ", p[0], p[1]);
        }
        out += "c\n";
    }
    out + "h f\n"
}

const R: f64 = 1.77;

/// What a round end is called, how it is drawn, and how far before its middle the line stops.
type End = (&'static str, fn(f64, f64) -> String, f64);

const ENDS: [End; 2] = [
    ("a dot", |x, y| dot(x, y, R), 0.0),
    ("a dot, its line to the rim", |x, y| dot(x, y, R), R),
];

/// The reader does not know the color of a filled shape: to it the last four are filled rounds too.
const OPEN: [End; 6] = [
    ("an open circle", |x, y| round(x, y, R), R),
    ("its line to the middle", |x, y| round(x, y, R), 0.0),
    (
        "filled with white",
        |x, y| format!("1 g\n{}0 g\n", dot(x, y, R).replace("h f", "h B")),
        R,
    ),
    (
        "a white round and its outline",
        |x, y| format!("1 g\n{}0 g\n{}", dot(x, y, R), round(x, y, R)),
        R,
    ),
    (
        "a ring of two filled rounds",
        |x, y| dot(x, y, R + 0.3).replace("h f", "h") + &dot(x, y, R - 0.3).replace(" f", " f*"),
        R,
    ),
    (
        "a small ring with a thick rim",
        |x, y| dot(x, y, 0.95).replace("h f", "h") + &dot(x, y, 0.42).replace(" f", " f*"),
        0.95,
    ),
];

/// Lines across both ends, from `low` under the dimension line to 4 over it.
fn cuts(x: f64, y: f64, long: f64, low: f64) -> String {
    let one = |at: f64| format!("{at} {} m {at} {} l S\n", y - low, y + 4.0);
    one(x) + &one(x + long)
}

fn length(number: &str, [x, y, long]: [f64; 3], (_, end, stop): End) -> String {
    let line = format!("{} {y} m {} {y} l S\n", x + stop, x + long - stop);
    let words = text(number, x + long / 2.0 - 5.0, y + 3.0);
    line + &end(x, y) + &end(x + long, y) + &words
}

fn is_at_a_line(all: &Sizes, number: &str) -> bool {
    let mut sizes = all.sizes.iter();
    sizes.any(|s| s.text == number && !s.points.is_empty())
}

#[test]
fn a_length_between_round_ends_is_read() {
    for end in ENDS {
        let sheet = length("70", [60.0, 200.0, 140.0], end);
        let all = read(&(sheet + &cuts(60.0, 200.0, 140.0, 30.0)));
        others_are_sure(&all);
        let size = one(&all, "70");
        assert_eq!((size.kind, size.value), (Kind::Length, Some(70.0)));
        assert!(size.sure(), "{}: {:?}", end.0, size.doubts);
        for x in [60.0, 200.0] {
            let there = size.points.iter().any(|p| (p[0] - x).abs() < 0.1);
            assert!(there, "{}: {:?}", end.0, size.points);
        }
    }
}

#[test]
fn two_lengths_share_the_round_between_them() {
    for end in ENDS {
        let first = length("30", [60.0, 200.0, 60.0], end) + &cuts(60.0, 200.0, 60.0, 30.0);
        let next = length("40", [120.0, 200.0, 80.0], end) + &cuts(120.0, 200.0, 80.0, 30.0);
        let all = read(&(first + &next));
        for (number, from, to) in [("30", 60.0, 120.0), ("40", 120.0, 200.0)] {
            let size = one(&all, number);
            let mut at: Vec<f64> = size.points.iter().map(|p| p[0].round()).collect();
            at.sort_by(f64::total_cmp);
            assert!(size.sure() && at == [from, to], "{}: {size:?}", end.0);
        }
    }
}

/// In a narrow place the round stands where a sign could be. It is none, and the number has no doubt for it.
#[test]
fn a_round_end_close_to_its_number_is_no_sign() {
    for (what, end, stop) in ENDS {
        for to in [17.0, 20.0, 24.0] {
            let line = format!("{} 200 m {} 200 l S\n", 60.0 + stop, 60.0 + to - stop);
            let ends = end(60.0, 200.0) + &end(60.0 + to, 200.0);
            let number = format!("{}", to / 2.0);
            let words = text(&number, 60.0 + to / 2.0 - 2.5 * number.len() as f64, 203.0);
            let all = read(&(line + &ends + &words + &cuts(60.0, 200.0, to, 30.0)));
            // The sheet has half a mm for each point.
            let size = one(&all, &number);
            let told: Vec<String> = size.doubts.iter().map(ToString::to_string).collect();
            let of_sign = told.iter().any(|d| d.contains("sign"));
            assert!(!of_sign && size.points.len() == 2, "{what}, {to}: {told:?}");
        }
    }
}

/// The edge that a leader ends at can be a round one.
#[test]
fn a_leader_with_a_dot_points_at_its_hole() {
    for (what, end, stop) in ENDS {
        let leader = format!("{} 200 m 370 200 l S\n", 330.0 + stop) + &end(330.0, 200.0);
        let note = text("\\33030", 373.0, 196.5);
        let all = read(&(round(300.0, 200.0, 30.0) + &leader + &note));
        others_are_sure(&all);
        let size = all.sizes.iter().find(|s| s.value == Some(30.0));
        let found = size.map(|s| (s.kind, s.fits));
        assert_eq!(
            found,
            Some((Kind::Diameter, Some(true))),
            "{what}: {all:#?}"
        );
        // The middle line of that hole goes over its edge, and so through the round.
        let mark = "[6 2 1 2] 0 d\n324 200 m 336 200 l S\n[] 0 d\n";
        let all = read(&(round(300.0, 200.0, 30.0) + &leader + &note + mark));
        let size = all.sizes.iter().find(|s| s.value == Some(30.0));
        assert_eq!(size.map(|s| s.fits), Some(Some(true)), "{what}");
    }
}

/// No rule takes an open circle for the end of a line: it can be a small hole.
#[test]
fn an_open_circle_is_no_end() {
    for end in OPEN {
        let sheet = length("70", [60.0, 200.0, 140.0], end);
        let all = read(&(sheet + &cuts(60.0, 200.0, 140.0, 30.0)));
        others_are_sure(&all);
        assert!(!is_at_a_line(&all, "70"), "{}: {all:#?}", end.0);
    }
}

/// A small hole on a round that is drawn as a whole line, and a line without an arrow to it: its size is not that of the round.
#[test]
fn a_small_hole_on_a_whole_round_is_no_end() {
    for (what, end, stop) in OPEN {
        let row = round(300.0, 200.0, 30.0) + &end(330.0, 200.0);
        let line = format!("{} 200 m 370 200 l S\n", 330.0 + stop);
        let all = read(&(row + &line + &text("\\3302", 373.0, 196.5)));
        let size = all.sizes.iter().find(|s| s.value == Some(2.0));
        assert!(size.is_none_or(|s| s.points.is_empty()), "{what}: {all:#?}");
    }
}

/// Nothing goes through the middle: a dot on a face, a letter at the end of a line.
#[test]
fn a_round_that_nothing_goes_through_is_no_end() {
    for end in ENDS {
        let all = read(&length("70", [60.0, 200.0, 140.0], end));
        assert!(!is_at_a_line(&all, "70"), "{}: {all:#?}", end.0);
        others_are_sure(&all);
    }
}

/// A letter O that is drawn as an outline, with an extension line that goes by at its rim and not through its middle.
#[test]
fn a_letter_drawn_as_an_outline_is_no_end() {
    let letter: End = (
        "a letter",
        |x, y| dot(x, y, 2.5).replace("h f", "h") + &dot(x, y, 1.9).replace(" f", " f*"),
        2.5,
    );
    for (what, end, stop) in [letter, ("a full stop", |x, y| dot(x, y, 0.7), 0.7)] {
        let sheet = length("70", [60.0, 200.0, 140.0], (what, end, stop));
        let beside = cuts(60.0 - stop, 200.0, 140.0 + 2.0 * stop, 30.0);
        let all = read(&(sheet + &beside));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
    }
}

/// A balloon is larger than any end.
#[test]
fn a_balloon_is_no_end() {
    let balloon: End = ("a balloon", |x, y| dot(x, y, 7.0), 7.0);
    let sheet = length("70", [60.0, 200.0, 140.0], balloon) + &cuts(60.0, 200.0, 140.0, 30.0);
    assert!(!is_at_a_line(&read(&sheet), "70"));
}

/// A line that ends in the round and runs beside its middle is not its line.
#[test]
fn a_line_that_misses_the_middle_has_no_round_end() {
    for (what, end, _) in ENDS {
        let v = 200.6;
        let beside = format!("60 {v} m 200 {v} l S\n");
        let ends = end(60.0, 200.0) + &end(200.0, 200.0) + &text("70", 125.0, 205.0);
        let all = read(&(beside + &ends + &cuts(60.0, 200.0, 140.0, 30.0)));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
        let is_there = |[tip, _]: &[[f64; 2]; 2]| (tip[1] - 200.0).abs() < 1.0;
        assert!(!all.arrows.iter().any(is_there), "{what}: {:?}", all.arrows);
    }
}

/// A line from one place to another, whose ends stop so far before.
fn line([x, y]: [f64; 2], [u, v]: [f64; 2], stop: [f64; 2]) -> String {
    let long = (u - x).hypot(v - y);
    let way = [(u - x) / long, (v - y) / long];
    let (a, b) = (stop[0], long - stop[1]);
    let at = |s: f64| format!("{} {}", x + way[0] * s, 842.0 - y - way[1] * s);
    format!("{} m {} l S\n", at(a), at(b))
}

/// The plate of 60 x 40 x 10 mm with a hole of 12 from #558: two views at 2:1, laid out as SolidCraft does it, y down.
fn plate((_, end, stop): End) -> Sheet {
    let (left, right, top, bottom) = (428.31, 768.47, 235.28, 462.05);
    let (low, high, hole) = (189.92, 133.23, [530.36, 377.01]);
    let whole = |a, b| line(a, b, [0.0, 0.0]);
    let mut out = String::from("1.42 w\n") + &round(hole[0], 842.0 - hole[1], 34.02);
    for (up, down) in [(top, bottom), (high, low)] {
        let corners = [[left, up], [right, up], [right, down], [left, down]];
        for i in 0..4 {
            out += &whole(corners[i], corners[(i + 1) % 4]);
        }
    }
    out += "0.71 w\n";
    for (a, b) in [
        ([425.5, low], [399.3, low]),
        ([425.5, high], [399.3, high]),
        ([425.5, top], [376.6, top]),
        ([425.5, bottom], [376.6, bottom]),
        ([487.8, hole[1]], [399.3, hole[1]]),
        ([left, 464.9], [left, 529.4]),
        ([right, 464.9], [right, 529.4]),
        ([hole[0], 419.5], [hole[0], 506.7]),
    ] {
        out += &whole(a, b);
    }
    for (a, b) in [
        ([404.93, high], [404.93, low]),
        ([382.25, top], [382.25, bottom]),
        ([404.93, hole[1]], [404.93, bottom]),
        ([left, 523.7], [right, 523.7]),
        ([left, 501.02], [hole[0], 501.02]),
    ] {
        out += &(line(a, b, [stop, stop]) + &end(a[0], 842.0 - a[1]) + &end(b[0], 842.0 - b[1]));
    }
    let tip = [496.5, 380.19];
    out += &(line(tip, [794.8, 352.2], [stop, 0.0]) + &end(tip[0], 842.0 - tip[1]));
    let mut say = |words: &str, x: f64, y: f64, way: &str| {
        let y = 842.0 - y;
        out += &format!("BT /F1 14.42 Tf {way} {x} {y} Tm ({words}) Tj ET\n");
    };
    let (level, upright) = ("1 0 0 1", "0 1 -1 0");
    say("10", 402.1, 169.6, upright);
    say("40", 379.4, 356.7, upright);
    say("15", 402.1, 427.5, upright);
    say("60", 590.4, 520.9, level);
    say("18", 471.3, 498.2, level);
    say("\\33012 THRU", 797.6, 353.6, level);
    say("ALL SIZES IN MM", 655.8, 695.0, level);
    Sheet {
        content: out,
        box_: "0 0 1190 842",
        ..Sheet::default()
    }
}

#[test]
fn a_plate_with_dots_has_its_sizes() {
    for end in ENDS {
        let all = common::drawn::sizes_of(&plate(end));
        let mut found: Vec<(Kind, Option<f64>)> = Vec::new();
        for size in &all.sizes {
            assert!(size.sure(), "{}: {size:?}", end.0);
            assert_eq!(size.fits, Some(true), "{}: {size:?}", end.0);
            found.push((size.kind, size.value));
        }
        found.sort_by(|a, b| a.1.partial_cmp(&b.1).expect("numbers"));
        let length = |n: f64| (Kind::Length, Some(n));
        let round = (Kind::Diameter, Some(12.0));
        let six = [
            length(10.0),
            round,
            length(15.0),
            length(18.0),
            length(40.0),
            length(60.0),
        ];
        assert_eq!(found, six, "{}", end.0);
    }
}
