//! Which question comes first (#201): the page asks and the importer proposes by this one order. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, angle, plate_among_views, round_corner, step_in_lines};
use pdf2sc_plugin::assume::{take_all, undo};
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::first::{First, Open, first};
use pdf2sc_plugin::plate::plate_of;
use serde_json::Value;

const ALL: Open = Open {
    plate: true,
    lines: true,
    length: true,
    middle: true,
};

/// The drawing, without a word about its projection when it is not `named`.
fn seen(d: &Drawing, named: bool) -> File {
    let mut json = d.file();
    if !named {
        json["drawing"]["projection"] = Value::Null;
    }
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// The reason, and the question that comes first.
fn asked(file: &mut File, open: &Open) -> (String, First) {
    let (taken, stop) = take_all(file, true);
    undo(file, taken);
    let stop = stop.expect("a reason");
    let n = file.dimensions.len();
    let its = first(file, &stop, open);
    assert!(file.dimensions.len() == n && file.plate.is_none());
    (stop.rule, its)
}

/// One view would make a plate, and another one shows a step: it is none (#382), and how the views stand is the question.
#[test]
fn how_the_views_stand_is_asked_and_not_a_plate_that_loses_a_step() {
    let mut file = seen(&step_in_lines(), false);
    assert!(plate_of(&mut file, true).is_none());
    let (rule, its) = asked(&mut file, &ALL);
    assert_eq!(rule, "the sheet does not name its projection");
    assert!(matches!(its, First::Reason));
    // Where all other views show only its edge, a yes loses nothing.
    let mut file = seen(&angle(true, &[], &[]), false);
    let (rule, its) = asked(&mut file, &ALL);
    assert_eq!(rule, "the sheet does not name its projection");
    assert!(matches!(its, First::Plate(plate) if plate.edges_only));
    // With full lines in them the views fit one projection, and nothing is asked (straight.rs).
    let mut file = seen(&angle(true, &[6.0], &[34.0]), false);
    assert!(take_all(&mut file, true).1.is_none());
}

#[test]
fn what_the_lines_show_is_asked_and_not_a_plate_that_loses_a_round_corner() {
    let mut file = seen(&round_corner(), true);
    assert!(plate_of(&mut file, true).is_none());
    let (_, its) = asked(&mut file, &ALL);
    let First::Lines(new, taken) = its else {
        panic!("no list");
    };
    assert_eq!((new.len(), taken.len()), (1, 1));
    assert_eq!(new[0].value, Some(8.0));
    // Who does not go by the lines is not asked again, and the plate would still lose the corner.
    let no = Open {
        lines: false,
        ..ALL
    };
    assert!(!matches!(asked(&mut file, &no).1, First::Lines(..)));
}

#[test]
fn a_plate_is_asked_about_when_nothing_else_makes_a_part() {
    let mut file = seen(&plate_among_views(), true);
    let (_, its) = asked(&mut file, &ALL);
    assert!(matches!(its, First::Plate(plate) if plate.whole && plate.beside == [10.0]));
    let no = Open {
        plate: false,
        ..ALL
    };
    assert!(!matches!(asked(&mut file, &no).1, First::Plate(_)));
}
