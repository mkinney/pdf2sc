//! Lengths, rounds and leaders as a drawing has them, for the tests of the sizes. Original code.

use super::{Sheet, text, with};
use pdf2sc_reader::sizes::{Size, Sizes};

pub fn head(x: f64, y: f64, way: f64) -> String {
    let back = x - 7.0 * way;
    format!("{x} {y} m {back} {} l {back} {} l f\n", y + 1.2, y - 1.2)
}

/// A dimension of `long` points from x on, with its number above the line, and what it measures at both ends.
pub fn length(number: &str, x: f64, y: f64, long: f64) -> String {
    let end = x + long;
    let mut out = format!("{x} {y} m {end} {y} l S\n");
    for at in [x, end] {
        out += &format!("{at} {} m {at} {} l S\n", y - 30.0, y + 4.0);
    }
    out += &(head(x, y, -1.0) + &head(end, y, 1.0));
    // \261 is one letter.
    let letters = number.chars().count() - 3 * number.matches("\\2").count();
    let half = 2.5 * letters as f64;
    out + &text(number, x + long / 2.0 - half, y + 3.0)
}

pub fn round(x: f64, y: f64, r: f64) -> String {
    let k = 0.5523 * r;
    let (w, e, n, s) = (x - r, x + r, y + r, y - r);
    format!(
        "{e} {y} m {e} {} {} {n} {x} {n} c {} {n} {w} {} {w} {y} c {w} {} {} {s} {x} {s} c {} {s} {e} {} {e} {y} c S\n",
        y + k,
        x + k,
        x - k,
        y + k,
        y - k,
        x - k,
        x + k,
        y - k
    )
}

/// A leader from the right side of a round, along its middle line, with a text behind its end.
pub fn leader(said: &str, x: f64, y: f64, r: f64) -> String {
    arm(x, y, r) + &text(said, x + r + 43.0, y - 3.5)
}

/// The same without its text.
pub fn arm(x: f64, y: f64, r: f64) -> String {
    let (tip, end) = (x + r, x + r + 40.0);
    round(x, y, r) + &format!("{tip} {y} m {end} {y} l S\n") + &head(tip, y, -1.0)
}

/// Two lengths that say a scale of 0.5 for each point, and the unit.
pub fn two() -> String {
    length("100", 60.0, 340.0, 200.0)
        + &length("50", 340.0, 340.0, 100.0)
        + &text("ALL DIMENSIONS IN MM", 60.0, 60.0)
}

pub fn sizes_of(sheet: &Sheet) -> Sizes {
    sheet.read().unwrap().sizes().unwrap()
}

pub fn read(more: &str) -> Sizes {
    sizes_of(&with(&(two() + more)))
}

pub fn one<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let mut found = all.sizes.iter().filter(|s| s.text == text);
    let size = found
        .next()
        .unwrap_or_else(|| panic!("no {text}: {all:#?}"));
    assert!(found.next().is_none(), "{text} is there twice");
    size
}

/// These sizes are as they are without what was added to the sheet.
pub fn others_are_sure(all: &Sizes) {
    for text in ["100", "50"] {
        assert!(one(all, text).sure(), "{text}: {:?}", one(all, text).doubts);
    }
}

/// The digits 0 to 5 as strokes, 8 points high.
pub fn strokes(digits: &str, x: f64, y: f64) -> String {
    let forms = [
        "00 40 48 08 00",
        "06 28 20",
        "08 48 44 04 00 40",
        "08 48 24 44 40 00",
        "08 04 44 48 40",
        "48 08 04 44 40 00",
    ];
    let mut out = String::from("0.5 w\n");
    for (i, d) in digits.chars().enumerate() {
        let form = forms[d.to_digit(6).expect("0 to 5") as usize];
        for (k, p) in form.split(' ').enumerate() {
            let at = |n: usize| f64::from(p.as_bytes()[n] - b'0');
            let (u, v) = (x + 6.0 * i as f64 + at(0), y + at(1));
            out += &format!("{u} {v} {} ", if k == 0 { 'm' } else { 'l' });
        }
        out += "S\n";
    }
    out
}
