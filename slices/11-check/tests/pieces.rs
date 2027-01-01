//! Edges that are written as many short pieces which touch, as some programs write a round that is seen from its side: each piece goes on
//! where the last one ended, and there is no gap between them however short they are.
//! Provenance: original code.

mod dashed;

use dashed::{K, sheet, verdict};
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::P2;
use pdf2sc_check::given::{Given, Stroke};
use pdf2sc_check::part::{Body, block, rod};
use pdf2sc_check::verdict::{Finding, State};
use std::f64::consts::PI;

/// Places as a PDF writes them, to a hundredth of a point.
fn written(p: P2) -> P2 {
    p.map(|x| (x * 100.0).round() / 100.0)
}

/// Each straight edge in so many pieces: short at its ends, long in its middle.
fn in_pieces(given: &mut Given, many: u32) {
    let all = std::mem::take(&mut given.strokes);
    for s in all {
        let Path::Line { a, b } = s.path else {
            given.strokes.push(s);
            continue;
        };
        if s.width < 1.0 || !s.dash.is_empty() {
            given.strokes.push(s);
            continue;
        }
        let share = |i: u32| (1.0 - (PI * f64::from(i) / f64::from(many)).cos()) / 2.0;
        let at = |i: u32| written([0, 1].map(|k| a[k] + (b[k] - a[k]) * share(i)));
        given.strokes.extend((0..many).map(|i| Stroke {
            path: Path::Line {
                a: at(i),
                b: at(i + 1),
            },
            ..s.clone()
        }));
    }
}

fn drilled(long: f64) -> Vec<Body> {
    let hole = rod(2, [30.0, 20.0], [12.0, 12.0], 0.0, 50.0, true);
    vec![block(long, 40.0, 50.0), hole]
}

#[test]
fn edges_in_many_pieces_are_edges() {
    let bodies = drilled(90.0);
    for many in [40, 112, 212, 400] {
        let mut given = sheet(&bodies, &bodies, 0.5, false);
        in_pieces(&mut given, many);
        let (found, said) = verdict(&given);
        let lines = found.findings.iter();
        let lines = lines.filter(|f| matches!(f, Finding::Line { .. } | Finding::Unsure { .. }));
        assert_eq!(lines.count(), 0, "{many}: {said}");
        assert_ne!(found.state(), State::Asked, "{many}: {said}");
    }
}

#[test]
fn a_wrong_length_is_a_question_in_pieces_too() {
    for many in [40, 212] {
        let mut given = sheet(&drilled(90.0), &drilled(91.0), 0.5, false);
        in_pieces(&mut given, many);
        let (found, said) = verdict(&given);
        assert_eq!(found.state(), State::Asked, "{many}: {said}");
        // And an edge that is not there.
        let bodies = drilled(90.0);
        let mut given = sheet(&bodies, &bodies, 0.5, false);
        in_pieces(&mut given, many);
        let top = given.views[1].area.top;
        let on_top = |s: &Stroke| {
            [0.0, 1.0]
                .iter()
                .all(|t| (s.path.at(*t)[1] - top).abs() < 0.02)
        };
        let before = given.strokes.len();
        given.strokes.retain(|s| !on_top(s));
        assert!(before - given.strokes.len() > 20 && K > 1.0);
        let (found, said) = verdict(&given);
        assert_eq!(found.state(), State::Asked, "{many}: {said}");
    }
}
