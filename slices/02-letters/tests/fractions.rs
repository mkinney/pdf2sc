//! A fraction with a level bar, drawn in strokes of one pen as a drawing program does: it is one text with the whole number
//! before it and the words behind it, level and on its side (#491).
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::Page;
use pdf2sc_letters::doubt::{Doubt, named};
use pdf2sc_sheet::Point;
use strokes::{page, read, said};

#[test]
fn a_whole_number_a_fraction_and_a_word_are_one_text() {
    for on_its_side in [false, true] {
        let size = page(
            &[
                ("1", [20.0, 47.0]),
                ("3", [33.0, 40.0]),
                ("4", [33.0, 55.0]),
            ],
            &[[[31.0, 52.5], [41.0, 52.5]]],
            on_its_side,
        );
        assert_eq!(said(&read(&size)), ["1 3/4"], "on its side: {on_its_side}");
        let note = page(
            &[
                ("3", [33.0, 40.0]),
                ("8", [33.0, 55.0]),
                ("DRILL", [48.0, 47.0]),
            ],
            &[[[31.0, 52.5], [41.0, 52.5]]],
            on_its_side,
        );
        assert_eq!(
            said(&read(&note)),
            ["3/8 DRILL"],
            "on its side: {on_its_side}"
        );
    }
}

#[test]
fn a_fraction_that_no_rule_has_gets_a_mark() {
    let odd = page(
        &[("4", [33.0, 40.0]), ("3", [33.0, 55.0])],
        &[[[31.0, 52.5], [41.0, 52.5]]],
        false,
    );
    let found = read(&odd);
    assert_eq!(said(&found), ["4/3"]);
    assert!(named(&found[0].claim).any(|d| d == Doubt::Fraction));
}

#[test]
fn three_digits_beside_each_other_are_no_fraction() {
    for on_its_side in [false, true] {
        let row = page(&[("818", [20.0, 40.0])], &[], on_its_side);
        assert_eq!(said(&read(&row)), ["818"], "on its side: {on_its_side}");
    }
}

/// The strokes between the two numbers. The second one is wider than 2.2 capitals: there the point found no row and was lost.
const BARS: [[f64; 2]; 2] = [[27.5, 48.5], [25.0, 51.0]];

/// 25 above a stroke and 64 below it, with small strokes at one of them.
fn two_sizes(bar: [f64; 2], small: &[[Point; 2]], on_its_side: bool) -> Page {
    let strokes = [&[[[bar[0], 52.5], [bar[1], 52.5]]], small].concat();
    let letters = [
        ("2", [30.0, 40.0]),
        ("5", [40.0, 40.0]),
        ("6", [30.0, 55.0]),
        ("4", [40.0, 55.0]),
    ];
    page(&letters, &strokes, on_its_side)
}

/// A small stroke at one of the two numbers makes them two texts and no fraction: `2.5` and `64` are inches and millimetres
/// (#620). `from`, `to`: the stroke at the 25; at the 64 it stands 15 lower. `texts`: what the two numbers say with it,
/// where a `_` is any sign.
fn are_two_texts([from, to]: [Point; 2], texts: [&str; 2]) {
    let like = |text: &str, wanted: &str| {
        let mut signs = text.chars().zip(wanted.chars());
        text.chars().count() == wanted.chars().count() && signs.all(|(t, w)| w == '_' || t == w)
    };
    for (bar, side) in BARS.iter().flat_map(|b| [(*b, false), (*b, true)]) {
        for (down, wanted) in [(0.0, [texts[0], "64"]), (15.0, ["25", texts[1]])] {
            let small = [[from[0], from[1] + down], [to[0], to[1] + down]];
            let found = read(&two_sizes(bar, &[small], side));
            let said = said(&found);
            let there = |w: &&str| said.iter().any(|t| like(t, w));
            assert!(
                wanted.iter().all(there),
                "{wanted:?}, bar {bar:?}, on its side: {side}: {said:?}"
            );
        }
    }
}

#[test]
fn a_point_before_a_number_at_the_bar_makes_no_fraction() {
    are_two_texts([[26.5, 49.7], [26.5, 50.0]], [".25", ".64"]);
}

#[test]
fn a_point_between_the_digits_at_the_bar_makes_no_fraction() {
    are_two_texts([[38.0, 49.7], [38.0, 50.0]], ["2.5", "6.4"]);
}

#[test]
fn a_point_behind_a_number_at_the_bar_makes_no_fraction() {
    are_two_texts([[49.5, 49.7], [49.5, 50.0]], ["25.", "64."]);
    // A thick one, which is as large as two strokes of an inch sign that hang together.
    are_two_texts([[49.3, 48.8], [50.3, 49.8]], ["25_", "64_"]);
}

#[test]
fn a_comma_or_a_stroke_at_a_number_at_the_bar_makes_no_fraction() {
    are_two_texts([[38.2, 49.5], [37.4, 51.0]], ["2,5", "6,4"]);
    are_two_texts([[38.0, 45.0], [38.0, 45.3]], ["2_5", "6_4"]);
    are_two_texts([[23.5, 45.0], [26.5, 45.0]], ["_25", "_64"]);
}

#[test]
fn without_a_point_they_are_a_fraction_with_its_inch_sign_too() {
    for bar in BARS {
        let size = two_sizes(bar, &[], false);
        assert_eq!(said(&read(&size)), ["25/64"], "bar {bar:?}");
    }
    let strokes = [[[49.5, 39.0], [49.5, 42.5]], [[51.5, 39.0], [51.5, 42.5]]];
    let inch = two_sizes(BARS[0], &strokes, false);
    assert_eq!(said(&read(&inch)), ["25/64\""]);
}
