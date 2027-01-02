//! When the name of a part begins with "CHECK: " (#188), on a sheet that says all by itself: tests/unit/forms-fractions.pdf with one
//! thing more or another way to say one. With SolidCraft itself: ci/asked.py. Provenance: original code.

use crate::answers_tests::said;
use crate::open;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from};
use crate::unit_tests::sheet;

/// Whether the name says it, and the rows of the report.
fn opened(bytes: Vec<u8>) -> (bool, Vec<String>) {
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let out = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let (design, _, rows) = said(&out.design, &out.report);
    assert!(rows.iter().all(|r| !r.starts_with("No part")), "{rows:#?}");
    let name = design["name"].as_str().unwrap_or_default();
    assert!(name.is_empty() || name == "CHECK: x", "{name}");
    (!name.is_empty(), rows)
}

fn with(more: &str) -> (bool, Vec<String>) {
    opened(onto(sheet("forms-fractions"), more))
}

/// The sheet has no doubt of its own, and a harmless note makes none.
#[test]
fn a_harmless_note_does_not_stand_in_the_name() {
    let (is_marked, rows) = with("");
    assert!(!is_marked && rows.is_empty(), "{rows:#?}");
    for note in ["PAINT GRAY", "BREAK SHARP EDGES 0.5 MAX"] {
        let (is_marked, rows) = with(&text(note, 0));
        assert!(!is_marked, "{note}: {rows:#?}");
        let row = format!("Not in the part: the text \"{note}\"");
        assert_eq!(rows.last(), Some(&row));
    }
}

/// A sheet that needs no guess, and a note asks for something that no view shows: the part lacks it, and its name says so.
#[test]
fn a_note_about_a_shape_that_the_part_lacks_stands_in_the_name() {
    for note in ["KEYWAY 5 WIDE", "4 HOLES EQUALLY SPACED", "GROOVE 2 X 1"] {
        let notes = text("PAINT GRAY", 0) + &text(note, 2);
        let (is_marked, rows) = with(&notes);
        assert!(is_marked, "{note}: {rows:#?}");
        let row = format!("Not in the part: \"{note}\" and 1 other text");
        assert_eq!(rows.last(), Some(&row));
    }
    // This one is a size to the reader, and the builder leaves it out.
    let (is_marked, rows) = with(&text("2 X 45\u{b0}", 0));
    assert!(is_marked, "{rows:#?}");
    assert!(
        rows.iter()
            .any(|r| r == "Compare the note \"2 X 45\u{b0}\": it is not used"),
        "{rows:#?}"
    );
}

/// The builder leaves these out as well. An inch sign does not end the text of a note, and a long one is looked at to its end.
#[test]
fn a_note_that_is_left_out_is_looked_at_whole() {
    let long = "2 X 0.5 ON THE OUTER SIDE OF BOTH LONG ENDS AS AGREED WITH THE SHOP, CHAMFERED";
    for note in ["1/8\" X 45\u{b0} CHAMFER", long] {
        let (is_marked, rows) = with(&text(note, 0));
        let start: String = format!("he note \"{note}").chars().take(39).collect();
        assert!(rows.iter().any(|r| r.contains(&start)), "{rows:#?}");
        assert!(is_marked, "{note}: {rows:#?}");
    }
}

pub fn circle(middle: [f64; 2], r: f64) -> String {
    let at = |[x, y]: [f64; 2]| format!("{:.3} {:.3}", middle[0] + x, middle[1] + y);
    let k = 0.5523;
    let ends = [[r, 0.0], [0.0, r], [-r, 0.0], [0.0, -r], [r, 0.0]];
    let curves = ends.windows(2).map(|w| {
        let ([a, b], [c, d]) = (w[0], w[1]);
        let out = [[a + k * c, b + k * d], [c + k * a, d + k * b], w[1]].map(at);
        format!("{} c", out.join(" "))
    });
    let curves: Vec<String> = curves.collect();
    format!("\n0.5 w {} m {} S", at(ends[0]), curves.join(" "))
}

/// The symbol in place of the words: two circles there, and a cone at their right. Third angle: its narrow end is near them.
fn symbol(middle: [f64; 2], third: bool) -> String {
    let at = |[x, y]: [f64; 2]| format!("{:.3} {:.3}", middle[0] + x, middle[1] + y);
    let [narrow, wide] = if third { [12.0, 27.0] } else { [27.0, 12.0] };
    let [a, b, c, d] = [[narrow, -3.0], [wide, -6.0], [wide, 6.0], [narrow, 3.0]].map(at);
    let cone = format!("\n0.5 w {a} m {b} l {c} l {d} l h S");
    [circle(middle, 3.0), circle(middle, 6.0), cone].concat()
}

/// The sheet with the symbol, and no words for it.
pub fn by_symbol() -> Vec<u8> {
    by_symbols(&[([710.0, 32.5], true)], "")
}

/// The same with each of these symbols: where its circles are, and whether it is the one for the third angle.
/// `more`: what else is drawn.
pub fn by_symbols(all: &[([f64; 2], bool)], more: &str) -> Vec<u8> {
    let mut bytes = sheet("forms-fractions");
    let words = b"(THIRD ANGLE)";
    let at = bytes.windows(words.len()).position(|w| w == words);
    let at = at.expect("the words");
    bytes[at + 1..at + words.len() - 1].fill(b' ');
    let all: Vec<String> = all.iter().map(|(at, third)| symbol(*at, *third)).collect();
    onto(bytes, &(all.concat() + more))
}

/// If the symbol is read wrong, the part is mirrored: a row says so, and the name too.
#[test]
fn a_projection_from_the_symbol_stands_in_the_name() {
    let (is_marked, rows) = opened(by_symbol());
    let row = "Assumed: third-angle projection, from the symbol on the sheet";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    assert!(is_marked, "{rows:#?}");
}
