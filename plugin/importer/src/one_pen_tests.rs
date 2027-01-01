//! A sheet that draws its edges and the lines of its sizes with one pen, in one color, all the way to the part (#312).
//! The plate is the made-up one of `color_tests`. Original code.

use crate::color_tests::{VOLUME, alone, built, drawn};
use crate::not_to_scale::part;
use crate::one_pen::{ROW, mark, may};
use crate::sizes::{Read, Source, read};
use crate::tests::{MODEL, REVIEW, StandIn};
use crate::tried::{Answers, Doubt, tried};
use crate::{Opened, Want, open};
use pdf2sc_reader::Drawing;
use serde_json::Value;
use std::f64::consts::PI;

/// What the second way alone reads.
fn read_by_arrows(bytes: Vec<u8>) -> Result<Read, String> {
    let drawing = Drawing::open(bytes).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    let taken = page.thin_by_one_pen();
    assert_eq!(taken, page.one_pen);
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().map_err(|e| e.to_string())?;
    page.thin_by_color(&sizes);
    page.without_pictures(&sizes);
    let mut read = read(&page, &sizes, &source, None, Doubt::Build).map_err(|w| w.rule)?;
    if taken > 0 {
        mark(&mut read, taken, false);
        assert_eq!(read.about[0].row[0], ROW);
    }
    Ok(read)
}

/// The volume of the part from it, and whether its name will say `CHECK:`.
fn by_arrows(bytes: Vec<u8>) -> Result<(f64, bool), String> {
    let read = read_by_arrows(bytes)?;
    let marked = read.guesses.of_the_sheet;
    let built = part(read).map_err(|w| format!("{}: {}", w.rule, w.more))?;
    Ok((built.solid.volume(), marked))
}

/// The lines to the sizes close shapes with the edges, and nothing but their arrows tells them apart.
/// (The sheets on which the first way gives no part are the made-up ones of the style `one-pen`.)
#[test]
fn black_sizes_of_one_pen_give_a_marked_part() {
    let (volume, marked) = by_arrows(alone("0 0 0")).expect("a part");
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{volume}");
    assert!(marked);
    assert!(ROW.chars().count() <= crate::points::ROW);
}

/// Each dash is a line of its own there, and the line of `Ø12 THRU` runs through the hole and its middle lines (#582): the plate of
/// 60 by 40 by 10 with its hole, to check.
#[test]
fn strokes_of_one_pen_give_a_marked_part() {
    let plate = include_bytes!("../../../tests/cadcraft/plain-one-pen.pdf");
    let read = read_by_arrows(plate.to_vec()).expect("its sizes");
    let went = tried(read, Answers::default(), &[]).1;
    let solid = went.map_err(|w| w.rule).expect("a part").built.solid;
    let (volume, truth) = (solid.volume(), (60.0 * 40.0 - PI * 36.0) * 10.0);
    assert!((volume / truth - 1.0).abs() < 1e-3, "{volume}");
    let mut host = StandIn::new(&solid);
    let Opened { design, .. } = open(plate.to_vec(), "x.pdf", MODEL, &mut host).expect("open");
    let design: Value = serde_json::from_str(&design).expect("a design");
    assert_eq!(design["name"], "CHECK: x");
}

/// From the file to the design: a part that is marked, by whichever way.
#[test]
fn such_a_sheet_opens_as_a_part_to_check() {
    let its = built(drawn("0.6 0 0")).expect("a part");
    let mut host = StandIn::new(&its.solid);
    let Opened { design, report } = open(drawn("0 0 0"), "x.pdf", MODEL, &mut host).expect("open");
    let design: Value = serde_json::from_str(&design).expect("a design");
    let summary = report["summary"].as_str().unwrap_or_default();
    assert!(summary.starts_with("The part is built"), "{summary}");
    assert_eq!(design["name"], "CHECK: x");
}

/// The plate is right as it is when the color tells its sizes apart: no second way, and no mark.
#[test]
fn the_first_way_stands_when_it_gives_a_part() {
    let its = built(drawn("0.6 0 0")).expect("a part");
    let mut host = StandIn::new(&its.solid);
    let bytes = drawn("0.6 0 0");
    let Opened { design, report } = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&design).expect("a design");
    assert_eq!(design["name"], "");
    assert!(!report["items"].to_string().contains(ROW));
}

/// "Stop and tell me" and the look at the sizes get no guess.
#[test]
fn who_wants_no_guess_gets_none() {
    let stop = Want {
        answers: Answers {
            thickness: None,
            doubt: Doubt::Stop,
        },
        ..MODEL
    };
    assert!(may(&MODEL) && !may(&stop) && !may(&REVIEW));
}
