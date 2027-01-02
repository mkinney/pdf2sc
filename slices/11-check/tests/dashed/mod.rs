//! Sheets whose hidden lines are drawn as one dashed line or as dashes that are lines of their own, in a pen as wide as wanted.
//! Provenance: original code; the sheets are made up here, drawn by the projector of this slice.

// Each test file takes what it needs of this.
#![allow(dead_code)]

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::dashes::put_together;
use pdf2sc_check::draw::{Frame, draw};
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::P2;
use pdf2sc_check::given::{Cut, Given, Kind, Look, Place, Size, Stroke};
use pdf2sc_check::ink::ink;
use pdf2sc_check::part::{Body, Part, block, rod};
use pdf2sc_check::verdict::Verdict;
use pdf2sc_sheet::Area;

/// The pen of the dashes and of the lines of the sizes, as a share of the edges.
pub const PENS: [f64; 5] = [0.35, 0.79, 0.81, 0.9, 1.0];
pub const NEAR: f64 = 0.7;
/// Points for one mm.
pub const K: f64 = 72.0 / 25.4;
pub const VIEWS: [(Frame, P2, usize); 3] = [
    (Frame::FRONT, [100.0, 500.0], 2),
    (Frame::ABOVE, [100.0, 250.0], 1),
    (Frame::RIGHT, [500.0, 500.0], 2),
];

/// The strokes of a hidden line: 4 points and a gap of 2, each dash for itself, or the whole.
pub fn hidden(path: Path, width: f64, own: bool) -> Vec<Stroke> {
    if own {
        return dashes(path, width, &[4.0, 2.0]);
    }
    let dash = vec![4.0, 2.0];
    vec![Stroke { path, width, dash }]
}

/// A dashed line with each dash for itself. `pattern`: a dash, a gap, and so on.
pub fn dashes(path: Path, width: f64, pattern: &[f64]) -> Vec<Stroke> {
    let long = path.long();
    let piece = |from: f64, to: f64| match path {
        Path::Line { .. } => Path::Line {
            a: path.at(from / long),
            b: path.at(to / long),
        },
        Path::Arc {
            c,
            r,
            from: begin,
            sweep,
        } => Path::Arc {
            c,
            r,
            from: begin + from / long * sweep,
            sweep: (to - from) / long * sweep,
        },
    };
    let (mut out, mut at) = (Vec::new(), 0.0);
    for (i, step) in pattern.iter().cycle().enumerate() {
        if at >= long {
            break;
        }
        if i % 2 == 0 {
            out.push(Stroke {
                path: piece(at, (at + step).min(long)),
                width,
                dash: vec![],
            });
        }
        at += step;
    }
    out
}

/// The sheet of these bodies in three views, with the lines of two sizes; `part`: what is held against it.
pub fn sheet(drawn: &[Body], part: &[Body], share: f64, own: bool) -> Given {
    let solid = Part {
        bodies: drawn.to_vec(),
    }
    .made(&[]);
    let mut given = Given {
        part: Part {
            bodies: part.to_vec(),
        },
        ..Given::default()
    };
    for (frame, at, up) in VIEWS {
        let [wide, high] = [
            if frame == Frame::RIGHT { 40.0 } else { 90.0 },
            [0.0, 40.0, 50.0][up],
        ];
        let look = Look {
            area: Area::of([at[0], at[1] - K * high, at[0] + K * wide, at[1]]),
            frame,
            scale: K,
            cut: Cut::Plain,
        };
        given.views.push(look);
        for piece in draw(&solid, &frame).pieces {
            for path in look.paths(at, &piece.path) {
                let full = Stroke {
                    path,
                    width: 1.0,
                    dash: vec![],
                };
                given.strokes.extend(if piece.seen {
                    vec![full]
                } else {
                    hidden(path, share, own)
                });
            }
        }
        let (a, b) = ([at[0], at[1] + 30.0], [at[0] + K * wide, at[1] + 30.0]);
        let path = Path::Line { a, b };
        given.strokes.push(Stroke {
            path,
            width: share,
            dash: vec![],
        });
        given.sizes.push(Size {
            kind: Kind::Length,
            value: Some(wide),
            step: 0.01,
            count: 1,
            view: given.views.len() - 1,
            place: Place::Between {
                from: [a[0], at[1]],
                to: [b[0], at[1]],
                line: [a, b],
            },
            from_nothing: false,
            not_to_scale: false,
            words: format!("{wide}.00"),
        });
    }
    given
}

pub fn verdict(given: &Given) -> (Verdict, String) {
    let verdict = check(given, &Fine::default());
    let said = words(given, &verdict).join(" ");
    (verdict, said)
}

/// The edges of each view, as the check has them.
pub fn edges(given: &Given) -> Vec<Vec<Path>> {
    let (strokes, _) = put_together(given.strokes.clone(), &given.views, 1.0, NEAR);
    let of = |look: &Look| ink(&strokes, &given.sizes, look, 1.0).thick;
    given.views.iter().map(of).collect()
}

pub fn holes() -> Vec<(&'static str, Vec<Body>)> {
    let with = |more: Vec<Body>| [vec![block(90.0, 40.0, 50.0)], more].concat();
    vec![
        (
            "a through hole",
            with(vec![rod(2, [30.0, 20.0], [10.0, 10.0], 0.0, 50.0, true)]),
        ),
        (
            "a blind hole",
            with(vec![rod(2, [30.0, 20.0], [10.0, 10.0], 28.0, 50.0, true)]),
        ),
        (
            "a hole from below",
            with(vec![rod(2, [30.0, 20.0], [12.0, 12.0], 0.0, 20.0, true)]),
        ),
        (
            "a shallow hole of two dashes",
            with(vec![
                rod(2, [30.0, 20.0], [14.0, 14.0], 46.8, 50.0, true),
                rod(2, [60.0, 20.0], [14.0, 14.0], 46.8, 50.0, true),
            ]),
        ),
        (
            "a thin row of holes",
            with(
                (0..6)
                    .map(|i| {
                        rod(
                            1,
                            [12.0 + 13.0 * f64::from(i), 25.0],
                            [6.0, 6.0],
                            0.0,
                            40.0,
                            true,
                        )
                    })
                    .collect(),
            ),
        ),
    ]
}
