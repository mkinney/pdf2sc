//! Windows of the part that stand in a row look like letters of single strokes: a keyhole is a 9 and a cross is a #. Their edges stay on the
//! page, for only a number that the sheet uses, or a text for sure, goes off it (#492, the review). Original code.

mod common;

use common::signs::{At, digits, line};
use common::with;
use pdf2sc_reader::Page;
use std::f64::consts::PI;

fn path(points: &[At]) -> String {
    let places = points.iter().enumerate().map(|(k, [x, y])| {
        let way = if k == 0 { 'm' } else { 'l' };
        format!("{x:.3} {y:.3} {way} ")
    });
    places.collect::<String>() + "S\n"
}

/// A part of a round, between two angles in parts of a half turn.
fn bow([x, y]: At, r: f64, from: f64, to: f64) -> Vec<At> {
    let on = |n: u32| (from + (to - from) * f64::from(n) / 16.0) * PI;
    (0..=16)
        .map(|n| [x + r * on(n).cos(), y + r * on(n).sin()])
        .collect()
}

/// Each window is so high and has its middle here.
type Window = fn(At, f64) -> String;

/// A round over a slot that is half as wide.
fn keyhole([x, y]: At, high: f64) -> String {
    let (r, half) = (high / 4.0, high / 8.0);
    let low = y - high / 2.0;
    let round = bow([x, y + high / 2.0 - r], r, -1.0 / 3.0, 4.0 / 3.0);
    let (right, left) = (round[0], round[16]);
    path(&round) + &path(&[left, [x - half, low], [x + half, low], right])
}

fn slot([x, y]: At, high: f64) -> String {
    let r = high / 4.0;
    let (top, low) = (y + high / 2.0 - r, y - high / 2.0 + r);
    path(&bow([x, top], r, 0.0, 1.0))
        + &path(&bow([x, low], r, 1.0, 2.0))
        + &path(&[[x - r, low], [x - r, top]])
        + &path(&[[x + r, low], [x + r, top]])
}

/// Two rounds with a narrow way between them.
fn dogbone([x, y]: At, high: f64) -> String {
    let r = high / 5.0;
    let top = bow([x, y + high / 2.0 - r], r, -1.0 / 3.0, 4.0 / 3.0);
    let low = bow([x, y - high / 2.0 + r], r, 2.0 / 3.0, 7.0 / 3.0);
    path(&top) + &path(&low) + &path(&[top[0], low[16]]) + &path(&[top[16], low[0]])
}

fn outline([x, y]: At, high: f64, corners: &[At]) -> String {
    let on = |[u, v]: &At| [x + u * high, y + v * high];
    path(
        &corners
            .iter()
            .chain(&corners[..1])
            .map(on)
            .collect::<Vec<_>>(),
    )
}

fn cross(at: At, high: f64) -> String {
    let (a, b, c) = (0.1, 0.35, 0.5);
    let corners = [
        [-a, -c],
        [a, -c],
        [a, -a],
        [b, -a],
        [b, a],
        [a, a],
        [a, c],
        [-a, c],
        [-a, a],
        [-b, a],
        [-b, -a],
        [-a, -a],
    ];
    outline(at, high, &corners)
}

fn tee(at: At, high: f64) -> String {
    let (a, b, c, d) = (0.1, 0.35, 0.5, 0.25);
    let corners = [
        [-a, -c],
        [a, -c],
        [a, d],
        [b, d],
        [b, c],
        [-b, c],
        [-b, d],
        [-a, d],
    ];
    outline(at, high, &corners)
}

fn read(content: &str) -> Page {
    with(content).read().expect("a page")
}

fn words() -> String {
    line([100.0, 100.0], 120.0, 0.0) + &digits("245", [150.0, 103.0], 0.0)
}

#[test]
fn windows_in_a_row_stay_on_the_page() {
    let rows: [(&str, &[Window]); 7] = [
        ("a keyhole", &[keyhole]),
        ("two keyholes", &[keyhole, keyhole]),
        ("a slot beside a keyhole", &[slot, keyhole]),
        ("three dogbones", &[dogbone, dogbone, dogbone]),
        ("three crosses", &[cross, cross, cross]),
        ("slots with a cross", &[slot, cross, slot]),
        ("slots with a T", &[slot, tee, slot]),
    ];
    // By the pen of the digits, as high as they are, and larger.
    for (name, row) in rows {
        for (high, pen) in [(8.0, 0.5), (14.0, 1.0), (28.0, 1.0)] {
            // Centre lines by the same pen too.
            for is_marked in [false, true] {
                let place = |n: usize| [280.0 + 1.2 * high * n as f64, 250.0];
                let all = row.iter().enumerate();
                let mut part: String = all.map(|(n, window)| window(place(n), high)).collect();
                part.insert_str(0, &format!("{pen} w\n"));
                for n in (0..row.len()).filter(|_| is_marked) {
                    let ([x, y], far) = (place(n), 0.6 * high);
                    part += &path(&[[x, y - far], [x, y + far]]);
                }
                let (with, without) = (read(&(words() + &part)), read(&part));
                let what = format!("{name}, {high}, {is_marked}: {:?}", with.texts);
                assert!(with.texts.iter().any(|t| t.text == "245"), "{what}");
                assert_eq!(with.lines.len(), without.lines.len() + 1, "{what}");
                assert_eq!(with.arcs.len(), without.arcs.len(), "{what}");
            }
        }
    }
}

/// An 8 and a 0 have no open end either. As a size that is as long as its line a number of them is one, and its ink goes off the page.
#[test]
fn a_size_of_closed_digits_is_a_number() {
    let mut sheet = String::new();
    for (k, words) in ["80", "124", "88", "100", "176"].iter().enumerate() {
        let y = 60.0 + 60.0 * k as f64;
        let long: f64 = words.parse().expect("a number");
        sheet += &line([60.0, y], long, 0.0);
        sheet += &digits(words, [50.0 + long / 2.0, y + 3.0], 0.0);
        for x in [60.0, 60.0 + long] {
            sheet += &path(&[[x, y - 3.0], [x, y + 30.0]]);
        }
    }
    let page = read(&sheet);
    let sizes = page.sizes().expect("sizes").sizes;
    for value in [80.0, 88.0, 100.0, 124.0, 176.0] {
        let is = |s: &&pdf2sc_reader::sizes::Size| s.value == Some(value);
        let size = sizes.iter().find(is).unwrap_or_else(|| panic!("{value}"));
        assert_eq!(size.fits, Some(true), "{value}");
    }
    // The line of the page, and of each size three.
    assert_eq!(page.lines.len(), 1 + 3 * 5);
}

/// Such a number without a line can be both. Its edges stay, and it is not dropped either: the person is asked.
#[test]
fn a_number_of_closed_digits_without_a_use_is_still_told() {
    let with = read(&(words() + &digits("88", [300.0, 250.0], 0.0)));
    // The line of the page, that of the size, and at least one for each round.
    assert!(with.lines.len() + with.arcs.len() >= 2 + 4);
    let sizes = with.sizes().expect("sizes");
    let left = sizes.left.iter().map(|l| &l.text);
    let mut all = sizes.sizes.iter().map(|s| &s.text).chain(left);
    assert!(all.any(|t| t == "88"), "{:?}", with.texts);
}
