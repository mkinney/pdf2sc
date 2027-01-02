//! A length for reference is heard before a middle line in the middle of the outline (#383): whether the builder goes by its number.
//! Where the hole of the finished part is then, plugin/importer/src/heard_tests.rs measures.
//! Provenance: original code.

mod common;

use common::middle::{PAPERS, Paper, WAYS, Way};
use common::set;
use common::sheet::{Drawing, Said, across, down};
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};

/// The number of the length for reference: it stands behind the four sizes of the plate and the one from the line.
const REFERENCE: usize = 5;
const NO_PLACE: &str = "a place without a size";

/// `change`: what else the length for reference has.
fn made(paper: &Paper, d: &Drawing, change: Option<Value>) -> Result<Plan, String> {
    let mut file = d.file();
    let unit = json!(if paper.inch { "inch" } else { "mm" });
    file["drawing"]["unit"] = unit.clone();
    if let Some(fields) = change {
        set(&mut file["dimensions"][REFERENCE], fields);
    }
    let thick = common::size(&mut file, "length", 0.3, &[], None);
    let name = json!({"name": "thickness"});
    set(&mut file["dimensions"][thick], name);
    for size in file["dimensions"].as_array_mut().unwrap() {
        size["unit"] = unit.clone();
    }
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    plan(&file).map_err(|why| why.rule)
}

fn with(mut d: Drawing, more: Said) -> Drawing {
    d.sizes.push(more);
    d
}

fn goes_by_it(plan: &Plan) -> bool {
    plan.sizes.contains(&REFERENCE)
}

#[test]
fn the_number_wins_where_it_says_something_else() {
    for paper in &PAPERS {
        let off = paper.little(false);
        for way in WAYS {
            for (drawn, more) in [(off, 0.0), (0.0, off)] {
                let d = with(paper.pair(drawn), paper.reference(way, drawn, more));
                let plan = made(paper, &d, None).unwrap();
                assert!(goes_by_it(&plan), "{paper:?} {way:?} {drawn} {more}");
            }
        }
    }
}

#[test]
fn one_that_agrees_is_not_used() {
    for paper in &PAPERS {
        for way in WAYS {
            let d = with(paper.pair(0.0), paper.reference(way, 0.0, 0.0));
            let plan = made(paper, &d, None).unwrap();
            assert!(!goes_by_it(&plan), "{paper:?} {way:?}");
        }
    }
}

/// 25 can also be 26: the line proves neither, so the part goes by the size, which has its mark.
#[test]
fn one_with_two_readings_is_used() {
    let paper = &PAPERS[1];
    let d = with(paper.pair(0.0), paper.reference(Way::Line, 0.0, 0.0));
    let two = json!({"other_readings": ["26"]});
    assert!(goes_by_it(&made(paper, &d, Some(two)).unwrap()));
}

/// Nobody has confirmed it, so it cannot be used; and it says something else.
#[test]
fn one_that_cannot_be_used_gives_a_question() {
    let paper = &PAPERS[1];
    let of = |more: f64| {
        let d = with(paper.pair(0.0), paper.reference(Way::Line, 0.0, more));
        let open = json!({"confirmed": false});
        made(paper, &d, Some(open)).map(|_| ())
    };
    assert_eq!(of(0.0), Ok(()));
    assert_eq!(of(paper.little(false)), Err(NO_PLACE.into()));
}

/// One that ends beside each place of the view can be about any of them; one that runs the other way is about none.
#[test]
fn one_that_leads_to_no_place_speaks_against_the_line() {
    let paper = &PAPERS[1];
    let of = |one: Said| {
        let d = with(paper.pair(0.0), one.words("REF"));
        made(paper, &d, None).map(|_| ())
    };
    assert_eq!(of(across(28.0, 122.0, 150.0, 50.0)), Err(NO_PLACE.into()));
    assert_eq!(of(down(28.0, 122.0, 150.0, 50.0)), Ok(()));
}

/// Two lengths in a row, from the left end to a short middle line and from there to the hole.
#[test]
fn two_in_a_row_are_heard_together() {
    let paper = &PAPERS[1];
    let of = |second: f64| {
        let mut d = paper.pair(0.0);
        d.sizes.push(across(10.0, 100.0, 110.0, 50.0).words("REF"));
        d.sizes
            .push(across(second, 110.0, 125.0, 50.0).words("REF"));
        d.chain.push([110.0, 105.0, 110.0, 125.0]);
        made(paper, &d, None).map(|p| p.sizes.contains(&6))
    };
    assert_eq!(of(15.0), Ok(false));
    assert_ne!(of(15.2), Ok(false));
}
