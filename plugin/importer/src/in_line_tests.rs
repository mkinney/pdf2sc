//! A view that was moved a little on the sheet (#188): the part is built, and a row says what was taken, from a PDF and from a file
//! that the web page saved. A made-up hinge pin. The rule itself: plugin/tests/in_line.rs. Original code.

use crate::both_tests::common::drawn::{leader, length};
use crate::both_tests::common::{text, with};
use crate::points::ROW;
use crate::saved;
use crate::tests::{MODEL, StandIn, built_from, read_from};
use crate::{Opened, open};
use serde_json::{Value, json};
use std::f64::consts::PI;

const ROW_SAYS: &str = "Assumed: a view a little out of line belongs to the others";

/// A pin of 40 x 100 mm, 2 points for a mm: from its side, and its end beside it, `by` points higher.
fn pin(by: f64) -> Vec<u8> {
    pin_with(by, "\\33040")
}

/// `round`: the size at its end.
fn pin_with(by: f64, round: &str) -> Vec<u8> {
    drawn(by, round, "")
}

/// The pin with this on the sheet too.
pub fn pin_with_text(by: f64, more: &str) -> Vec<u8> {
    drawn(by, "\\33040", more)
}

fn drawn(by: f64, round: &str, more: &str) -> Vec<u8> {
    let side = "60 200 200 80 re S\n";
    let content = String::from(side)
        + &length("100", 60.0, 310.0, 200.0)
        + &leader(round, 400.0, 240.0 + by, 40.0)
        + &text("ALL DIMENSIONS IN MM", 60.0, 60.0)
        + more;
    with(&content).bytes()
}

fn row(opened: &Opened) -> Option<String> {
    let items = opened.report["items"].as_array().expect("items").iter();
    let mut its = items.filter(|i| i["title"] == ROW_SAYS);
    its.next()
        .map(|i| i["message"].as_str().expect("a text").to_string())
}

/// It counts as a guess for the name of the design (guesses.rs). The name alone proves nothing here: this pin has "CHECK: " anyway,
/// because no line of it is dashed.
#[test]
fn it_counts_as_a_guess_from_a_pdf_and_from_a_file() {
    for (by, counts) in [(0.0, false), (6.0, true)] {
        let read = read_from(pin(by));
        assert_eq!(read.guesses.of_the_sheet, counts, "{by}");
    }
    for (options, counts) in [(json!({}), true), (json!({"views": "1"}), false)] {
        let (read, _) = saved::read(&saved_pin(40.0), &options).expect("read");
        assert_eq!(read.guesses.of_the_sheet, counts, "{options}");
    }
}

#[test]
fn the_part_from_a_pdf_is_built_and_the_row_says_why() {
    assert!(ROW_SAYS.chars().count() <= ROW);
    for (by, is_said) in [(0.0, false), (6.0, true), (-6.0, true)] {
        let built = built_from(pin(by));
        let volume = built.solid.volume();
        assert!((volume / (PI * 40_000.0) - 1.0).abs() < 1e-3, "{volume}");
        let mut host = StandIn::new(&built.solid);
        let opened = open(pin(by), "x.pdf", MODEL, &mut host).expect("opened");
        let said = row(&opened);
        assert_eq!(said.is_some(), is_said, "{by}: {said:?}");
        let more = "2.1 mm on paper out of line with the one beside it. Look whether it shows the same part";
        assert!(said.is_none_or(|s| s.contains(more)));
    }
}

/// The same as a file of the page, its end 6 points out of line. `round`: the size at it.
fn saved_pin(round: f64) -> Vec<u8> {
    let mut file: Value = serde_json::from_str(include_str!(
        "../../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .expect("JSON");
    let one = |kind: &str, value: f64, points: Value| {
        let mut d = file["dimensions"][0].clone();
        let change = json!({"kind": kind, "value": value, "text": value.to_string(), "points": points,
            "count": 1, "words": null, "tolerance": null, "id": format!("s{value}"), "key": format!("{:016x}", value as u64)});
        for (key, v) in change.as_object().expect("fields") {
            d[key] = v.clone();
        }
        d
    };
    let sizes = [
        one("length", 100.0, json!([[60, 90], [260, 90]])),
        one(
            "diameter",
            round,
            json!([[440, 166], [400, 206], [360, 166]]),
        ),
    ];
    file["dimensions"] = json!(sizes);
    file["drawing"]["scale"] =
        json!({"from": [60, 90], "to": [260, 90], "distance": 100, "text": "100"});
    let side = json!([
        [60, 120, 260, 120],
        [260, 120, 260, 200],
        [260, 200, 60, 200],
        [60, 200, 60, 120]
    ]);
    let end = json!([[400, 166, 40, 0, 2.0 * PI]]);
    file["drawing"]["lines"] = json!([{"width": 1.4, "dash": "none", "lines": side, "arcs": end}]);
    file.to_string().into_bytes()
}

fn open_saved(round: f64, options: &str) -> Opened {
    let mut host = StandIn::new(&built_from(pin(0.0)).solid);
    saved::open(&saved_pin(round), options, &mut host).expect("opened")
}

fn titles(opened: &Opened) -> Vec<&str> {
    let items = opened.report["items"].as_array().expect("items").iter();
    items.filter_map(|i| i["title"].as_str()).collect()
}

#[test]
fn a_saved_file_goes_the_same_way() {
    let opened = open_saved(40.0, "{}");
    assert!(row(&opened).is_some(), "{:#}", opened.report);
    let asks = |t: &&str| t.starts_with("Is it of another part?");
    assert!(!titles(&opened).iter().any(asks), "{:#}", opened.report);
}

/// The size at the end does not fit the view beside it, as with two parts on one sheet: the reason rests on the guess.
#[test]
fn without_a_part_the_row_is_there_too() {
    let mut host = StandIn::new(&built_from(pin(0.0)).solid);
    for (by, is_said) in [(0.0, false), (6.0, true)] {
        let bytes = pin_with(by, "\\33025");
        let opened = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
        assert!(titles(&opened)[0].starts_with("No part: "));
        assert_eq!(row(&opened).is_some(), is_said, "{:#}", opened.report);
    }
}

#[test]
fn a_file_without_a_part_still_has_the_way_to_choose_the_views() {
    let opened = open_saved(25.0, "{}");
    let (all, report) = (titles(&opened), &opened.report);
    assert!(all[0].starts_with("No part: "), "{report:#}");
    assert!(row(&opened).is_some(), "{report:#}");
    let next = "Next: look below whether the view that was set in line is of this part.";
    let line = report["summary"].as_str().expect("a line");
    assert!(line.ends_with(next), "{line}");
    let ask = "Is it of another part? Open this again and type which views to use";
    assert!(ask.chars().count() <= ROW);
    let at = all.iter().position(|t| *t == ask).expect("the way");
    assert_eq!(all[at + 1], "On the sheet are 2", "{report:#}");
    assert!(all[at + 2].starts_with("View 1 "), "{report:#}");
    assert!(all[at + 3].starts_with("View 2 "), "{report:#}");
    // Who chose has said it: nothing is taken, and nothing is asked.
    let chosen = open_saved(25.0, r#"{"views": "1"}"#);
    assert!(row(&chosen).is_none() && !titles(&chosen).contains(&ask));
}
