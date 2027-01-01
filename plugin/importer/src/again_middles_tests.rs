//! Middle lines and hidden lines whose dashes are lines of their own, in a pen up to as wide as the edges: what cannot be told apart
//! there speaks against no part (slices/11-check/src/undecided.rs), with both choices, and a wrong length is found as before.
//! Provenance: original code.

use crate::again_strokes_tests::single;
use crate::again_tests::tried_from;
use crate::answers_tests::common::sheet::{Drawing, L, across, box_of, down, round};
use crate::tried::{DIFFERS, Doubt};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// Points for a mm: the sheet is as large as the part.
const K: f64 = 72.0 / 25.4;
const CHAINS: [[f64; 4]; 3] = [
    [10.0, 2.0, 2.0, 2.0],
    [12.0, 3.0, 3.0, 3.0],
    [8.0, 2.0, 1.0, 2.0],
];

/// The dashes of a level or an upright line.
fn dashes([x, y, u, v]: L, pattern: &[f64]) -> Vec<L> {
    let long = (u - x).hypot(v - y);
    let at = |t: f64| [x + (u - x) * t / long, y + (v - y) * t / long];
    let (mut out, mut from) = (Vec::new(), 0.0);
    for (i, step) in pattern.iter().cycle().enumerate() {
        if from >= long {
            return out;
        }
        if i % 2 == 0 {
            let (a, b) = (at(from), at((from + step).min(long)));
            out.push([a[0], a[1], b[0], b[1]]);
        }
        from += step;
    }
    out
}

/// A block of 80 x 40 x 30 mm with a hole right through it. `said`: how long the sheet says it is.
fn block(wide: f64, said: f64, (chain, over, pen): (&[f64], f64, f64)) -> Value {
    let ([x, y], side, above) = ([100.0, 200.0], 440.0, 60.0);
    let [long, deep, high] = [80.0, 40.0, 30.0].map(|n| K * n);
    let (c, r) = ([x + K * 30.0, y + K * 20.0], K * wide / 2.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + long, y + deep));
    d.solid.extend(box_of(side, y, side + high, y + deep));
    d.solid.extend(box_of(x, above, x + long, above + high));
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for w in [-r, r] {
        d.dashed.push([side, c[1] + w, side + high, c[1] + w]);
        d.dashed.push([c[0] + w, above, c[0] + w, above + high]);
    }
    d.sizes.extend([
        across(said, x, x + long, y + deep + 30.0),
        down(40.0, y, y + deep, 60.0),
        across(30.0, x, c[0], y - 12.0),
        down(20.0, y, c[1], x + long + 30.0),
        across(30.0, side, side + high, y + deep + 30.0),
        round("diameter", wide, c, r, [0.3, 2.4, 4.5]),
    ]);
    let mut file = d.file();
    let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
    let hidden = kinds.iter_mut().find(|k| k["dash"] == "dash");
    hidden.expect("the dashes")["width"] = json!(1.4 * pen);
    let mut file = single(file);
    let out = r + over;
    let middles = [
        [c[0] - out, c[1], c[0] + out, c[1]],
        [c[0], c[1] - out, c[0], c[1] + out],
        [side - over, c[1], side + high + over, c[1]],
        [c[0], above - over, c[0], above + high + over],
        // And the line of the first size, which the same pen draws.
        [x, y + deep + 30.0, x + long, y + deep + 30.0],
    ];
    let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
    let thin = kinds.last_mut().and_then(|k| k["lines"].as_array_mut());
    let thin = thin.expect("the dashes");
    for (i, line) in middles.into_iter().enumerate() {
        let its = if i < 4 {
            dashes(line, chain)
        } else {
            vec![line]
        };
        thin.extend(its.into_iter().map(|l| json!(l)));
    }
    file
}

/// 8 mm, "10 2 2 2" and 5 points over the circle: the sheet of the triage of #408. The others were lost in the same way.
#[test]
fn a_right_part_is_built_however_its_middle_lines_fall() {
    let mut wrong = Vec::new();
    for wide in [4.3, 5.6, 7.1, 7.5, 8.0, 11.0, 15.0] {
        for chain in &CHAINS {
            for (over, pen) in [(3.0, 1.0), (5.0, 0.5), (5.0, 0.9), (5.0, 1.0), (7.0, 0.82)] {
                for doubt in [Doubt::Stop, Doubt::Build] {
                    let about = format!("{wide} mm, {chain:?}, {over} over, {pen}, {doubt:?}");
                    match tried_from(block(wide, 80.0, (chain, over, pen)), None, doubt) {
                        Ok(made) if made.built.again.is_none() => {
                            wrong.push(format!("{about}: no check"))
                        }
                        Ok(made) if made.guesses.differs.is_empty() => {}
                        Ok(made) => wrong.push(format!("{about}: {:?}", made.guesses.differs)),
                        // Where one pen draws all, the builder can make no part by itself, before the check.
                        Err(why) if pen == 1.0 && !why.contains(DIFFERS) => {}
                        Err(why) => wrong.push(format!("{about}: no part: {why}")),
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// The same sheet with 81 where 80 is right: no part with "Stop and tell me", or one that is marked.
#[test]
fn a_wrong_length_beside_such_lines_is_found() {
    for wide in [7.5, 8.0, 11.0] {
        for chain in &CHAINS {
            for pen in [0.5, 0.9, 1.0] {
                let made = tried_from(block(wide, 81.0, (chain, 5.0, pen)), None, Doubt::Stop);
                let Ok(made) = made else { continue };
                let again = made.built.again.as_ref().expect("a check");
                let state = again.verdict.state();
                assert_ne!(state, pdf2sc_check::verdict::State::Fits, "{wide}, {pen}");
            }
        }
    }
}
