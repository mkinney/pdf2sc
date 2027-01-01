//! A note says in one of its rows how often its hole is there (#534): for which rows that holds, and for which it does not. What has to
//! come out was worked out before the reader saw the sheets. Original code.

mod common;

use common::drawn::{arm, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Sizes};

/// `n` holes of 9 mm, each in a round of 14 mm, and the rows of a note at the leader of the first one.
fn sheet(n: usize, rows: &[&str]) -> Sizes {
    let (x, y) = (120.0, 230.0);
    let mut out = arm(x, y, 14.0) + &round(x, y, 9.0);
    for i in 1..n {
        let down = y - 45.0 * i as f64;
        out += &(round(x, down, 14.0) + &round(x, down, 9.0));
    }
    for (i, row) in rows.iter().enumerate() {
        out += &text(row, x + 57.0, y - 3.5 - 13.0 * i as f64);
    }
    let all = read(&out);
    others_are_sure(&all);
    all
}

/// How often a size is there, and whether the drawing says so.
fn said(all: &Sizes, text: &str) -> (u32, bool) {
    let size = one(all, text);
    (size.count, size.counted)
}

fn asks_how_often(all: &Sizes, text: &str) -> bool {
    let doubts = &one(all, text).doubts;
    doubts.iter().any(|d| matches!(d, Doubt::TimesToo(..)))
}

const HOLE: &str = "2X \\3309 THRU";

#[test]
fn the_count_of_the_hole_holds_for_each_row_that_says_more_about_it() {
    let mut wrong = Vec::new();
    for (rows, wide) in [
        // How the count is written.
        (vec![HOLE, "C'BORE \\33014 X 6 DEEP"], "Ø14"),
        (vec!["2 x \\3309 THRU", "C'BORE \\33014 X 6 DEEP"], "Ø14"),
        (vec!["\\3309 THRU 2X", "C'BORE \\33014 X 6 DEEP"], "Ø14"),
        (
            vec!["\\3309 THRU 2 PLACES", "C'BORE \\33014 X 6 DEEP"],
            "Ø14",
        ),
        (
            vec!["2 HOLES \\3309 THRU", "C'BORE \\33014 X 6 DEEP"],
            "Ø14",
        ),
        (vec!["2X", "\\3309 THRU", "C'BORE \\33014 X 6 DEEP"], "Ø14"),
        // What the row below it is.
        (vec![HOLE, "\\33014 C'BORE X 6 DEEP"], "Ø14"),
        (vec![HOLE, "COUNTERBORE \\33014"], "Ø14"),
        (vec![HOLE, "CSK \\33014 X 90\\260"], "Ø14"),
        (vec![HOLE, "\\33014 X 6 DEEP"], "Ø14"),
        (vec!["2X \\33014 X 6 DEEP", "\\3309 THRU"], "Ø9"),
        (vec!["2X \\3309 REAM", "\\3308.7 DRILL"], "Ø8.7"),
        // A thread is the head.
        (vec!["2X M10X1.5 THRU", "C'BORE \\33014 X 6 DEEP"], "Ø14"),
        (vec!["2X M10X1.5", "\\3308.5 DRILL THRU"], "Ø8.5"),
    ] {
        if said(&sheet(2, &rows), wide) != (2, true) {
            wrong.push(rows);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn it_holds_for_every_row_and_not_only_for_the_next_one() {
    let rows = ["2X \\3309 THRU", "C'BORE \\33014 X 6 DEEP", "CSK \\33016"];
    let all = sheet(2, &rows);
    assert_eq!(said(&all, "Ø14"), (2, true));
    assert_eq!(said(&all, "Ø16"), (2, true));
}

/// Once is a count too: then nobody has to guess whether it is for all equal rounds.
#[test]
fn a_hole_that_is_there_once_says_so_for_its_counterbore() {
    let all = sheet(2, &["1X \\3309 THRU", "C'BORE \\33014 X 6 DEEP"]);
    assert_eq!(said(&all, "Ø14"), (1, true));
}

#[test]
fn a_thread_below_its_drill_is_there_as_often() {
    let all = sheet(2, &["2X \\3308.5 THRU", "M10X1.5"]);
    let thread = all.notes.iter().find(|n| n.text.starts_with("M10"));
    assert_eq!(thread.map(|n| n.count), Some(2), "{:?}", all.notes);
}

#[test]
fn a_count_of_its_own_stays_and_asks_when_it_is_another_one() {
    let all = sheet(2, &[HOLE, "2X C'BORE \\33014 X 6 DEEP"]);
    assert_eq!(said(&all, "Ø14"), (2, true));
    assert!(!asks_how_often(&all, "Ø14"));
    for (row, n) in [
        ("1X C'BORE \\33014 X 6 DEEP", 1),
        ("4X C'BORE \\33014 X 6 DEEP", 4),
    ] {
        let all = sheet(2, &[HOLE, row]);
        assert_eq!(said(&all, "Ø14"), (n, true), "{row}");
        assert!(asks_how_often(&all, "Ø14"), "{row}");
    }
    // What stands below such a row is not counted by anyone.
    let all = sheet(2, &[HOLE, "1X C'BORE \\33014 X 6 DEEP", "CSK \\33016"]);
    assert_eq!(said(&all, "Ø16"), (1, false));
}

/// The count of a lower row says nothing about the hole above it.
#[test]
fn no_count_goes_up() {
    let all = sheet(2, &["\\3309 THRU", "2X C'BORE \\33014 X 6 DEEP"]);
    assert_eq!(said(&all, "Ø9"), (1, false));
    assert_eq!(said(&all, "Ø14"), (2, true));
}

/// What does not say that it is of the same hole keeps the question.
#[test]
fn another_hole_and_the_circle_of_the_holes_do_not_take_the_count() {
    for (row, other) in [
        ("\\33040 B.C.", "Ø40"),
        ("\\33014", "Ø14"),
        ("\\33014 THRU", "Ø14"),
        ("\\3307 THRU", "Ø7"),
    ] {
        let all = sheet(2, &[HOLE, row]);
        assert_eq!(said(&all, other), (1, false), "{row}");
    }
    // The second hole of a list begins a note of its own.
    let rows = [
        HOLE,
        "C'BORE \\33014 X 6 DEEP",
        "3X \\3307 THRU",
        "C'BORE \\33012 X 5 DEEP",
    ];
    let all = sheet(2, &rows);
    assert_eq!(said(&all, "Ø14"), (2, true));
    assert_eq!(said(&all, "Ø12"), (3, true));
}
