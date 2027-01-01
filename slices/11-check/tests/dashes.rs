//! Dashes that are lines of their own, in the pen of the sizes and in any width up to that of the edges, are hidden lines and no
//! edges (dashes.rs).
//! Provenance: original code.

mod dashed;

use dashed::{NEAR, PENS, edges, holes, sheet, verdict};
use pdf2sc_check::dashes::put_together;
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::FULL;
use pdf2sc_check::given::Stroke;
use pdf2sc_check::part::{block, rod};
use pdf2sc_check::verdict::{Finding, State, Weight};

/// A hidden line that is not the part's own is a question by a thin pen. By one as wide as the edges it is a mark: the pen does not say
/// for sure that these are dashes (decision 319).
#[test]
fn a_wrong_depth_is_a_question_by_a_thin_pen_and_a_mark_by_a_wide_one() {
    let blind = |to: f64| {
        vec![
            block(90.0, 40.0, 50.0),
            rod(2, [30.0, 20.0], [10.0, 10.0], to, 50.0, true),
        ]
    };
    for (drawn, part) in [(28.0, 20.0), (20.0, 28.0), (28.0, 0.0), (0.0, 28.0)] {
        for share in PENS {
            let (verdict, said) = verdict(&sheet(&blind(drawn), &blind(part), share, true));
            let wanted = if share < 0.8 {
                State::Asked
            } else {
                State::Marked
            };
            assert_eq!(
                verdict.state(),
                wanted,
                "{drawn} for {part}, {share}: {said}"
            );
            let unsure = |f: &Finding| matches!(f, Finding::Unsure { .. });
            assert_eq!(verdict.of(Weight::Mark).any(unsure), share >= 0.8, "{said}");
        }
    }
}

/// The strokes of a middle line, long and short by turns, are no edges and no hidden line.
#[test]
fn a_middle_line_of_strokes_is_neither_an_edge_nor_hidden() {
    let bodies = &holes()[0].1;
    let mut given = sheet(bodies, bodies, 1.0, true);
    let mut x = 95.0;
    for (i, long) in [10.0, 2.0].into_iter().cycle().take(37).enumerate() {
        let path = Path::Line {
            a: [x, 440.0],
            b: [x + long, 440.0],
        };
        assert!(i < 40);
        given.strokes.push(Stroke {
            path,
            width: 1.0,
            dash: vec![],
        });
        x += long + 2.0;
    }
    let (verdict, said) = verdict(&given);
    assert_ne!(verdict.state(), State::Asked, "{said}");
    let as_hidden = ["hidden line that", "where the part has no hidden"];
    assert!(!as_hidden.iter().any(|w| said.contains(w)), "{said}");
    let whole = sheet(bodies, bodies, 1.0, false);
    assert_eq!(edges(&given), edges(&whole));
}

/// Dashes on a round, as arcs or as short lines, drawn either way about: one dashed circle.
#[test]
fn dashes_on_a_round_are_one_circle_and_the_way_of_a_dash_does_not_matter() {
    let look = sheet(&holes()[0].1, &[], 1.0, true).views[0];
    let circle = Path::Arc {
        c: [200.0, 420.0],
        r: 24.0,
        from: 0.3,
        sweep: FULL,
    };
    let n = (circle.long() / 6.0).round() as u32;
    for in_lines in [false, true] {
        let mut strokes = Vec::new();
        for i in 0..n {
            let begin = 0.3 + FULL * f64::from(i) / f64::from(n);
            let sweep = if i % 3 == 0 { -4.0 / 24.0 } else { 4.0 / 24.0 };
            let begin = if sweep < 0.0 { begin - sweep } else { begin };
            let path = Path::Arc {
                c: [200.0, 420.0],
                r: 24.0,
                from: begin,
                sweep,
            };
            let pieces = if in_lines {
                let at = |j: u32| path.at(f64::from(j) / 4.0);
                (0..4)
                    .map(|j| Path::Line {
                        a: at(j),
                        b: at(j + 1),
                    })
                    .collect()
            } else {
                vec![path]
            };
            strokes.extend(pieces.into_iter().map(|path| Stroke {
                path,
                width: 1.0,
                dash: vec![],
            }));
        }
        let (out, gaps) = put_together(strokes, &[look], 1.0, NEAR);
        assert_eq!(out.len(), 1, "{in_lines}: {out:?}");
        assert!(
            !out[0].dash.is_empty() && gaps[0] > 1.5 && gaps[0] < 2.5,
            "{gaps:?}"
        );
        let Path::Arc { c, r, sweep, .. } = out[0].path else {
            panic!("{:?}", out[0])
        };
        assert!((c[0] - 200.0).abs() < 0.1 && (r - 24.0).abs() < 0.1 && sweep.abs() > FULL - 1e-6);
    }
}
