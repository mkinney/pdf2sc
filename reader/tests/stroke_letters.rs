//! Letters that are drawn with single strokes are read (#492), each size with a mark, and no short line of the part is taken for one.
//! One sheet is CADCraft's own (tests/cadcraft). Original code.

mod common;

use common::signs::{digits, line};
use common::{text, with};
use pdf2sc_reader::sizes::Doubt;
use pdf2sc_reader::{Drawing, Page};
use std::fmt::Write;

fn kept(name: &str) -> Page {
    let here = env!("CARGO_MANIFEST_DIR");
    let bytes = std::fs::read(format!("{here}/../tests/{name}.pdf")).expect("the sheet");
    Drawing::open(bytes)
        .expect("a PDF")
        .read(0)
        .expect("a page")
}

fn page(content: &str) -> Page {
    with(content).read().expect("a page")
}

fn said(page: &Page) -> Vec<&str> {
    let mut all: Vec<&str> = page.texts.iter().map(|t| t.text.as_str()).collect();
    all.sort_unstable();
    all
}

#[test]
fn the_strokes_of_cadcraft_give_the_lengths_each_with_a_mark() {
    let page = kept("cadcraft/plain-stroke");
    let all = page.sizes().expect("sizes").sizes;
    let mut values: Vec<f64> = all.iter().filter_map(|s| s.value).collect();
    values.sort_by(f64::total_cmp);
    for right in [10.0, 15.0, 18.0, 40.0, 60.0] {
        assert!(values.contains(&right), "{values:?}");
    }
    for s in &all {
        assert!(s.doubts.contains(&Doubt::DrawnLetters), "{}", s.text);
    }
}

#[test]
fn level_upright_and_slanted_rows_are_read_where_they_stand() {
    let sheet = [
        line([100.0, 100.0], 120.0, 0.0),
        digits("245", [150.0, 103.0], 0.0),
        line([60.0, 100.0], 120.0, 90.0),
        digits("276", [57.0, 150.0], 90.0),
        line([300.0, 100.0], 120.0, 30.0),
        digits("547", [342.0, 130.0], 30.0),
    ];
    let page = page(&sheet.concat());
    // 276 on its head is a clean 9L2.
    assert_eq!(said(&page), ["245", "276", "547"]);
    for (words, turn) in [("245", 0.0_f64), ("276", 90.0), ("547", 30.0)] {
        let t = page.texts.iter().find(|t| t.text == words).expect(words);
        let (sin, cos) = turn.to_radians().sin_cos();
        let off = (t.along[0] - cos).hypot(t.along[1] + sin);
        assert!(off < 0.01, "{words}: {:?}", t.along);
    }
    // The three lines and that of the page itself stay, and no stroke of a digit does.
    assert_eq!(page.lines.len(), 1 + 3);
}

/// What a part has that is as small as a letter: a centre mark, a dashed line, a hatching, the sign of a surface, a small hole.
#[test]
fn short_lines_of_the_part_stay() {
    let mut part = String::from("0.5 w\n");
    for x in [300, 340, 380] {
        writeln!(
            part,
            "{} 200 m {} 200 l S {x} 196 m {x} 204 l S",
            x - 4,
            x + 4
        )
        .expect("written");
    }
    for k in 0..8 {
        let x = 300 + 9 * k;
        writeln!(part, "{x} 240 m {} 240 l S", x + 6).expect("written");
        // Hatching between two lines.
        writeln!(part, "{x} 260 m {} 268 l S", x + 8).expect("written");
    }
    part += "290 260 m 390 260 l S 290 268 m 390 268 l S\n";
    part += "300 300 m 304 293 l 312 307 l S\n";
    part += "350 300 8 8 re S\n";
    let words = line([100.0, 100.0], 120.0, 0.0) + &digits("245", [150.0, 103.0], 0.0);
    let (with, without) = (page(&(words.clone() + &part)), page(&part));
    assert_eq!(said(&with), ["245"]);
    assert!(without.drawn_letters.is_none());
    assert_eq!(with.lines.len(), without.lines.len() + 1);
    assert_eq!(with.arcs.len(), without.arcs.len());
}

/// A dash that goes on behind a number is a dashed line, and no minus of it.
#[test]
fn a_dashed_line_beside_a_number_is_none_of_it() {
    let mut sheet = line([100.0, 100.0], 120.0, 0.0) + &digits("245", [150.0, 103.0], 0.0);
    for k in 0..5 {
        let x = 174 + 9 * k;
        writeln!(sheet, "{x} 107 m {} 107 l S", x + 6).expect("written");
    }
    let page = page(&sheet);
    assert_eq!(said(&page), ["245"]);
    assert_eq!(page.lines.len(), 1 + 1 + 5);
}

/// The sizes of this sheet are text, and a note of it is strokes: nothing on it changes.
#[test]
fn strokes_beside_sizes_that_are_text_stay_as_they_are() {
    let page = kept("unit/forms-note-as-lines");
    assert!(page.drawn_letters.is_none());
    for s in &page.sizes().expect("sizes").sizes {
        assert!(!s.doubts.contains(&Doubt::DrawnLetters), "{}", s.text);
    }
}

/// Numbers that stand above their lines, which a look for lines that end at a number does not find (#540, the review).
#[test]
fn numbers_above_unbroken_lines_are_sizes_as_text_too() {
    let mut sheet = digits("2456724567", [300.0, 400.0], 0.0);
    for (n, words) in ["120", "100"].iter().enumerate() {
        let y = 100.0 + 80.0 * n as f64;
        sheet += &line([100.0, y], 120.0, 0.0);
        sheet += &format!(
            "100 {} m 100 {} l S 220 {} m 220 {} l S\n",
            y - 3.0,
            y + 40.0,
            y - 3.0,
            y + 40.0
        );
        sheet += &text(words, 150.0, y + 3.0);
    }
    let page = page(&sheet);
    assert!(page.drawn_letters.is_none(), "{:?}", said(&page));
}
