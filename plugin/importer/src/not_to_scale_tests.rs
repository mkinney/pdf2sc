//! A PDF that calls a size, or all of the sheet, not to scale (#301): the shop sheet, where the place of a hole is written
//! as 1.60 and not as 1.50. The lines still show 1.50. Original code.

use crate::compare::are_alike;
use crate::not_to_scale::part;
use crate::open;
use crate::part::{Built, Why};
use crate::points::ROW;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, read_from, sheet};
use pdf2sc_plugin::build::not_to_scale::only_it;
use serde_json::Value;

/// The number stands upright on the page. A line below it.
const UNDER: &str = "\n0.25 w 132.2 444.27 m 132.2 463.73 l S";

fn other_hole(more: &str) -> Vec<u8> {
    let mut bytes = onto(sheet(), more);
    let place = b"131.000 444.270 Tm (1.50)";
    let at = bytes.windows(place.len()).position(|w| w == place);
    bytes[at.expect("the size") + place.len() - 3] = b'6';
    bytes
}

fn made(more: &str) -> Result<Built, Why> {
    part(read_from(other_hole(more)))
}

/// Behind the number, so far up the page.
fn behind(words: &str, y: f64) -> String {
    format!("\nBT /F1 10 Tf 0 1 -1 0 131 {y} Tm ({words}) Tj ET")
}

/// The hole has the size that is written, and is the only size that is asked about because of its line.
fn is_built_with_a_mark(more: &str) {
    let plain = part(read_from(sheet()))
        .map_err(|w| w.about)
        .expect("a part");
    let made = made(more).unwrap_or_else(|w| panic!("{more}: {}: {}", w.rule, w.about));
    let asked = |b: &Built| {
        b.params
            .asked
            .values()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
    };
    let new: Vec<String> = asked(&made)
        .into_iter()
        .filter(|a| !asked(&plain).contains(a))
        .collect();
    assert!(
        new.len() == 1 && new[0].contains("not to scale"),
        "{more}: {new:?}"
    );
    assert!(!are_alike(&made.solid, &plain.solid), "the number counts");
}

#[test]
fn without_a_word_a_hole_at_another_place_stops_the_part() {
    let why = made("").err().expect("no part");
    assert!(why.about.contains("1.60"), "{}", why.about);
}

#[test]
fn an_underlined_size_gives_a_part_with_a_mark() {
    is_built_with_a_mark(UNDER);
}

#[test]
fn nts_beside_a_size_gives_a_part_with_a_mark() {
    for y in [466.5, 472.0] {
        is_built_with_a_mark(&behind("NTS", y));
    }
}

#[test]
fn nts_beside_a_size_leaves_the_one_for_the_whole_sheet() {
    let many = |more: &str| {
        let texts = read_from(other_hole(more)).file.texts;
        texts.iter().filter(|t| only_it(t)).count()
    };
    let all = text("NTS", 0);
    assert_eq!(many(&all), 1);
    // In one text with the number, and as a text of its own near it.
    for y in [466.5, 472.0] {
        let one = behind("NTS", y);
        assert_eq!(many(&one), 0, "{y}");
        assert_eq!(many(&format!("{one}{all}")), 1, "{y}");
    }
}

/// The report says that nobody compared the part with the lines.
#[test]
fn a_whole_sheet_not_to_scale_says_so_in_the_report() {
    let said = |bytes: Vec<u8>| {
        let made = part(read_from(bytes.clone()))
            .map_err(|w| w.about)
            .expect("a part");
        let mut host = StandIn::new(&made.solid);
        let opened = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
        let items = opened.report["items"].as_array().expect("items").iter();
        let row = |i: &Value| i["title"].as_str().expect("a row").to_string();
        let rows: Vec<String> = items.map(row).collect();
        assert!(rows.iter().all(|r| r.chars().count() <= ROW), "{rows:#?}");
        rows.iter()
            .any(|r| r.ends_with("nobody compared the part with lines"))
    };
    let note = text("NOT TO SCALE", 0);
    assert!(said(other_hole(&note)));
    assert!(!said(onto(sheet(), &note)), "all its sizes fit the lines");
}
