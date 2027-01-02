//! A picture of a round part beside its views has ellipses for its circles, and no straight edge that runs aslant. It is left out by
//! itself and named, as the picture of a block (several.rs) is (#201). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, ring};
use pdf2sc_plugin::build::small_sides::small;
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_plugin::{part, table};
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_2;

const LEFT_OUT: &str = "a picture of the part, seen aslant";

fn told(d: &Drawing) -> String {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// A whole ellipse in 32 steps, as the reader makes them from a curve. `turn`: the way of its long side, in radians.
fn ellipse(x: f64, y: f64, long: f64, short: f64, turn: f64) -> Vec<[f64; 4]> {
    let at = |i: u32| {
        let t = f64::from(i) * std::f64::consts::TAU / 32.0;
        let (a, b) = (long * t.cos(), short * t.sin());
        let (c, s) = (turn.cos(), turn.sin());
        [x + a * c - b * s, y + a * s + b * c]
    };
    let step = |i: u32| [at(i)[0], at(i)[1], at(i + 1)[0], at(i + 1)[1]];
    (0..32).map(step).collect()
}

/// The ring with these beside its views.
fn with(ovals: &[Vec<[f64; 4]>]) -> Drawing {
    let mut d = ring(None);
    d.solid.extend(ovals.concat());
    d
}

/// Its outside, and two bolt holes in it.
fn aslant() -> [Vec<[f64; 4]>; 3] {
    [
        ellipse(300.0, 480.0, 50.0, 30.0, 0.5),
        ellipse(275.0, 466.0, 5.0, 3.0, 0.5),
        ellipse(325.0, 494.0, 5.0, 3.0, 0.5),
    ]
}

#[test]
fn a_picture_of_a_round_part_is_left_out_and_named() {
    let alone = told(&ring(None));
    assert!(alone.starts_with("Will be built: "), "{alone}");
    let text = told(&with(&aslant()));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(LEFT_OUT), "{text}");
}

/// The same in so many steps, each rounded as a file has it, in the other order, and every third one the other way round.
fn fine(x: f64, y: f64, long: f64, short: f64, turn: f64, many: u32) -> Vec<[f64; 4]> {
    let at = |i: u32| {
        let t = f64::from(i % many) * std::f64::consts::TAU / f64::from(many);
        let (a, b) = (long * t.cos(), short * t.sin());
        let (c, s) = (turn.cos(), turn.sin());
        [x + a * c - b * s, y + a * s + b * c].map(|v| (v * 1000.0).round() / 1000.0)
    };
    let step = |i: u32| {
        let (a, b) = if i.is_multiple_of(3) {
            (at(i + 1), at(i))
        } else {
            (at(i), at(i + 1))
        };
        [a[0], a[1], b[0], b[1]]
    };
    (0..many).rev().map(step).collect()
}

#[test]
fn a_picture_in_very_short_strokes_is_known_too() {
    for (many, turn) in [(128, 0.5), (256, 0.0), (400, 2.1)] {
        let [a, b] = [25.0 * f64::cos(turn), 25.0 * f64::sin(turn)];
        let text = told(&with(&[
            fine(300.0, 480.0, 50.0, 30.0, turn, many),
            fine(300.0 - a, 480.0 - b, 5.0, 3.0, turn, many),
            fine(300.0 + a, 480.0 + b, 5.0, 3.0, turn, many),
        ]));
        assert!(text.starts_with("Will be built: "), "{many}: {text}");
        assert!(text.contains(LEFT_OUT), "{many}: {text}");
    }
    // One alone can still be the form of a part.
    let text = told(&with(&[fine(300.0, 480.0, 50.0, 30.0, 0.5, 256)]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains(LEFT_OUT), "{text}");
}

#[test]
fn the_steps_of_a_picture_are_no_small_sides() {
    // A pin that stands, seen from above its end: each ellipse lies level, and its flattest steps rise by less than half a point.
    let low = ellipse(300.0, 530.0, 40.0, 24.0, 0.0);
    let mut pin = ellipse(300.0, 480.0, 40.0, 24.0, 0.0);
    pin.extend(low.into_iter().filter(|l| l[1].min(l[3]) > 529.9));
    pin.extend([260.0, 340.0].map(|x| [x, 480.0, x, 530.0]));
    let d = with(&[pin]);
    let text = told(&d);
    assert!(text.contains(LEFT_OUT), "{text}");
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    assert!(small(&file).is_none());
}

#[test]
fn a_picture_in_line_with_the_middle_of_a_round_view_is_one() {
    // Below the end view, whose middle is at 440, and much narrower than it.
    let text = told(&with(&[
        ellipse(440.0, 480.0, 50.0, 30.0, 0.5),
        ellipse(415.0, 466.0, 5.0, 3.0, 0.5),
        ellipse(465.0, 494.0, 5.0, 3.0, 0.5),
    ]));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(LEFT_OUT), "{text}");
}

#[test]
fn an_oval_that_may_be_a_view_is_no_picture() {
    let [outside, hole, _] = aslant();
    // One oval can be the form of a part, also with a second edge around the same middle, and with one that lies another way.
    let edge = ellipse(300.0, 480.0, 40.0, 24.0, 0.5);
    let across_it = ellipse(275.0, 466.0, 5.0, 3.0, 2.0);
    for shape in [
        vec![outside.clone()],
        vec![outside.clone(), edge],
        vec![outside.clone(), across_it],
    ] {
        let text = told(&with(&shape));
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(!text.contains(LEFT_OUT), "{text}");
    }
    // A size belongs to it.
    let mut d = with(&[outside, hole]);
    let [low, high] = [250.0, 350.0];
    d.sizes.push(across(33.0, low, high, 540.0));
    d.sizes.push(down(20.0, 450.0, 510.0, 230.0));
    let text = told(&d);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_view_with_two_oval_windows_is_no_picture() {
    // A flange that stands aslant on a plate, seen from the side: its two round holes are ellipses. No size is at it.
    let mut d = with(&aslant()[1..]);
    d.solid.extend(box_of(240.0, 440.0, 360.0, 520.0));
    let text = told(&d);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains(LEFT_OUT), "{text}");
}

fn sketches(file: &Value) -> usize {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    Sketches::new(&file, false).map_or(0, |s| s.count())
}

#[test]
fn a_view_with_ellipses_keeps_its_sketch() {
    // The ring has two views, and a picture beside them gives no sketch.
    assert_eq!(sketches(&ring(None).file()), 2);
    let mut d = with(&aslant());
    assert_eq!(sketches(&d.file()), 2);
    // A size belongs to it.
    d.sizes.push(across(33.0, 250.0, 350.0, 540.0));
    d.sizes.push(down(20.0, 450.0, 510.0, 230.0));
    assert_eq!(sketches(&d.file()), 3);
    // It is as wide as the end view, and stands below it.
    let wide = [
        ellipse(440.0, 420.0, 97.5, 58.5, 0.5),
        ellipse(400.0, 398.0, 5.0, 3.0, 0.5),
        ellipse(480.0, 442.0, 5.0, 3.0, 0.5),
    ];
    assert_eq!(sketches(&with(&wide).file()), 3);
}

#[test]
fn the_only_view_keeps_its_sketch() {
    // Beside it stand the lines of a size, as wide as the outline: they are no view.
    let mut d = with(&aslant());
    d.solid.drain(..4);
    d.arcs.clear();
    d.solid.extend([
        [100.0, 150.0, 200.0, 150.0],
        [100.0, 135.0, 100.0, 165.0],
        [200.0, 135.0, 200.0, 165.0],
    ]);
    let mut file = d.file();
    file["dimensions"] = json!([]);
    assert_eq!(sketches(&file), 1);
}

#[test]
fn a_scroll_is_looked_at_and_ends_soon() {
    // 40 quarter arcs, each 1 point wider than the one before, around a hub. Without a limit this takes minutes.
    let mut d = ring(None);
    let mut c = [300.0, 480.0];
    d.arcs.push([c[0], c[1], 6.0, 0.0, 4.0 * FRAC_PI_2]);
    for i in 0..40 {
        let from = f64::from(i) * FRAC_PI_2;
        d.arcs
            .push([c[0], c[1], 10.0 + f64::from(i), from, FRAC_PI_2]);
        let end = from + FRAC_PI_2;
        c = [c[0] - end.cos(), c[1] - end.sin()];
    }
    let text = told(&d);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains(LEFT_OUT), "{text}");
}
