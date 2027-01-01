//! A length that is taken as the size of a round (#163): the size is marked, the report has its row, and the name of the design says
//! CHECK. The distance of two holes above the round is never taken so.
//! Provenance: original code, on the made-up plate of the builder's tests.

use crate::answers_tests::common::spanned::{long, plate, two_small};
use crate::part::{Built, Why};
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, tried};
use pdf2sc_plugin::file::read;
use serde_json::Value;

fn made(file: Value) -> Result<Built, String> {
    with(file, Doubt::Build).map_err(|w| w.rule)
}

pub fn with(mut file: Value, doubt: Doubt) -> Result<Built, Why> {
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let mut file = read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let typed = Answers {
        doubt,
        ..Answers::default()
    };
    tried(read, typed, &[]).1.map(|t| t.built)
}

#[test]
fn a_length_that_is_taken_as_the_size_of_a_round_is_marked_and_has_its_row() {
    let built = made(plate(30.0, long)).expect("a part");
    let all = built.params.all.iter();
    let marks = all.filter_map(|p| p["comment"].as_str());
    let marks: Vec<&str> = marks.filter(|c| c.starts_with("?? check this:")).collect();
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks[0].contains("was taken as its size"), "{marks:?}");
    let checks = &built.params.checks;
    let asks = |end: &str| checks.iter().any(|c| c.row().ends_with(end));
    assert!(asks("is it the size of this round?"), "{checks:?}");
    let rows = built.assumed.iter();
    let rows: Vec<String> = rows.filter_map(|t| assumed(t, &built.params)).collect();
    let is = |r: &&String| r.contains("is taken as the size of a round");
    let row = rows.iter().find(is).expect("a row");
    assert!(row.starts_with("Assumed: "), "{row}");
}

/// The builder asks for the hole (plugin/tests/over_round.rs). A drop goes on by that question: the hole is measured from the lines
/// as a size of its own, with its mark, and the length stays the distance of the two small holes.
#[test]
fn the_distance_of_two_holes_above_a_round_is_never_its_size() {
    for r in [30.0, 29.7] {
        let built = made(plate(r, two_small)).expect("a part");
        let texts = |key: &str| -> Vec<String> {
            let all = built.params.all.iter();
            let texts = all.filter_map(|p| p[key].as_str().map(String::from));
            texts.collect()
        };
        let marks = texts("comment");
        let marks: Vec<&String> = marks.iter().filter(|c| c.starts_with("??")).collect();
        assert_eq!(marks.len(), 1, "{marks:?}");
        let measured = marks[0].contains("No size was read for this diameter");
        assert!(
            measured && marks[0].contains("The lines measure"),
            "{marks:?}"
        );
        assert!(texts("name").iter().any(|n| n == "hole_1_width_apart"));
        assert!(!built.assumed.iter().any(|t| t.contains("is taken as")));
    }
}

/// With "Stop and tell me" nothing is taken from a length: there is no part, and the question names the length that can be the size.
#[test]
fn with_stop_the_size_of_the_round_is_asked_for() {
    const ASKS: &str = "Is it the size of this round?";
    let asked = |file| with(file, Doubt::Stop).err().expect("a question");
    let why = asked(plate(30.0, long));
    assert_eq!(why.rule, "a circle without a size");
    assert!(why.about.contains("20"), "{}", why.about);
    assert!(why.about.contains(ASKS), "{}", why.about);
    // Where the length is about something else, it is not named.
    let why = asked(plate(30.0, two_small));
    assert!(!why.about.contains(ASKS), "{}", why.about);
}
