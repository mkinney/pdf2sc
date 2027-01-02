//! What stands on a sheet and is in no size is said in a sentence, and nothing is said of a sheet that has no such thing. Original
//! code.

mod common;

use common::drawn::{length, others_are_sure, two};
use common::{text, with};
use pdf2sc_reader::sizes::Topic;

/// The topics of the sheet with this on it, each with its sentence.
fn asides(more: &str) -> Vec<(Topic, String)> {
    let page = with(&(two() + more)).read().unwrap();
    let sizes = page.sizes().unwrap();
    others_are_sure(&sizes);
    let all = page.asides(&sizes).into_iter();
    // This one stands on each of these sheets, and names the unit.
    all.map(|a| (a.topic, a.text.replace("\"ALL DIMENSIONS IN MM\"", "-")))
        .filter(|(_, text)| !text.ends_with(": -."))
        .collect()
}

fn says(more: &str, topic: Topic, words: &[&str]) {
    let all = asides(more);
    let one = all.iter().find(|a| a.0 == topic);
    let (_, one) = one.unwrap_or_else(|| panic!("no {topic:?}: {all:?}"));
    for w in words {
        assert!(one.contains(w), "{w}: {one}");
    }
}

#[test]
fn a_sheet_whose_texts_are_all_read_says_nothing() {
    assert_eq!(asides(""), []);
    // A general tolerance that is clear is used, and its text is no note.
    assert_eq!(
        asides(&text("GENERAL TOLERANCE \\2610.2", 300.0, 200.0)),
        []
    );
}

#[test]
fn what_is_not_used_is_said() {
    let note = "BREAK ALL EDGES 1 X 45\\260";
    let said = ["BREAK ALL EDGES 1 X 45°"];
    says(&text(note, 300.0, 200.0), Topic::Notes, &said);
    let general = text("GENERAL TOLERANCE \\2610.2", 300.0, 200.0)
        + &text("GENERAL TOLERANCE \\2610.5", 300.0, 180.0);
    let said = ["±0.2", "±0.5", "the sheet says more than one thing"];
    says(&general, Topic::General, &said);
    says(
        &text("\\2610.05", 300.0, 200.0),
        Topic::Tolerances,
        &["±0.05"],
    );
    // 80 points at 0.5 mm.
    let said = ["1 dimension line has no number", "about 40.0 mm"];
    says(&length("", 60.0, 200.0, 80.0), Topic::NoNumber, &said);
    let unseen = format!("q 3 Tr\n{}Q\n", text("40", 300.0, 200.0));
    says(&unseen, Topic::Unseen, &["(1)"]);
}

/// The sentence cuts a long text, and the list has all of it: a rule that looks for the thickness needs the end too (#469).
#[test]
fn a_long_note_is_whole_in_the_list() {
    let note = format!("{}10 THK", "STORE INDOORS BEFORE ANY WORK, ".repeat(5));
    let mut sheet = with(&(two() + &text(&note, 20.0, 200.0)));
    sheet.box_ = "0 0 1200 400";
    let page = sheet.read().unwrap();
    let all = page.asides(&page.sizes().unwrap());
    let notes = all.iter().find(|a| a.topic == Topic::Notes).unwrap();
    assert!(notes.each.iter().any(|e| e[0] == note), "{notes:?}");
    assert!(notes.text.contains("...") && !notes.text.contains("10 THK"));
}

/// A note can also name the scale (#186).
#[test]
fn what_stands_beside_a_scale_is_said() {
    for note in [
        "SCALE 1:1, ALL CHAMFERS 1 X 45\\260",
        "NOTE: CHAMFERS 1 X 45\\260, SCALE 1:1",
        "SCALE 1:1. DEBURR",
        "FULL SIZE, 12 THK",
    ] {
        let named = note.replace("\\260", "°");
        says(&text(note, 300.0, 200.0), Topic::Notes, &[&named]);
    }
    for alone in [
        "SCALE 1:1",
        "NOTE: SCALE 1:1",
        "2. DRAWING SCALE = 1:1",
        "(SCALE 1:1)",
        "SCALE 1:1 @ A3",
        "FULL SIZE",
        "SECTION A-A, SCALE 2:1",
        "DETAIL B \\(SCALE 2:1\\)",
    ] {
        assert_eq!(asides(&text(alone, 300.0, 200.0)), [], "{alone}");
    }
}

#[test]
fn a_long_list_ends() {
    let row = |i: u32| {
        text(
            &format!("SEE NOTE {i}{i}"),
            300.0,
            270.0 - 20.0 * f64::from(i),
        )
    };
    let rows: String = (1..12).map(row).collect();
    says(&rows, Topic::Notes, &["SEE NOTE 11", "more"]);
}

/// The title block at the bottom right, a row for each pair of a label and its text, and more on the sheet.
fn block(rows: &[(&str, &str)], more: &str) -> Vec<(Topic, String)> {
    let top = 20 + 15 * rows.len();
    let mut out = format!("340 20 m 340 {top} l S 440 20 m 440 {top} l S 580 20 m 580 {top} l S\n");
    for (i, (label, said)) in rows.iter().enumerate() {
        let y = 20.0 + 15.0 * i as f64;
        out += &format!("340 {y} m 580 {y} l S\n");
        out += &(text(label, 344.0, y + 4.0) + &text(said, 444.0, y + 4.0));
    }
    asides(&(out + &format!("340 {top} m 580 {top} l S\n") + more))
}

/// The usual rows, whose texts are all in a field or in the scale.
const ROWS: [(&str, &str); 5] = [
    ("TITLE", "PLATE"),
    ("DRAWING NO", "1"),
    ("REV", "A"),
    ("MATERIAL", "STEEL"),
    ("SHEET", "1 OF 2"),
];

#[test]
fn a_field_hides_no_other_text_of_the_title_block() {
    assert_eq!(block(&ROWS, ""), []);
    for (at, said) in [
        (2, "ALL CHAMFERS 1 X 45\\260"),
        (2, "BREAK ALL EDGES 0.5"),
        (2, "THICKNESS 12 AFTER GRINDING"),
        (2, "CHAMFER 1 X 45\\260 ALL ROUND"),
        (3, "STEEL SHEET 12 THICK"),
        // The same letters as the number of the drawing, and still not it.
        (2, "1"),
        (2, "1-1/16"),
    ] {
        let mut rows = ROWS.to_vec();
        rows.push(("FINISH", said));
        let named = said.replace("\\260", "°");
        let is_said = |all: &[(Topic, String)]| {
            let own = all.iter().find(|a| a.0 == Topic::TitleBlock);
            own.is_some_and(|a| a.1.contains(&format!("\"{named}\"")))
        };
        let all = block(&rows, "");
        assert!(is_said(&all), "{named}: {all:?}");
        // Without the field too.
        rows.remove(at);
        let all = block(&rows, "");
        assert!(is_said(&all), "{named}, without {:?}: {all:?}", ROWS[at]);
    }
    let mut rows = ROWS;
    rows[3].1 = "STEEL, 12 THICK";
    let all = block(&rows, "");
    assert!(all.iter().any(|a| a.1.contains("12 THICK")), "{all:?}");
}

/// One or two words of the title block can speak about the shape too (#186).
#[test]
fn a_short_text_of_the_title_block_that_speaks_of_the_shape_is_said() {
    let with = |label: &str, said: &str| {
        let mut rows = ROWS.to_vec();
        rows.retain(|r| r.0 != label);
        rows.push((label, said));
        block(&rows, "")
    };
    for (label, said) in [
        ("TITLE", "PLATE 12THK"),
        ("MATERIAL", "STEEL 12MM"),
        ("MATERIAL", "STEEL T=12"),
        ("MATERIAL", "12MM STEEL"),
        ("MATERIAL", "1/4\" STEEL"),
        ("MATERIAL", "PL 12"),
        ("MATERIAL", "STEEL 16GA"),
        ("MATERIAL", "STEEL, DEBURRED"),
        ("FINISH", "BREAK EDGES"),
        ("FINISH", "DEBURR"),
        ("FINISH", "NO BURRS"),
        ("FINISH", "SCALE 1:1 DEBURR"),
    ] {
        let all = with(label, said);
        let is_it = |a: &(Topic, String)| a.0 == Topic::TitleBlock && a.1.contains(said);
        assert!(all.iter().any(is_it), "{label}, {said}: {all:?}");
    }
    // A fraction looks like a scale, also on a sheet that names no other one or the same one.
    for said in ["1/4\" STEEL", "PL 1/4", "STEEL T=1/4", "1/4 THK"] {
        for scale in [None, Some("1:1"), Some("1:4")] {
            let mut rows = ROWS.to_vec();
            rows[3].1 = said;
            rows.extend(scale.map(|s| ("SCALE", s)));
            let all = block(&rows, "");
            let is_it = |a: &(Topic, String)| a.0 == Topic::TitleBlock && a.1.contains(said);
            assert!(all.iter().any(is_it), "{said}, {scale:?}: {all:?}");
        }
    }
    for (label, said) in [
        ("TITLE", "BASE PLATE"),
        ("TITLE", "EDGE GUARD"),
        ("TITLE", "PLATE 2"),
        ("MATERIAL", "S235"),
        ("MATERIAL", "6061-T6 ALUMINUM"),
        ("MATERIAL", "AISI 304"),
        ("FINISH", "PAINTED"),
        ("FINISH", "ZINC PLATED"),
        ("SCALE", "1:1"),
    ] {
        assert_eq!(with(label, said), [], "{label}, {said}");
    }
}

#[test]
fn a_loose_tolerance_that_begins_the_general_one_is_said() {
    for (general, loose) in [
        ("0.15", "0.1"),
        ("0.25", "0.2"),
        ("0.2", "0.1"),
        ("0.2", "0.2"),
    ] {
        let rows = [
            ("TITLE", "PLATE"),
            ("TOLERANCES", &*format!("\\261{general}")),
        ];
        assert_eq!(block(&rows, ""), [], "{general}");
        let all = block(&rows, &text(&format!("\\261{loose}"), 300.0, 200.0));
        let own = all.iter().find(|a| a.0 == Topic::Tolerances);
        let own = own.unwrap_or_else(|| panic!("{general}, {loose}: {all:?}"));
        assert!(own.1.contains(&format!("\"±{loose}\"")), "{}", own.1);
    }
}

/// Point 4 of docs/decisions/311-sheet-facts.md.
#[test]
fn a_tolerance_for_angles_alone_is_taken_and_told() {
    let alone = text("ANGLES \\2611\\260", 300.0, 200.0);
    let words = ["ANGLES ±1°", "stands alone", "all angles"];
    says(&alone, Topic::Angles, &words);
}
