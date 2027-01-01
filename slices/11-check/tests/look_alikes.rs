//! What only looks like dashes, a row of equal ribs, teeth or slots or a short step, stays an edge beside dashes that are lines of
//! their own (dashes.rs): a right part is no question, and one without them is found.
//! Provenance: original code.

mod dashed;

use dashed::{PENS, edges, holes, sheet, verdict};
use pdf2sc_check::compare::Which;
use pdf2sc_check::part::{Body, Corner, Does, Num, Shape, block};
use pdf2sc_check::verdict::{Finding, State, Verdict};

/// A block of 90 x 40 x 50 mm whose front view has these corners on its upper side, from the right to the left.
fn with_top(top: &[[f64; 3]]) -> Vec<Body> {
    let corners = [&[[0.0, 0.0, 0.0], [90.0, 0.0, 0.0]], top].concat();
    let corner = |[x, z, round]: [f64; 3]| Corner {
        at: [Num::fixed(x), Num::fixed(z)],
        round: Num::fixed(round),
    };
    vec![Body {
        shape: Shape::Pushed {
            axis: 1,
            corners: corners.into_iter().map(corner).collect(),
            from: Num::fixed(0.0),
            to: Num::fixed(40.0),
        },
        does: Does::Add,
    }]
}

/// `n` ribs or slots, each as wide as this with this much between them, whose top is at one height and whose floor at the other.
fn row_of(n: u32, [wide, between]: [f64; 2], [top, floor]: [f64; 2]) -> Vec<Body> {
    let mut all = vec![[90.0, floor, 0.0]];
    for i in (0..n).rev() {
        let x = 20.0 + (wide + between) * f64::from(i);
        all.extend(
            [[x + wide, floor], [x + wide, top], [x, top], [x, floor]].map(|[x, z]| [x, z, 0.0]),
        );
    }
    all.push([0.0, floor, 0.0]);
    with_top(&all)
}

/// Slots with round ends right through the block, one behind the other in one line.
fn round_slots(n: u32) -> Vec<Body> {
    let mut all = vec![block(90.0, 40.0, 50.0)];
    let corner = |x: f64, z: f64| Corner {
        at: [Num::fixed(x), Num::fixed(z)],
        round: Num::fixed(2.0),
    };
    all.extend((0..n).map(|i| {
        let x = 10.0 + 14.0 * f64::from(i);
        Body {
            shape: Shape::Pushed {
                axis: 1,
                corners: vec![
                    corner(x, 20.0),
                    corner(x + 9.0, 20.0),
                    corner(x + 9.0, 24.0),
                    corner(x, 24.0),
                ],
                from: Num::fixed(0.0),
                to: Num::fixed(40.0),
            },
            does: Does::Cut,
        }
    }));
    all
}

/// What looks like dashes and is drawn in full lines.
fn look_alikes() -> Vec<(&'static str, Vec<Body>)> {
    vec![
        ("equal ribs", row_of(6, [4.0, 3.0], [50.0, 44.0])),
        (
            "equal teeth, as small as dashes",
            row_of(9, [1.4, 0.7], [50.0, 49.0]),
        ),
        ("equal slots", row_of(6, [3.0, 4.0], [42.0, 50.0])),
        ("equal slots with round ends", round_slots(5)),
        (
            "a small step",
            with_top(&[
                [90.0, 48.5, 0.0],
                [78.0, 48.5, 0.0],
                [78.0, 50.0, 0.0],
                [0.0, 50.0, 0.0],
            ]),
        ),
    ]
}

fn missed(verdict: &Verdict) -> Vec<Finding> {
    let is = |f: &&Finding| matches!(f, Finding::Line { odd, .. } if odd.which == Which::PartSeen);
    verdict.findings.iter().filter(is).cloned().collect()
}

/// A right part is no question in any pen, and its edges are those of the sheet with dashed lines in one piece.
#[test]
fn a_right_part_with_dashes_of_their_own_is_no_question_in_any_pen() {
    for (name, bodies) in holes().into_iter().chain(look_alikes()) {
        for share in PENS {
            for own in [false, true] {
                let given = sheet(&bodies, &bodies, share, own);
                let (verdict, said) = verdict(&given);
                assert_ne!(
                    verdict.state(),
                    State::Asked,
                    "{name}, {share}, {own}: {said}"
                );
                let whole = sheet(&bodies, &bodies, share, false);
                assert_eq!(edges(&given), edges(&whole), "{name}, {share}");
            }
        }
    }
}

/// What a sheet with dashed lines in one piece says about the edges of a wrong part, one with dashes of their own says too.
#[test]
fn an_edge_that_is_missing_is_found_beside_dashes_of_their_own() {
    let plain = &holes()[0].1;
    let longer = [vec![block(90.8, 40.0, 50.0)], plain[1..].to_vec()].concat();
    let all = look_alikes().into_iter();
    let all = all.map(|(name, bodies)| (name, [bodies, plain[1..].to_vec()].concat()));
    let mut count = 0;
    for (name, other) in all.chain([("a wrong length", longer)]) {
        for (drawn, part) in [(&other, plain), (plain, &other)] {
            for share in PENS {
                let [whole, own] =
                    [false, true].map(|own| verdict(&sheet(drawn, part, share, own)));
                // No more than six lines of a view are told, so the one list can end before the other.
                let [one, two] = [&whole.0, &own.0].map(missed);
                assert_eq!(one.is_empty(), two.is_empty(), "{name}, {share}: {}", own.1);
                assert!(
                    one.iter().zip(&two).all(|(a, b)| a == b),
                    "{name}, {share}: {}",
                    own.1
                );
                assert_ne!(own.0.state(), State::Fits, "{name}, {share}");
                if whole.0.state() == State::Asked && !missed(&whole.0).is_empty() {
                    assert_eq!(own.0.state(), State::Asked, "{name}, {share}: {}", own.1);
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 40, "{count}");
}

/// A row of ribs, teeth or slots that the part lacks is found among the lines of the sheet, where the sizes have a pen of their own.
#[test]
fn ribs_teeth_and_slots_that_the_part_lacks_are_found() {
    let plain = [block(90.0, 40.0, 50.0)];
    for (name, bodies) in look_alikes() {
        for share in PENS {
            let given = sheet(&bodies, &plain, share, true);
            let (verdict, said) = verdict(&given);
            assert_ne!(verdict.state(), State::Fits, "{name}, {share}");
            assert!(
                share >= 0.8 || verdict.state() == State::Asked,
                "{name}, {share}: {said}"
            );
        }
    }
}
