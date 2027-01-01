//! A view that somebody moved a little on the sheet is set in line, with what belongs to it, and that is said (#188). What is not
//! sure to be such a view stays where it is. Then the views are a question, or for a round part, whose end may stand anywhere, a
//! part with that to check (turned_reading.rs). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::build::in_line::set_in_line;
use pdf2sc_plugin::build::turned_reading::ANYWHERE;
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::unusable::Unusable;
use pdf2sc_plugin::{part, table};
use std::f64::consts::TAU;

fn file(d: &Drawing) -> File {
    read(d.file().to_string().as_bytes()).ok().unwrap()
}

fn built(file: File) -> String {
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// A shelf bushing of 24 x 60 mm with a bore of 12, 3 points for a mm: from its side, and its end beside it, `by` points lower and
/// `more` points larger.
fn bushing(by: f64, more: f64) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 174.0, 280.0, 246.0));
    for y in [192.0, 228.0] {
        d.dashed.push([100.0, y, 280.0, y]);
    }
    let middle = [440.0, 210.0 + by];
    d.arcs.push([440.0, middle[1], 36.0 + more, 0.0, TAU]);
    d.arcs.push([440.0, middle[1], 18.0, 0.0, TAU]);
    d.chain.push([395.0, middle[1], 485.0, middle[1]]);
    d.sizes.push(across(60.0, 100.0, 280.0, 280.0));
    let at = [0.3, 2.4, 4.5];
    d.sizes
        .push(round("diameter", 24.0, middle, 36.0 + more, at));
    d.sizes.push(round("diameter", 12.0, middle, 18.0, at));
    d
}

/// A block in three views, the one from its side `by` points out of line.
fn block(by: f64) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(200.0, 250.0, 440.0, 370.0));
    d.solid.extend(box_of(200.0, 100.0, 440.0, 190.0));
    d.solid.extend(box_of(500.0, 250.0 + by, 590.0, 370.0 + by));
    d.sizes.push(across(80.0, 200.0, 440.0, 400.0));
    d.sizes.push(down(40.0, 250.0 + by, 370.0 + by, 620.0));
    d.sizes.push(across(30.0, 500.0, 590.0, 400.0));
    d
}

#[test]
fn a_view_a_little_out_of_line_is_set_in_line_and_named() {
    let right = built(file(&bushing(0.0, 0.0)));
    assert!(right.starts_with("Will be built: "), "{right}");
    for (by, mm) in [(-8.0, "2.8 mm"), (-2.0, "0.7 mm"), (5.0, "1.8 mm")] {
        let as_it_is = built(file(&bushing(by, 0.0)));
        assert!(as_it_is.contains(ANYWHERE), "{as_it_is}");
        let mut moved = file(&bushing(by, 0.0));
        let told = set_in_line(&mut moved);
        assert_eq!(told.len(), 1, "{by}");
        assert!(told[0].contains(mm), "{}", told[0]);
        assert!(told[0].contains("24 mm wide"), "{}", told[0]);
        assert_eq!(built(moved), right, "{by}");
    }
}

#[test]
fn a_view_that_stands_in_line_stays() {
    for by in [0.0, 0.6] {
        assert!(set_in_line(&mut file(&bushing(by, 0.0))).is_empty());
    }
}

#[test]
fn a_view_that_is_farther_off_or_has_another_size_stays() {
    let after = |d: &Drawing| {
        let mut file = file(d);
        assert!(set_in_line(&mut file).is_empty());
        built(file)
    };
    for by in [10.0, -10.0] {
        let told = after(&bushing(by, 0.0));
        assert!(told.contains(ANYWHERE), "{told}");
    }
    // An end that is larger than the part is wide, and a part that is not round.
    for d in [bushing(5.0, 2.0), block(30.0)] {
        let told = after(&d);
        assert!(told.starts_with("The part cannot be built: "), "{told}");
    }
}

#[test]
fn views_that_the_person_chose_stay() {
    let mut file = file(&bushing(5.0, 0.0));
    file.picked = vec![1, 2];
    assert!(set_in_line(&mut file).is_empty());
}

/// Of three views two stand in line: the third one moves to them, not they to it.
#[test]
fn of_three_views_the_one_that_is_off_moves() {
    let mut moved = file(&block(5.0));
    assert_eq!(set_in_line(&mut moved).len(), 1);
    // The size at that view goes with it, and those of the others stay.
    let up_and_down: Vec<f64> = moved.dimensions[1].points.iter().map(|p| p[1]).collect();
    assert_eq!(up_and_down, [250.0, 370.0]);
    assert_eq!(moved.dimensions[0].points[0], [200.0, 400.0]);
    let told = built(moved);
    assert!(told.starts_with("Will be built: "), "{told}");
}

/// A dimension line whose number nobody could read speaks against the view that it is at. It goes with that view.
#[test]
fn a_line_without_a_number_goes_with_its_view() {
    let mut file = file(&bushing(5.0, 0.0));
    file.unread = Some(vec![
        [[500.0, 197.0], [500.0, 233.0]],
        [[60.0, 192.0], [60.0, 228.0]],
    ]);
    assert_eq!(set_in_line(&mut file).len(), 1);
    let ends = file.unread.unwrap();
    assert_eq!(ends[0], [[500.0, 192.0], [500.0, 228.0]]);
    assert_eq!(ends[1], [[60.0, 192.0], [60.0, 228.0]]);
}

/// The same for a size that was found and that no part can go by: a round, or a length that ends at the middle of the view.
#[test]
fn a_size_that_cannot_be_used_goes_with_its_view() {
    let bore = |y: f64| vec![[458.0, y], [440.0, y + 18.0], [422.0, y]];
    let to_the_middle = |y: f64| vec![[500.0, y - 36.0], [500.0, y]];
    let at_the_side = vec![[60.0, 192.0], [60.0, 228.0]];
    let mut file = file(&bushing(5.0, 0.0));
    for (kind, points) in [
        (Kind::Diameter, bore(215.0)),
        (Kind::Length, to_the_middle(215.0)),
        (Kind::Length, at_the_side.clone()),
        (Kind::Length, Vec::new()),
    ] {
        file.unusable.push(Unusable {
            kind,
            text: "1Z".into(),
            value: None,
            points,
            corners: Some([[0.0; 2]; 4]),
        });
    }
    assert_eq!(set_in_line(&mut file).len(), 1);
    // Where its text stands says nothing any more: nobody knows if it belongs to the view that moved.
    assert!(file.unusable.iter().all(|u| u.corners.is_none()));
    let after: Vec<_> = file.unusable.into_iter().map(|u| u.points).collect();
    let right = [bore(210.0), to_the_middle(210.0), at_the_side, Vec::new()];
    assert_eq!(after, right);
}
