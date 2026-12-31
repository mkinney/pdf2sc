//! "Is this one flat plate, cut right through?" (#201): when that is asked, and what a yes makes. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use pdf2sc_plugin::answers::thick;
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::plate::{Plate, is_plate, plate_of};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const WHOLE: f64 = std::f64::consts::TAU;

/// A plate of 80 x 40 mm, 3 points for a mm, with a hole of 6 mm and a window of 20 x 10 mm.
fn front() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid
        .extend(box_of(X + 120.0, Y + 45.0, X + 180.0, Y + 75.0));
    let hole = [X + 60.0, Y + 60.0];
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, X, X + 60.0, 130.0),
        down(20.0, Y, Y + 60.0, 70.0),
        across(40.0, X, X + 120.0, 120.0),
        across(20.0, X + 120.0, X + 180.0, 120.0),
        down(15.0, Y, Y + 45.0, 80.0),
        down(10.0, Y + 45.0, Y + 75.0, 80.0),
    ]);
    d
}

/// The same with its edge at the right, 10 mm thick by a size, and far beyond it one more view with a line
/// inside that is thinner than an edge.
fn three() -> Drawing {
    let mut d = front();
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    for y in [45.0, 51.0, 69.0, 75.0] {
        d.dashed.push([440.0, Y + y, 470.0, Y + y]);
    }
    d.solid.extend(box_of(560.0, Y, 590.0, Y + 120.0));
    d.thin.push([572.0, Y, 572.0, Y + 120.0]);
    d.sizes.extend([
        across(10.0, 440.0, 470.0, 300.0),
        across(4.0, 560.0, 572.0, 300.0),
    ]);
    d
}

fn file(d: &Drawing) -> File {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn asked(d: &Drawing) -> (File, Option<Plate>) {
    let mut file = file(d);
    assert!(assume(&mut file, true).is_err(), "there is a question");
    let plate = plate_of(&mut file, true);
    assert!(file.plate.is_none(), "nothing is taken before the answer");
    (file, plate)
}

fn answered(d: &Drawing, mm: f64) -> Plan {
    let (mut file, plate) = asked(d);
    is_plate(&mut file, &plate.expect("a question"));
    thick(&mut file, mm);
    plan_with(&file, Which::None).unwrap()
}

#[test]
fn a_plate_among_other_views_is_asked_about_with_the_thickness_of_its_edge() {
    let (_, plate) = asked(&three());
    let plate = plate.expect("a question");
    assert_eq!(plate.bounds, [X, Y, X + 240.0, Y + 120.0]);
    assert_eq!(plate.thick, Some(10.0));
}

#[test]
fn a_yes_makes_the_part_from_that_view_and_names_what_the_others_show() {
    let plan = answered(&three(), 10.0);
    assert_eq!(plan.sheet.views.len(), 1);
    let will = plan.will.join("; ");
    assert!(
        will.contains("window 1 in the front view, through"),
        "{will}"
    );
    // The thin line is not in the part. The edge shows nothing that is missing.
    let not = plan.not.join("; ");
    assert!(not.contains("what the other views show"), "{not}");
    assert!(not.contains("view 3") && not.contains("{10}"), "{not}");
    assert!(!not.contains("view 2") && !not.contains("{9}"), "{not}");
    // The person has said that all goes through.
    assert!(plan.assumed.iter().all(|a| !a.contains("goes through")));
}

/// Its own edge says that it is no flat plate, and a person new to CAD would say yes too easily.
#[test]
fn beside_a_slot_or_a_hole_from_the_side_nothing_is_asked() {
    let mut slot = three();
    slot.solid.extend([
        [440.0, Y + 45.0, 452.0, Y + 45.0],
        [452.0, Y + 45.0, 452.0, Y + 75.0],
        [440.0, Y + 75.0, 452.0, Y + 75.0],
    ]);
    assert!(asked(&slot).1.is_none());
    let mut hole = three();
    hole.arcs.push([455.0, Y + 60.0, 6.0, 0.0, WHOLE]);
    assert!(asked(&hole).1.is_none());
    // A line that is drawn in pieces ends nowhere inside.
    let mut pieces = three();
    pieces.solid.extend([
        [440.0, Y + 45.0, 452.0, Y + 45.0],
        [452.0, Y + 45.0, 470.0, Y + 45.0],
    ]);
    assert!(asked(&pieces).1.is_some());
    // The other face of the same plate shows its hole and its window too, mirrored.
    let mut back = front();
    back.solid.extend(box_of(440.0, Y, 680.0, Y + 120.0));
    back.solid.extend(box_of(500.0, Y + 45.0, 560.0, Y + 75.0));
    back.arcs.push([620.0, Y + 60.0, 9.0, 0.0, WHOLE]);
    assert!(asked(&back).1.is_some());
}

/// A smaller round inside a larger one is a step or another part: nothing of it would be left in a plate that is cut right through.
#[test]
fn a_round_inside_a_round_is_no_plate_that_is_cut_through() {
    let mut d = front();
    d.arcs.push([X + 60.0, Y + 60.0, 15.0, 0.0, WHOLE]);
    let hole = [X + 60.0, Y + 60.0];
    d.sizes
        .push(round("diameter", 10.0, hole, 15.0, [0.3, 2.4, 4.5]));
    assert!(asked(&d).1.is_none());
}

/// Where a text of the sheet speaks of a depth, not all goes through.
#[test]
fn beside_a_word_about_a_depth_nothing_is_asked() {
    for text in ["BORE DEPTH 5", "BLIND"] {
        let mut file = file(&three());
        assert!(plate_of(&mut file, true).is_some());
        file.texts.push(text.into());
        assert!(plate_of(&mut file, true).is_none(), "{text}");
    }
}

/// The outline is not seen here, only a ring inside of it. A size that goes beyond the ring on both sides says that there is more.
#[test]
fn a_ring_inside_an_outline_that_is_not_seen_is_no_plate() {
    let mut d = Drawing::new();
    let middle = [X + 120.0, Y + 120.0];
    for r in [90.0, 60.0] {
        d.arcs.push([middle[0], middle[1], r, 0.0, WHOLE]);
    }
    let at = [0.3, 2.4, 4.5];
    d.sizes.extend([
        round("diameter", 60.0, middle, 90.0, at),
        round("diameter", 40.0, middle, 60.0, at),
    ]);
    assert!(asked(&d).1.is_some(), "a ring alone can be one");
    d.sizes.push(across(80.0, X, X + 240.0, 420.0));
    assert!(asked(&d).1.is_none());
}

#[test]
fn another_thickness_than_the_edge_shows_is_said() {
    let not = answered(&three(), 5.0).not.join("; ");
    assert!(not.contains("view 2") && not.contains("{9}"), "{not}");
}

#[test]
fn a_window_in_the_only_view_is_asked_about_too() {
    let mut d = front();
    d.thin.push([X, 295.0, X, 305.0]);
    let (_, plate) = asked(&d);
    assert_eq!(plate.expect("a question").thick, None);
    let will = answered(&d, 8.0).will.join("; ");
    assert!(
        will.contains("window 1 in the front view, through"),
        "{will}"
    );
    // How thick it is alone does not say that the window goes through.
    // The lines of one kind only are looked at in another way, and are no less a plate.
    assert!(asked(&front()).1.is_some());
    let mut only = file(&d);
    thick(&mut only, 8.0);
    let why = plan_with(&only, Which::None).err().expect("no part");
    assert_eq!(why.rule, "a window that is not shown to go through");
}

/// One rectangle without a round could also be a turned part from its side.
#[test]
fn a_plate_without_holes_takes_its_thickness() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.thin.push([X + 60.0, Y, X + 60.0, Y + 120.0]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(20.0, X, X + 60.0, 130.0),
    ]);
    let mut file = file(&d);
    file.plate = Some([X + 120.0, Y + 60.0]);
    thick(&mut file, 8.0);
    let plan = plan_with(&file, Which::None).unwrap();
    // The thin line is not cut, and that is said.
    let not = plan.not.join("; ");
    assert!(not.contains("{2}"), "{not}");
}

/// The edge is too thin to be found as a view, or a size goes to a line that is not cut. The person has said what the part is.
#[test]
fn a_size_that_is_not_in_the_plate_is_named_and_stops_nothing() {
    let mut below = front();
    below.sizes.push(down(3.0, Y + 170.0, Y + 179.0, X + 235.0));
    let mut nowhere = front();
    nowhere.sizes.push(Said {
        points: Vec::new(),
        ..across(25.0, X, X + 75.0, 140.0)
    });
    for d in [below, nowhere] {
        let plan = answered(&d, 8.0);
        let not = plan.not.join("; ");
        assert!(not.contains("{9}"), "{not}");
    }
}

#[test]
fn without_the_sizes_of_a_view_nothing_is_asked() {
    let mut d = three();
    // Nobody knows where the hole is, also in a plate, and nobody may measure it.
    d.sizes.remove(3);
    d.sizes.remove(3);
    let mut file = file(&d);
    file.texts.push("DO NOT SCALE".into());
    assert!(plate_of(&mut file, true).is_none_or(|p| !p.whole));
}
