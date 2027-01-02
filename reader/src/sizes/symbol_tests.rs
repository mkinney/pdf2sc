//! Tests of the symbol for the projection, with made-up symbols, holes and title blocks.
//! Provenance: original code.

use super::*;
use crate::Pen;
use crate::Text;
use crate::shapes::Arc;
use std::f64::consts::{PI, TAU};

fn pen(dash: &'static str) -> Pen {
    Pen {
        width: 0.5,
        dash,
        color: None,
    }
}

fn circle(page: &mut Page, centre: Point, radius: f64, dash: &'static str) {
    let arc = Arc {
        centre,
        radius,
        from: 0.0,
        sweep: TAU,
        off: 0.0,
        flat: None,
    };
    page.arcs.push((arc, pen(dash)));
}

/// Lines from each point to the next one.
fn path(page: &mut Page, points: &[Point]) {
    for two in points.windows(2) {
        page.lines.push(([two[0], two[1]], Some(pen("none"))));
    }
}

fn frame(page: &mut Page, [a, b]: [Point; 2]) {
    path(page, &[a, [b[0], a[1]], b, [a[0], b[1]], a]);
}

fn words(page: &mut Page, text: &str, at: Point) {
    page.texts.push(Text {
        text: text.into(),
        at,
        along: [1.0, 0.0],
        width: 5.0 * text.len() as f64,
        height: 8.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    });
}

/// A symbol with its circles at `at`, and a cone whose narrow and wide end are so far away along the paper's `k`.
fn drawn(page: &mut Page, at: Point, k: usize, [narrow, wide]: [f64; 2], dash: &'static str) {
    circle(page, at, 4.0, dash);
    circle(page, at, 8.0, "none");
    let corner = |along: f64, across: f64| {
        let mut out = [at[0] + across, at[1] + across];
        out[k] = at[k] + along;
        out
    };
    let first = corner(narrow, -4.0);
    let others = [corner(wide, -8.0), corner(wide, 8.0), corner(narrow, 4.0)];
    path(page, &[first, others[0], others[1], others[2], first]);
}

fn page(all: &[(usize, [f64; 2])]) -> Page {
    let mut page = Page::default();
    for (i, (k, cone)) in all.iter().enumerate() {
        let at = [200.0, 200.0 * (i + 1) as f64];
        drawn(&mut page, at, *k, *cone, "none");
    }
    page
}

const THIRD: (usize, [f64; 2]) = (0, [16.0, 36.0]);
const FIRST: (usize, [f64; 2]) = (0, [36.0, 16.0]);

/// A block with a hole that has a chamfer around its mouth, seen from above, and its section, which stands below it in the
/// third angle and above it in the first. `leg`: how far the chamfer goes out, and `down`: how deep. The face is in pieces.
fn hole(page: &mut Page, x: f64, third: bool, [radius, leg, down]: [f64; 3]) {
    let at = [x, 300.0];
    frame(page, [[x - 60.0, 260.0], [x + 60.0, 340.0]]);
    circle(page, at, radius, "none");
    circle(page, at, radius + leg, "none");
    let top = if third { 370.0 } else { 170.0 };
    let (floor, end) = (top + 57.0, top + down);
    let wide = radius + leg;
    path(
        page,
        &[
            [x - wide, top],
            [x - 60.0, top],
            [x - 60.0, floor],
            [x + 60.0, floor],
            [x + 60.0, top],
            [x + wide, top],
        ],
    );
    path(page, &[[x - wide, top], [x + wide, top]]);
    path(page, &[[x - radius, end], [x + radius, end]]);
    for side in [-1.0, 1.0] {
        let wall = x + side * radius;
        path(page, &[[x + side * wide, top], [wall, end], [wall, floor]]);
    }
}

/// 10 mm with 2 X 45 degrees at 1:1, a countersink of 60 degrees, and a slender taper, each small enough for a symbol.
const HOLES: [[f64; 3]; 3] = [[14.2, 5.6, 5.6], [8.0, 4.0, 6.9], [8.0, 4.0, 24.0]];

#[test]
fn the_circles_stand_at_the_end_that_they_are_seen_from_or_at_the_other() {
    for (k, cone, says) in [
        (0, [16.0, 36.0], "third"),
        (0, [-16.0, -36.0], "third"),
        (0, [36.0, 16.0], "first"),
        (0, [-36.0, -16.0], "first"),
        (1, [16.0, 36.0], "third"),
        (1, [-16.0, -36.0], "third"),
        (1, [36.0, 16.0], "first"),
        (1, [-36.0, -16.0], "first"),
    ] {
        assert_eq!(symbol(&page(&[(k, cone)])), Some(says), "{k} {cone:?}");
    }
}

#[test]
fn a_symbol_in_a_title_block_with_its_centre_lines_counts() {
    for (shape, says) in [(THIRD, "third"), (FIRST, "first")] {
        let mut page = page(&[shape]);
        frame(&mut page, [[180.0, 185.0], [250.0, 215.0]]);
        frame(&mut page, [[100.0, 185.0], [180.0, 215.0]]);
        path(&mut page, &[[188.0, 200.0], [240.0, 200.0]]);
        path(&mut page, &[[200.0, 188.0], [200.0, 212.0]]);
        words(&mut page, "PROJECTION", [185.0, 183.0]);
        words(&mut page, "SCALE 1:2", [120.0, 205.0]);
        assert_eq!(symbol(&page), Some(says));
    }
}

#[test]
fn a_symbol_may_have_marks_and_pieces_of_its_own() {
    let mut page = page(&[THIRD]);
    let on = |angle: f64| [200.0 + 8.0 * angle.cos(), 200.0 + 8.0 * angle.sin()];
    path(&mut page, &[on(0.3), on(0.5), on(0.7)]);
    path(&mut page, &[[215.0, 199.0], [217.0, 201.0]]);
    path(&mut page, &[[216.0, 198.6], [216.0, 201.4]]);
    // A dash of the centre line that is a filled shape.
    let dash = [
        [222.0, 199.8],
        [228.0, 199.8],
        [228.0, 200.2],
        [222.0, 200.2],
    ];
    page.fills.push(dash.to_vec());
    assert_eq!(symbol(&page), Some("third"));
    page.fills.push(dash.map(|[x, y]| [x, y + 3.0]).to_vec());
    assert_eq!(symbol(&page), None, "an arrow or a letter inside");
}

#[test]
fn a_hole_with_its_section_is_no_symbol() {
    for shape in HOLES {
        for third in [true, false] {
            let mut page = Page::default();
            hole(&mut page, 200.0, third, shape);
            assert_eq!(page.projection(), None, "{shape:?} {third}");
            // The second part of the sheet has no say either, whatever hole it has.
            hole(&mut page, 500.0, third, HOLES[0]);
            assert_eq!(page.projection(), None, "{shape:?} {third}, two parts");
        }
    }
}

#[test]
fn a_hole_takes_nothing_from_a_word_or_a_symbol() {
    for shape in HOLES {
        for (third, own, says) in [(true, THIRD, "third"), (false, FIRST, "first")] {
            let mut page = Page::default();
            hole(&mut page, 200.0, third, shape);
            let mut named = Page::default();
            hole(&mut named, 200.0, third, shape);
            let text = format!("{} ANGLE PROJECTION", says.to_uppercase());
            words(&mut named, &text, [600.0, 500.0]);
            assert_eq!(named.projection(), Some(says), "{shape:?}");
            drawn(&mut page, [703.0, 523.0], own.0, own.1, "none");
            assert_eq!(page.projection(), Some(says), "{shape:?}");
        }
    }
}

#[test]
fn a_word_wins_over_a_symbol() {
    for text in ["THIRD ANGLE PROJECTION", "FIRST ANGLE PROJECTION"] {
        for shape in [THIRD, FIRST] {
            let mut page = page(&[shape]);
            words(&mut page, text, [20.0, 20.0]);
            let says = if text.starts_with('T') {
                "third"
            } else {
                "first"
            };
            assert_eq!(page.projection(), Some(says), "{text} {shape:?}");
            assert!(!page.projection_is_drawn());
        }
    }
    let mut both = page(&[THIRD]);
    assert!(both.projection_is_drawn());
    words(&mut both, "THIRD ANGLE OR FIRST ANGLE", [20.0, 20.0]);
    assert_eq!(both.projection(), None);
}

/// Each of these makes a cone with its circles, which could be a symbol, a view of a part.
#[test]
fn what_belongs_to_a_view_makes_it_no_symbol() {
    type Change = fn(&mut Page);
    let all: [(&str, Change); 11] = [
        ("a wall goes on", |p| {
            path(p, &[[236.0, 208.0], [260.0, 208.0]]);
        }),
        ("an edge between the halves", |p| {
            path(p, &[[212.0, 150.0], [212.0, 250.0]]);
        }),
        ("an extension line", |p| {
            path(p, &[[236.0, 211.0], [236.0, 240.0]]);
        }),
        ("a leader", |p| path(p, &[[207.0, 193.0], [230.0, 150.0]])),
        ("a leader that ends short", |p| {
            path(p, &[[207.0, 190.0], [230.0, 150.0]]);
        }),
        ("a third view", |p| {
            path(p, &[[192.0, 300.0], [208.0, 300.0]]);
        }),
        ("a round in line", |p| {
            circle(p, [320.0, 200.0], 20.0, "none");
        }),
        ("a round close by", |p| {
            circle(p, [215.0, 218.0], 3.0, "none");
        }),
        ("a hole inside", |p| {
            circle(p, [200.0, 200.0], 2.0, "none");
        }),
        ("a size", |p| words(p, "Ø16", [198.0, 189.0])),
        ("a number", |p| words(p, "20", [222.0, 189.0])),
    ];
    for (what, change) in all {
        let mut page = page(&[THIRD]);
        assert_eq!(symbol(&page), Some("third"));
        change(&mut page);
        assert_eq!(symbol(&page), None, "{what}");
    }
    // As steep as a countersink, with nothing around it.
    assert_eq!(symbol(&page(&[(0, [16.0, 22.0])])), None);
    // Too large for a symbol.
    let mut large = page(&[THIRD]);
    for (arc, _) in &mut large.arcs {
        arc.radius *= 5.0;
        arc.centre = arc.centre.map(|n| n * 5.0);
    }
    for n in large.lines.iter_mut().flat_map(|l| &mut l.0).flatten() {
        *n *= 5.0;
    }
    assert_eq!(symbol(&large), None);
}

#[test]
fn what_is_not_clear_says_nothing() {
    // Both symbols, as in a list of what they mean.
    let mut both = page(&[THIRD]);
    drawn(&mut both, [430.0, 370.0], FIRST.0, FIRST.1, "none");
    assert_eq!(symbol(&both), None);
    assert!(both.names_both_angles());
    // In one row each of them is in line with the other, and so neither is one for sure.
    let mut row = page(&[THIRD]);
    assert!(!row.names_both_angles());
    drawn(&mut row, [260.0, 200.0], FIRST.0, FIRST.1, "none");
    assert!(symbols(&row).is_empty() && row.names_both_angles());
    words(&mut row, "THIRD ANGLE PROJECTION", [20.0, 20.0]);
    assert!(!row.names_both_angles(), "a word wins");
    // A circle that is hidden: the eye stands at the wide end.
    let mut hidden = Page::default();
    drawn(&mut hidden, [200.0, 200.0], 0, THIRD.1, "dash");
    assert_eq!(symbol(&hidden), None);
    // Half a circle is none, also when it is there twice, and two halves are one.
    let half = |page: &mut Page| page.arcs.iter_mut().for_each(|a| a.0.sweep = PI);
    let mut halves = page(&[THIRD]);
    half(&mut halves);
    assert_eq!(symbol(&halves), None);
    halves.arcs.extend(halves.arcs.clone());
    assert_eq!(symbol(&halves), None);
    halves.arcs[2..].iter_mut().for_each(|a| a.0.from = PI);
    assert_eq!(symbol(&halves), Some("third"));
    // A cone that lacks a side, and one around its own circles.
    let mut open = page(&[THIRD]);
    open.lines.remove(0);
    assert_eq!(symbol(&open), None);
    assert_eq!(symbol(&page(&[(0, [-16.0, 36.0])])), None);
    // An arrow head pointing at the outer circle along its centre line (as a diameter leader on a tapered pin).
    let mut pin = page(&[THIRD]);
    path(&mut pin, &[[192.0, 200.0], [160.0, 200.0]]);
    pin.fills
        .push(vec![[192.0, 200.0], [185.0, 201.2], [185.0, 198.8]]);
    assert_eq!(symbol(&pin), None);
}

#[test]
fn exact_pdf_stays_strict_and_picture_limits_follow_quality() {
    // The middle of the small circle is off by 0.85 pt: too sloppy for an exact PDF and for a crisp 200 dpi picture,
    // accepted only when the picture's measured uncertainty justifies it.
    let mut p = page(&[THIRD]);
    p.arcs[0].0.centre[0] += 0.85;
    assert_eq!(symbol(&p), None, "exact PDF stays strict at 0.3 pt");

    p.quality = Some(crate::scan::Quality {
        pixel: 0.32,
        blur: 0.33,
        fit: 0.05,
        skew: 0.0,
    });
    assert_eq!(symbol(&p), None, "crisp 200 dpi stays tighter than 0.85 pt");

    p.quality = Some(crate::scan::Quality {
        pixel: 0.67,
        blur: 0.80,
        fit: 0.09,
        skew: 0.0,
    });
    assert_eq!(symbol(&p), Some("third"), "blurry/coarse picture adapts");

    // Exact PDF still rejects a 0.5 pt slant-end gap; a picture accepts a corner trimmed by thinning.
    let mut trimmed = page(&[THIRD]);
    trimmed.lines[0].0[1][0] -= 0.5;
    assert_eq!(symbol(&trimmed), None, "exact PDF rejects 0.5 pt gap");
    trimmed.quality = Some(crate::scan::Quality {
        pixel: 0.44,
        blur: 0.44,
        fit: 0.07,
        skew: 0.0,
    });
    assert_eq!(symbol(&trimmed), Some("third"));
}

/// A picture may have thousands of short lines, by dust or by intent: the search beside each pair of circles stays short,
/// wherever they stand.
#[test]
fn a_crowd_of_lines_does_not_hold_the_search_up() {
    fn short(i: usize, y: f64) -> [Point; 2] {
        let x = 275.0 + 0.005 * i as f64;
        [[x, y], [x, y + 4.0]]
    }
    // Slanted lines from both corners of one wide end.
    fn fan(i: usize) -> [Point; 2] {
        let far = 295.0 + 0.005 * i as f64;
        let [y, to] = [[190.0, 195.0], [210.0, 205.0]][i % 2];
        [[275.0, y], [far, to]]
    }
    fn ends(i: usize) -> [Point; 2] {
        let (x, r) = [(275.0, 10.0), (300.0, 5.0)][i % 2];
        let x = x + 0.002 * i as f64;
        [[x, 200.0 - r], [x, 200.0 + r]]
    }
    type Line = fn(usize) -> [Point; 2];
    let crowds: [(&str, Line); 4] = [
        ("beside the way", |i| short(i, 300.0)),
        ("on the way", |i| short(i, 196.0)),
        ("sides", fan),
        ("ends", ends),
    ];
    for (what, line) in crowds {
        let mut p = Page::default();
        p.quality = Some(crate::scan::Quality {
            pixel: 0.44,
            blur: 0.44,
            fit: 0.07,
            skew: 0.0,
        });
        for i in 0..20 {
            let at = [200.0 + 3.0 * f64::from(i), 200.0];
            circle(&mut p, at, 5.0, "none");
            circle(&mut p, at, 10.0, "none");
        }
        path(&mut p, &[[275.0, 190.0], [275.0, 210.0]]);
        for i in 0..6000 {
            path(&mut p, &line(i));
        }
        let start = std::time::Instant::now();
        assert_eq!(symbol(&p), None, "{what}");
        let took = start.elapsed().as_secs_f64();
        assert!(took < 4.0, "{what}: {took:.1} s");
    }
}
