//! A length that no text gives is measured, and what speaks against it (#201, docs/decisions/201-assumed.md). All drawings are made
//! up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::{Taken, assume};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::look_odd::Yes;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::comment::mark;
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::unusable::Unusable;
use serde_json::{Value, json};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
const WHOLE: f64 = std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 mm at each of these places. Only the first hole has its
/// size, and none has a place.
fn plate(holes: &[[f64; 2]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    for [x, y] in holes {
        d.arcs.push([X + x, Y + y, 9.0, 0.0, WHOLE]);
        for wall in [y - 9.0, y + 9.0] {
            d.dashed.push([440.0, Y + wall, 470.0, Y + wall]);
        }
    }
    let [x, y] = holes[0];
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [X + x, Y + y], 9.0, ALL),
    ]);
    d
}

/// The same with a hole whose place along the height is given: only the 30 mm from the left are missing.
fn one_missing() -> Drawing {
    let mut d = plate(&[[90.0, 40.0]]);
    d.sizes.push(down(13.333, Y, Y + 40.0, 370.0));
    d
}

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn taken(d: &Drawing) -> (File, Vec<Taken>) {
    let mut file = seen(&d.file());
    let taken = assume(&mut file, true).unwrap();
    assert!(plan_with(&file, Which::None).is_ok());
    (file, taken)
}

/// Why nothing was taken. The file is as it was then.
fn question(mut file: File) -> Stop {
    let before = file.dimensions.len();
    let counts: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    let why = assume(&mut file, true).err().expect("a question");
    assert_eq!(file.dimensions.len(), before);
    assert!(file.dimensions.iter().map(|d| d.count).eq(counts));
    assert!(file.dimensions.iter().all(|d| d.words.is_none()));
    why
}

fn says(file: File, words: &str) {
    let about = question(file).about;
    let not = "it was not taken from the lines, because";
    assert!(about.contains(not) && about.contains(words), "{about}");
}

fn comment(file: File, size: usize) -> String {
    let kept = Kept::new(file, None);
    mark(&kept.sizes[size], &kept)
}

#[test]
fn a_length_that_is_missing_is_measured_and_says_so() {
    let (file, taken) = taken(&one_missing());
    let [one] = taken.as_slice() else {
        panic!("{} were taken", taken.len());
    };
    let d = &file.dimensions[one.size];
    assert_eq!((d.value, d.text.as_deref()), (Some(30.0), Some("30")));
    assert!(d.doubtful);
    assert_eq!(one.ask, "measured from the left edge of the front view");
    assert!(
        one.whole
            .contains("measure 30 \u{b1} 0.09 mm, and 30 mm was taken"),
        "{}",
        one.whole
    );
    let (size, comment) = (one.size, comment(file, one.size));
    assert_eq!(size, 5);
    assert!(
        comment.contains("measured from the lines of the drawing as 30"),
        "{comment}"
    );
    assert!(!comment.contains("on the drawing \""), "{comment}");
}

#[test]
fn a_measured_length_has_no_general_tolerance() {
    let mut json = one_missing().file();
    let rule = json!({"for": "all", "places": null, "upper": 0.2, "lower": -0.2});
    json["drawing"]["general_tolerance"] =
        json!({"from": "drawing", "text": "as drawn", "standard": null, "rules": [rule]});
    let mut file = seen(&json);
    let size = assume(&mut file, true).unwrap()[0].size;
    let kept = Kept::new(file, None);
    let says = |i: usize| mark(&kept.sizes[i], &kept).contains("general tolerance \u{b1}0.2 mm");
    assert!(says(0) && !says(size));
}

#[test]
fn the_number_is_neat_only_within_the_error_of_the_lines() {
    let at = |x: f64| {
        let mut d = one_missing();
        d.arcs[0][0] = X + x;
        d.sizes[3] = round("diameter", 6.0, [X + x, Y + 40.0], 9.0, ALL);
        let (file, taken) = taken(&d);
        let text = file.dimensions[taken[0].size].text.clone().unwrap();
        (text, taken[0].whole.clone())
    };
    let (text, whole) = at(90.15);
    assert_eq!(text, "30");
    assert!(whole.contains("30.05 \u{b1} 0.09 mm, and 30 mm"), "{whole}");
    assert_eq!(at(91.0).0, "30.3");
}

#[test]
fn a_sheet_that_is_not_to_scale_is_not_measured() {
    let mut note = seen(&one_missing().file());
    note.texts.push("DO NOT SCALE DRAWING".into());
    says(note, "\"DO NOT SCALE DRAWING\"");
    let mut json = one_missing().file();
    json["drawing"]["title_block"]["scale"] = json!("N.T.S.");
    says(seen(&json), "\"N.T.S.\"");
}

#[test]
fn sizes_that_disagree_with_the_lines_are_no_scale() {
    // A picture that is stretched along its height, and a view with a piece broken out of its length.
    for (size, value) in [(1, 42.0), (0, 200.0)] {
        let mut d = one_missing();
        d.sizes[size].value = value;
        says(
            seen(&d.file()),
            "are not drawn in one scale in the front view",
        );
    }
}

#[test]
fn without_a_size_to_compare_with_it_stays_a_question() {
    // How wide the plate is: the two sizes of the front view run along its height, and a round that can be read in two ways
    // proves nothing.
    let mut json = one_missing().file();
    json["dimensions"][3]["other_readings"] = json!(["88"]);
    json["dimensions"].as_array_mut().unwrap().remove(0);
    says(seen(&json), "no size of the front view runs this way");
    // The view from the side has its height only, and the scale of the front view says nothing about it.
    let mut d = one_missing();
    d.sizes.push(across(30.0, X, X + 90.0, 130.0));
    d.sizes.remove(2);
    says(seen(&d.file()), "says the scale of the view from the right");
}

#[test]
fn a_view_in_another_scale_changes_nothing_in_this_one() {
    // The thickness is drawn twice as large as the rest.
    let mut d = one_missing();
    d.solid.truncate(4);
    d.solid.extend(box_of(440.0, Y, 500.0, Y + 120.0));
    d.dashed.iter_mut().for_each(|l| l[2] = 500.0);
    d.sizes[2] = across(10.0, 440.0, 500.0, 300.0);
    let (file, all) = taken(&d);
    assert_eq!(all.len(), 1);
    assert_eq!(file.dimensions[all[0].size].value, Some(30.0));
}

#[test]
fn a_number_with_two_readings_does_not_prove_the_scale() {
    let mut json = one_missing().file();
    for d in json["dimensions"].as_array_mut().unwrap() {
        d["other_readings"] = json!(["88"]);
    }
    says(seen(&json), "no size at the front view says its scale");
}

#[test]
fn a_size_of_the_drawing_wins_over_a_measured_one() {
    let mut json = one_missing().file();
    let n = common::size(
        &mut json,
        "length",
        30.05,
        &[[X, 130.0], [X + 90.0, 130.0]],
        Some("REF"),
    );
    common::set(
        &mut json["dimensions"][n],
        json!({"role": "reference", "tolerance": null}),
    );
    let mut file = seen(&json);
    assert!(assume(&mut file, true).unwrap().is_empty());
    let plan = plan_with(&file, Which::None).ok().unwrap();
    assert!(plan.sizes.contains(&n));
}

#[test]
fn a_size_for_reference_wins_also_when_another_place_is_missing() {
    let mut json = plate(&[[90.0, 40.0]]).file();
    let at = [[X, 130.0], [X + 90.0, 130.0]];
    let n = common::size(&mut json, "length", 30.05, &at, Some("REF"));
    let more = json!({"role": "reference", "tolerance": null});
    common::set(&mut json["dimensions"][n], more);
    let all = assume(&mut seen(&json), true).unwrap();
    let asks: Vec<&str> = all.iter().map(|t| t.ask.as_str()).collect();
    assert_eq!(asks, ["measured from the upper edge of the front view"]);
}

#[test]
fn a_small_drawing_of_a_large_part_is_not_measured() {
    let mut d = one_missing();
    d.sizes.iter_mut().for_each(|s| s.value *= 10.0);
    says(seen(&d.file()), "too small to measure");
}

#[test]
fn without_a_known_edge_it_is_measured_from_what_is_nearest() {
    // Only how far the two holes are apart is known.
    let mut d = plate(&[[60.0, 60.0], [180.0, 60.0]]);
    d.sizes[3].count = 2;
    d.sizes[0] = across(40.0, X + 60.0, X + 180.0, 130.0);
    d.sizes.push(down(20.0, Y, Y + 60.0, 370.0));
    let (file, all) = taken(&d);
    assert_eq!(file.dimensions[all[0].size].value, Some(20.0));
    // So it says the way and the view.
    let way = "from left to right in the front view";
    assert_eq!(all[0].ask, format!("measured {way}"));
    let whole = &all[0].whole;
    assert!(
        whole.starts_with(&format!("No size was read for this length, {way}. ")),
        "{whole}"
    );
}

#[test]
fn a_comb_with_more_places_than_anybody_checks_is_a_question() {
    let mut d = plate(&[[90.0, 40.0]]);
    d.solid.remove(0);
    let teeth = (0..24).map(|i| X + 10.0 * f64::from(i));
    for x in teeth {
        d.solid.extend([
            [x, Y, x + 5.0, Y],
            [x + 5.0, Y, x + 5.0, Y + 12.0],
            [x + 5.0, Y + 12.0, x + 10.0, Y + 12.0],
            [x + 10.0, Y + 12.0, x + 10.0, Y],
        ]);
    }
    says(seen(&d.file()), "more than 40 sizes are missing");
}

#[test]
fn what_was_taken_before_the_question_is_not_kept() {
    // The size for both rounds and the place of one along the plate can be taken, and how high it is cannot.
    let mut file = seen(&plate(&[[60.0, 60.0], [180.0, 60.0]]).file());
    let line = [[370.0, Y], [370.0, Y + 60.0]];
    file.unread = Some(vec![line]);
    let before = file.clone();
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!(all.len(), 2);
    let diameter = |file: &File| file.dimensions[3].count;
    assert_eq!([&before, &file].map(diameter), [1.0, 2.0]);
    pdf2sc_plugin::assume::undo(&mut file, all);
    assert!(file == before);
    says(file, "could not be read");
}

#[test]
fn a_dimension_line_there_whose_number_was_not_read_is_a_question() {
    let mut file = seen(&one_missing().file());
    file.unread = Some(vec![[[X, 130.0], [X + 90.0, 130.0]]]);
    says(
        file,
        "the number of a dimension line there could not be read",
    );
    // The place can follow from any other one that runs this way, such as the whole width.
    let mut file = seen(&one_missing().file());
    file.unread = Some(vec![[[X, 130.0], [X + 240.0, 130.0]]]);
    says(file, "could not be read");
    // One from beside the view to this place.
    let mut file = seen(&one_missing().file());
    file.unread = Some(vec![[[X - 30.0, 130.0], [X + 90.0, 130.0]]]);
    says(file, "could not be read");
    // One that runs the other way, or beside the view, says nothing about it.
    let mut file = seen(&one_missing().file());
    let beside = [[X + 340.0, 130.0], [X + 370.0, 130.0]];
    file.unread = Some(vec![[[X + 30.0, Y], [X + 30.0, Y + 120.0]], beside]);
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}

/// Who says "Build it, and mark each guess" gets it measured, with a mark that says so. A yes to one odd line is none to this (#469).
#[test]
fn a_dimension_line_without_its_number_is_measured_only_with_the_general_yes() {
    let with = |despite: Option<Yes>, past_unread: bool| {
        let mut file = seen(&one_missing().file());
        file.unread = Some(vec![[[X, 130.0], [X + 90.0, 130.0]]]);
        (file.despite, file.past_unread) = (despite, past_unread);
        file
    };
    let all = assume(&mut with(Some(Yes::Any), true), true).unwrap();
    let whole = &all[0].whole;
    assert!(
        whole.contains("look for it on the drawing, it counts"),
        "{whole}"
    );
    let one_line = Yes::To(([X, Y], [X, Y + 120.0]));
    for despite in [None, Some(one_line)] {
        says(with(despite, false), "could not be read");
    }
}

#[test]
fn a_size_that_was_seen_and_could_not_be_used_is_a_question() {
    let with = |kind: Kind, value: Option<f64>, points: &[[f64; 2]]| {
        let mut file = seen(&one_missing().file());
        file.unusable.push(Unusable {
            kind,
            text: "3O".into(),
            value,
            points: points.to_vec(),
            corners: None,
        });
        file
    };
    let to_the_hole = [[X, 130.0], [X + 90.0, 130.0]];
    let words = "the size \"3O\" can be about this, and it could not be used";
    says(with(Kind::Length, None, &to_the_hole), words);
    // Nobody knows where it is, and it is no longer than the view.
    says(with(Kind::Length, Some(31.0), &[]), words);
    // One that runs the other way, one of another kind, and one that is longer than the whole view.
    let up = [[60.0, Y], [60.0, Y + 40.0]];
    for file in [
        with(Kind::Length, None, &up),
        with(Kind::Diameter, None, &[]),
        with(Kind::Length, Some(500.0), &[]),
    ] {
        let mut file = file;
        assert_eq!(assume(&mut file, true).unwrap().len(), 1);
    }
}

#[test]
fn a_hole_beside_the_middle_is_not_put_there() {
    // A mm beside it: both places are measured.
    let (_, all) = taken(&plate(&[[123.0, 60.0]]));
    assert_eq!(all.len(), 2);
    assert!(all.iter().all(|t| t.ask.starts_with("measured from")));
    // The person has said that it is not meant so.
    let mut file = seen(&plate(&[[120.0, 60.0]]).file());
    assert!(assume(&mut file, false).is_err());
}
