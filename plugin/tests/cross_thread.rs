//! The note of a thread beside a hole across a pin that has no size (#378): it is not given to that hole when a bore that has its size can
//! be the one that it is about. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, round};
use common::told;
use std::f64::consts::TAU;

const M: f64 = 210.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A pin of 40 x 80 mm, 3 points for a mm, with a hole of 5 mm across it that has no size, and a bore so wide through it. `M6 THRU` stands
/// at the bore.
fn pin(bore: f64) -> Drawing {
    let mut d = Drawing::new();
    let r = 1.5 * bore;
    d.solid.extend(box_of(100.0, M - 60.0, 340.0, M + 60.0));
    d.dashed
        .extend([-r, r].map(|y| [100.0, M + y, 340.0, M + y]));
    d.arcs.push([250.0, M, 7.5, 0.0, TAU]);
    d.arcs.extend([60.0, r].map(|r| [500.0, M, r, 0.0, TAU]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        across(50.0, 100.0, 250.0, 320.0),
        round("diameter", 40.0, [500.0, M], 60.0, ALL),
        round("diameter", bore, [500.0, M], r, ALL).words("THRU"),
    ]);
    d.notes
        .push(("M6 THRU", "thread", [500.0 + r + 8.0, M - r - 8.0]));
    d
}

/// The same pin without the bore, 40 mm long, and from there on 5.5 mm wide: that is no hole. Only the view from the side.
fn thin_end() -> Drawing {
    let mut d = pin(5.5);
    d.dashed.clear();
    d.arcs.truncate(1);
    d.solid.clear();
    d.arcs[0][0] = 160.0;
    d.solid.extend(box_of(100.0, M - 60.0, 220.0, M + 60.0));
    d.solid
        .extend([-8.25, 8.25].map(|y| [220.0, M + y, 340.0, M + y]));
    d.solid.push([340.0, M - 8.25, 340.0, M + 8.25]);
    d.sizes.truncate(1);
    d.sizes.extend([
        across(40.0, 100.0, 220.0, 310.0),
        across(20.0, 100.0, 160.0, 320.0),
        round("diameter", 40.0, [130.0, M], 60.0, ALL),
        round("diameter", 5.5, [280.0, M], 8.25, ALL),
    ]);
    d.notes[0].2 = [170.0, M - 20.0];
    d
}

#[test]
fn an_outside_diameter_is_no_hole_of_the_note() {
    let text = told(&thin_end().file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(
        text.contains("thread_m6x1_drill (Ø5.00 mm) across the axis"),
        "{text}"
    );
}

#[test]
fn the_note_of_a_bore_is_not_given_to_a_hole_without_a_size() {
    // The bore can not be the one of this thread.
    let text = told(&pin(20.0).file());
    assert!(text.contains("for the thread M6x1, drilled"), "{text}");
    let text = told(&pin(5.5).file());
    assert!(text.starts_with("The part cannot be built"), "{text}");
}
