//! UNTOLERANCED DIMENSIONS ARE BASIC (#430): each parameter says that its size is a basic one, none has the general tolerance of the
//! sheet, and one quiet row says why. The part stays as it is. Original code.

use crate::both_tests::common;
use crate::plain_tests::made;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from, sheet};
use common::drawn::{leader, length, round};
use serde_json::Value;

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
const VALUE: &str = "general tolerance";
const BASIC: &str = "a basic size, without a tolerance";

fn word(v: &Value) -> String {
    v.as_str().expect("words").to_string()
}

/// Of each parameter of the shop sheet with these texts its formula and its comment.
fn sizes(more: &str) -> Vec<[String; 2]> {
    let built = built_from(onto(sheet(), more));
    let all = built.params.all.iter();
    all.map(|p| [word(&p["expr"]), word(&p["comment"])])
        .collect()
}

#[test]
fn each_size_that_had_the_general_tolerance_is_basic() {
    let general = text("GENERAL TOLERANCES ±.010", 0);
    let before = sizes(&general);
    let after = sizes(&(general + &text(NOTE, 3)));
    assert_eq!(before.len(), after.len());
    let mut n = 0;
    for ([number, was], [now, comment]) in before.iter().zip(&after) {
        assert_eq!(number, now);
        assert!(!comment.contains(VALUE), "{comment}");
        if was.contains(VALUE) {
            assert!(comment.contains(BASIC), "{comment}\nbefore: {was}");
            n += 1;
        }
    }
    assert!(n > 3, "{before:#?}");
}

#[test]
fn another_note_about_basic_sizes_leaves_the_general_tolerance() {
    let general = text("GENERAL TOLERANCES ±.010", 0);
    let other = text("BASIC DIMENSIONS ARE IN BOXES", 3);
    assert_eq!(sizes(&general), sizes(&(general.clone() + &other)));
}

#[test]
fn one_quiet_row_says_why() {
    for (block, row) in [
        ("GENERAL TOLERANCES ±.010", "a note calls them basic"),
        ("", "Sizes without a tolerance are basic: a note says so"),
    ] {
        let bytes = onto(sheet(), &(text(block, 0) + &text(NOTE, 3)));
        let mut host = StandIn::new(&built_from(bytes.clone()).solid);
        let report = crate::open(bytes, "x.pdf", MODEL, &mut host);
        let report = report.expect("opened").report;
        let items = report["items"].as_array().expect("items");
        let ours = items.iter().filter(|i| word(&i["title"]).contains(row));
        let ours: Vec<&Value> = ours.collect();
        let [one] = ours[..] else {
            panic!("{block}: {items:#?}")
        };
        assert!(word(&one["message"]).contains(NOTE), "{one}");
        assert!(items.iter().all(|i| i["code"] != "general"), "{items:#?}");
    }
}

/// A text about angles that is not clear keeps them out, and the row says so (the review of #434).
#[test]
fn angles_that_are_not_clear_are_named() {
    let block = text("TOLERANCES: ±.010", 0) + &text("MACH ±1° BEND ±2°", 5);
    let bytes = onto(sheet(), &(block + &text(NOTE, 3)));
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let report = crate::open(bytes, "x.pdf", MODEL, &mut host);
    let report = report.expect("opened").report;
    let items = report["items"].as_array().expect("items");
    let ours = items.iter().map(|i| word(&i["message"]));
    let ours: Vec<String> = ours.filter(|m| m.contains(NOTE)).collect();
    assert!(
        ours.len() == 1 && ours[0].contains("MACH ±1° BEND ±2°"),
        "{items:#?}"
    );
}

/// A plate of 100 x 60 x 20 with one hole and these words at it.
fn plate(hole: &str) -> String {
    let outline = "2 w\n60 150 m 260 150 l 260 270 l 60 270 l h S\n";
    outline.to_string()
        + &round(140.0, 210.0, 12.0)
        + "0.5 w\n"
        + &length("100", 60.0, 303.0, 200.0)
        + &format!("q 0 1 -1 0 27 0 cm\n{}Q\n", length("60", 150.0, 0.0, 120.0))
        + &leader(hole, 140.0, 210.0, 12.0)
        + &common::text("ALL DIMENSIONS IN MM", 60.0, 60.0)
        + &common::text("20 MM THK", 60.0, 40.0)
}

/// Of each parameter of the part from this page its name and its comment.
fn comments(page: &str) -> Vec<[String; 2]> {
    let tried = made(common::with(page).bytes());
    let tried = tried.unwrap_or_else(|why| panic!("{}: {}", why.rule, why.about));
    let all = tried.built.params.all.iter();
    all.map(|p| [word(&p["name"]), word(&p["comment"])])
        .collect()
}

/// HOLES | ±0.05 with lines around both cells is no tolerance frame (the triage of #434).
#[test]
fn a_tolerance_in_a_ruled_row_leaves_no_size_basic() {
    let note = common::text(NOTE, 330.0, 100.0);
    let row = |y: f64, cells: [&str; 2]| {
        let cell = |(k, words): (usize, &str)| {
            let x = 330.0 + 60.0 * k as f64;
            format!("{x} {y} 60 16 re S\n") + &common::text(words, x + 4.0, y + 4.5)
        };
        cells.into_iter().enumerate().map(cell).collect::<String>()
    };
    let is_basic = |rows: &str| {
        let all = comments(&(plate("\\33012 THRU") + &note + rows));
        assert!(all.len() > 3, "{all:#?}");
        all.iter().any(|p| p[1].contains(BASIC))
    };
    assert!(is_basic(""));
    let holes = row(140.0, ["HOLES", "\\2610.05"]);
    let block = common::text("TOLERANCES: \\2610.1", 400.0, 40.0);
    // A word of form, or nothing, in the first cell makes no frame of it either.
    for cells in [
        ["SQUARE HOLE", "\\2610.05"],
        ["CIRCULAR HOLE", "H7"],
        ["HOLE POSITION", "\\2610.1"],
        ["FLAT", "\\2610.05"],
        ["", "\\2610.05"],
    ] {
        assert!(!is_basic(&row(140.0, cells)), "{cells:?}");
    }
    for rows in [
        holes.clone(),
        row(140.0, ["HOLES", "H7"]),
        holes.clone() + &row(124.0, ["SLOTS", "\\2610.2"]),
        holes + &block,
    ] {
        assert!(!is_basic(&rows), "{rows}");
    }
}

/// A depth stands in a note, and a note has no role in a file.
#[test]
fn a_size_from_a_note_is_basic_too() {
    let of = |more: &str| comments(&(plate("\\33012 X 6 DEEP") + more));
    let block = common::text("TOLERANCES: \\2610.1", 400.0, 40.0);
    let before = of(&block);
    let after = of(&(block + &common::text(NOTE, 330.0, 100.0)));
    let depth = |all: &[[String; 2]]| {
        let found = all.iter().find(|p| p[0] == "hole_1_depth");
        found.expect("a depth")[1].clone()
    };
    assert!(depth(&before).contains(VALUE), "{before:#?}");
    assert!(depth(&after).contains(BASIC), "{after:#?}");
    for ([_, was], [name, comment]) in before.iter().zip(&after) {
        assert!(!comment.contains(VALUE), "{name}: {comment}");
        assert_eq!(
            was.contains(VALUE),
            comment.contains(BASIC),
            "{name}: {comment}\n{was}"
        );
    }
}
