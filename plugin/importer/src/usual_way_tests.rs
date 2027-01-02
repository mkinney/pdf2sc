//! A made-up sheet that does not name its projection, and whose lines fit both (#636).
//! With SolidCraft itself: ci/test_laid.py, the sheets of tests/sheets/usual.py.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::ask::Question;
use crate::named_tests::{by_symbols, circle};
use crate::part::Why;
use crate::points::ROW;
use crate::report::Report;
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tests::read_from;
use crate::tried::{Answers, Doubt, Tried, tried};
use crate::usual_way::{IF_FIRST, USUAL};
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::Projection;
use serde_json::json;
use std::f64::consts::{FRAC_PI_4, TAU};

/// A block of 60 x 40 x 30 with a hole of 8 that goes down through it, 20 from the left and 12 from the front; 3 points for one. In the other
/// projection it is the mirror image.
fn block() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(200.0, 250.0, 380.0, 340.0));
    d.solid.extend(box_of(200.0, 100.0, 380.0, 220.0));
    d.solid.extend(box_of(430.0, 250.0, 550.0, 340.0));
    d.arcs.push([260.0, 184.0, 12.0, 0.0, TAU]);
    let wall = |x: f64| [x, 250.0, x, 340.0];
    d.dashed.extend([248.0, 272.0, 454.0, 478.0].map(wall));
    d.sizes.extend([
        across(60.0, 200.0, 380.0, 370.0),
        down(30.0, 250.0, 340.0, 170.0),
        across(40.0, 430.0, 550.0, 370.0),
        across(20.0, 200.0, 260.0, 80.0),
        down(12.0, 184.0, 220.0, 170.0),
        round("diameter", 8.0, [260.0, 184.0], 12.0, [2.2, 3.1, 4.0]),
    ]);
    d
}

/// What comes of the sheet in this unit, after this change to what was read.
fn made(
    d: &Drawing,
    unit: &str,
    doubt: Doubt,
    change: impl FnOnce(&mut Read),
) -> Result<Tried, Why> {
    let mut file = d.file();
    file["drawing"]["unit"] = json!(unit);
    file["drawing"]["projection"] = json!(null);
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
        size["unit"] = json!(unit);
    }
    let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let mut read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    change(&mut read);
    let thickness = None;
    tried(read, Answers { thickness, doubt }, &[]).1
}

fn says_it(made: &Tried) -> bool {
    made.built.assumed.iter().any(|t| t.starts_with(USUAL))
}

#[test]
fn an_inch_sheet_is_built_in_third_angle_and_says_so() {
    let usual = made(&block(), "inch", Doubt::Build, |_| ()).map_err(|w| w.rule);
    let usual = usual.expect("a part");
    let volume = 25.4_f64.powi(3) * 30.0 * (60.0 * 40.0 - FRAC_PI_4 * 64.0);
    let got = usual.built.solid.volume();
    assert!((got / volume - 1.0).abs() < 1e-3, "{got}, not {volume}");
    assert!(says_it(&usual), "{:?}", usual.built.assumed);
    assert!(!usual.guesses.is_sure(&usual.built), "the name says CHECK");
    // The design has it among its parameters.
    let mut design = json!({"params": []});
    usual.unit.put(&mut design);
    let its = &design["text_params"][1];
    assert_eq!(its["name"], "drawing_projection");
    assert_eq!(its["text"], "third angle");
    let note = its["comment"].as_str().expect("a note");
    assert!(note.starts_with("?? check this: third-angle"), "{note}");
}

/// It can turn the whole part into its mirror image, so the first line begins with it and the first row is its own, also when a size is
/// doubtful. It is there once.
#[test]
fn the_first_line_and_the_first_row_say_it() {
    let doubt = |r: &mut Read| {
        let ask = Question::new("is it 20?", "The number is not clear.");
        r.doubts.insert(3, vec![ask]);
    };
    for is_doubtful in [false, true] {
        let change = |r: &mut Read| {
            if is_doubtful {
                doubt(r)
            }
        };
        let usual = made(&block(), "inch", Doubt::Build, change).map_err(|w| w.rule);
        let usual = usual.expect("a part");
        assert_eq!(usual.built.params.asked.len(), usize::from(is_doubtful));
        let mut report = Report::of_a_file();
        report.part(&usual);
        let out = report.json();
        let line = out["summary"].as_str().expect("a line");
        let begins = format!("Built in {USUAL}. {IF_FIRST}. Next: check the points below");
        assert!(line.starts_with(&begins), "{line}");
        let rows = out["items"].as_array().expect("rows").iter();
        let rows: Vec<&str> = rows.filter_map(|i| i["title"].as_str()).collect();
        let row = "Assumed: third angle. If it is in first angle, the part is mirrored";
        assert!(line.contains("If it is in first angle, the part is mirrored."));
        assert!(row.chars().count() <= ROW && rows[0] == row, "{rows:?}");
        assert_eq!(rows.iter().filter(|r| r.contains("third")).count(), 1);
        assert_eq!(rows.iter().any(|r| r.contains("is it 20?")), is_doubtful);
        let again = |t: &String| assumed(t, &usual.built.params);
        assert!(
            !usual
                .built
                .assumed
                .iter()
                .filter_map(again)
                .any(|r| r == row)
        );
    }
}

/// Through the reader: a clear symbol is an answer. Without one, whatever is drawn like the symbol for the first angle is a doubt.
#[test]
fn what_is_like_the_symbol_for_the_first_angle_is_an_answer_or_a_doubt() {
    let (at, aside) = ([700.0, 510.0], [730.0, 550.0]);
    let (over, beside) = ([700.0, 550.0], [750.0, 510.0]);
    let (third, first) = (Some(Projection::Third), Some(Projection::First));
    // A cell whose lines touch the larger circle, one that is free of it, and a circle in the row of the symbol.
    let touches = "\n0.5 w 694 504 41 12 re S";
    let free = "\n0.5 w 692 502 45 16 re S";
    let round = circle([765.0, 510.0], 9.0);
    for (what, all, more, says, doubts) in [
        ("third", vec![(at, true)], "", third, false),
        (
            "third twice",
            vec![(at, true), (aside, true)],
            "",
            third,
            false,
        ),
        ("first", vec![(at, false)], "", first, false),
        ("in a free cell", vec![(at, false)], free, first, false),
        ("in a cell", vec![(at, false)], touches, None, true),
        ("a circle", vec![(at, false)], &round, None, true),
        ("twice", vec![(at, false), (over, false)], "", None, true),
        ("a row", vec![(at, false), (beside, false)], "", None, true),
        ("both", vec![(at, true), (aside, false)], "", None, true),
        (
            "a row of both",
            vec![(at, true), (beside, false)],
            "",
            None,
            true,
        ),
        // Nothing here speaks for the first angle.
        ("third in a cell", vec![(at, true)], touches, None, false),
    ] {
        let read = read_from(by_symbols(&all, more));
        assert_eq!(*read.file.drawing.projection, says, "{what}");
        assert_eq!(read.guesses.doubts_projection, doubts, "{what}");
    }
}

/// How a symbol is drawn: the circles have radii of 4 and 8, and the cone stands at their right.
#[derive(Clone, Copy)]
struct Hand {
    /// Each end of the cone in two halves that meet at the centre line, as one half of it was drawn and mirrored.
    halves: bool,
    /// The slanted sides end so far beside the corners of the wide end.
    beside: f64,
    /// The small circle is so far out of the middle.
    out: f64,
    /// The cone is so many times as wide as its circles.
    wide: f64,
    long: f64,
}

const CLEAN: Hand = Hand {
    halves: false,
    beside: 0.0,
    out: 0.0,
    wide: 1.0,
    long: 20.0,
};

fn by_hand([x, y]: [f64; 2], third: bool, hand: Hand) -> String {
    let (near, far) = (x + 14.0, x + 14.0 + hand.long);
    let [narrow, wide] = if third { [near, far] } else { [far, near] };
    let [low, high] = [4.0, 8.0].map(|r| r * hand.wide);
    let line = |a: [f64; 2], b: [f64; 2]| {
        format!(
            "\n0.5 w {:.3} {:.3} m {:.3} {:.3} l S",
            a[0], a[1], b[0], b[1]
        )
    };
    let mut out = circle([x + hand.out, y], 4.0) + &circle([x, y], 8.0);
    for (at, r) in [(narrow, low), (wide, high)] {
        if hand.halves {
            out += &line([at, y - r], [at, y]);
            out += &line([at, y], [at, y + r]);
        } else {
            out += &line([at, y - r], [at, y + r]);
        }
    }
    for side in [-1.0, 1.0] {
        let corner = [wide + hand.beside, y + side * high];
        out += &line([narrow, y + side * low], corner);
    }
    out
}

/// What the reader makes of a sheet with these symbols and nothing else that names its projection.
fn seen(all: &[([f64; 2], bool)], hand: Hand, more: &str) -> (Option<Projection>, bool) {
    let drawn: String = all.iter().map(|(at, t)| by_hand(*at, *t, hand)).collect();
    let read = read_from(by_symbols(&[], &(drawn + more)));
    (
        *read.file.drawing.projection,
        read.guesses.doubts_projection,
    )
}

/// Through the reader: to a person such a cone looks like each other one.
#[test]
fn a_cone_whose_ends_are_in_two_halves_is_seen() {
    let (at, over) = ([700.0, 510.0], [700.0, 550.0]);
    let (third, first) = (Some(Projection::Third), Some(Projection::First));
    let touches = "\n0.5 w 692 502 46 16 re S";
    let halves = Hand {
        halves: true,
        ..CLEAN
    };
    for (what, all, more, wanted) in [
        ("third", vec![(at, true)], "", (third, false)),
        ("first", vec![(at, false)], "", (first, false)),
        ("in a cell", vec![(at, false)], touches, (None, true)),
        ("twice", vec![(at, false), (over, false)], "", (None, true)),
        ("both", vec![(at, true), (over, false)], "", (None, true)),
    ] {
        assert_eq!(seen(&all, CLEAN, more), wanted, "{what}, whole ends");
        assert_eq!(seen(&all, halves, more), wanted, "{what}, halves");
    }
}

/// Through the reader: one that is drawn too badly for an answer is still a doubt when it is like the one for the first angle.
#[test]
fn a_symbol_that_is_drawn_badly_is_a_doubt() {
    let at = [700.0, 510.0];
    let with = |change: fn(&mut Hand)| {
        let mut hand = CLEAN;
        change(&mut hand);
        hand
    };
    for (what, good, bad) in [
        (
            "sides beside the corners",
            with(|h| h.beside = 0.25),
            with(|h| h.beside = 0.5),
        ),
        (
            "a small circle out of the middle",
            with(|h| h.out = 0.3),
            with(|h| h.out = 0.6),
        ),
        (
            "a cone wider than its circles",
            with(|h| h.wide = 1.12),
            with(|h| h.wide = 1.18),
        ),
        // Each side comes in by 4.
        (
            "a short cone",
            with(|h| h.long = 8.4),
            with(|h| h.long = 7.6),
        ),
    ] {
        let first = (Some(Projection::First), false);
        assert_eq!(seen(&[(at, false)], good, ""), first, "{what}");
        assert_eq!(seen(&[(at, false)], bad, ""), (None, true), "{what}");
        assert_eq!(seen(&[(at, true)], bad, ""), (None, false), "{what}");
    }
    // As steep as a countersink of 60 degrees: that is a hole, and no symbol.
    let steep = with(|h| h.long = 6.93);
    assert_eq!(seen(&[(at, false)], steep, ""), (None, false));
}

#[test]
fn a_word_for_either_projection_wins_and_nothing_is_assumed() {
    let middle = |projection: Projection| {
        let put = |r: &mut Read| *r.file.drawing.projection = Some(projection);
        let made = made(&block(), "inch", Doubt::Build, put).map_err(|w| w.rule);
        let made = made.expect("a part");
        assert!(!says_it(&made));
        made.built.solid
    };
    let (third, first) = (middle(Projection::Third), middle(Projection::First));
    assert!(!crate::compare::are_one(&third, &first), "two parts");
    let usual = made(&block(), "inch", Doubt::Build, |_| ()).map_err(|w| w.rule);
    let usual = usual.expect("a part").built.solid;
    assert!(crate::compare::are_one(&usual, &third));
}

#[test]
fn what_is_no_silent_inch_sheet_stays_a_question() {
    let d = block();
    let mut cut = block();
    let hatch = [0.0, 8.0, 16.0, 24.0].map(|x| [600.0 + x, 90.0, 620.0 + x, 70.0]);
    cut.thin.extend(hatch);
    let all = [
        ("in mm", made(&d, "mm", Doubt::Build, |_| ())),
        ("stop", made(&d, "inch", Doubt::Stop, |_| ())),
        (
            "both are named, or a symbol is not clear",
            made(&d, "inch", Doubt::Build, |r| {
                r.guesses.doubts_projection = true
            }),
        ),
        (
            "a saved file",
            made(&d, "inch", Doubt::Build, |r| r.file.unread = None),
        ),
        ("a section", made(&cut, "inch", Doubt::Build, |_| ())),
    ];
    for (name, made) in all {
        let why = made.err().map(|why| why.rule);
        assert_eq!(why.as_deref(), Some(NO_PROJECTION), "{name}");
    }
}
