//! A number that the reader of `src/scan` does not see on a picture and the letters slice does (#309): it comes with a doubt, and what
//! was read before stays as it was. The drawing is tests/pictures/plate.png, with one of its numbers painted on it once more, larger.
//! What stands beside that number and looks like a sign of it, a small hole or an edge, stays in the drawing.
//! Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::Size;
use std::path::Path;

/// How many times as large the second number is. Letters of two heights are what the first reader is not made for.
const LARGER: f64 = 2.3;

fn plate() -> Shot {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/pictures/plate.png");
    Shot::open(&std::fs::read(path).unwrap()).unwrap()
}

fn png(w: usize, h: usize, grey: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(grey).unwrap();
    writer.finish().unwrap();
    out
}

/// What is drawn beside the larger number, in heights of its digits: a round of this diameter, or an upright line of this length.
#[derive(Clone, Copy, Debug)]
enum Beside {
    Nothing,
    Round(f64),
    Line(f64),
}

/// Where the larger number begins on its strip, and how far from it the next thing stands, in heights of its digits.
const LEFT: usize = 200;
const GAP: f64 = 0.3;

/// The sheet with a strip of paper below it, on which the level number `text` stands once more, larger, and something `beside` it. And
/// the middle of that, with half of its size, in pixels.
fn with_a_larger_one(shot: &Shot, page: &Page, text: &str, beside: Beside) -> (Vec<u8>, [f64; 3]) {
    let ([w, h], grey) = shot.picture();
    let k = w as f64 / page.width;
    let one = page
        .texts
        .iter()
        .find(|t| t.text == text && t.along[0] == 1.0);
    let one = one.unwrap();
    let (x, y) = (
        one.at[0] * k - 2.0,
        (one.at[1] - 0.72 * one.height) * k - 2.0,
    );
    let (wide, high) = (one.width * k + 4.0, 0.72 * one.height * k + 4.0);
    let paper = grey[w + 1];
    let more = 100;
    let mut out = grey.to_vec();
    out.resize(w * (h + more), paper);
    for v in 0..(high * LARGER) as usize {
        for u in 0..(wide * LARGER) as usize {
            let from = |n: usize, start: f64| (start + n as f64 / LARGER) as usize;
            out[(h + 30 + v) * w + LEFT + u] = grey[from(v, y) * w + from(u, x)];
        }
    }
    let tall = (high - 4.0) * LARGER;
    let half = tall / 2.0
        * match beside {
            Beside::Nothing => 0.0,
            Beside::Round(size) | Beside::Line(size) => size,
        };
    let across = if matches!(beside, Beside::Round(_)) {
        half
    } else {
        0.0
    };
    let x = LEFT as f64 + (wide - 2.0) * LARGER + GAP * tall + across;
    let y = (h + 30) as f64 + high * LARGER / 2.0;
    for (i, p) in out.iter_mut().enumerate().skip(w * h) {
        let (u, v) = ((i % w) as f64 - x, (i / w) as f64 - y);
        let off = match beside {
            Beside::Nothing => continue,
            Beside::Round(_) => (u.hypot(v) - half).abs(),
            Beside::Line(_) => u.hypot((v.abs() - half).max(0.0)),
        };
        let paper = 1.0 - (1.8 - off).clamp(0.0, 1.0);
        *p = (f64::from(*p) * paper) as u8;
    }
    (png(w, h + more, &out), [x, y, half])
}

#[test]
fn a_number_of_another_height_is_read_and_has_a_doubt() {
    let shot = plate();
    let before = shot.read().unwrap();
    let (picture, _) = with_a_larger_one(&shot, &before, "70", Beside::Nothing);
    let shot = Shot::open(&picture).unwrap();
    let page = shot.read().unwrap();
    let below = before.height;
    let new: Vec<_> = page.texts.iter().filter(|t| t.at[1] > below).collect();
    assert_eq!(
        new.len(),
        1,
        "{:?}",
        new.iter().map(|t| &t.text).collect::<Vec<_>>()
    );
    assert_eq!(new[0].text, "70");
    let [x, y] = new[0].at;
    let inside = |at: [f64; 2]| {
        at[0] > x && at[0] < x + new[0].width && at[1] < y && at[1] > y - new[0].height
    };
    assert!(
        new[0].unclear.iter().any(|d| d.second && inside(d.at)),
        "no doubt"
    );
    // The others are the same, in the same order.
    let texts = |p: &Page| -> Vec<String> {
        let all = p.texts.iter().filter(|t| t.at[1] <= below);
        all.map(|t| t.text.clone()).collect()
    };
    assert_eq!(texts(&page), texts(&before));
}

/// The numbers on the strip, and the page in pixels of the picture.
fn read_beside(text: &str, beside: Beside) -> (Vec<String>, Page, f64, [f64; 3]) {
    let shot = plate();
    let before = shot.read().unwrap();
    let (picture, place) = with_a_larger_one(&shot, &before, text, beside);
    let shot = Shot::open(&picture).unwrap();
    let page = shot.read().unwrap();
    let below = page.texts.iter().filter(|t| t.at[1] > before.height);
    let texts = below.map(|t| t.text.clone()).collect();
    let k = shot.picture().0[0] as f64 / page.width;
    (texts, page, k, place)
}

/// The number is read with the round as its last 0, and the hole was gone from the drawing with that.
#[test]
fn a_hole_that_is_read_as_a_0_stays_a_hole() {
    for (text, size, read) in [("15", 0.6, "150"), ("15", 0.8, "150"), ("70", 0.8, "700")] {
        let (texts, page, k, [x, y, r]) = read_beside(text, Beside::Round(size));
        // Without this the test would show nothing.
        assert_eq!(texts, [read], "{text} {size}");
        let is_it = |c: [f64; 2], radius: f64| {
            (c[0] * k - x).hypot(c[1] * k - y) < 2.0 && (radius * k - r).abs() < 1.5
        };
        let mut rounds = page.arcs.iter().map(|(a, _)| a);
        assert!(
            rounds.any(|a| a.sweep > 6.0 && is_it(a.centre, a.radius)),
            "{text} {size}: the hole is gone"
        );
    }
}

/// So it is with an edge, which is read as a 1.
#[test]
fn an_edge_that_is_read_as_a_1_stays_a_line() {
    for (text, size, read) in [("15", 0.8, "151"), ("70", 0.9, "701")] {
        let (texts, page, k, [x, y, half]) = read_beside(text, Beside::Line(size));
        assert_eq!(texts, [read], "{text} {size}");
        let is_it = |ends: &[[f64; 2]; 2]| {
            let [a, b] = ends.map(|p| p.map(|n| n * k));
            let near = |n: f64, to: f64| (n - to).abs() < 4.0;
            near(a[0], x)
                && near(b[0], x)
                && near(a[1].min(b[1]), y - half)
                && near(a[1].max(b[1]), y + half)
        };
        assert!(
            page.lines.iter().any(|(ends, _)| is_it(ends)),
            "{text} {size}: the edge is gone"
        );
    }
}

/// The sheet with the level number `text` once more, larger, in the drawing: its top left corner stands at `to`, in pixels.
fn with_one_in_it(shot: &Shot, text: &str, to: [usize; 2]) -> Vec<u8> {
    let page = shot.read().unwrap();
    let ([w, h], grey) = shot.picture();
    let k = w as f64 / page.width;
    let is_it = |t: &&pdf2sc_reader::Text| t.text == text && t.along[0] == 1.0;
    let one = page.texts.iter().find(is_it).unwrap();
    let high = 0.72 * one.height * k;
    let (x, y) = (one.at[0] * k, one.at[1] * k - high);
    let mut out = grey.to_vec();
    for v in 0..(high * LARGER) as usize {
        for u in 0..(one.width * k * LARGER) as usize {
            let from = |n: usize, start: f64| (start + n as f64 / LARGER) as usize;
            out[(to[1] + v) * w + to[0] + u] = grey[from(v, y) * w + from(u, x)];
        }
    }
    png(w, h, &out)
}

/// Such a number stands nearer to the line of the 70 than the 70 itself, and is as long. The line stays with the one that the first
/// reader read.
#[test]
fn a_number_of_the_second_reader_takes_no_line_from_one_that_was_read() {
    let shot = plate();
    let picture = with_one_in_it(&shot, "70", [480, 727]);
    let page = Shot::open(&picture).unwrap().read().unwrap();
    // Without this the test would show nothing.
    assert_eq!(page.texts.iter().filter(|t| t.text == "70").count(), 2);
    let sizes = |p: &Page| p.sizes().unwrap().sizes;
    let all = sizes(&page);
    for before in sizes(&shot.read().unwrap()) {
        let same = |s: &Size| distance(s.at, before.at) < 1.0 && s.value == before.value;
        let has_line = |s: &Size| s.points.len() == before.points.len();
        assert!(
            all.iter().any(|s| same(s) && has_line(s)),
            "{} has lost its line",
            before.text
        );
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
