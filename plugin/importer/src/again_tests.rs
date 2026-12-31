//! The check of slice 11 beside the look of the builder (#319): what it says goes to its sizes and into the report, a doubt about a
//! number is closed only by other sizes, and what the builder asks stays.
//! Provenance: original code.

use crate::again::Again;
use crate::again_marks::{differs, marks, unproved};
use crate::answers_tests::common::sheet::{angle, one_view, ring, tapped_plate};
use crate::ask::Question;
use crate::sizes::Read;
use crate::tried::{Answers, DIFFERS, Doubt, Tried, tried};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::given::{Given, Kind, Place, Size};
use pdf2sc_check::verdict::{Finding, State, Verdict};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn tried_from(mut file: Value, thickness: Option<f64>, doubt: Doubt) -> Result<Tried, String> {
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
        not_to_scale: false,
        words: words.into(),
    };
    let twice = |size: usize, with: [usize; 2]| Finding::Twice {
        size,
        with: with.to_vec(),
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
        by_fit: BTreeSet::new(),
        fine: Fine::default(),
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

/// Three lengths side by side at 2 points for a unit, of which the last one is doubted. Its number in the file is 6.
fn side_by_side() -> Again {
    let mut its = by_hand(vec![]);
    its.verdict.findings.clear();
    its.given.views = vec![pdf2sc_check::given::Look {
        area: pdf2sc_sheet::Area::of([0.0, 0.0, 300.0, 300.0]),
        frame: pdf2sc_check::draw::Frame::FRONT,
        scale: 2.0,
        cut: pdf2sc_check::given::Cut::Plain,
    }];
    let mut at = 0.0;
    for size in &mut its.given.sizes[..3] {
        let (from, to) = ([at, 10.0], [at + 2.0 * size.value.expect("a number"), 10.0]);
        let line = [from, to];
        size.place = Place::Between { from, to, line };
        at = to[0];
    }
    its
}

/// The trial of #319: the line closes the doubt about the number, and nothing when something else is asked at the size, at one of the
/// two that say the scale, or when the number has picked the line.
#[test]
fn the_own_line_answers_a_doubt_about_the_number_alone() {
    let its = side_by_side();
    let mut doubts = BTreeMap::from([(6, vec![number()])]);
    let closed = marks(&its, &mut doubts);
    assert_eq!(closed.len(), 1);
    assert!(closed[0].1.contains("its own line"), "{}", closed[0].1);
    assert!(doubts.is_empty());
    for more in [6, 4] {
        let mut doubts = BTreeMap::from([(6, vec![number()])]);
        doubts.entry(more).or_default().push(other());
        assert!(marks(&its, &mut doubts).is_empty());
        assert!(doubts[&6].iter().any(|q| q.of_number));
    }
    let mut picked = side_by_side();
    picked.by_fit = BTreeSet::from([2]);
    let mut doubts = BTreeMap::from([(6, vec![number()])]);
    assert!(marks(&picked, &mut doubts).is_empty());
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
    let made = tried_from(d.file(), None, Doubt::Stop).expect("a part");
    let again = made.built.again.as_ref().expect("the check takes it");
    let found = &again.verdict.findings;
    assert_eq!(again.verdict.state(), State::Fits, "{found:?}");
    assert!(made.guesses.differs.is_empty() && made.guesses.unproved.is_empty());
    assert!(made.built.params.asked.is_empty());
}

/// The sheet draws the hole for M3 as wide as the thread, and the part has its drill: the same hole, and no difference. As wide as no
/// thread M3 can be, it stays one.
#[test]
fn a_thread_drawn_at_its_outside_is_no_difference() {
    let drawn = |radius: f64| {
        let mut d = tapped_plate(10.0, "M3 THRU");
        let wall = |x: &mut f64, middle: f64| {
            if ((*x - middle).abs() - 3.75).abs() < 1e-9 {
                *x = middle + radius * (*x - middle).signum();
            }
        };
        d.arcs[0][2] = radius;
        for [x, y, u, v] in &mut d.dashed {
            wall(x, 190.0);
            wall(u, 190.0);
            wall(y, 210.0);
            wall(v, 210.0);
        }
        tried_from(d.file(), None, Doubt::Build)
    };
    for radius in [3.75, 4.5] {
        let made = drawn(radius).expect("a part");
        let again = made.built.again.as_ref().expect("the check takes it");
        let found = &again.verdict.findings;
        assert!(made.guesses.differs.is_empty(), "{radius}: {found:?}");
    }
    let wide = drawn(9.0);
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
