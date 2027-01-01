//! Which texts of a sheet stand in the mark of a size that was measured, and which do not (#469). On whole sheets in SolidCraft:
//! ci/test_missing.py. Original code.

use super::*;
use crate::answers_tests::as_read;
use crate::both_tests::common;
use crate::thick_note::{noted, speaks};
use crate::tried::{Answers, Doubt, tried};

/// What the two rules of the review found unread: no list of words knows all of it.
const STOCK: [&str; 14] = [
    "12 PLATE HOT ROLLED",
    "10 PLATE HOT ROLLED",
    "1/2 PLATE HOT ROLLED",
    "3/8 PLATE HOT ROLLED",
    "10 STEEL HOT ROLLED",
    "10 MM STEEL HOT ROLLED",
    "10 FLAT BAR",
    "MAKE FROM 3/8 PLATE, HOT ROLLED",
    "3/8 HRS",
    "HOT ROLLED 10",
    "GAUGE 10 SHT",
    "FROM 10 STRIP",
    "DEEP 12",
    "HEIGHT OF THE PLATE IS 10",
];

/// What the reader takes for something else, with the stock in it.
const WORKS: [&str; 5] = [
    "ANNEAL 3/8 HRS",
    "CASE HARDEN 3/8 HRS",
    "3/8 HRS, ZINC .0002",
    "FINISH 10 HRS",
    "10 BAR",
];

/// A note of more than 120 letters that ends so.
fn long(end: &str) -> String {
    format!(
        "MATERIAL SHALL BE HOT ROLLED, CERTIFIED PER THE PURCHASE ORDER, FREE OF SCALE AND RUST, AND STORED INDOORS BEFORE ANY WORK BEGINS, {end}"
    )
}

/// What the reader hands over for a sheet with these notes.
fn read_from(texts: &[&str]) -> Vec<Aside> {
    let row = |(i, t): (usize, &&str)| common::text(t, 20.0, 150.0 + 60.0 * i as f64);
    let notes: String = texts.iter().enumerate().map(row).collect();
    let mut page = common::with(&(common::drawn::two() + &notes));
    page.box_ = "0 0 1200 400";
    let page = page.read().expect("a page");
    page.asides(&page.sizes().expect("its sizes"))
}

fn aside(topic: Topic, why: &str, texts: &[&str]) -> Aside {
    Aside {
        topic,
        text: String::new(),
        each: texts.iter().map(|t| [t.to_string(), why.into()]).collect(),
    }
}

fn notes(texts: &[&str]) -> Vec<Aside> {
    vec![aside(Topic::Notes, "", texts)]
}

/// The mark of the one length of this plate that no text gives, and the rows of the report. The thickness was typed.
fn mark(asides: &[Aside], material: Option<&str>) -> (String, Vec<[String; 2]>) {
    let mut read = as_read();
    let block = &mut read.file.drawing.title_block;
    (block.material, block.part_name) = (material.map(String::from), None);
    let typed = Answers {
        thickness: Some(10.0),
        doubt: Doubt::Build,
    };
    let (rows, made) = tried(read, typed, asides);
    let made = made.map_err(|why| why.rule).expect("a part");
    let all = made.built.params.all.iter();
    let marks = all.filter_map(|p| p["comment"].as_str());
    let marks: Vec<&str> = marks.filter(|c| c.contains(NO_SIZE)).collect();
    assert_eq!(marks.len(), 1, "{marks:#?}");
    (marks[0].to_string(), rows)
}

#[test]
fn a_text_about_the_stock_stands_whole_in_the_mark() {
    for text in STOCK {
        let all = [
            (notes(&[text]), None),
            (vec![aside(Topic::TitleBlock, "", &[text])], None),
            (vec![], Some(text)),
            // The label and the field: it is named once.
            (notes(&[&format!("MATERIAL: {text}")]), Some(text)),
        ];
        for (asides, material) in all {
            let (mark, _) = mark(&asides, material);
            assert!(mark.contains("The sheet also says \""), "{text}: {mark}");
            assert!(
                mark.contains(&format!("{text}\": is that this length?")),
                "{mark}"
            );
        }
    }
}

#[test]
fn a_sheet_without_such_a_text_keeps_the_short_mark() {
    for (asides, material) in [
        (vec![], None),
        (
            notes(&["2. ALL HOLES THROUGH", "PAINT GRAY", "SHEET 1 OF 2"]),
            None,
        ),
        (notes(&["2026-12-24", "12/2026"]), Some("6061-T6")),
        (vec![], Some("A36 STEEL PLATE")),
        (vec![aside(Topic::Works, "a finish", &["Ra 3.2"])], None),
        (vec![aside(Topic::Marks, "a surface sign", &["3.2"])], None),
        (vec![aside(Topic::General, "", &["\u{b1}0.2"])], None),
        (vec![aside(Topic::Scales, "", &["1:2", "1:5"])], None),
    ] {
        let (mark, _) = mark(&asides, material);
        assert!(!mark.contains("The sheet also says"), "{asides:?}: {mark}");
    }
}

#[test]
fn the_likeliest_come_first_and_all_are_in_the_report() {
    let texts = ["LIP 2", "5 THK", "KEY 4", "10 PLATE HOT ROLLED", "RIB 7"];
    let (marked, rows) = mark(&notes(&texts), None);
    let names = "The sheet also says \"10 PLATE HOT ROLLED\", \"5 THK\", \"LIP 2\" and 2 more: is one of them this length?";
    assert!(marked.contains(names), "{marked}");
    let row = rows.iter().find(|r| r[0].starts_with("Check 5 texts"));
    let row = row.expect("the row with all of them");
    for text in texts {
        assert!(row[1].contains(&format!("\"{text}\"")), "{row:?}");
    }
    let (marked, rows) = mark(&notes(&texts[..2]), None);
    let names = "\"5 THK\" and \"LIP 2\": is one of them";
    assert!(marked.contains(names), "{marked}");
    assert!(!rows.iter().any(|r| r[0].contains("texts: one can be")));
}

#[test]
fn what_is_used_is_not_named_and_a_coat_on_the_stock_is() {
    let file = as_read().file;
    let of = |asides: &[Aside], used| unused(&file, asides, &[], used);
    let both = notes(&["10 THK", "LIP 2"]);
    assert!(of(&both, None).contains(&"10 THK".into()));
    assert!(!of(&both, Some("10 THK")).contains(&"10 THK".into()));
    let coats = aside(Topic::Works, "a coat", &["3/8 PLATE, GALVANIZED", "ZINC 8"]);
    let all = of(&[coats], None);
    assert!(all.contains(&"3/8 PLATE, GALVANIZED".into()), "{all:?}");
    assert!(!all.contains(&"ZINC 8".into()), "{all:?}");
    let table = aside(Topic::Marks, IN_TABLE, &["PLATE 10"]);
    assert!(of(&[table], None).contains(&"PLATE 10".into()));
}

#[test]
fn what_the_reader_takes_for_a_finish_or_the_like_is_named_when_more_stands_in_it() {
    for text in WORKS {
        let asides = read_from(&[text]);
        let is_work = |a: &Aside| a.topic == Topic::Works && a.each[0][0] == text;
        assert!(asides.iter().any(is_work), "{text}: {asides:?}");
        let (mark, _) = mark(&asides, None);
        assert!(mark.contains(&format!("\"{text}\"")), "{text}: {mark}");
    }
    for text in ["Ra 3.2", "58-62 HRC", "125 RMS", "1.25 KG", "TORQUE 25"] {
        let asides = read_from(&[text]);
        assert!(asides.iter().any(|a| a.topic == Topic::Works), "{text}");
        let (mark, _) = mark(&asides, None);
        assert!(!mark.contains(&format!("\"{text}\"")), "{text}: {mark}");
    }
}

#[test]
fn the_end_of_a_long_note_is_judged_and_shown() {
    let file = as_read().file;
    for end in ["10 THK", "10 PLATE", "10 HRS"] {
        let text = long(end);
        let asides = read_from(&[&text]);
        // Words that are known are a question on a sheet without a typed thickness.
        assert_eq!(speaks(&file, &asides), end != "10 HRS", "{end}");
        let (mark, rows) = mark(&asides, None);
        assert!(mark.contains(&format!(" {end}\"")), "{mark}");
        let whole = |r: &[String; 2]| r[0].contains("can be a size") && r[1].contains(&text);
        assert!(rows.iter().any(whole), "{rows:#?}");
    }
    // A sure note that cannot be read takes the thickness from no other one.
    assert!(noted(&file, &read_from(&["10 MM THK"])).is_some());
    let both = read_from(&["10 MM THK", &long("12 THK")]);
    assert_eq!(noted(&file, &both), None);
}

#[test]
fn of_three_long_notes_each_number_and_the_question_stand_in_the_mark() {
    let texts = ["10 HRS", "11 HRS", "12 HRS"].map(long);
    let texts = texts.each_ref().map(String::as_str);
    let (marked, rows) = mark(&notes(&texts), None);
    for end in ["10 HRS", "11 HRS", "12 HRS"] {
        assert!(marked.contains(&format!(" {end}\"")), "{marked}");
    }
    assert!(marked.contains("is one of them this length?"), "{marked}");
    let row = rows.iter().find(|r| r[0].starts_with("Check 3 texts"));
    let row = row.expect("the row with all of them");
    assert!(texts.iter().all(|t| row[1].contains(t)), "{row:?}");
}
