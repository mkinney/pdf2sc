//! Which drawn signs belong to the sheet (#358), with made-up ones, and what looks like one and could be a view. Original code.

mod common;

use common::drawn::{arm, length, read, round};
use common::text;

/// The page of the tests is so high, and a file counts from below.
const HIGH: f64 = 400.0;

/// The bounds of the signs that were found, from below and rounded, the widest first.
fn signs(content: &str) -> Vec<[i64; 4]> {
    let found = read(content).signs;
    let mut all: Vec<[i64; 4]> = (found.iter())
        .map(|s| {
            let of = |k: usize, up: bool| {
                let ends = s.iter().map(|p| p[k]);
                if up {
                    ends.fold(f64::NEG_INFINITY, f64::max)
                } else {
                    ends.fold(f64::INFINITY, f64::min)
                }
            };
            let [x0, y0, x1, y1] = [of(0, false), of(1, true), of(0, true), of(1, false)];
            [x0, HIGH - y0, x1, HIGH - y1].map(|n| n.round() as i64)
        })
        .collect();
    all.sort_by_key(|b| b[0] - b[2]);
    all
}

fn closed(corners: &[[f64; 2]]) -> String {
    let mut out = String::new();
    for (i, [x, y]) in corners.iter().enumerate() {
        out += &format!("{x} {y} {}\n", if i == 0 { "m" } else { "l" });
    }
    out + "s\n"
}

fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    closed(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

#[test]
fn a_stamp_is_a_sign_with_both_of_its_boxes() {
    let words = text("CHECKED", 100.0, 100.0);
    let one = boxed(95.0, 95.0, 148.0, 112.0);
    assert_eq!(signs(&(words.clone() + &one)), [[95, 95, 148, 112]]);
    let two = words.clone() + &one + &boxed(92.0, 92.0, 151.0, 115.0);
    assert_eq!(signs(&two), [[92, 92, 151, 115], [95, 95, 148, 112]]);
    assert!(signs(&words).is_empty(), "words alone");
}

#[test]
fn a_box_that_can_be_a_view_is_no_stamp() {
    let words = text("CHECKED", 100.0, 100.0);
    let large = words.clone() + &boxed(95.0, 60.0, 148.0, 140.0);
    assert!(signs(&large).is_empty(), "much higher than its words");
    let long = words.clone() + &boxed(95.0, 95.0, 300.0, 112.0);
    assert!(signs(&long).is_empty(), "much longer than its words");
    let open = words + "95 95 m 148 95 l 148 112 l 95 112 l S\n";
    assert!(signs(&open).is_empty(), "one side is missing");
    let named = text("VIEW A", 100.0, 100.0) + &boxed(95.0, 95.0, 148.0, 112.0);
    assert!(signs(&named).is_empty(), "the name of a view");
}

#[test]
fn the_triangle_of_a_revision_is_a_sign_and_a_wedge_is_none() {
    let letter = text("B", 107.0, 103.0);
    let sign = closed(&[[100.0, 100.0], [120.0, 100.0], [110.0, 117.4]]);
    assert_eq!(signs(&(letter.clone() + &sign)), [[100, 100, 120, 117]]);
    assert!(signs(&sign).is_empty(), "without a letter");
    let wedge = closed(&[[100.0, 100.0], [140.0, 100.0], [100.0, 114.0]]);
    assert!(signs(&(letter.clone() + &wedge)).is_empty());
    let beside = closed(&[[120.0, 100.0], [140.0, 100.0], [130.0, 117.4]]);
    assert!(
        signs(&(letter + &beside)).is_empty(),
        "the letter is outside"
    );
}

#[test]
fn a_number_in_a_circle_is_a_sign_with_its_line() {
    let number = text("3", 97.2, 96.5);
    let circle = round(100.0, 100.0, 9.0);
    let line = "106.4 93.6 m 120 80 l S\n";
    let all = signs(&(number.clone() + &circle + line));
    assert_eq!(all, [[91, 91, 109, 109], [106, 80, 120, 94]]);
    // An edge that ends at the circle does not come from its middle.
    let edge = "109 100 m 109 60 l S\n";
    let all = signs(&(number.clone() + &circle + edge));
    assert_eq!(all, [[91, 91, 109, 109]]);
    assert!(signs(&(number + &round(100.0, 100.0, 30.0))).is_empty());
    assert!(signs(&circle).is_empty(), "a round without a number");
}

/// A small view with a word in it looks like a stamp. What says that it is none is that somebody measures it or points at it.
#[test]
fn a_box_that_is_measured_is_no_stamp() {
    let stamp = text("CHECKED", 100.0, 100.0) + &boxed(95.0, 95.0, 148.0, 112.0);
    let found = |more: &str| {
        let all = signs(&(stamp.clone() + more));
        all.contains(&[95, 95, 148, 112])
    };
    assert!(found(""), "nothing is measured at it");
    // Its extension lines begin 3 points above it, and the arrows are 33 points away.
    assert!(!found(&length("50", 95.0, 145.0, 53.0)), "its width");
    assert!(!found(&length("50", 95.0, 112.0, 53.0)), "directly at it");
    assert!(
        !found(&length("150", 148.0, 145.0, 150.0)),
        "from its right side to something else"
    );
    // The number of this size was not read, and its lines are there all the same.
    let bare = "95 115 m 95 149 l S 148 115 m 148 149 l S 95 145 m 148 145 l S\n";
    assert!(!found(bare), "a size without a number");
    let points = "148 104 m 155 105.2 l 155 102.8 l f 148 104 m 200 104 l S\n";
    assert!(!found(points), "an arrow points at it");
    assert!(found(&length("50", 300.0, 145.0, 53.0)), "a size elsewhere");
    assert!(
        found("60 130 m 190 130 l S\n"),
        "a line that goes past above it"
    );
}

#[test]
fn a_round_or_a_triangle_that_is_measured_is_no_sign() {
    let number = text("3", 97.2, 96.5) + &round(100.0, 100.0, 9.0);
    assert_eq!(signs(&number), [[91, 91, 109, 109]]);
    let wide = length("18", 91.0, 145.0, 18.0);
    assert!(signs(&(number.clone() + &wide)).is_empty(), "its width");
    let leader = text("3", 97.2, 96.5) + &arm(100.0, 100.0, 9.0);
    assert!(!signs(&leader).contains(&[91, 91, 109, 109]), "its leader");
    let wedge =
        text("B", 107.0, 103.0) + &closed(&[[100.0, 100.0], [120.0, 100.0], [110.0, 117.4]]);
    let wide = "100 97 m 100 60 l S 120 97 m 120 60 l S 100 64 m 120 64 l S\n";
    assert!(signs(&(wedge + wide)).is_empty(), "the width of a wedge");
}

/// The sign of the third angle: circles of 4 and 8 points around this place, and its cone to the right.
fn projection(x: f64, y: f64) -> String {
    let cone = [[16.0, -4.0], [36.0, -8.0], [36.0, 8.0], [16.0, 4.0]];
    round(x, y, 4.0) + &round(x, y, 8.0) + &closed(&cone.map(|[u, v]| [x + u, y + v]))
}

/// The sign and each of its centre lines are signs of their own, so that nothing beside them goes with them.
#[test]
fn the_sign_of_the_projection_is_no_larger_than_it_is() {
    let sign = projection(200.0, 200.0);
    assert_eq!(signs(&sign), [[191, 191, 237, 209]], "alone");
    let short = "188 200 m 240 200 l S 200 188 m 200 212 l S\n";
    let all = signs(&(sign.clone() + short));
    let lines = [[188, 200, 240, 200], [200, 188, 200, 212]];
    assert_eq!(all, [lines[0], [191, 191, 237, 209], lines[1]]);
    // These go on over the whole sheet. Nobody knows what they are, and they are no reason to pass over what is beside them.
    let long = "20 200 m 580 200 l S 200 20 m 200 380 l S\n";
    assert_eq!(signs(&(sign + long)), [[191, 191, 237, 209]], "long lines");
}

#[test]
fn a_datum_has_the_line_to_its_triangle() {
    let datum = text("A", 100.0, 100.0) + &boxed(96.0, 96.0, 110.0, 110.0);
    let stem = "103 96 m 103 86 l S 103 86 m 99 80 l 107 80 l f\n";
    let all = signs(&(datum.clone() + stem));
    assert_eq!(all, [[96, 96, 110, 110], [103, 86, 103, 96]]);
    let line = "103 96 m 103 86 l S\n";
    assert_eq!(signs(&(datum + line)), [[96, 96, 110, 110]], "no triangle");
}
