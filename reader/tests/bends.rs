//! A number at the end of a bent line (#419): how far away it may stand, and what happens between two lines. Every drawing is made up.
//! Provenance: original code.

mod common;

use common::page::{blank, dim, head, line, one, scaled, text};
use pdf2sc_reader::shapes::Point;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes};
use pdf2sc_reader::{Drawing, Page};

/// How high the letters are, and the digits.
const EM: f64 = 10.0;
const DIGIT: f64 = 0.72 * EM;

/// A narrow place from x to x + long with its arrows from outside. The line goes on over one of them, to the left or to the right,
/// and then through these points.
fn narrow(page: &mut Page, [x, y]: Point, long: f64, to_left: bool, bends: &[Point]) {
    for at in [x, x + long] {
        line(page, [at, y - 4.0], [at, y + 30.0]);
    }
    line(page, [x - 15.0, y], [x, y]);
    line(page, [x + long, y], [x + long + 15.0, y]);
    head(page, [x, y], [1.0, 0.0]);
    head(page, [x + long, y], [-1.0, 0.0]);
    let mut last = [if to_left { x - 15.0 } else { x + long + 15.0 }, y];
    for at in bends {
        line(page, last, *at);
        last = *at;
    }
}

/// A number with its left side at x and the middle of its digits at y.
fn number(page: &mut Page, words: &str, [x, y]: Point) {
    text(page, words, [x, y + DIGIT / 2.0], EM);
}

fn is_at(size: &Size, x: f64, long: f64) -> bool {
    let mut ends: Vec<f64> = size.points.iter().map(|p| p[0]).collect();
    ends.sort_by(f64::total_cmp);
    ends.len() == 2 && (ends[0] - x).abs() < 0.1 && (ends[1] - x - long).abs() < 0.1
}

/// Two narrow places of 16 points, whose lines end at y = 170, one at x = `ends[0]` from the left and the other from the right.
fn two(mut page: Page, ends: [f64; 2]) -> Page {
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[[ends[0], 170.0]]);
    narrow(&mut page, [300.0, 200.0], 16.0, true, &[[ends[1], 170.0]]);
    page
}

#[test]
fn a_number_belongs_to_its_bent_line_up_to_one_and_a_half_digits_away() {
    for gap in [0.3, 0.6, 0.9, 1.2, 1.5] {
        let ways: [&[Point]; 3] = [
            &[[140.0, 175.0]],
            &[[136.0, 175.0], [146.0, 175.0]],
            &[[136.0, 185.0], [140.0, 175.0], [150.0, 175.0]],
        ];
        for bends in ways {
            let mut page = scaled();
            narrow(&mut page, [100.0, 200.0], 16.0, false, bends);
            let end = bends[bends.len() - 1];
            number(&mut page, "8", [end[0] + gap * DIGIT, end[1]]);
            let sizes = page.sizes().unwrap();
            let size = one(&sizes, "8");
            assert!(is_at(size, 100.0, 16.0), "{gap} {bends:?}: {size:?}");
            assert!(size.sure(), "{gap} {bends:?}: {:?}", size.doubts);
        }
    }
}

#[test]
fn it_also_stands_over_the_end_of_its_line() {
    for gap in [0.3, 0.9, 1.5] {
        let mut page = scaled();
        narrow(&mut page, [100.0, 200.0], 16.0, false, &[[145.0, 175.0]]);
        let middle = 175.0 - gap * DIGIT - DIGIT / 2.0;
        number(&mut page, "8", [145.0 - 0.28 * EM, middle]);
        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "8");
        assert!(is_at(size, 100.0, 16.0) && size.sure(), "{gap}: {size:?}");
    }
}

#[test]
fn farther_away_it_belongs_to_nothing_and_says_so() {
    let mut page = scaled();
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[[140.0, 175.0]]);
    number(&mut page, "8", [140.0 + 2.5 * DIGIT, 175.0]);
    let sizes = page.sizes().unwrap();
    let size = one(&sizes, "8");
    assert!(size.doubts.contains(&Doubt::NotJoined), "{size:?}");
    assert_eq!(sizes.bare.len(), 1, "{:?}", sizes.bare);
}

/// No scale is known on these sheets, so the length says nothing.
#[test]
fn between_two_lines_that_are_as_near_it_is_a_question() {
    for gap in [0.6, 1.2, 1.5] {
        let far = gap * DIGIT;
        let mut page = two(blank(), [200.0 - far, 205.6 + far]);
        number(&mut page, "8", [200.0, 170.0]);
        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "8");
        assert!(
            size.doubts.iter().any(|d| matches!(d, Doubt::AsNear(_))),
            "{gap}: {size:?}"
        );
        assert_eq!(sizes.bare.len(), 1, "{gap}: {:?}", sizes.bare);
    }
}

/// The line of the other place ends behind the number without a bend, just as far away.
#[test]
fn a_neighbour_that_is_a_straight_line_can_be_as_near() {
    for gap in [0.3, 0.6, 0.9, 1.2, 1.5] {
        let far = gap * DIGIT;
        let mut page = blank();
        narrow(
            &mut page,
            [100.0, 200.0],
            16.0,
            false,
            &[[200.0 - far, 170.0]],
        );
        narrow(&mut page, [220.6 + far, 170.0], 16.0, true, &[]);
        number(&mut page, "8", [200.0, 170.0]);
        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "8");
        assert!(
            size.doubts.iter().any(|d| matches!(d, Doubt::AsNear(_))),
            "{gap}: {size:?}"
        );
    }
}

#[test]
fn it_belongs_to_the_line_that_is_clearly_nearer() {
    for (ends, x) in [([198.0, 217.0], 100.0), ([188.6, 207.6], 300.0)] {
        let mut page = two(blank(), ends);
        number(&mut page, "8", [200.0, 170.0]);
        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "8");
        assert!(is_at(size, x, 16.0), "{ends:?}: {size:?}");
        assert!(
            !size.doubts.iter().any(|d| matches!(d, Doubt::AsNear(_))),
            "{ends:?}: {size:?}"
        );
    }
}

/// It fits only the line that is farther away: that line gets it, with a mark.
#[test]
fn the_length_never_decides_against_a_nearer_line_in_silence() {
    let mut page = scaled();
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[[196.0, 170.0]]);
    narrow(&mut page, [300.0, 200.0], 24.0, true, &[[214.0, 170.0]]);
    number(&mut page, "12", [200.0, 170.0]);
    let sizes = page.sizes().unwrap();
    let size = one(&sizes, "12");
    assert!(!size.sure() && !size.doubts.is_empty(), "{size:?}");
}

/// Two numbers one below the other, each at the end of a line of its own.
#[test]
fn two_rows_with_a_line_each_do_not_change_places() {
    let mut page = scaled();
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[[194.0, 155.0]]);
    narrow(&mut page, [300.0, 200.0], 24.0, true, &[[217.0, 170.0]]);
    number(&mut page, "8", [200.0, 155.0]);
    number(&mut page, "12", [200.0, 170.0]);
    let sizes = page.sizes().unwrap();
    assert!(is_at(one(&sizes, "8"), 100.0, 16.0), "{sizes:#?}");
    assert!(is_at(one(&sizes, "12"), 300.0, 24.0), "{sizes:#?}");
}

/// A line that runs into others is no line that ends before a number: here it is the corner of a box.
#[test]
fn a_line_that_goes_on_to_something_else_ends_at_no_number() {
    let mut page = scaled();
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[[140.0, 175.0]]);
    line(&mut page, [140.0, 175.0], [140.0, 140.0]);
    line(&mut page, [140.0, 175.0], [100.0, 160.0]);
    number(&mut page, "8", [140.0 + 1.4 * DIGIT, 175.0]);
    let sizes = page.sizes().unwrap();
    let size = one(&sizes, "8");
    assert!(size.points.is_empty() && !size.sure(), "{size:?}");
}

/// The line of the 8 has a corner nearer to the 12 than the line of the 12 ends, and goes on from there to its own number.
#[test]
fn a_corner_on_the_way_to_another_number_takes_none() {
    let mut page = blank();
    let corner = [198.0, 172.0];
    let bends = [corner, [198.0, 120.0], [210.0, 120.0]];
    narrow(&mut page, [100.0, 200.0], 16.0, false, &bends);
    narrow(&mut page, [235.0, 170.0], 24.0, true, &[]);
    number(&mut page, "12", [200.0, 170.0]);
    number(&mut page, "8", [214.0, 120.0]);
    let sizes = page.sizes().unwrap();
    assert!(is_at(one(&sizes, "8"), 100.0, 16.0), "{sizes:#?}");
    assert!(is_at(one(&sizes, "12"), 235.0, 24.0), "{sizes:#?}");
}

/// The sizes of a public sheet of tests/old-us-sheets, drawn new.
fn old_sheet(name: &str) -> Sizes {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/old-us-sheets");
    let bytes = std::fs::read(format!("{folder}/{name}/clean.pdf")).unwrap();
    let page = Drawing::open(bytes).unwrap().read(0).unwrap();
    page.sizes().unwrap()
}

/// The two ends of the line of a size, from top to bottom, in whole points.
fn ends(sizes: &Sizes, text: &str) -> Vec<[i64; 2]> {
    let whole = |p: &Point| p.map(|v| v.round() as i64);
    let mut ends: Vec<_> = one(sizes, text).points.iter().map(whole).collect();
    ends.sort_by_key(|p| p[1]);
    ends
}

/// Three rows of numbers at bent lines. Before #419 the .063 stood at the line of the .051, which had none. Compared by eye.
#[test]
fn each_number_of_a_public_sheet_has_the_line_that_ends_at_it() {
    let sizes = old_sheet("47-terminal");
    assert_eq!(ends(&sizes, ".025"), [[272, 137], [272, 141]]);
    assert_eq!(ends(&sizes, ".063"), [[280, 197], [280, 212]]);
    assert_eq!(ends(&sizes, ".051"), [[296, 204], [296, 212]]);
    let sizes = old_sheet("46-changed-set-screw");
    assert_eq!(ends(&sizes, ".09"), [[286, 143], [286, 148]]);
}

/// Thousands of lines from the end of one line: they are not followed, and the page has an end.
#[test]
fn a_bundle_of_lines_is_not_followed() {
    let mut page = scaled();
    dim(&mut page, Some("20"), 60.0, 300.0, 40.0);
    narrow(&mut page, [100.0, 200.0], 16.0, false, &[]);
    for i in 0..3000 {
        let a = f64::from(i) * 0.002;
        let far = [131.0 + 60.0 * a.cos(), 200.0 + 60.0 * a.sin()];
        line(&mut page, [131.0, 200.0], far);
    }
    let start = std::time::Instant::now();
    let sizes = page.sizes();
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    if let Ok(sizes) = sizes {
        assert!(sizes.sizes.iter().any(|s| s.text == "20"));
    }
}
