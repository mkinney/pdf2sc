//! Small shapes on a picture whose size is counted in its pixels (#361): a cut at each corner, a V in an edge, a notch in a hole and a square
//! hole on a leader. All of their ink lies right beside a line that was found. Original code.

use crate::small_plates_tests::{Plate, Way, said};
use crate::small_shapes_tests::{Is, Plain};

/// The corners of the front view and of the side view of the plate `Wide`, each with the way into the view.
const CORNERS: [[f64; 4]; 8] = [
    [100.0, 150.0, 1.0, 1.0],
    [300.0, 150.0, -1.0, 1.0],
    [300.0, 250.0, -1.0, -1.0],
    [100.0, 250.0, 1.0, -1.0],
    [380.0, 150.0, 1.0, 1.0],
    [420.0, 150.0, -1.0, 1.0],
    [420.0, 250.0, -1.0, -1.0],
    [380.0, 250.0, 1.0, -1.0],
];

fn run(places: &[[f64; 2]]) -> String {
    let to = |p: &[f64; 2]| format!("{} {}", p[0], p[1]);
    let all: Vec<String> = places.iter().map(to).collect();
    format!("{} l S\n", all.join(" l ").replacen(" l ", " m ", 1))
}

/// All of them in this size, in points, each with its name.
fn shapes(s: f64) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = CORNERS
        .iter()
        .map(|[x, y, u, v]| {
            (
                format!("corner {x} {y}"),
                run(&[[x + s * u, *y], [*x, y + s * v]]),
            )
        })
        .collect();
    for (name, y, way) in [("upper", 250.0, -1.0), ("lower", 150.0, 1.0)] {
        let v = run(&[
            [150.0 - s / 2.0, y],
            [150.0, y + way * s],
            [150.0 + s / 2.0, y],
        ]);
        out.push((format!("V in the {name} edge"), v));
    }
    // At the lower side and at the right side of the hole, outward.
    let (h, dip) = (s / 2.0, 20.0 - (400.0 - s * s / 4.0).sqrt());
    let low = 180.0 + dip;
    out.push((
        "notch below the hole".into(),
        run(&[
            [200.0 - h, low],
            [200.0 - h, low - s],
            [200.0 + h, low - s],
            [200.0 + h, low],
        ]),
    ));
    let high = 400.0 - low;
    let side = [[high, 200.0 - h], [220.0 + s, 200.0], [high, 200.0 + h]];
    out.push(("V beside the hole".into(), run(&side)));
    for x in [232.0, 245.0] {
        let (a, b) = (x - s / 2.0, x + s / 2.0);
        let square = run(&[[a, a], [b, a], [b, b], [a, b], [a, a]]);
        out.push((format!("square on the leader at {x}"), square));
    }
    out
}

/// All shapes on this plate in this color, and those of them that are lost without a word.
fn silent(
    (plate, color): (Plate, &str),
    dots: u32,
    pixels: &[f64],
    pens: &[f64],
    show: bool,
) -> Vec<String> {
    let mut plain = Plain::default();
    let mut wrong = Vec::new();
    for pixel in pixels {
        for pen in pens {
            for (name, shape) in shapes(pixel * 72.0 / f64::from(dots)) {
                let more = format!("q {pen} w {color} RG {shape}Q\n");
                let is = plain.with(plate, Way::Painted(dots), &more);
                let name = format!("{plate:?} {color}, {dots} dpi, {pixel} px, pen {pen}: {name}");
                let what = match &is {
                    Is::Nothing => "nothing",
                    Is::NoPart(_) => "no part",
                    Is::Told(_) => "told",
                    Is::Silent => "SILENT",
                };
                if show {
                    println!("CASE {name}: {what}");
                }
                if is == Is::Silent {
                    wrong.push(name);
                }
            }
        }
    }
    wrong
}

/// What its lines explain is no mark: the plate alone has none.
#[test]
fn a_picture_without_small_ink_has_no_row_about_it() {
    for plate in [Plate::Wide, Plate::Blue] {
        for dots in [100, 150, 200, 300] {
            let rows = said(plate.sheet(""), Way::Painted(dots), &plate.solid());
            let rows = rows.expect("a part");
            assert!(!rows.iter().any(|r| r.contains("small mark")), "{rows:#?}");
        }
    }
}

#[test]
fn small_ink_right_beside_a_line_has_a_row() {
    let wide = (Plate::Wide, "0 0 0");
    // At 200 dpi the edge lies between two rows of pixels.
    let one = |(dots, pixels)| silent(wide, dots, &[pixels], &[0.36], false);
    let wrong = [(100, 3.0), (150, 3.0), (200, 2.0)].map(one).concat();
    assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
}

/// These sizes at these places of a picture in color, and no promise for others: small shapes can be lost without a row, mostly on an
/// all-black picture (#606).
/// `cargo test --release -p pdf2sc-importer --lib small_pixels_tests -- --ignored --nocapture`
#[test]
#[ignore = "takes minutes"]
fn all_small_ink_right_beside_a_line_has_a_row() {
    let plates = [
        (Plate::Wide, "0 0 0"),
        (Plate::Wide, "0.8 0 0"),
        (Plate::Blue, "0 0 0.8"),
    ];
    let pixels = [2.0, 2.1, 2.6, 3.0, 3.5, 4.0, 5.0];
    let mut wrong = Vec::new();
    std::thread::scope(|s| {
        let mut all = Vec::new();
        for plate in plates {
            for dots in [100, 150, 200, 300] {
                all.push(s.spawn(move || silent(plate, dots, &pixels, &[0.36, 1.0], true)));
            }
        }
        for one in all {
            wrong.extend(one.join().expect("no panic"));
        }
    });
    assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
}
