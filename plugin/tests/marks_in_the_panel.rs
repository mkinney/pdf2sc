//! What a plan marks (`rounded` of it), the panel says too: a part from a saved file is built there, and no importer adds the mark
//! (#383).
//! Provenance: original code.

mod common;

use common::bar;
use common::middle::{PAPERS, Paper, Way};
use common::sheet::{Drawing, across, box_of};
use common::stepped::{rounded, stepped};
use pdf2sc_plugin::part::Part;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;

/// 0.6 points for a mm. The left hole is at 24.7, and even places are at 25.
const PAPER: &Paper = &PAPERS[0];
const OFF: f64 = 0.3;

/// With a view from the right, which shows that the plate is 8 mm thick.
fn thick(mut d: Drawing) -> Value {
    d.solid.extend(box_of(200.0, 100.0, 204.8, 136.0));
    d.dashed
        .extend([106.0, 112.0].map(|y| [200.0, y, 204.8, y]));
    d.sizes.push(across(8.0, 200.0, 204.8, 176.0));
    d.file()
}

fn pair(note: Option<&'static str>) -> Value {
    let mut d = PAPER.pair(OFF);
    d.notes
        .extend(note.map(|text| (text, "other", [300.0, 300.0])));
    thick(d)
}

/// The sentence of the panel that begins with "Assumed".
fn assumed(file: &Value) -> String {
    let text = common::told(file);
    assert!(text.starts_with("Will be built: "), "{text}");
    let its = text.lines().find(|l| l.starts_with("Assumed: "));
    its.unwrap_or_default().into()
}

/// The size from the line to the right hole, and the whole length, are those that the place of the left hole goes by.
fn is_marked(file: &Value, why: &str) {
    let text = assumed(file);
    let (_, mark) = text.split_once("check this: ").unwrap_or_default();
    let (sizes, reason) = mark.split_once(", because ").unwrap_or_default();
    let has_both = sizes.contains("100 mm") && sizes.contains("25 mm");
    assert!(has_both && reason.contains(why), "{text}");
}

#[test]
fn a_note_in_the_file_gives_the_mark_with_its_words() {
    is_marked(&pair(Some("HOLE PITCH 50.3")), "\"HOLE PITCH 50.3\"");
}

/// The page leaves out the loose texts of a sheet when it saves the sizes.
#[test]
fn a_file_that_does_not_say_what_else_is_there_gives_the_mark() {
    is_marked(&pair(None), "does not say what else stands on the sheet");
}

/// Two holes with a size from the line each, and numbers that are 0.3 mm more than their lines.
fn off_their_lines() -> Value {
    thick(PAPER.beside_line(&[25.0, -20.0], OFF))
}

#[test]
fn a_number_that_does_not_fit_its_line_says_so() {
    let text = assumed(&off_their_lines());
    for (size, line) in [("25.3 mm", "25 mm"), ("20.3 mm", "20 mm")] {
        let mark = format!("({size}), because it does not fit its line, which is {line} long");
        assert!(text.contains(&mark), "{text}");
    }
    assert_eq!(text.matches("does not fit its line").count(), 2, "{text}");
    let right = assumed(&thick(PAPER.beside_line(&[25.0, -20.0], 0.0)));
    assert!(!right.contains("does not fit"), "{right}");
}

/// The scale that judges a length is that of the others (#621): a wrong whole length has its mark too, and no right number has one.
#[test]
fn a_whole_length_that_does_not_fit_its_line_says_so() {
    let mut d = PAPER.beside_line(&[25.0], 0.0);
    d.sizes[0].value += OFF;
    let text = assumed(&thick(d));
    let mark = "(100.3 mm), because it does not fit its line, which is 100 mm long";
    assert!(text.contains(mark), "{text}");
    assert_eq!(text.matches("does not fit its line").count(), 1, "{text}");
}

/// Where no other length is left that says the scale, that is a mark and no silence.
#[test]
fn a_length_that_no_other_one_judges_says_so() {
    let mut file = thick(PAPER.beside_line(&[25.0], 0.0));
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        if size["kind"] == "length" && size["value"] != 100.0 {
            size["words"] = json!("NTS");
        }
    }
    let text = assumed(&file);
    let mark = "(100 mm), because it has no other length beside it that says the scale";
    assert!(text.contains(mark), "{text}");
}

/// One file for each rule that marks sizes, by the name of its source.
fn each_rule() -> Vec<(&'static str, Value)> {
    let mut off_the_line = PAPER.pair(OFF);
    off_the_line.sizes.extend([
        PAPER.reference(Way::Line, OFF, 0.0),
        PAPER.reference(Way::End, OFF, OFF),
    ]);
    let third = 100.0 / 3.0;
    let shared = stepped([33.0; 3], [third; 3], [12.0, 26.0, 45.0], 100.0);
    vec![
        ("open_notes.rs", pair(Some("HOLE PITCH 50.3"))),
        ("open_notes.rs", pair(None)),
        ("off_line.rs", off_their_lines()),
        ("off_line.rs", bar::rounded(202.0).file()),
        ("reference.rs", thick(off_the_line)),
        ("rounding.rs", rounded("mm", false)),
        ("rounding.rs", shared),
    ]
}

#[test]
fn the_panel_names_each_size_that_a_rule_marks() {
    for (rule, file) in each_rule() {
        let (kept, rows) = common::open(&file, &[]);
        let Part::Can(plan) = &kept.part else {
            panic!("{rule}: no part")
        };
        assert!(!plan.rounded.is_empty(), "{rule}: no size is marked");
        let text = assumed(&file);
        for (i, why) in &plan.rounded {
            let size = &rows[*i].size;
            assert!(
                text.contains(size.as_str()),
                "{rule}, {size}, {why}: {text}"
            );
        }
    }
}

/// A new rule that marks sizes needs its file above.
#[test]
fn no_rule_that_marks_sizes_is_left_out_above() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/build");
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(folder).expect("the folder") {
        let path = entry.expect("a file").path();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if text.contains("plan.rounded") {
            found.insert(path.file_name().unwrap().to_string_lossy().to_string());
        }
    }
    let known: BTreeSet<String> = each_rule().iter().map(|r| r.0.to_string()).collect();
    assert_eq!(json!(found), json!(known));
}
