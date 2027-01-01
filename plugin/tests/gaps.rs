//! A view in pieces is one view (#360): its edges stop at a gap and go on behind it. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_plugin::build::gaps_closed;
use pdf2sc_plugin::file::{File, read};

fn file(d: &Drawing) -> File {
    read(d.file().to_string().as_bytes()).ok().unwrap()
}

/// A bar of 100 x 40 mm whose two long edges have a gap from 200 on, and its side.
fn bar(gap: f64) -> Drawing {
    let mut d = Drawing::new();
    for y in [100.0, 220.0] {
        let behind = [200.0 + gap, y, 400.0, y];
        d.solid.extend([[100.0, y, 200.0, y], behind]);
    }
    d.solid.extend([100.0, 400.0].map(|x| [x, 100.0, x, 220.0]));
    d.solid.extend(box_of(460.0, 100.0, 490.0, 220.0));
    d.sizes.extend([
        across(100.0, 100.0, 400.0, 300.0),
        down(40.0, 100.0, 220.0, 60.0),
        across(10.0, 460.0, 490.0, 300.0),
    ]);
    d
}

fn lines(f: &File) -> usize {
    let kinds = f.drawing.lines.iter().flatten();
    kinds.map(|g| g.lines.len()).sum()
}

fn stays(d: &Drawing) {
    let mut file = file(d);
    let before = lines(&file);
    assert!(gaps_closed(&mut file).is_empty());
    assert_eq!(lines(&file), before);
}

#[test]
fn two_pieces_beside_a_gap_are_one_view() {
    let mut file = file(&bar(4.0));
    let before = lines(&file);
    let told = gaps_closed(&mut file);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("2 edges go on"), "{}", told[0]);
    assert!(told[0].starts_with("The left piece "), "{}", told[0]);
    assert!(told[0].contains(" mm wide and about"), "{}", told[0]);
    assert_eq!(lines(&file), before - 2);
    assert!(gaps_closed(&mut file).is_empty());
}

#[test]
fn the_room_between_two_views_is_no_gap() {
    stays(&bar(12.0));
}

/// Two views close to each other end at corners.
#[test]
fn closed_views_stay_two() {
    let mut d = bar(4.0);
    d.solid.extend([200.0, 204.0].map(|x| [x, 100.0, x, 220.0]));
    stays(&d);
}

/// The line of a break is thin and stands at the ends. What is missing there is not drawn, and only a size says how long it is.
#[test]
fn a_broken_view_is_left_alone() {
    let mut d = bar(4.0);
    d.thin.extend([200.0, 204.0].map(|x| [x, 96.0, x, 224.0]));
    stays(&d);
}

#[test]
fn one_edge_that_goes_on_says_nothing() {
    let mut d = bar(4.0);
    d.solid[3] = [204.0, 210.0, 400.0, 220.0];
    stays(&d);
}
