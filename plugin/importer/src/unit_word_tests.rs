//! One word names the unit of a sheet, alone or for the whole sheet, and its numbers, tolerances or lines say something else (#311):
//! all the way to the part. The sheets are those of tests/unit. Original code.

use crate::not_to_scale::part;
use crate::points::ROW;
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, Doubt};
use crate::unit_tests::{read_in, sheet, summary};
use crate::{Want, open};
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

struct Opened {
    title: String,
    line: String,
    rows: Vec<String>,
    /// How many sizes there are, and how many of them say "check this".
    sizes: [usize; 2],
}

fn opened(name: &str, doubt: Doubt) -> Opened {
    let built = part(read_in(name, None).unwrap_or_else(|w| panic!("{name}: {}", w.rule)));
    let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let answers = Answers {
        doubt,
        ..Answers::default()
    };
    let all = open(sheet(name), "x.pdf", Want { answers, ..MODEL }, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&all.design).expect("JSON");
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let items = all.report["items"].as_array().expect("items");
    // A place that the importer worked out has no comment.
    let all_sizes = design["params"].as_array().expect("sizes").iter();
    let sizes: Vec<&Value> = all_sizes.filter(|p| p["comment"].is_string()).collect();
    let asked = sizes
        .iter()
        .filter(|p| text(&p["comment"]).starts_with("?? check this: "));
    Opened {
        title: text(&design["name"]),
        line: text(&all.report["summary"]),
        rows: items.iter().map(|i| text(&i["title"])).collect(),
        sizes: [sizes.len(), asked.count()],
    }
}

/// `CHECK:`, a doubt at each size, and a row that names both units. Without the rule each of these comes out unmarked.
#[test]
fn a_word_that_the_rest_does_not_agree_with_gives_a_marked_part() {
    for (name, said, row) in [
        (
            "word-metric-over-threads",
            "one word says mm, and other signs say inches: it is taken as inches.",
            "Guess: the unit is inches, but one word on the sheet says mm",
        ),
        (
            "word-metric-alone",
            "one word says mm, and other signs say inches: it is taken as inches.",
            "Guess: the unit is inches, but one word on the sheet says mm",
        ),
        (
            "word-inch-numbers-mm",
            "one word says inches, and other signs say mm: it is taken as mm.",
            "Guess: the unit is mm, but one word on the sheet says inches",
        ),
        (
            "word-mm-inch-tolerance",
            "one word says mm, and other signs say inches: it is taken as mm.",
            "Guess: the unit is mm, by one word, but other signs say inches",
        ),
    ] {
        let it = opened(name, Doubt::Build);
        assert!(it.title.starts_with("CHECK: "), "{name}: {}", it.title);
        let line = format!("Built, but {said}");
        assert!(it.line.starts_with(&line), "{name}: {}", it.line);
        assert!(it.rows.iter().any(|r| r == row), "{name}: {:?}", it.rows);
        assert!(row.chars().count() <= ROW, "{row}");
        let [all, asked] = it.sizes;
        assert!(all > 6 && asked == all, "{name}: {asked} of {all}");
        // "Stop and tell me" gives none.
        let it = opened(name, Doubt::Stop);
        let first = "No part: one word says its unit, and other signs disagree.";
        assert_eq!(it.rows[0], first, "{name}");
    }
}

/// A thread of inches is bought, and says nothing about a sheet with the word METRIC.
#[test]
fn a_word_that_nothing_speaks_against_is_sure() {
    let it = opened("forms-word-alone", Doubt::Stop);
    assert!(it.line.starts_with("The part is built"), "{}", it.line);
    let [all, asked] = it.sizes;
    assert!(all > 6 && asked == 0, "{asked} of {all}");
    assert!(!it.rows.iter().any(|r| r.contains("unit")), "{:?}", it.rows);
}

/// The cell of the title block with its label is said for the whole sheet: it wins, and one row tells the numbers.
#[test]
fn a_unit_that_is_stated_wins_with_a_mark() {
    let it = opened("forms-stated-against-numbers", Doubt::Build);
    assert!(it.title.starts_with("CHECK: "), "{}", it.title);
    let row = "Check the unit: the sheet says mm, but its numbers look like inches";
    assert!(it.rows.iter().any(|r| r == row), "{:?}", it.rows);
    assert!(row.chars().count() <= ROW, "{row}");
}

/// The title block states one unit, and its scale is that of the lines only in the other one (#421): that one is built, and the first
/// line says so. That the part has its right size stands in unit_tests.rs.
#[test]
fn a_stated_unit_that_the_scale_of_the_sheet_does_not_fit_is_a_question() {
    for (name, its, no) in [
        ("stated-inch-mm-lines", "mm", "inches"),
        ("stated-inch-mm-lines-half", "mm", "inches"),
        ("stated-mm-inch-lines", "inches", "mm"),
        ("stated-mm-inch-lines-half", "inches", "mm"),
    ] {
        let it = opened(name, Doubt::Build);
        assert!(it.title.starts_with("CHECK: "), "{name}: {}", it.title);
        let said = format!("the sheet says {no}, and its scale fits only {its}");
        let line = format!("Built, but {said}: it is taken as {its}.");
        assert!(it.line.starts_with(&line), "{name}: {}", it.line);
        let row = format!("Guess: the unit is {its}, but the sheet says {no}");
        assert!(it.rows.contains(&row), "{name}: {:?}", it.rows);
        assert!(row.chars().count() <= ROW, "{row}");
        let [all, asked] = it.sizes;
        assert!(all > 6 && asked == all, "{name}: {asked} of {all}");
        // "Stop and tell me" gives none.
        let it = opened(name, Doubt::Stop);
        let first = "No part: its signs for mm and for inches do not agree.";
        assert_eq!(it.rows[0], first, "{name}");
    }
    for (unit, said) in [
        (Unit::Inch, "You chose inches, but the sheet speaks for mm."),
        (Unit::Mm, "You chose mm, but the drawing says inches."),
    ] {
        let line = summary("stated-inch-mm-lines", unit);
        assert!(line.contains(said), "{line}");
    }
}

#[test]
fn a_choice_against_the_word_or_with_it_is_told() {
    let line = summary("word-metric-alone", Unit::Mm);
    let said = "You chose mm, but the sheet speaks for inches.";
    assert!(line.contains(said), "{line}");
    let line = summary("word-metric-alone", Unit::Inch);
    let said = "You chose inches, but one word on the sheet says mm.";
    assert!(line.contains(said), "{line}");
}
