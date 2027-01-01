//! A row that only says a fact, such as the note that calls plain sizes basic (#430), puts no CHECK in a name and is never the reason in
//! the first line. A name with CHECK always has its reason there (docs/decisions/358-quiet-report.md). Original code.

use crate::as_drawn::out_of_line;
use crate::guesses::Guesses;
use crate::in_line_tests::pin_with_text;
use crate::named_tests::by_symbol;
use crate::open;
use crate::report::Report;
use crate::said_tests::{onto, text};
use crate::sheet::About;
use crate::sizes::Read;
use crate::tests::{MODEL, StandIn, built_from};
use crate::tried::{Answers, Tried, tried};
use crate::unit_tests::{read_in, sheet};
use serde_json::Value;

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
const ROW: &str = "a note says so";
const QUIET: &str = "The part is built, but nobody has checked it yet. Next: compare it";

/// The name of the design, the first line and all rows.
fn said(bytes: Vec<u8>) -> [String; 3] {
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let out = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&out.design).expect("a design");
    let words = |v: &Value| v.as_str().expect("words").to_string();
    let rows = out.report["items"].to_string();
    [words(&design["name"]), words(&out.report["summary"]), rows]
}

#[test]
fn a_sure_sheet_stays_quiet_with_the_note() {
    let plain = || sheet("forms-fractions");
    let [name, line, _] = said(plain());
    assert!(name.is_empty() && line.starts_with(QUIET), "{name}: {line}");
    let [with, its, rows] = said(onto(plain(), &text(NOTE, 3)));
    assert!(rows.contains(ROW), "{rows}");
    assert_eq!([with, its], [name, line]);
}

#[test]
fn what_was_assumed_is_the_reason_with_the_note_too() {
    let note = text(NOTE, 3);
    let pin = |more: &str| pin_with_text(6.0, more);
    let on_pin = crate::both_tests::common::text(NOTE, 330.0, 100.0);
    for (plain, with, why) in [
        (pin(""), pin(&on_pin), "a view a little out of line"),
        (
            by_symbol(),
            onto(by_symbol(), &note),
            "third-angle projection",
        ),
    ] {
        let [name, line, _] = said(plain);
        let begins = format!("The part is built, but check it. Assumed: {why}");
        assert!(line.starts_with(&begins), "{line}");
        assert_eq!(name, "CHECK: x");
        let [with, its, rows] = said(with);
        assert!(rows.contains(ROW), "{rows}");
        assert_eq!([with, its], [name, line]);
    }
}

fn of_a_sure_sheet(change: impl FnOnce(&mut Read)) -> Tried {
    let mut read = read_in("forms-fractions", None).expect("read");
    change(&mut read);
    tried(read, Answers::default(), &[]).1.expect("tried")
}

/// Whether the name says CHECK, and the first line.
fn line(made: &Tried) -> (bool, String) {
    let mut report = Report::of_a_file();
    report.part(made);
    let line = report.json()["summary"].as_str().expect("a line").into();
    (!made.guesses.title(&made.built, None).is_empty(), line)
}

/// The rule for all rows: the reason is the same with a fact before or behind it, in the list and as the row of the unit.
#[test]
fn a_fact_is_never_the_reason() {
    let fact = || About::fact(["A fact".into(), "The drawing says it.".into()]);
    let with = |about: Vec<About>, unit: bool, is_open: bool| {
        line(&of_a_sure_sheet(|read| {
            read.about = about;
            read.guesses.of_the_sheet = is_open;
            read.unit = unit.then(|| ["A fact of the unit".into(), "It is named.".into()]);
            read.guesses.unit_is_said = true;
        }))
    };
    let assumed = || About::assumed(out_of_line(&["It is".into()]));
    for (is_open, rows) in [(false, 0), (true, 0), (true, 1)] {
        let own = || (0..rows).map(|_| assumed()).collect::<Vec<_>>();
        let alone = with(own(), false, is_open);
        assert_eq!(alone.0, is_open);
        let said = alone.1.contains("but check it");
        assert_eq!(said, is_open, "{}", alone.1);
        for unit in [false, true] {
            for (before, behind) in [(1, 0), (0, 1), (2, 1)] {
                let mut all: Vec<About> = (0..before).map(|_| fact()).collect();
                all.extend(own());
                all.extend((0..behind).map(|_| fact()));
                let got = with(all, unit, is_open);
                // Where to look next goes by whether there are rows at all.
                let why = |line: &str| line.split(" Next: ").next().map(String::from);
                assert_eq!((got.0, why(&got.1)), (alone.0, why(&alone.1)));
            }
        }
    }
}

/// Each thing that puts CHECK in the name has its words in the first line.
#[test]
fn a_name_with_check_has_its_reason_in_the_first_line() {
    let row = || Some(["A row".to_string(), "More.".to_string()]);
    type Change = fn(&mut Guesses, Option<[String; 2]>);
    let all: [(&str, Change); 5] = [
        ("about the whole sheet", |g, _| g.of_the_sheet = true),
        ("asks for a shape", |g, _| g.lacks = true),
        ("not every page", |g, row| g.not_read.extend(row)),
        ("the drawing says tube", |g, row| g.tube = row),
        ("a circle with a number", |g, row| g.circles = row),
    ];
    for (why, change) in all {
        let mut made = of_a_sure_sheet(|_| ());
        assert!(!line(&made).0);
        change(&mut made.guesses, row());
        let (is_marked, line) = line(&made);
        assert!(is_marked, "{why}");
        let begins = "The part is built, but check it: ";
        assert!(line.starts_with(begins) && line.contains(why), "{line}");
    }
}
