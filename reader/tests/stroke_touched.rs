//! A digit of single strokes that touches a line of the drawing is not read. Then the row that was read has a doubt there, for 25 THICK without
//! its 2 is 5 THICK (#492, the review). Original code.

mod common;

use common::signs::{At, digits, line, signs};
use common::with;
use pdf2sc_reader::sizes::Topic;
use pdf2sc_reader::{Page, Text};

/// How far apart the digits stand, and how high they are, in points.
const NEXT: f64 = 7.0;
const HIGH: f64 = 8.0;

/// A line of the drawing that begins at a digit, from the middle of its foot. `way`: to which side it goes.
type Touches = fn(At, f64) -> String;

const LINES: [(&str, Touches); 4] = [
    ("level", |[x, y], way| {
        format!("0.3 w {x} {y} m {} {y} l S\n", x + 60.0 * way)
    }),
    ("upright", |[x, y], _| {
        format!("0.3 w {x} {} m {x} {} l S\n", y - 30.0, y + 40.0)
    }),
    ("slanted, from below", |[x, y], way| {
        format!("0.3 w {x} {y} m {} {} l S\n", x + 40.0 * way, y - 50.0)
    }),
    ("slanted, from above", |[x, y], way| {
        let top = y + HIGH;
        format!("0.3 w {x} {top} m {} {} l S\n", x + 40.0 * way, top + 50.0)
    }),
];

/// A sheet whose dimension line says the height and the pen of its letters, and this row, turned as a program does it.
fn sheet(row: &str, turn: f64) -> Page {
    let (sin, cos) = f64::to_radians(turn).sin_cos();
    let content = line([40.0, 340.0], 120.0, 0.0)
        + &digits("276", [90.0, 343.0], 0.0)
        + &format!(
            "q {cos:.3} {sin:.3} {:.3} {cos:.3} 220 120 cm\n{row}Q\n",
            -sin
        );
    with(&content).read().expect("a page")
}

fn has_doubt(t: &Text) -> bool {
    t.unclear.iter().any(|d| d.sign == '.')
}

/// The first, the middle and the last digit, and there a 1 that is one upright stroke.
#[test]
fn a_digit_that_touches_a_line_gives_its_row_a_doubt() {
    let rows = [
        ("24567", 0),
        ("24567", 2),
        ("24567", 4),
        ("I4567", 0),
        ("24I67", 2),
        ("2456I", 4),
    ];
    for (name, touching) in LINES {
        for (words, touched) in rows {
            for turn in [0.0, 90.0] {
                // Each of these digits has a stroke at the middle of its foot, or near it.
                let at = [NEXT * touched as f64 + 2.0, 0.0];
                let way = if touched == 0 { -1.0 } else { 1.0 };
                let page = sheet(&(digits(words, [0.0, 0.0], 0.0) + &touching(at, way)), turn);
                let rest: Vec<&Text> = page.texts.iter().filter(|t| t.text != "276").collect();
                let what = format!("{words}, {touched}, {name}, {turn}: {rest:?}");
                assert!(!rest.is_empty(), "{what}");
                assert!(rest.iter().any(|t| has_doubt(t)), "{what}");
                let said: String = rest.iter().map(|t| &t.text[..]).collect();
                assert!(said.replace(' ', "").len() < words.len(), "{what}");
            }
        }
    }
}

/// The same row without the line, and with lines that are as near and no digit: nothing is lost there.
#[test]
fn a_row_that_is_whole_has_no_doubt() {
    let edge = |x: f64, low: f64, high: f64| format!("0.3 w {x} {low} m {x} {high} l S\n");
    for (name, more) in [
        ("nothing", String::new()),
        ("edges", edge(-3.0, -20.0, 30.0) + &edge(36.0, -3.0, 60.0)),
        (
            "a step",
            edge(-3.0, -20.0, 4.0) + "0.3 w -3 4 m -40 4 l S\n",
        ),
        (
            "a tick",
            "0.3 w 36 -4 m 42 2 l S 20 -1 m 80 -1 l S\n".into(),
        ),
    ] {
        let page = sheet(&(digits("24567", [0.0, 0.0], 0.0) + &more), 0.0);
        let row = page.texts.iter().find(|t| t.text == "24567");
        let row = row.unwrap_or_else(|| panic!("{name}: {:?}", page.texts));
        assert!(!has_doubt(row), "{name}: {row:?}");
    }
}

/// A note stands at no line that could contradict it, and it is no size that could ask by itself. So the report names it.
#[test]
fn a_note_that_lost_a_digit_is_named() {
    let named = |more: &str| {
        let note = signs("25 WE", [0.0, 0.0], 0.0, |_| String::new());
        let page = sheet(&(note + more), 0.0);
        let sizes = page.sizes().expect("sizes");
        let all = page.asides(&sizes).into_iter();
        let unread: Vec<String> = all
            .filter(|a| a.topic == Topic::Unread)
            .map(|a| a.text)
            .collect();
        unread.concat()
    };
    assert_eq!(named(""), "");
    let lost = named("0.3 w 0 0 m -60 0 l S\n");
    assert!(lost.contains("beside \"5 WE\""), "{lost}");
}
