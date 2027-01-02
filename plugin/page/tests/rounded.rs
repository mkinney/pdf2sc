//! A wrong number on a sheet in whole mm is not taken for a rounded one in silence (#641), also on the page, which has no second check.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::bar::{Bar, HOLE, LONG, rounded};
use pdf2sc_page::make::look;
use serde_json::{Value, json};

fn said(bar: &Bar) -> Value {
    look(json!({"file": bar.file()}).to_string().as_bytes())
}

/// What the page says to check at this size.
fn mark(said: &Value, size: usize) -> Option<&str> {
    let all = said["check"].as_array()?;
    all.iter().find(|c| c["size"] == size)?["why"].as_str()
}

/// Once: without 201, or without 120, all others fit one scale, and nobody knows which one is wrong. In both views it is one mistake too.
#[test]
fn one_wrong_whole_number_gives_no_part_without_a_mark() {
    for (twice, per) in [(false, 2.0), (true, 2.0), (true, 1.0)] {
        let mut bar = Bar {
            twice,
            per,
            ..Bar::exact()
        };
        let right = said(&bar);
        assert_eq!(right["state"], "can", "{right}");
        assert_eq!(right["check"], json!([]), "{right}");
        for whole in [199.0, 201.0] {
            bar.says[LONG] = whole;
            let wrong = said(&bar);
            let is_marked = mark(&wrong, LONG).is_some();
            assert!(wrong["state"] != "can" || is_marked, "{whole}: {wrong}");
        }
    }
}

/// The short sizes let the scale move, so 202 for 199.94 fits as well as 200: no part by this rule is without its mark.
#[test]
fn a_part_by_whole_numbers_that_count_as_rounded_says_so() {
    for long in [200.0, 202.0] {
        let its = said(&rounded(long));
        assert_eq!(its["state"], "can", "{its}");
        let all = its["check"].as_array().expect("its marks");
        let says = |c: &Value| {
            c["why"]
                .as_str()
                .is_some_and(|w| w.contains("count as rounded"))
        };
        assert!(all.iter().any(says), "{long}: {its}");
    }
    let its = said(&rounded(202.0));
    let why = mark(&its, LONG).unwrap_or_default();
    assert!(why.contains("count as rounded"), "{its}");
}

/// A hole is as wide as its diameter says, not its radius.
#[test]
fn the_mark_at_a_hole_says_how_wide_it_is_drawn() {
    let mut bar = Bar::exact();
    (bar.drawn[1], bar.drawn[HOLE]) = (24.6, 10.48);
    let its = said(&bar);
    let why = mark(&its, HOLE).unwrap_or_default();
    assert!(why.contains("its line is 10.5 mm long"), "{its}");
}
