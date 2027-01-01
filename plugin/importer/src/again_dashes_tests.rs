//! Hidden lines whose dashes are lines of their own, in a pen up to as wide as the edges, as simple CAD programs draw them: a right part
//! is no difference for the check (slices/11-check/src/dashes.rs), with both choices, and a wrong sheet is one as before.
//! Provenance: original code.

use crate::again_strokes_tests::{block_with_m12, single};
use crate::again_tests::tried_from;
use crate::answers_tests::common::depth;
use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::tried::{DIFFERS, Doubt};
use pdf2sc_check::verdict::State;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// The pen of the dashes, as a share of the edges, which are 1.4 points wide.
const PENS: [f64; 5] = [0.35, 0.79, 0.81, 0.9, 1.0];

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with a hole of this radius in points that is `deep` points deep.
fn block(r: f64, deep: f64) -> Drawing {
    let c = [190.0, 210.0];
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 530.0, 270.0));
    d.solid.extend(box_of(100.0, 30.0, 340.0, 120.0));
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    // The face that the hole is seen in is at the left of the one side view, and nearest to the first view in the other.
    for w in [-r, r] {
        d.dashed.push([440.0, c[1] + w, 440.0 + deep, c[1] + w]);
        d.dashed.push([c[0] + w, 120.0, c[0] + w, 120.0 - deep]);
    }
    if deep < 90.0 {
        let (x, y) = (440.0 + deep, 120.0 - deep);
        d.dashed.push([x, c[1] - r, x, c[1] + r]);
        d.dashed.push([c[0] - r, y, c[0] + r, y]);
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(30.0, 100.0, c[0], 130.0),
        down(20.0, 150.0, c[1], 370.0),
        across(30.0, 440.0, 530.0, 300.0),
    ]);
    d
}

fn holes() -> Vec<(&'static str, Drawing)> {
    let ten = || round("diameter", 10.0, [190.0, 210.0], 15.0, [0.0, 2.0, 4.0]);
    let (mut plain, mut blind, mut m8) = (block(15.0, 90.0), block(15.0, 60.0), block(10.2, 90.0));
    plain.sizes.push(ten());
    blind.sizes.push(ten());
    m8.notes.push(("M8 THRU", "thread", [200.2, 204.0]));
    vec![
        ("plain", plain),
        ("M8", m8),
        ("M12", block_with_m12()),
        ("blind", blind),
    ]
}

/// The file with its dashes in this pen. `own`: each is a line of its own. `shared`: the line of the first length has that pen too.
fn drawn(d: &Drawing, name: &str, (share, own, shared): (f64, bool, bool)) -> Value {
    let mut file = d.file();
    if name == "blind" {
        depth(&mut file, "20 DEEP", 5);
    }
    let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
    for kind in kinds.iter_mut().filter(|k| k["dash"] == "dash") {
        kind["width"] = json!(1.4 * share);
    }
    let mut file = if own { single(file) } else { file };
    if shared {
        let kinds = file["drawing"]["lines"].as_array_mut().expect("lines");
        let all = kinds.last_mut().and_then(|k| k["lines"].as_array_mut());
        all.expect("the dashes")
            .push(json!([100.0, 300.0, 340.0, 300.0]));
    }
    file
}

fn styles() -> impl Iterator<Item = (f64, bool, bool)> {
    let ways = [(false, false), (true, false), (true, true)];
    let of = move |share| ways.map(|(own, shared)| (share, own, shared));
    PENS.into_iter().flat_map(of)
}

#[test]
fn a_right_part_is_no_difference_however_its_dashes_are_drawn() {
    let mut wrong = Vec::new();
    for (name, d) in holes() {
        for style in styles() {
            for doubt in [Doubt::Stop, Doubt::Build] {
                let about = format!("{name}, {style:?}, {doubt:?}");
                match tried_from(drawn(&d, name, style), None, doubt) {
                    Ok(made) if made.built.again.is_none() => {
                        wrong.push(format!("{about}: no check"))
                    }
                    Ok(made) if made.guesses.differs.is_empty() => {}
                    Ok(_) => wrong.push(format!("{about}: differs")),
                    // One pen for all and no line of a size: the builder itself makes no part of it, before the check.
                    Err(e) if style.0 == 1.0 && !style.2 && !e.contains(DIFFERS) => {}
                    Err(e) => wrong.push(format!("{about}: no part: {e:?}")),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A wrong length, an edge that is not on the sheet and one that the part has not: none is lost among the dashes.
#[test]
fn a_wrong_sheet_is_no_fit_however_its_dashes_are_drawn() {
    for (name, right) in holes() {
        let mut long = right.clone();
        long.sizes[4].value = 31.0;
        let mut without = right.clone();
        without.solid.remove(7);
        let mut more = right.clone();
        more.solid.push([320.0, 150.0, 320.0, 270.0]);
        for (fault, d) in [("length", long), ("missing", without), ("more", more)] {
            for style in styles() {
                let made = tried_from(drawn(&d, name, style), None, Doubt::Stop);
                let Ok(made) = made else { continue };
                let again = made.built.again.as_ref().expect("a check");
                let state = again.verdict.state();
                assert_ne!(state, State::Fits, "{name}, {fault}, {style:?}");
            }
        }
    }
}
