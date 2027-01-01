//! The check of slice 11 beside the look of the builder (#319): what it says goes to its sizes and into the report, a doubt about a
//! number is closed only by other sizes, and what the builder asks stays.
//! Provenance: original code.

use crate::again::Again;
use crate::again_marks::{differs, marks, unproved};
use crate::answers_tests::common::sheet::{
    Drawing, across, angle, box_of, down, one_view, ring, tapped_plate,
};
use crate::ask::Question;
use crate::report::Report;
use crate::sizes::Read;
use crate::tried::{Answers, DIFFERS, Doubt, STOP, Tried, tried};
use crate::tried_tests::opened;
use pdf2sc_check::given::{Given, Kind, Place, Size, last_digit};
use pdf2sc_check::verdict::{Finding, State, Verdict};
use pdf2sc_plugin::build::work::done;
use pdf2sc_plugin::file::{self, Unit, read};
use pdf2sc_plugin::number;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub fn tried_from(mut file: Value, thickness: Option<f64>, doubt: Doubt) -> Result<Tried, String> {
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let mut file = read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: BTreeMap::new(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let made = tried(read, Answers { thickness, doubt }, &[]).1;
    made.map_err(|why| format!("{}: {}", why.rule, why.about))
}

/// 30 = 10 + 20, and a length of 7 that stands alone. Their numbers in the file are 4, 5, 6 and 9.
fn by_hand(more: Vec<Finding>) -> Again {
    let size = |words: &str| Size {
        kind: Kind::Length,
        value: words.parse().ok(),
        step: 1.0,
        count: 1,
        view: 0,
        place: Place::NoWord,
        from_nothing: false,
        not_to_scale: false,
        words: words.into(),
    };
    let twice = |size: usize, with: [usize; 2]| Finding::Twice {
        size,
        with: with.to_vec(),
        same: true,
    };
    let mut findings = vec![twice(0, [1, 2]), twice(1, [0, 2]), twice(2, [0, 1])];
    findings.extend(more);
    Again {
        given: Given {
            sizes: ["30", "10", "20", "7"].map(size).to_vec(),
            ..Given::default()
        },
        verdict: Verdict {
            findings,
            exact: 0.0,
        },
        taken: vec![4, 5, 6, 9],
        without: BTreeSet::new(),
    }
}

fn number() -> Question {
    Question {
        of_number: true,
        ..Question::new("is its 3 right?", "Its 3 is not clear.")
    }
}

fn other() -> Question {
    Question::new("which line does it belong to?", "Two lines are near.")
}

#[test]
fn a_doubt_about_a_number_is_answered_by_other_sizes_and_says_which() {
    let mut doubts = BTreeMap::from([(4, vec![number(), other()]), (9, vec![number()])]);
    let closed = marks(&by_hand(vec![]), &mut doubts);
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].0, 4);
    let why = &closed[0].1;
    assert!(why.contains("Its 3 is not clear."), "{why}");
    assert!(why.contains("the sizes 10, 20 say the same"), "{why}");
    // Another question at the same size stays, and so does that about a number which nothing else says.
    assert_eq!(doubts[&4].len(), 1);
    assert_eq!(doubts[&4][0].short, other().short);
    assert_eq!(doubts[&9].len(), 1);
}

#[test]
fn a_doubt_stays_when_its_witness_is_doubted_or_the_check_has_something_to_say() {
    let both = BTreeMap::from([(4, vec![number()]), (5, vec![other()])]);
    let mut doubts = both.clone();
    assert!(marks(&by_hand(vec![]), &mut doubts).is_empty());
    assert_eq!(doubts.len(), both.len());
    for finding in [
        Finding::Off { size: 0, line: 8.0 },
        Finding::Off { size: 1, line: 8.0 },
        Finding::OneWidth,
        Finding::Nowhere { view: 0 },
    ] {
        let mut doubts = BTreeMap::from([(4, vec![number()])]);
        assert!(marks(&by_hand(vec![finding]), &mut doubts).is_empty());
        assert!(doubts[&4].iter().any(|q| q.of_number));
    }
}

#[test]
fn each_finding_goes_to_its_sizes_or_into_the_report() {
    let its = by_hand(vec![
        Finding::Off { size: 3, line: 8.0 },
        Finding::NoWord { size: 2 },
        Finding::Contradict {
            sizes: vec![0, 1],
            by: 2.0,
        },
        Finding::OneWidth,
    ]);
    let mut doubts = BTreeMap::new();
    assert!(marks(&its, &mut doubts).is_empty());
    let at: Vec<usize> = doubts.keys().copied().collect();
    assert_eq!(at, [4, 5, 9]);
    let row = "The sizes 30, 10 do not agree: they are 2 apart";
    assert_eq!(differs(&its), [[row.to_string(), format!("{row}.")]]);
    assert_eq!(unproved(&its).len(), 1);
    // The same question is not put twice.
    marks(&its, &mut doubts);
    assert!(doubts.values().all(|all| all.len() == 1));
}

/// A hole without a depth is built through. The check has nothing against it, for no view shows the other end; that somebody has to
/// look is what the builder says, and it stays (#201).
#[test]
fn a_hole_without_a_depth_keeps_the_question_of_the_builder() {
    let mut file = one_view(300.0);
    file["drawing"]["scale"] =
        json!({"from": [100.0, 380.0], "to": [500.0, 380.0], "distance": 100.0, "text": "100"});
    let made = tried_from(file, Some(10.0), Doubt::Build).expect("a part");
    let again = made.built.again.as_ref().expect("the check takes it");
    let hole = 2;
    let n = again
        .taken
        .iter()
        .position(|i| *i == hole)
        .expect("the hole");
    assert!(!again.verdict.marked_at(n), "{:?}", again.verdict.findings);
    let asks = |c: &&crate::params::Check| c.ask == "does it go through?";
    assert_eq!(made.built.params.checks.iter().filter(asks).count(), 1);
    assert!(made.built.params.asked.contains_key(&hole));
}

#[test]
fn a_right_sheet_gets_no_mark_and_no_question() {
    let mut d = ring(Some("THRU"));
    // The line of a size, thinner than the edges.
    d.thin.push([100.0, 330.0, 124.0, 330.0]);
    let before = done().mouths;
    let made = tried_from(d.file(), None, Doubt::Stop).expect("a part");
    let again = made.built.again.as_ref().expect("the check takes it");
    // The look of the builder has done the dear work, once for each view, and the check does none of it again.
    assert_eq!(done().mouths - before, again.given.views.len() as u64);
    let found = &again.verdict.findings;
    assert_eq!(again.verdict.state(), State::Fits, "{found:?}");
    assert!(made.guesses.differs.is_empty() && made.guesses.unproved.is_empty());
    assert!(made.built.params.asked.is_empty());
}

/// The sheet draws the hole for M3 as wide as the thread, and the part has its drill: the same hole, and no difference. As wide as no
/// thread M3 can be, it stays one.
#[test]
fn a_thread_drawn_at_its_outside_is_no_difference() {
    let drawn = |radius: f64, dashed: bool| {
        let mut d = tapped_plate(10.0, "M3 THRU");
        let wall = |x: &mut f64, middle: f64| {
            if ((*x - middle).abs() - 3.75).abs() < 1e-9 {
                *x = middle + radius * (*x - middle).signum();
            }
        };
        d.arcs[0][2] = radius;
        if dashed {
            // The outside of the thread, dashed around the hole that is seen.
            d.dashed_arcs
                .push([190.0, 210.0, 4.5, 0.0, std::f64::consts::TAU]);
        }
        for [x, y, u, v] in &mut d.dashed {
            wall(x, 190.0);
            wall(u, 190.0);
            wall(y, 210.0);
            wall(v, 210.0);
        }
        tried_from(d.file(), None, Doubt::Build)
    };
    for (radius, dashed) in [(3.75, false), (3.75, true), (4.5, false)] {
        let made = drawn(radius, dashed).expect("a part");
        let again = made.built.again.as_ref().expect("the check takes it");
        let found = &again.verdict.findings;
        assert!(made.guesses.differs.is_empty(), "{radius}: {found:?}");
    }
    let wide = drawn(9.0, false);
    assert!(wide.is_err() || wide.is_ok_and(|made| !made.guesses.differs.is_empty()));
}

/// A line that no size explains: named in the report and the name with "Build it", and no part with "Stop and tell me".
#[test]
fn a_part_that_differs_is_built_with_its_mark_or_not_at_all() {
    let d = angle(true, &[6.0], &[34.0]);
    let mut made = tried_from(d.file(), None, Doubt::Build).expect("a part");
    let its = "The front view has a line that the part does not have";
    made.guesses.differs = vec![[its.into(), format!("{its}.")]];
    let title = made.guesses.title(&made.built, Some("x"));
    assert_eq!(title, "CHECK: x");
    let first = made.guesses.line(None, 200).expect("a line");
    assert!(
        first.starts_with("Built although the drawing differs: "),
        "{first}"
    );
    let why = crate::tried::agrees(made).err().expect("a question");
    assert_eq!(why.rule, DIFFERS);
    assert!(why.about.contains("The front view has a line"));
}

/// The ring, drawn 8 thick, with this number at its thickness.
fn ring_that_says(value: f64) -> Drawing {
    let mut d = ring(Some("THRU"));
    d.thin.push([100.0, 330.0, 124.0, 330.0]);
    d.sizes[0].value = value;
    d
}

/// A decimal comma says as much about a number as a point does: how exact it is, and so whether its line fits it.
#[test]
fn a_decimal_comma_is_held_against_its_line_as_a_point_is() {
    for (text, value) in [
        ("8.2", 8.2),
        ("8,2", 8.2),
        ("8,20", 8.2),
        ("8,2 mm", 8.2),
        ("8.0", 8.0),
        ("8,0", 8.0),
    ] {
        let mut file = ring_that_says(value).file();
        file["dimensions"][0]["text"] = text.into();
        // The scale is that of the other sizes, as a reader has it.
        file["drawing"]["scale"] =
            json!({"from": [350.0, 100.0], "to": [530.0, 100.0], "distance": 60.0, "text": "60"});
        let made = tried_from(file, None, Doubt::Build).expect("a part");
        let checks = made.built.params.checks.iter();
        let off = checks.filter(|c| c.ask == "it does not fit the length of its line");
        assert_eq!(off.count(), usize::from(value != 8.0), "{text}");
    }
}

/// The check reads no number: it only asks how fine one is written, and says the same as of the number that the builder took from
/// the text, which is always written with a point.
#[test]
fn how_fine_a_number_is_does_not_depend_on_its_sign_for_the_decimals() {
    for (text, value, one) in [
        ("12,5", 12.5, 0.1),
        ("12.5", 12.5, 0.1),
        ("0,125", 0.125, 0.001),
        (",50", 0.5, 0.01),
        ("1,250", 1.25, 0.001),
        ("1,250", 1250.0, 1.0),
        ("40", 40.0, 1.0),
        ("3 7/16", 3.4375, 0.0625),
    ] {
        let taken = number::size(text, value, file::Kind::Length, Unit::Mm).expect(text);
        assert!(taken.as_written, "{text}");
        assert_eq!(last_digit(&taken.expression, value), one, "{text}");
        assert_eq!(last_digit(text, value), one, "{text}");
    }
}

/// A block of 80 x 50 x 32 mm with one corner cut down to 14, 3 points for a mm: from the front, from above and from the right. Only
/// the way of levels.rs makes a part of it.
fn low_corner() -> Drawing {
    let mut d = Drawing::new();
    for [x, y, u, v] in [
        [100.0, 250.0, 340.0, 346.0],
        [100.0, 60.0, 340.0, 210.0],
        [400.0, 250.0, 550.0, 346.0],
    ] {
        d.solid.extend(box_of(x, y, u, v));
    }
    d.solid.extend([
        [190.0, 304.0, 340.0, 304.0],
        [190.0, 250.0, 190.0, 304.0],
        [190.0, 150.0, 340.0, 150.0],
        [190.0, 150.0, 190.0, 210.0],
        [400.0, 304.0, 460.0, 304.0],
        [460.0, 250.0, 460.0, 304.0],
    ]);
    d.thin.push([100.0, 390.0, 340.0, 390.0]);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 390.0),
        across(30.0, 100.0, 190.0, 370.0),
        down(32.0, 250.0, 346.0, 60.0),
        down(14.0, 304.0, 346.0, 370.0),
        across(50.0, 400.0, 550.0, 370.0),
        across(20.0, 400.0, 460.0, 390.0),
    ]);
    d
}

/// From a number that is 0.4 mm off its line, which the look of the builder lets pass, to what the person gets: the part with the place
/// named first, or no part and the question. By each way to a part, for each has to ask.
#[test]
fn what_the_check_finds_goes_all_the_way_to_the_person() {
    let mut low = low_corner();
    low.sizes[2].value = 32.4;
    for (d, by_levels) in [(ring_that_says(8.4), false), (low, true)] {
        let made = tried_from(d.file(), None, Doubt::Build).expect("a part");
        assert_eq!(made.built.levels.is_some(), by_levels);
        let first = made.guesses.differs.first().expect("a difference")[0].clone();

        let (design, line, _) = opened(&d, json!({}));
        assert!(
            design["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("CHECK: ")),
            "{design:#}"
        );
        let begins = format!("Built although the drawing differs: {first}");
        assert!(line.starts_with(&begins), "{line}");

        let (design, line, rows) = opened(&d, json!({"if_missing": STOP}));
        let features = design["features"].as_array().expect("features").iter();
        let kinds: Vec<&str> = features.filter_map(|f| f["type"].as_str()).collect();
        assert!(kinds.iter().all(|k| *k == "sketch"), "{kinds:?}");
        assert!(line.contains("There is no part yet"), "{line}");
        let why = rows.first().expect("a row");
        assert_eq!(
            why,
            "No part: the part differs from the drawing at one place."
        );
    }
}

/// The work of the check grows about with the square of the bodies, so a sheet with hundreds of holes is left to the look of the builder.
#[test]
fn a_part_with_hundreds_of_holes_is_not_drawn_again() {
    for (side, is_drawn) in [(2_u32, true), (18, false)] {
        let mut file = one_view(300.0);
        let [x, y] = [380.0, 220.0].map(|long| long / f64::from(side));
        let at = |i: u32| {
            [
                110.0 + x * (f64::from(i % side) + 0.5),
                110.0 + y * (f64::from(i / side) + 0.5),
            ]
        };
        let hole = |i: u32| json!([at(i)[0], at(i)[1], 4.0, 0.0, 360.0]);
        file["drawing"]["lines"][0]["arcs"] = (0..side * side).map(hole).collect();
        file["drawing"]["lines"][1]["lines"] = json!([]);
        file["drawing"]["scale"] =
            json!({"from": [100.0, 380.0], "to": [500.0, 380.0], "distance": 100.0, "text": "100"});
        let [x, y] = at(0);
        let its = &mut file["dimensions"][2];
        its["points"] = json!([[x + 4.0, y], [x, y + 4.0], [x - 4.0, y]]);
        its["value"] = json!(2);
        its["text"] = json!("\u{d8}2");
        its["count"] = json!(side * side);
        let made = tried_from(file, Some(10.0), Doubt::Build).expect("a part");
        assert_eq!(made.built.again.is_some(), is_drawn, "{side}");
        // The report says so, and it is no mark.
        assert!(is_drawn || made.guesses.unproved.is_empty() && made.guesses.differs.is_empty());
        let mut report = Report::of_a_file();
        report.part(&made);
        let report = report.json();
        let rows = report["items"].as_array().expect("rows").iter();
        let rows = rows.filter(|r| r["code"] == "second");
        let rows: Vec<&str> = rows.filter_map(|r| r["title"].as_str()).collect();
        let row = "No second check: the part has more than 200 holes and shapes";
        assert_eq!(rows, if is_drawn { vec![] } else { vec![row] });
    }
}
