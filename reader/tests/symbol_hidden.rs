//! A tapered pin seen from its wide end has the shape of the projection symbol, but its small circle is hidden and drawn in
//! dashes: read as a symbol it says the wrong way, on a PDF and on pictures (#360). Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/pictures.rs"]
mod pictures;

use common::symbol::{LAYOUTS, Layout, PENS, SIZES, hidden_sheet, symbol_sheet};
use pictures::{QUALITIES, Quality, try_as};

/// Points: dash and gap of hidden lines, from dashes twice as long as their gaps to dashes that are more than four times as long as their gaps.
const DASHES: [[f64; 2]; 3] = [[3.0, 1.5], [4.0, 1.0], [6.0, 1.3]];

/// The same for soft pictures, where a short gap is filled from both sides.
const SHORT: [[f64; 2]; 3] = [[2.5, 0.6], [3.0, 0.8], [4.0, 1.0]];

/// A name, the sheet, and how it is looked at.
type Case = (String, Vec<u8>, Quality);

/// One layout with the narrow end near the circles, and one with the wide end.
fn few() -> impl Iterator<Item = Layout> {
    let is = |l: &Layout| ["right-narrow", "below-wide"].contains(&l.name);
    LAYOUTS.into_iter().filter(is)
}

#[test]
fn a_hidden_small_circle_is_no_symbol_on_pictures() {
    // The dashes that were read most often.
    none_is_read(&hidden(few(), &DASHES[1..]));
}

#[test]
#[ignore = "all 1,728 cases, some minutes: cargo test --release --all-features --test symbol_hidden -- --ignored"]
fn no_hidden_small_circle_at_all_is_a_symbol() {
    none_is_read(&hidden(LAYOUTS.into_iter(), &DASHES));
}

#[test]
fn on_a_soft_picture_a_hidden_circle_is_none_and_a_seen_one_is_still_read() {
    let looks = [Quality::Soft(100.0, 1), Quality::Soft(100.0, 2)];
    let (mut dashed, mut seen) = (Vec::new(), Vec::new());
    for layout in few() {
        for (pen_name, pen) in PENS {
            for (size, radius) in SIZES {
                for look in looks {
                    let name = format!("{}/{pen_name}/{size}", layout.name);
                    for dash in SHORT {
                        let sheet = hidden_sheet(layout, radius, pen, false, dash);
                        dashed.push((format!("{name}/{dash:?}"), sheet.bytes(), look));
                    }
                    let sheet = symbol_sheet(layout, radius, pen, false);
                    seen.push((format!("{name}/{}", layout.truth), sheet.bytes(), look));
                }
            }
        }
    }
    none_is_read(&dashed);
    seen_are_read(&seen, 18);
}

#[test]
#[ignore = "1,008 cases: cargo test --release --all-features --test symbol_hidden -- --ignored"]
fn no_hidden_small_circle_is_a_symbol_on_any_soft_picture() {
    let soft = [
        (100.0, 1),
        (100.0, 2),
        (150.0, 1),
        (150.0, 2),
        (150.0, 3),
        (200.0, 2),
    ];
    let long = [[5.0, 1.0], [6.0, 1.3], [3.0, 1.5], [4.0, 2.0]];
    let is = |l: &Layout| ["right-narrow", "above-narrow"].contains(&l.name);
    let mut cases = Vec::new();
    for layout in LAYOUTS.into_iter().filter(is) {
        for dash in SHORT.into_iter().chain(long) {
            for radius in [5.5, 8.5, 14.0, 22.0] {
                for pen in [0.5, 0.8, 1.1] {
                    let pdf = hidden_sheet(layout, radius, [pen, 0.3], false, dash).bytes();
                    for (dpi, blurs) in soft {
                        let name = format!("{}/{pen}/{radius}/{dash:?}", layout.name);
                        cases.push((name, pdf.clone(), Quality::Soft(dpi, blurs)));
                    }
                }
            }
        }
    }
    none_is_read(&cases);
}

#[test]
fn in_black_and_white_a_hidden_circle_is_none_and_a_seen_one_is_still_read() {
    black_and_white(&[150.0, 200.0], 22);
}

#[test]
#[ignore = "all 144 cases: cargo test --release --all-features --test symbol_hidden -- --ignored"]
fn in_black_and_white_at_any_resolution_too() {
    black_and_white(&[150.0, 200.0, 300.0, 400.0], 44);
}

#[test]
fn a_sharp_picture_with_grey_is_not_taken_for_black_and_white() {
    let mut dashed = Vec::new();
    for layout in LAYOUTS.into_iter().filter(|l| l.name == "right-wide") {
        for radius in [5.5, 8.0, 12.0, 18.0] {
            for pen in [0.5, 0.9, 1.5] {
                for dash in [[2.5, 0.5], [3.0, 0.8]] {
                    let name = format!("{}/{pen}/{radius}/{dash:?}", layout.name);
                    let sheet = hidden_sheet(layout, radius, [pen, 0.3], false, dash);
                    dashed.push((name, sheet.bytes(), Quality::Soft(120.0, 0)));
                }
            }
        }
    }
    none_is_read(&dashed);
}

/// Without grey a line is a whole number of pixels wide, so a seen circle is uneven, but a gap is empty.
fn black_and_white(dpis: &[f32], at_least: usize) {
    let (mut dashed, mut seen) = (Vec::new(), Vec::new());
    for layout in LAYOUTS.into_iter().filter(|l| l.name == "right-narrow") {
        for radius in [5.5, 8.4, 14.0] {
            for pen in [0.5, 0.7, 1.0, 1.4] {
                for look in dpis.iter().map(|dpi| Quality::BlackWhite(*dpi)) {
                    let name = format!("{}/{pen}/{radius}", layout.name);
                    for dash in [[2.5, 0.5], [3.5, 0.6]] {
                        let sheet = hidden_sheet(layout, radius, [pen, 0.3], false, dash);
                        dashed.push((format!("{name}/{dash:?}"), sheet.bytes(), look));
                    }
                    let sheet = symbol_sheet(layout, radius, [pen, 0.3], false);
                    seen.push((format!("{name}/{}", layout.truth), sheet.bytes(), look));
                }
            }
        }
    }
    none_is_read(&dashed);
    seen_are_read(&seen, at_least);
}

/// None says the wrong way, and so many say the right one.
fn seen_are_read(seen: &[Case], at_least: usize) {
    let read = said(seen);
    let wrong: Vec<_> = read.iter().filter(|(n, says)| !n.contains(says)).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    println!("{} of {} seen ones are read", read.len(), seen.len());
    assert!(read.len() >= at_least, "{} of {}", read.len(), seen.len());
}

fn hidden(layouts: impl Iterator<Item = Layout>, dashes: &[[f64; 2]]) -> Vec<Case> {
    let mut cases = Vec::new();
    for layout in layouts {
        for (pen_name, pen) in PENS {
            for (size, radius) in SIZES {
                for middle in [false, true] {
                    for &dash in dashes {
                        let name = format!("{}/{pen_name}/{size}/{middle}/{dash:?}", layout.name);
                        let pdf = hidden_sheet(layout, radius, pen, middle, dash).bytes();
                        cases.extend(QUALITIES.map(|q| (name.clone(), pdf.clone(), q)));
                    }
                }
            }
        }
    }
    cases
}

/// What is read as a symbol, and what it says. A picture that is refused says nothing.
fn said(cases: &[Case]) -> Vec<(String, &'static str)> {
    std::thread::scope(|scope| {
        let parts = cases.chunks(cases.len().div_ceil(3));
        let all: Vec<_> = parts
            .map(|part| {
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for (name, pdf, q) in part {
                        if let Some(says) = try_as(pdf, *q).ok().and_then(|p| p.projection()) {
                            out.push((format!("{name} [{q:?}]"), says));
                        }
                    }
                    out
                })
            })
            .collect();
        all.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

fn none_is_read(cases: &[Case]) {
    let wrong: Vec<String> = said(cases)
        .into_iter()
        .map(|(name, says)| format!("{name} {says}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} read as a symbol:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
}
