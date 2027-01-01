//! Witnesses for the second witness (#323): who may speak for the number of a size, asked for each size and not only for the
//! sheet. The sheets are made up here: the projector draws the part, and each size stands at its place.
//! Provenance: original code.

use pdf2sc_check::check::check;
use pdf2sc_check::compare::Fine;
use pdf2sc_check::draw::{Frame, draw};
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::P2;
use pdf2sc_check::given::{Cut, Given, Kind, Look, Place, Size, Stroke, last_digit};
use pdf2sc_check::part::{Body, Corner, Does, Num, Part, Shape};
use pdf2sc_check::seam::proved;
use pdf2sc_check::verdict::{Finding, Verdict};
use pdf2sc_sheet::Area;

/// So many times each of these sizes.
fn by(sizes: &[(usize, f64)]) -> Num {
    Num {
        rest: 0.0,
        by: sizes.to_vec(),
    }
}

fn size(kind: Kind, words: &str, view: usize, place: Place) -> Size {
    let digits = words.split_once('.').map_or(0, |(_, d)| d.len());
    Size {
        kind,
        value: words.parse().ok(),
        step: 10f64.powi(-(digits as i32)),
        count: 1,
        view,
        place,
        from_nothing: false,
        not_to_scale: false,
        words: words.to_string(),
    }
}

/// The view of a part from one side with its corner 0, 0 at `at`, and room for `wide` by `high` units.
fn look(frame: Frame, scale: f64, at: P2, wide: [f64; 2], high: [f64; 2]) -> Look {
    Look {
        area: Area::of([
            at[0] + scale * wide[0],
            at[1] - scale * high[1],
            at[0] + scale * wide[1],
            at[1] - scale * high[0],
        ]),
        frame,
        scale,
        cut: Cut::Plain,
    }
}

/// The sheet of a part: each view as the pen draws it, and one thin line, so that the edges are known by their pen.
fn sheet(bodies: Vec<Body>, views: &[(Look, P2)], sizes: Vec<Size>) -> Given {
    let mut given = Given {
        part: Part { bodies },
        sizes,
        views: views.iter().map(|v| v.0).collect(),
        strokes: vec![Stroke {
            path: Path::Line {
                a: [20.0, 20.0],
                b: [90.0, 20.0],
            },
            width: 0.35,
            dash: Vec::new(),
        }],
        gaps: Vec::new(),
    };
    let solid = given.part.made(&given.values());
    for (look, at) in views {
        for piece in draw(&solid, &look.frame).pieces {
            let pen = |path: Path| Stroke {
                path,
                width: if piece.seen { 1.4 } else { 0.7 },
                dash: if piece.seen { vec![] } else { vec![4.0, 2.0] },
            };
            given
                .strokes
                .extend(look.paths(*at, &piece.path).into_iter().map(pen));
        }
    }
    given
}

fn marked(verdict: &Verdict, size: usize) -> bool {
    verdict.findings.iter().any(|f| {
        matches!(f, Finding::Coarse { size: s } | Finding::Off { size: s, .. } | Finding::Unproved { size: s } if *s == size)
    })
}

/// A disc with four holes on a circle that is only drawn. Each hole is `rounds` rounds with one middle.
fn disc(rounds: usize) -> Given {
    let mut bodies = vec![Body {
        shape: Shape::Round {
            axis: 2,
            at: [Num::fixed(0.0), Num::fixed(0.0)],
            wide: [by(&[(0, 1.0)]), by(&[(0, 1.0)])],
            from: Num::fixed(0.0),
            to: by(&[(1, 1.0)]),
        },
        does: Does::Add,
    }];
    for (x, y) in [(0.5, 0.0), (0.0, 0.5), (-0.5, 0.0), (0.0, -0.5)] {
        for wide in [3, 4].into_iter().take(rounds) {
            let from = if wide == 3 {
                Num::fixed(0.0)
            } else {
                by(&[(1, 1.0), (5, -1.0)])
            };
            bodies.push(Body {
                shape: Shape::Round {
                    axis: 2,
                    at: [by(&[(2, x)]), by(&[(2, y)])],
                    wide: [by(&[(wide, 1.0)]), by(&[(wide, 1.0)])],
                    from,
                    to: by(&[(1, 1.0)]),
                },
                does: Does::Cut,
            });
        }
    }
    let (above, front) = ([200.0, 200.0], [200.0, 400.0]);
    let round = |middle: P2, wide: f64| Place::Round {
        middle,
        radius: wide / 2.0,
    };
    let hole = [235.0, 200.0];
    let mut sizes = vec![
        size(Kind::Diameter, "100.00", 0, round(above, 100.0)),
        size(
            Kind::Length,
            "12.00",
            1,
            Place::Between {
                from: [250.0, 400.0],
                to: [250.0, 388.0],
                line: [[270.0, 400.0], [270.0, 388.0]],
            },
        ),
        size(Kind::Diameter, "70.00", 0, round(above, 70.0)),
        size(Kind::Diameter, "8.00", 0, round(hole, 8.0)),
    ];
    if rounds == 2 {
        sizes.push(size(Kind::Diameter, "14.00", 0, round(hole, 14.0)));
        sizes.push(size(Kind::Depth, "5.00", 0, round(hole, 14.0)));
    }
    let views = [
        (
            look(Frame::ABOVE, 1.0, above, [-50.0, 50.0], [-50.0, 50.0]),
            above,
        ),
        (
            look(Frame::FRONT, 1.0, front, [-50.0, 50.0], [0.0, 12.0]),
            front,
        ),
    ];
    sheet(bodies, &views, sizes)
}

/// The drill and the counterbore have one middle, so the circle that they lie on says the same thing twice: it is still
/// one size, and no witness for itself. Here a last digit is finer than the sheet can show, so the size keeps its mark.
#[test]
fn a_size_is_no_witness_for_itself() {
    for rounds in [1, 2] {
        let given = disc(rounds);
        let verdict = check(&given, &Fine::default());
        assert!(
            !verdict
                .findings
                .iter()
                .any(|f| matches!(f, Finding::NoPlace { .. } | Finding::Nowhere { .. })),
            "{rounds}: {:?}",
            verdict.findings
        );
        assert_eq!(verdict.others_say(2), None, "{rounds} rounds in each hole");
        assert_eq!(proved(&given, &verdict, 2), None);
        assert!(marked(&verdict, 2), "{rounds}: {:?}", verdict.findings);
    }
}

/// A step of whole mm at 1:5: 14 and 26 are 40 together. `beside`: how far the end of each size lies from its line.
fn step(beside: f64) -> Given {
    step_of(["14", "26", "40"], beside)
}

/// The same with these three numbers.
fn step_of([first, second, both]: [&str; 3], beside: f64) -> Given {
    let place = |words: &str| words.parse::<f64>().unwrap();
    let k = 72.0 / 25.4 / 5.0;
    let zero = Num::fixed(0.0);
    let corner = |x: &Num, z: &Num| Corner {
        at: [x.clone(), z.clone()],
        round: Num::fixed(0.0),
    };
    let (long, middle) = (by(&[(2, 1.0)]), by(&[(0, 1.0)]));
    let (high, low) = (by(&[(3, 1.0)]), by(&[(4, 1.0)]));
    let body = Body {
        shape: Shape::Pushed {
            axis: 1,
            corners: vec![
                corner(&zero, &zero),
                corner(&long, &zero),
                corner(&long, &low),
                corner(&middle, &low),
                corner(&middle, &high),
                corner(&zero, &high),
            ],
            from: zero.clone(),
            to: by(&[(5, 1.0)]),
        },
        does: Does::Add,
    };
    let (front, above) = ([100.0, 200.0], [100.0, 120.0]);
    let along = |words: &str, view: usize, at: P2, a: f64, b: f64| {
        let (a, b) = (at[0] + k * a, at[0] + k * b + beside);
        let place = Place::Between {
            from: [a, at[1]],
            to: [b, at[1]],
            line: [[a, at[1] + 20.0], [b, at[1] + 20.0]],
        };
        size(Kind::Length, words, view, place)
    };
    let up = |words: &str, view: usize, at: P2, b: f64| {
        let (a, b) = (at[1], at[1] - k * b - beside);
        let place = Place::Between {
            from: [at[0], a],
            to: [at[0], b],
            line: [[at[0] - 20.0, a], [at[0] - 20.0, b]],
        };
        size(Kind::Length, words, view, place)
    };
    let sizes = vec![
        along(first, 0, front, 0.0, place(first)),
        along(second, 0, front, place(first), place(both)),
        along(both, 0, front, 0.0, place(both)),
        up("30", 0, front, 30.0),
        up("12", 0, front, 12.0),
        up("20", 1, above, 20.0),
    ];
    let views = [
        (
            look(Frame::FRONT, k, front, [0.0, 40.0], [0.0, 30.0]),
            front,
        ),
        (
            look(Frame::ABOVE, k, above, [0.0, 40.0], [0.0, 20.0]),
            above,
        ),
    ];
    sheet(vec![body], &views, sizes)
}

/// 14 and 26 say that the length is 40. They do not say that it is 41, though whole mm may be rounded: that number keeps
/// its doubt, and as after a scan, where no line can show one mm, it is marked at its place: also where one mm is a little
/// more than the sheet is exact, and the next number would fit the line as well (0.13).
#[test]
fn a_ring_speaks_for_no_number_that_is_one_last_digit_off() {
    for (beside, near) in [(0.0, Fine::default().near), (0.13, 1.5), (0.15, 1.5)] {
        let given = step(beside);
        let verdict = check(
            &given,
            &Fine {
                near,
                ..Fine::default()
            },
        );
        for size in 0..given.sizes.len() {
            let ring = size < 3;
            assert_eq!(
                proved(&given, &verdict, size).is_some(),
                ring,
                "{beside}, {}: {:?}",
                given.sizes[size].words,
                verdict.findings
            );
            // The three others stand alone: only a line can speak for them, and at this scale a scan cannot.
            assert_eq!(marked(&verdict, size), !ring && beside > 0.0);
            for by in [-2.0, -1.0, 1.0, 2.0] {
                let mut wrong = given.clone();
                wrong.sizes[size].value = given.sizes[size].value.map(|v| v + by);
                let verdict = check(
                    &wrong,
                    &Fine {
                        near,
                        ..Fine::default()
                    },
                );
                let about = format!("{beside}, {} {by:+}", given.sizes[size].words);
                assert_eq!(verdict.others_say(size), None, "{about}");
                assert_eq!(proved(&wrong, &verdict, size), None, "{about}");
                assert!(marked(&verdict, size), "{about}: {:?}", verdict.findings);
            }
        }
    }
}

/// The same where the line is not to scale: 14 and 26 are the only witnesses that the length has.
#[test]
fn a_length_that_is_not_to_scale_needs_a_ring_that_fits_it() {
    let mut given = step(0.0);
    given.sizes[2].not_to_scale = true;
    let unproved = |given: &Given| {
        let verdict = check(
            given,
            &Fine {
                near: 1.5,
                ..Fine::default()
            },
        );
        verdict.findings.contains(&Finding::Unproved { size: 2 })
    };
    assert!(!unproved(&given));
    given.sizes[2].value = Some(41.0);
    assert!(unproved(&given));
}

/// A doubt is closed only by the same number. 14.4 and 26 say 40.4: a 40 beside them may be rounded, so nothing contradicts it, but it
/// may also have lost its decimal, and that is what the doubt asks.
#[test]
fn a_number_that_is_only_near_closes_no_doubt() {
    for (length, value, witness, closes) in [
        ("40.4", 40.4, true, true),
        ("40,4", 40.4, true, true),
        ("40", 40.0, true, false),
        ("40,3", 40.3, false, false),
    ] {
        let mut given = step_of(["14.4", "26", "40.4"], 0.0);
        given.sizes[2].value = Some(value);
        given.sizes[2].step = last_digit(length, value);
        let fine = Fine {
            near: 1.5,
            ..Fine::default()
        };
        let verdict = check(&given, &fine);
        let found = &verdict.findings;
        assert!(
            !found
                .iter()
                .any(|f| matches!(f, Finding::Contradict { .. })),
            "{length}: {found:?}"
        );
        assert_eq!(
            verdict.others_say(2).is_some(),
            witness,
            "{length}: {found:?}"
        );
        assert!(
            ![0, 1].iter().any(|n| verdict.marked_at(*n)),
            "{length}: {found:?}"
        );
        assert_eq!(
            proved(&given, &verdict, 2).is_some(),
            closes,
            "{length}: {found:?}"
        );
    }
}

/// A size from a line where the part has nothing: only that the part has nothing there is no finding, and a wrong number is one (#383).
#[test]
fn a_size_from_nothing_is_still_held_against_its_line() {
    for (words, from_nothing, right) in [
        ("35.00", false, Finding::NoPlace { size: 4 }),
        ("35.00", true, Finding::NoWord { size: 4 }),
        (
            "35.40",
            true,
            Finding::Off {
                size: 4,
                line: 35.0,
            },
        ),
    ] {
        let mut given = disc(1);
        let [from, to] = [[215.0, 200.0], [250.0, 200.0]];
        let line = [[215.0, 130.0], [250.0, 130.0]];
        let its = size(Kind::Length, words, 0, Place::Between { from, to, line });
        given.sizes.push(Size {
            from_nothing,
            ..its
        });
        let all = check(&given, &Fine::default()).findings;
        assert!(all.contains(&right), "{words}: {all:?}");
        let says = all.contains(&Finding::NoPlace { size: 4 });
        assert_eq!(says, !from_nothing, "{words}: {all:?}");
    }
}
