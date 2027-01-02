//! A note says in one of its rows how often its hole is there (#534): for which rows that holds, and for which it does not. What has to
//! come out was worked out before the reader saw the sheets. Original code.

mod common;

use common::drawn::{arm, head, one, others_are_sure, read, round};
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
        (vec!["2X \\33014 X 6 DEEP", "\\3309 DURCH"], "Ø9"),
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

/// How often the second row is there: a thread is a note, all else a size.
fn second(all: &Sizes, row: &str) -> u32 {
    let name = row
        .split(' ')
        .find(|w| w.contains(|c: char| c.is_ascii_digit()));
    let name = name.expect("a size").replace("\\330", "Ø");
    let note = all.notes.iter().find(|n| n.text.starts_with(&name));
    note.map_or_else(|| one(all, &name).count, |n| n.count)
}

/// Each pair with whether its rows can be one hole by their sizes.
fn compare(pairs: &[(&str, &str, bool)]) {
    let is_wrong = |(top, low, is): &&(&str, &str, bool)| {
        let count = second(&sheet(2, &[&format!("2X {top}"), low]), low);
        count != if *is { 2 } else { 1 }
    };
    let wrong: Vec<_> = pairs.iter().filter(is_wrong).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A list of holes: what the first one counts says nothing about the next one.
#[test]
fn a_hole_that_cannot_be_the_same_one_does_not_take_the_count() {
    compare(&[
        ("\\3309 THRU", "M6X1 THRU", false),
        ("M6X1 THRU", "\\33020 DRILL THRU", false),
        ("\\33010 REAM THRU", "\\3306 DRILL THRU", false),
        ("\\33010 REAM", "\\3306 THRU", false),
        ("\\3309 THRU", "C'BORE \\3308 X 6 DEEP", false),
        ("M10X1.5 THRU", "C'BORE \\3309 X 6 DEEP", false),
        // Made in the same way, they are two holes, whatever their sizes.
        ("\\33010 DRILL THRU", "\\3309.8 DRILL THRU", false),
        ("\\33010 DRILL THRU", "\\3309.61 DRILL THRU", false),
        ("\\33010 DRILL THRU", "\\3309.6 DRILL THRU", false),
        ("\\3306.5 DRILL THRU", "\\3306.35 DRILL THRU", false),
        ("\\3309.8 REAM THRU", "\\33010 REAM THRU", false),
        ("\\33010 REAM THRU", "\\3309.8 REAM THRU", false),
        ("\\3309 BORE THRU", "\\33014 BORE X 6 DEEP", false),
        ("\\33014 BORE X 6 DEEP", "\\3309 BORE THRU", false),
        // The word in a counterbore is none of these.
        ("\\3309 BORE THRU", "C'BORE \\33014 X 6 DEEP", true),
    ]);
}

/// The second drill is made as the row above it, and not as the first row.
#[test]
fn of_two_drills_below_a_reamer_or_a_thread_only_the_first_is_of_its_hole() {
    for (head, first, other) in [
        ("2X \\33010 REAM THRU", "9.8", "9.7"),
        ("2X M10X1.5 THRU", "8.5", "8.6"),
    ] {
        let rows = [first, other].map(|d| format!("\\330{d} DRILL THRU"));
        let all = sheet(2, &[head, &rows[0], &rows[1]]);
        assert_eq!(said(&all, &format!("Ø{first}")), (2, true), "{head}");
        assert_eq!(said(&all, &format!("Ø{other}")), (1, false), "{head}");
    }
}

/// The drill of a thread is wider than its core and narrower than its outside (docs/decisions/62-tap-drill.md): 4.917 and 6 for M6X1.
#[test]
fn a_thread_and_its_drill_are_one_hole_between_the_core_and_the_outside() {
    compare(&[
        ("\\3304.91 THRU", "M6X1 THRU", false),
        ("\\3304.92 THRU", "M6X1 THRU", true),
        ("\\3305 THRU", "M6 THRU", true),
        ("\\3305.99 THRU", "M6X1 THRU", true),
        ("\\3306 THRU", "M6X1 THRU", false),
        ("M6X1 THRU", "\\3304.91 DRILL THRU", false),
        ("M6X1 THRU", "\\3304.92 DRILL THRU", true),
        ("M6X1 THRU", "\\3305.99 DRILL THRU", true),
        ("M6X1 THRU", "\\3306 DRILL THRU", false),
        // Each pitch has its own core: 8.376 and 8.647.
        ("M10X1.5 THRU", "\\3308.5 DRILL THRU", true),
        ("M10X1.25 THRU", "\\3308.5 DRILL THRU", false),
        // In the unit of the sheet: .1959 in are 4.975 mm.
        ("1/4-20 UNC THRU", "\\3304.97 DRILL THRU", false),
        ("1/4-20 UNC THRU", "\\3304.98 DRILL THRU", true),
        // No table has the drill of this one.
        ("M16X2 THRU", "\\33014 DRILL THRU", false),
    ]);
}

#[test]
fn a_counterbore_is_wider_than_its_thread() {
    compare(&[
        ("M10X1.5 THRU", "C'BORE \\33010 X 6 DEEP", false),
        ("M10X1.5 THRU", "C'BORE \\33010.1 X 6 DEEP", true),
        ("M16X2 THRU", "C'BORE \\33026 X 6 DEEP", true),
        ("C'BORE \\33010.1 X 6 DEEP", "M10X1.5 THRU", true),
        ("C'BORE \\33010 X 6 DEEP", "M10X1.5 THRU", false),
        ("C'BORE \\33014 X 6 DEEP", "M10X1.5", true),
        // Without the word it can be another hole.
        ("\\33014 X 6 DEEP", "M10X1.5", false),
    ]);
}

/// 1/64 in, 0.397 mm, is what a reamer of up to 1 in takes away at most.
#[test]
fn a_drill_is_smaller_than_its_reamer_by_the_usual_allowance() {
    compare(&[
        ("\\33010 REAM", "\\33010.1 DRILL", false),
        ("\\33010 REAM", "\\3309.8 DRILL", true),
        ("\\33010 REAM", "\\3309.61 DRILL", true),
        ("\\33010 REAM", "\\3309.6 DRILL", false),
        ("\\3309.61 DRILL", "\\33010 REAM", true),
        ("\\3309.6 DRILL", "\\33010 REAM", false),
        ("\\33010.1 DRILL", "\\33010 REAM", false),
        // For a larger one no number is known.
        ("\\33025.4 REAM", "\\33025.1 DRILL", true),
        ("\\33026 REAM", "\\33025.7 DRILL", false),
    ]);
}

/// The only leader of a note is that of all its rows, at whichever of them it ends.
#[test]
fn the_row_at_which_the_only_leader_ends_does_not_matter() {
    let (x, y) = (120.0, 230.0);
    let all = [HOLE, "C'BORE \\33014 X 6 DEEP", "CSK \\33016"];
    for n in 2..=all.len() {
        for at in 0..n {
            let mut out = arm(x, y, 14.0) + &round(x, y, 9.0);
            out += &(round(x, y - 45.0, 14.0) + &round(x, y - 45.0, 9.0));
            for (i, row) in all[..n].iter().enumerate() {
                let up = 13.0 * (at as f64 - i as f64);
                out += &text(row, x + 57.0, y - 3.5 + up);
            }
            let read = read(&out);
            for wide in &["Ø14", "Ø16"][..n - 1] {
                assert_eq!(said(&read, wide), (2, true), "{wide}, row {at} of {n}");
            }
        }
    }
}

/// Two holes, one below the other, and a row of text at the leader of each. By their sizes they could be one hole, so the row asks.
#[test]
fn a_row_with_a_leader_of_its_own_does_not_take_the_count() {
    let (x, y) = (120.0, 230.0);
    let (tip, down) = (x + 14.0, y - 45.0);
    for (own, low, name, count) in [
        (false, "M6X1 THRU", "M6X1", 2),
        (true, "M6X1 THRU", "M6X1", 1),
        (false, "C'BORE \\33014 X 6 DEEP", "Ø14", 2),
        (true, "C'BORE \\33014 X 6 DEEP", "Ø14", 1),
        // This one cannot be the hole above it, and does not ask.
        (true, "\\3309 THRU", "Ø9", 1),
    ] {
        let mut out = arm(x, y, 14.0) + &round(x, down, 14.0);
        out += &text("2X \\3305 THRU", x + 57.0, y - 3.5);
        out += &text(low, x + 57.0, y - 16.5);
        if own {
            let (bend, end) = (tip + 20.0, x + 54.0);
            out += &format!("{tip} {down} m {bend} {down} l {end} {} l S\n", y - 13.0);
            out += &head(tip, down, -1.0);
        }
        let all = read(&out);
        let note = all.notes.iter().find(|n| n.text.starts_with(name));
        let (its, doubts) = note.map_or_else(
            || (one(&all, name).count, &one(&all, name).doubts),
            |n| (n.count, &n.doubts),
        );
        assert_eq!(its, count, "{low} {own}");
        let asks = doubts.iter().any(|d| matches!(d, Doubt::TimesToo(..)));
        assert_eq!(asks, own && name != "Ø9", "{low} {own}");
    }
}
