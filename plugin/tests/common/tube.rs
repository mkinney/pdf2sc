//! A tube and a square tube with holes across them, 3 points for a mm. All made up.
//! Provenance: original code.

use super::sheet::{Drawing, across, box_of, down, round};
use std::f64::consts::TAU;

pub const M: f64 = 210.0;
pub const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// The left end of the view from the side, and the middle of the view of the end.
pub const LEFT: f64 = 100.0;
pub const END: f64 = 500.0;
/// The middle of the view from above.
pub const TOP: f64 = 80.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Body {
    /// 40 mm wide, 80 mm long, 3 points for a mm, with a bore of 24 mm, or a window of 24 x 24 mm.
    Tube,
    Square,
}

/// A hole so far from the left end, how many walls it goes through, and the word at its own size.
pub type Hole = (f64, usize, Option<&'static str>);

/// `end`, `above`: whether the view of the end and one from above show the walls of the holes; without `above` there is no such view.
pub fn hollow(body: Body, holes: &[Hole], end: bool, above: bool) -> Drawing {
    hollow_with(6.0, body, holes, end, above)
}

/// The same with holes that are so many mm wide.
pub fn hollow_with(wide: f64, body: Body, holes: &[Hole], end: bool, above: bool) -> Drawing {
    let radius = 1.5 * wide;
    let mut d = Drawing::new();
    d.solid
        .extend(box_of(LEFT, M - 60.0, LEFT + 240.0, M + 60.0));
    d.dashed
        .extend([-36.0, 36.0].map(|y| [LEFT, M + y, LEFT + 240.0, M + y]));
    d.sizes.push(across(80.0, LEFT, LEFT + 240.0, 300.0));
    if body == Body::Tube {
        d.arcs.extend([60.0, 36.0].map(|r| [END, M, r, 0.0, TAU]));
        d.sizes.extend([
            round("diameter", 40.0, [END, M], 60.0, ALL),
            round("diameter", 24.0, [END, M], 36.0, ALL),
        ]);
    } else {
        for r in [60.0, 36.0] {
            d.solid.extend(box_of(END - r, M - r, END + r, M + r));
        }
        d.sizes.extend([
            down(40.0, M - 60.0, M + 60.0, 60.0),
            across(40.0, END - 60.0, END + 60.0, 300.0),
            down(8.0, M - 60.0, M - 36.0, 580.0),
            down(8.0, M + 36.0, M + 60.0, 580.0),
            across(8.0, END - 60.0, END - 36.0, 290.0),
            across(8.0, END + 36.0, END + 60.0, 290.0),
            down(20.0, M - 60.0, M, 70.0),
        ]);
    }
    if above {
        d.solid
            .extend(box_of(LEFT, TOP - 60.0, LEFT + 240.0, TOP + 60.0));
        d.dashed
            .extend([-36.0, 36.0].map(|y| [LEFT, TOP + y, LEFT + 240.0, TOP + y]));
    }
    // Where the walls of a hole begin and end, from the middle of the part. In the view of the end a round body is less deep there.
    let chord = |r: f64| match body {
        Body::Tube => (r * r - radius * radius).max(0.0).sqrt(),
        // Beside the window there is material from side to side.
        Body::Square if radius > 36.0 && r == 36.0 => 0.0,
        Body::Square => r,
    };
    for (at, walls, words) in holes {
        let x = LEFT + 3.0 * at;
        d.arcs.push([x, M, radius, 0.0, TAU]);
        if let Some(words) = words {
            d.sizes
                .push(round("diameter", wide, [x, M], radius, ALL).words(words));
        }
        d.sizes.push(across(*at, LEFT, x, 320.0 + at));
        for side in [1.0, -1.0].into_iter().take(*walls) {
            for off in [-radius, radius] {
                if end {
                    // The eye of the view from the side is at the left of the view of the end.
                    let [a, b] = [36.0, 60.0].map(|r| END - side * chord(r));
                    d.dashed.push([a, M + off, b, M + off]);
                }
                if above {
                    let [a, b] = [36.0, 60.0].map(|r| TOP + side * r);
                    d.dashed.push([x + off, a, x + off, b]);
                }
            }
        }
    }
    d
}

pub const THRU: Option<&str> = Some("THRU");
