//! Dashed lines and centre lines on pictures are one line each, and what only looks like a row of dashes stays as it is (#565). Each
//! sheet is one of faulty.rs with a few lines more in its free lower part. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/worn.rs"]
mod worn;

use faulty::{made, print};
use pdf2sc_reader::scan::Shot;
use worn::{painted, worn};

/// Below this nothing else stands on the sheet, in points from its lower edge.
const FREE: f64 = 170.0;
const LOOKS: [&str; 3] = ["clean", "noise", "thin"];

/// A line that was found: its ends from left to right in points of the sheet, and its dashes.
type Line = ([[f64; 2]; 2], String);

/// The lines in the free part of the sheet when this stands there.
fn lines(content: &str, look: &str) -> Vec<Line> {
    let mut sheet = made("plain").sheet();
    sheet.content += content;
    let clean = painted(sheet.bytes(), 150.0);
    let picture = worn(&clean, look, 150.0, 7);
    let page = Shot::open(&picture.png()).and_then(|s| s.read()).unwrap();
    let times = 72.0 / 150.0 * picture.w as f64 / page.width;
    let high = page.height * times;
    let all = page.lines.iter().map(|(ends, pen)| {
        let mut ends = ends.map(|[x, y]| [x * times, high - y * times]);
        ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let dash = pen.as_ref().map_or("none", |p| p.dash);
        (ends, dash.to_string())
    });
    all.filter(|(ends, _)| ends.iter().all(|p| p[1] < FREE && p[1] > 5.0))
        .collect()
}

/// Strokes along one line from `at`: how long each is, and how wide the gap behind it.
fn strokes(at: [f64; 2], way: [f64; 2], all: &[[f64; 2]]) -> String {
    let mut from = 0.0;
    let mut out = String::new();
    for [long, gap] in all {
        let [a, b] = [from, from + long].map(|s| [at[0] + s * way[0], at[1] + s * way[1]]);
        out += &format!("{} {} m {} {} l S\n", a[0], a[1], b[0], b[1]);
        from += long + gap;
    }
    out
}

fn is_near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1.5
}

/// In each look the content is one line between these places, with such dashes.
fn is_one(content: &str, ends: [[f64; 2]; 2], dash: &str) {
    for look in LOOKS {
        let got = lines(content, look);
        let [(found, how)] = &got[..] else {
            panic!("{look}: {got:?}");
        };
        let right = is_near(found[0], ends[0]) && is_near(found[1], ends[1]);
        assert!(right && how == dash, "{look}: {got:?}");
    }
}

/// In each look it is so many lines, and none of them has dashes.
fn is_plain(content: &str, count: usize) {
    for look in LOOKS {
        let got = lines(content, look);
        let plain = got.iter().all(|l| l.1 == "none");
        assert!(plain && got.len() == count, "{look}: {got:?}");
    }
}

#[test]
fn a_dashed_line_is_one_line() {
    // Gaps as wide as the dashes are more than a capital wide.
    let all = strokes([60.0, 90.0], [1.0, 0.0], &[[8.0, 8.0]; 9]);
    is_one(&all, [[60.0, 90.0], [196.0, 90.0]], "dash");
}

#[test]
fn a_tilted_dashed_line_is_one_line() {
    let way = [0.9, 0.19_f64.sqrt()];
    let all = strokes([60.0, 60.0], way, &[[7.0, 4.0]; 12]);
    let end = [60.0 + 128.0 * way[0], 60.0 + 128.0 * way[1]];
    is_one(&all, [[60.0, 60.0], end], "dash");
}

/// Its last dash is cut short, so short that it looks like a dot.
#[test]
fn a_dashed_line_goes_to_the_end_of_its_cut_dash() {
    let mut all = vec![[9.0, 5.0]; 6];
    all.push([1.2, 0.0]);
    let all = strokes([60.0, 90.0], [1.0, 0.0], &all);
    is_one(&all, [[60.0, 90.0], [145.2, 90.0]], "dash");
}

#[test]
fn a_centre_line_with_dots_is_one_line() {
    let all = [[20.0, 4.0], [1.0, 4.0]].repeat(5);
    let all = strokes([60.0, 90.0], [1.0, 0.0], &all[..9]);
    is_one(&all, [[60.0, 90.0], [196.0, 90.0]], "chain");
}

/// Two dots in each gap.
#[test]
fn a_phantom_line_is_one_line() {
    let all = [[24.0, 4.0], [1.0, 4.0], [1.0, 4.0]].repeat(4);
    let all = strokes([60.0, 90.0], [1.0, 0.0], &all[..10]);
    is_one(&all, [[60.0, 90.0], [198.0, 90.0]], "chain");
}

/// Two plates with a wall between them: the lines of one go on in the other.
#[test]
fn hatching_has_no_dashes() {
    let mut all = String::from("60 60 90 48 re S 60 84 m 150 84 l S\n");
    for (low, k) in [60.0, 84.0]
        .iter()
        .flat_map(|y| (0..8).map(move |k| (*y, k)))
    {
        let x = 63.0 + 8.0 * f64::from(k);
        all += &format!("{x} {low} m {} {} l S\n", x + 24.0, low + 24.0);
    }
    for look in LOOKS {
        let got = lines(&all, look);
        let dashed: Vec<_> = got.iter().filter(|l| l.1 != "none").collect();
        assert!(dashed.is_empty() && got.len() >= 15, "{look}: {got:?}");
    }
}

#[test]
fn two_outlines_end_to_end_stay_two() {
    let two = strokes([60.0, 90.0], [1.0, 0.0], &[[30.0, 6.0], [30.0, 0.0]]);
    is_plain(&format!("1.4 w\n{two}0.6 w\n"), 2);
}

/// A hole as wide as the line itself, and some of them in a row.
#[test]
fn a_plain_line_with_small_holes_has_no_dashes() {
    for holes in [&[75.0][..], &[30.0, 60.0, 90.0]] {
        let mut all = String::from("60 90 m 180 90 l S q 1 g\n");
        for x in holes {
            all += &format!("{} 88 1 4 re f\n", 60.0 + x);
        }
        all += "Q\n";
        for look in LOOKS {
            let got = lines(&all, look);
            assert!(!got.is_empty(), "{look}");
            assert!(got.iter().all(|l| l.1 == "none"), "{look}: {got:?}");
        }
    }
}

/// An empty field of a list: dashes of a text, no line.
#[test]
fn a_row_of_letters_is_no_dashed_line() {
    for text in ["- - -", "- - - - - -", "FINISH - - -"] {
        for look in LOOKS {
            let got = lines(&print(text, 60.0, 90.0, 10.0), look);
            assert!(got.iter().all(|l| l.1 == "none"), "{text} {look}: {got:?}");
        }
    }
}

/// The dots that lead from a word to its page.
#[test]
fn the_dots_of_a_leader_are_no_line() {
    for dots in [" . . . . . . . . ", "............"] {
        let text = format!("BOLT{dots}12");
        for look in LOOKS {
            let got = lines(&print(&text, 60.0, 90.0, 10.0), look);
            assert!(got.is_empty(), "{dots} {look}: {got:?}");
        }
    }
}
