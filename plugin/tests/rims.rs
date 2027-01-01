//! Round bites around the rim of a turned part (#475): arcs in the view of the end, and no whole circles. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, round};
use common::{asked, built, told};
use pdf2sc_plugin::build::axis_holes::GAP;
use pdf2sc_plugin::build::bolt_circle::{COUNTS, NOT_EVEN};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::Value;
use std::f64::consts::{PI, TAU};

const M: f64 = 210.0;
const END: [f64; 2] = [440.0, M];
/// In points, 2 for a mm: the radius of the rim, of a bite, and of the circle through the middles of the bites.
const RIM: f64 = 90.0;
const BITE: f64 = 18.0;
const RING: f64 = 96.0;

/// Half of the angle that a bite takes from the rim, and half of the angle of its own arc.
fn half(bite: f64) -> [f64; 2] {
    let rim = ((RING * RING + RIM * RIM - bite * bite) / (2.0 * RING * RIM)).acos();
    [rim, ((RING - RIM * rim.cos()) / bite).acos()]
}

/// The arc of a bite at this angle of the page.
fn bite(at: f64, radius: f64) -> [f64; 5] {
    let own = half(radius)[1];
    let [x, y] = [END[0] + RING * at.cos(), M + RING * at.sin()];
    [x, y, radius, at + PI - own, 2.0 * own]
}

/// A disc of 90 x 12 mm with a hub of 46 mm, 34 mm long over all. Four bites of 18 mm stand on a circle of 96 mm, so each is 6 mm
/// deep: 45 - (48 - 9). `off`: how far the one on the left is turned. First come the four bites and then the pieces of the rim.
fn knob(off: f64) -> Drawing {
    let mut d = Drawing::new();
    let take = half(BITE)[0];
    // The corners of the bites above and below, and of the one towards the eye; the deepest place of those above and below.
    let [far, near, deep] = [RIM * take.cos(), RIM * take.sin(), RING - BITE];
    for way in [1.0, -1.0] {
        let level = |r: f64, x: f64| {
            [
                x,
                M + way * r,
                if x == 100.0 { 124.0 } else { 168.0 },
                M + way * r,
            ]
        };
        d.solid
            .extend([level(far, 100.0), level(near, 100.0), level(46.0, 124.0)]);
        d.dashed.push(level(deep, 100.0));
    }
    for (x, r) in [(100.0, far), (124.0, far), (168.0, 46.0)] {
        d.solid.push([x, M - r, x, M + r]);
    }
    let at = [0.0, 0.25, 0.5, 0.75].map(|n| n * TAU);
    let at = [at[0], at[1], at[2] + off, at[3]];
    d.arcs.extend(at.map(|a| bite(a, BITE)));
    for (i, a) in at.iter().enumerate() {
        let next = if i == 3 { TAU } else { at[i + 1] };
        d.arcs
            .push([END[0], M, RIM, a + take, next - a - 2.0 * take]);
    }
    d.arcs.push([END[0], M, 46.0, 0.0, TAU]);
    let all = [0.3, 2.4, 4.5];
    let own = [PI - 0.9, PI, PI + 0.9];
    d.sizes.extend([
        across(34.0, 100.0, 168.0, 330.0),
        across(12.0, 100.0, 124.0, 315.0),
        round("diameter", 90.0, END, RIM, [0.5, 2.2, 4.0]),
        round("diameter", 46.0, END, 46.0, all),
        round("diameter", 18.0, [END[0] + RING, M], BITE, own)
            .times(4)
            .words("THRU EQ SP ON Ø96 B.C."),
    ]);
    d
}

/// Which hidden lines a sheet has: none at all, only those of the bites, or also the walls of the whole holes, in the bitten flange or in
/// both flanges.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hidden {
    Nothing,
    Bites,
    InOne,
    InBoth,
}

const THRU: &str = "THRU EQ SP";
const NO_WORD: &str = "EQ SP";

/// The same disc, seen from its bitten end, with four whole holes of 6 mm on a circle of 66 mm between its bites and its hub. `two`: behind
/// the hub stands a second flange of 76 mm, which the bites do not reach and the holes can. `words`: what stands beside the holes.
fn mixed(two: bool, hidden: Hidden, words: &'static str) -> Drawing {
    let mut d = knob(0.0);
    for [x, _, u, _] in d.solid.iter_mut().chain(&mut d.dashed) {
        (*x, *u) = (268.0 - *x, 268.0 - *u);
    }
    d.arcs.pop();
    d.arcs.extend([0.0_f64, 0.25, 0.5, 0.75].map(|n| {
        let (sin, cos) = (n * TAU).sin_cos();
        [END[0] + 66.0 * cos, M + 66.0 * sin, 6.0, 0.0, TAU]
    }));
    let left = if two { 76.0 } else { 100.0 };
    let hub = round("diameter", 46.0, [120.0, M], 46.0, [0.3, 2.4, 4.5]);
    d.sizes[0] = across((168.0 - left) / 2.0, left, 168.0, 330.0);
    d.sizes[1] = across(12.0, 144.0, 168.0, 315.0);
    d.sizes[3] = hub;
    if two {
        d.solid.extend(box_of(76.0, M - 76.0, 100.0, M + 76.0));
        d.sizes.extend([
            across(12.0, 76.0, 100.0, 315.0),
            round("diameter", 76.0, [88.0, M], 76.0, [0.3, 2.4, 4.5]),
        ]);
    }
    d.sizes.push(
        round("diameter", 6.0, [END[0] + 66.0, M], 6.0, [0.3, 2.4, 4.5])
            .times(4)
            .words(words),
    );
    // Of two circles in the words nothing says which is which: each has its size at its own dash-dot circle.
    d.sizes[4].words = Some(THRU);
    for (wide, r) in [(96.0, RING), (66.0, 66.0)] {
        d.chain_arcs.push([END[0], M, r, 0.0, TAU]);
        d.sizes
            .push(round("diameter", wide, END, r, [0.7, 2.7, 4.9]).words("B.C."));
    }
    let flanges: &[f64] = match hidden {
        Hidden::Nothing => {
            d.dashed.clear();
            return d;
        }
        Hidden::Bites => &[],
        Hidden::InOne => &[144.0],
        Hidden::InBoth => &[76.0, 144.0],
    };
    let behind: &[f64] = if two { &[46.0, 76.0] } else { &[46.0] };
    let rounds = behind.iter().map(|r| [END[0], M, *r, 0.0, TAU]);
    d.dashed_arcs.extend(rounds);
    for x in flanges {
        let walls = [-72.0, -60.0, -6.0, 6.0, 60.0, 72.0].map(|y| [*x, M + y, x + 24.0, M + y]);
        d.dashed.extend(walls);
    }
    d
}

/// The middles of the circles that are cut together.
fn cut(file: &Value) -> usize {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).unwrap_or_else(|why| panic!("{why:?}"));
    let all = plan.steps.iter().filter(|s| s.1["center"].is_array());
    all.count()
}

#[test]
fn all_bites_of_the_note_are_cut_where_they_are_drawn() {
    let file = knob(0.0).file();
    built(&file, "a round bite at the rim ");
    built(&file, "(Ø18 mm) through, 4 times evenly on a circle of ");
    assert_eq!(cut(&file), 4);
    assert!(!told(&file).contains("shows its walls"), "{}", told(&file));
}

#[test]
fn without_a_word_that_they_go_through_it_is_said() {
    let mut d = knob(0.0);
    d.sizes[4].words = Some("EQ SP ON Ø96 B.C.");
    built(&d.file(), "shows its walls from face to face");
}

#[test]
fn another_count_is_a_question_with_both_numbers() {
    let asks = |d: &Drawing, numbers: &str| {
        asked(&d.file(), COUNTS);
        asked(&d.file(), numbers);
    };
    let mut d = knob(0.0);
    d.sizes[4].count = 5;
    asks(&d, "5 times, and 4 in ");
    // One is larger than the others.
    let mut d = knob(0.0);
    let [own, wide] = [BITE, 1.1 * BITE].map(|r| half(r)[0]);
    d.arcs[2] = bite(PI, 1.1 * BITE);
    d.arcs[5][4] -= wide - own;
    d.arcs[6][3] += wide - own;
    d.arcs[6][4] -= wide - own;
    asks(&d, "4 times, and 3 in ");
    // One is not drawn, as where a number stands over it.
    let mut d = knob(0.0);
    d.arcs.remove(2);
    asks(&d, "4 times, and 3 in ");
}

#[test]
fn bites_that_are_not_even_are_a_question() {
    asked(&knob(0.1).file(), NOT_EVEN);
}

#[test]
fn a_piece_of_the_rim_that_is_missing_is_a_question() {
    let mut d = knob(0.0);
    d.arcs.remove(5);
    asked(&d.file(), GAP);
}

const BOTH_OR_ONE: &str = "a hole through one wall or through more";
const NO_DEPTH: &str = "a circle that is neither THRU nor has a depth";
const SHOWN: &str = "the hole hole_2_diameter (Ø6 mm) goes through: the drawing does not say it, and the view from the side shows its walls";
const TAKEN: &str =
    "the hole hole_2_diameter (Ø6 mm) goes through: nothing beside its size says so";

/// The bites and the whole holes are cut, each as what it is.
fn cuts_both(d: &Drawing) {
    let file = d.file();
    built(&file, "a round bite at the rim ");
    built(
        &file,
        "a hole hole_2_diameter (Ø6 mm) through, 4 times evenly on ",
    );
    assert_eq!(cut(&file), 8);
}

#[test]
fn whole_holes_between_the_bites_of_one_flange_stay_holes() {
    use Hidden::{Bites, InOne, Nothing};
    for hidden in [Nothing, Bites, InOne] {
        let d = mixed(false, hidden, THRU);
        cuts_both(&d);
        assert!(!told(&d.file()).contains("goes through"), "{hidden:?}");
    }
    // Without the word: what the walls show is said, a sheet without any hidden line is marked, and one that has others is asked.
    for (hidden, words, not) in [(InOne, SHOWN, TAKEN), (Nothing, TAKEN, SHOWN)] {
        let d = mixed(false, hidden, NO_WORD);
        cuts_both(&d);
        built(&d.file(), words);
        assert!(!told(&d.file()).contains(not), "{hidden:?}");
    }
    asked(&mixed(false, Bites, NO_WORD).file(), NO_DEPTH);
}

/// The bites prove nothing about the holes beside them: these can end in the bitten flange or go on through the other one.
#[test]
fn whole_holes_in_a_bitten_flange_before_another_one_are_a_question_until_their_walls_are_drawn() {
    use Hidden::{Bites, InBoth, InOne, Nothing};
    for words in [THRU, NO_WORD] {
        for hidden in [Nothing, Bites, InOne] {
            let file = mixed(true, hidden, words).file();
            asked(&file, BOTH_OR_ONE);
            asked(&file, "Ø6 mm");
        }
        cuts_both(&mixed(true, InBoth, words));
    }
    built(&mixed(true, InBoth, NO_WORD).file(), SHOWN);
}

/// The sheet draws the hidden lines of its bites, so a bore without walls is no bore of a sheet that leaves all hidden lines out.
#[test]
fn a_bore_without_walls_beside_the_hidden_lines_of_the_bites_is_a_question() {
    let mut d = knob(0.0);
    d.arcs.push([END[0], M, 20.0, 0.0, TAU]);
    d.sizes
        .push(round("diameter", 20.0, END, 20.0, [0.3, 2.4, 4.5]).words("THRU"));
    asked(&d.file(), "");
    // It is the walls that are missing: with them there is a part, and also on a sheet without any hidden line.
    let mut shown = d.clone();
    let walls = [-20.0, 20.0].map(|y| [100.0, M + y, 168.0, M + y]);
    shown.dashed.extend(walls);
    built(&shown.file(), "Ø20 mm");
    d.dashed.clear();
    built(&d.file(), "Ø20 mm");
}

/// Each of the two has its own depth: what is said about one is not said about the other.
#[test]
fn bites_without_a_word_say_nothing_about_the_holes_beside_them() {
    for hidden in [Hidden::Nothing, Hidden::InOne] {
        let mut d = mixed(false, hidden, THRU);
        d.sizes[4].words = Some(NO_WORD);
        cuts_both(&d);
        built(
            &d.file(),
            "(Ø18 mm) goes through: the drawing does not say it",
        );
        assert!(!told(&d.file()).contains("(Ø6 mm) goes through"));
    }
}

/// A second flange as wide as the first: the view from the side shows no bite in it, and no word says which one the bites cut.
#[test]
fn a_flange_without_bites_is_a_question() {
    let spool = |bitten: bool| {
        let mut d = knob(0.0);
        d.arcs.pop();
        d.solid.retain(|l| l[0] != 168.0);
        let first = |l: &[f64; 4]| [l[0] + 68.0, l[1], l[2] + 68.0, l[3]];
        if bitten {
            // The same edges as in the first one.
            let is_its = |l: &&[f64; 4]| l[2] == 124.0 || l[2] == 100.0;
            d.solid = [
                d.solid.clone(),
                d.solid.iter().filter(is_its).map(first).collect(),
            ]
            .concat();
            d.dashed = [d.dashed.clone(), d.dashed.iter().map(first).collect()].concat();
        } else {
            d.solid.extend(box_of(168.0, M - RIM, 192.0, M + RIM));
        }
        d.sizes[0] = across(46.0, 100.0, 192.0, 330.0);
        d.sizes[3] = round("diameter", 46.0, [146.0, M], 46.0, [0.3, 2.4, 4.5]);
        d.sizes.push(across(12.0, 168.0, 192.0, 315.0));
        d.file()
    };
    asked(&spool(false), "");
    // It is the other flange that asks: with its own bites there is a part.
    built(&spool(true), "(Ø18 mm) through, 4 times evenly on ");
}
