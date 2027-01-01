//! What is taken when a size is missing, and what speaks against it (#201, docs/decisions/201-assumed.md). All drawings are made
//! up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::{Taken, assume};
use pdf2sc_plugin::build::Stop;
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

/// The same with two holes and their places: only for how many of them the one size is stands nowhere.
fn pair() -> Drawing {
    let mut d = plate(&[[60.0, 60.0], [180.0, 60.0]]);
    d.sizes.extend([
        across(20.0, X, X + 60.0, 130.0),
        across(60.0, X, X + 180.0, 120.0),
        down(20.0, Y, Y + 60.0, 370.0),
    ]);
    d
}

fn one() -> Drawing {
    plate(&[[120.0, 60.0]])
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
    let all = |f: &File| -> Vec<_> {
        let sizes = f.dimensions.iter();
        sizes
            .map(|d| {
                (
                    d.count,
                    d.words.as_deref().map(String::from),
                    d.in_the_middle,
                )
            })
            .collect()
    };
    let before = all(&file);
    let why = assume(&mut file, true).err().expect("a question");
    assert_eq!(all(&file), before);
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
fn a_sheet_that_is_not_to_scale_is_a_question() {
    for d in [one(), pair()] {
        let mut note = seen(&d.file());
        note.texts.push("DO NOT SCALE DRAWING".into());
        says(note, "\"DO NOT SCALE DRAWING\"");
        let mut json = d.file();
        json["drawing"]["title_block"]["scale"] = json!("N.T.S.");
        says(seen(&json), "\"N.T.S.\"");
        json["drawing"]["title_block"]["scale"] = json!("NONE");
        says(seen(&json), "\"NONE\"");
    }
}

#[test]
fn sizes_that_disagree_with_the_lines_speak_against_it() {
    // A picture that is stretched along its height, and a view with a piece broken out of its length.
    for (size, value) in [(1, 42.0), (0, 200.0)] {
        for mut d in [one(), pair()] {
            d.sizes[size].value = value;
            says(
                seen(&d.file()),
                "are not drawn in one scale in the front view",
            );
        }
    }
}

#[test]
fn a_file_without_its_sheet_gets_nothing() {
    for d in [one(), pair()] {
        let mut file = seen(&d.file());
        file.unread = None;
        says(file, "the file lacks the notes");
    }
}

#[test]
fn a_hole_that_is_drawn_in_the_middle_is_put_there() {
    let (file, all) = taken(&one());
    assert_eq!((all.len(), all[0].size), (1, 3));
    assert_eq!(all[0].ask, "is it in the middle?");
    // The word is not on the drawing, and nothing says so.
    let comment = comment(file, 3);
    assert!(!comment.to_uppercase().contains("CENTERED"), "{comment}");
    let plan = plan_with(&seen(&one().file()), Which::None);
    assert!(plan.is_err());
}

#[test]
fn a_dimension_line_to_the_middle_whose_number_was_not_read_is_a_question() {
    let with = |line: [[f64; 2]; 2]| {
        let mut file = seen(&one().file());
        file.unread = Some(vec![line]);
        file
    };
    let words = "the number of a dimension line there could not be read";
    says(with([[X, 130.0], [X + 120.0, 130.0]]), words);
    says(with([[370.0, Y], [370.0, Y + 60.0]]), words);
    // One at another place is none.
    let mut file = with([[X, 130.0], [X + 200.0, 130.0]]);
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}

/// This drawing with a size on it that no part can go by.
fn with_unusable(d: &Drawing, kind: Kind, value: Option<f64>, points: &[[f64; 2]]) -> File {
    let mut file = seen(&d.file());
    file.unusable.push(Unusable {
        kind,
        text: "7.O".into(),
        value,
        points: points.to_vec(),
        corners: None,
    });
    file
}

fn is_taken(mut file: File) {
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}

#[test]
fn a_size_that_could_not_be_used_speaks_against_what_it_can_be_about() {
    let words = "the size \"7.O\" can be about this, and it could not be used";
    let circle = |x: f64| ALL.map(|a| [X + x + 9.0 * a.cos(), Y + 60.0 + 9.0 * a.sin()]);
    // At the other hole, or nobody knows where.
    for points in [&circle(180.0)[..], &[]] {
        says(with_unusable(&pair(), Kind::Diameter, None, points), words);
    }
    says(with_unusable(&pair(), Kind::Length, None, &[]), words);
    // At another place, and what is no size of a round.
    is_taken(with_unusable(&pair(), Kind::Diameter, None, &circle(120.0)));
    is_taken(with_unusable(&pair(), Kind::Angle, None, &[]));

    let to_the_middle = [[X, 130.0], [X + 120.0, 130.0]];
    for (value, points) in [
        (None, &[][..]),
        (Some(38.0), &[]),
        (None, &to_the_middle),
        (Some(500.0), &to_the_middle),
    ] {
        says(with_unusable(&one(), Kind::Length, value, points), words);
    }
    is_taken(with_unusable(&one(), Kind::Diameter, None, &[]));
    is_taken(with_unusable(&one(), Kind::Angle, None, &[]));
    // Nothing in a view of 80 x 40 is 500 mm from its edge.
    is_taken(with_unusable(&one(), Kind::Length, Some(500.0), &[]));
    is_taken(with_unusable(&pair(), Kind::Length, Some(500.0), &[]));
}

/// A number that found no use stops the guess only when it can be the size of one of these rounds (#537).
#[test]
fn a_number_without_a_line_speaks_against_rounds_that_it_can_be_the_size_of() {
    // A text of 12 x 8 points whose line begins here, level or upright on the page.
    let level = |x: f64, y: f64| Some([[x, y], [x + 12.0, y], [x + 12.0, y - 8.0], [x, y - 8.0]]);
    let upright = |x: f64, y: f64| Some([[x, y], [x, y - 12.0], [x - 8.0, y - 12.0], [x - 8.0, y]]);
    // Above the view, and 4 points beside the second hole.
    let (far, near) = (level(X, Y - 60.0), level(X + 193.0, Y + 64.0));
    let length = Kind::Length;
    // The holes are drawn 6 mm wide.
    for (kind, value, corners, stops) in [
        (length, Some(53.0), far, false),
        (length, Some(1.0), far, false),
        (length, Some(53.0), level(X + 114.0, Y + 64.0), false),
        (length, Some(53.0), upright(X + 120.0, Y + 64.0), false),
        // It stands at one of them.
        (length, Some(53.0), near, true),
        (length, Some(8.0), near, true),
        (length, Some(8.0), upright(X + 180.0, Y + 49.0), true),
        // It is about as large as they are drawn, across or from the middle.
        (length, Some(6.5), far, true),
        (length, Some(3.0), far, true),
        // It has the sign of a round.
        (Kind::Diameter, Some(9.0), far, true),
        (Kind::Radius, Some(9.0), far, true),
        // Nobody knows which number it is, or where it stands.
        (length, None, far, true),
        (length, Some(53.0), None, true),
        (length, Some(53.0), Some([[X, Y - 60.0]; 4]), true),
    ] {
        let mut file = with_unusable(&pair(), kind, value, &[]);
        file.unusable[0].corners = corners;
        let why = assume(&mut file, true).err().map(|stop| stop.about);
        let case = format!("{kind:?} {value:?} {corners:?}: {why:?}");
        assert_eq!(why.is_some(), stops, "{case}");
        let said = "can be about this, and it could not be used";
        assert!(why.is_none_or(|w| w.contains(said)), "{case}");
    }
}

/// The same number still says where a hole can be.
#[test]
fn a_number_without_a_line_far_from_a_hole_can_be_its_place() {
    let mut file = with_unusable(&one(), Kind::Length, Some(38.0), &[]);
    file.unusable[0].corners = Some([[X, 90.0], [X + 12.0, 90.0], [X + 12.0, 82.0], [X, 82.0]]);
    says(file, "the size \"7.O\" can be about this");
}

#[test]
fn a_length_without_a_line_in_the_file_speaks_against_the_middle() {
    let mut json = one().file();
    let n = common::size(&mut json, "length", 38.0, &[], None);
    // Without a line any other one stops the part by itself.
    common::set(
        &mut json["dimensions"][n],
        json!({"text": "38", "role": "reference"}),
    );
    says(seen(&json), "the size \"38\" can be about this");
}

#[test]
fn a_round_for_reference_without_a_line_speaks_against_the_equal_ones() {
    let mut json = pair().file();
    let n = common::size(&mut json, "diameter", 6.1, &[], None);
    let more = json!({"text": "\u{d8}6.1", "role": "reference", "tolerance": null});
    common::set(&mut json["dimensions"][n], more);
    says(seen(&json), "6.1\" can be about this");
}

#[test]
fn a_dimension_line_across_an_equal_round_whose_number_was_not_read_is_a_question() {
    let mut file = seen(&pair().file());
    let y = Y + 100.0;
    file.unread = Some(vec![[[X + 171.0, y], [X + 189.0, y]]]);
    says(
        file,
        "the number of a dimension line there could not be read",
    );
}

#[test]
fn words_at_the_hole_that_nobody_knows_are_a_question() {
    let mut d = one();
    d.sizes[3].words = Some("SPOTFACE");
    let mut file = seen(&d.file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert!(all.len() < 2, "the same is taken {} times", all.len());
    let about = question(seen(&d.file())).about;
    assert!(about.contains("\"SPOTFACE\" beside"), "{about}");
}

/// How a round hole is made, or that it is one, says nothing about its shape (#301).
#[test]
fn a_hole_that_is_drilled_or_reamed_is_a_hole() {
    for words in ["DRILL", "REAM", "HOLE", "DRILL, THRU", "BORED"] {
        let mut d = one();
        d.sizes[3].words = Some(words);
        let (_, all) = taken(&d);
        assert_eq!(all.len(), 1, "{words}");
    }
}

/// A text of the drawing, whatever it is, is never taken for what the program has assumed.
#[test]
fn centered_as_drawn_on_the_sheet_is_a_word_of_the_sheet() {
    let mut d = one();
    d.sizes[3].words = Some("CENTERED AS DRAWN");
    let (file, all) = taken(&d);
    assert!(all.is_empty() && file.dimensions.iter().all(|d| !d.in_the_middle));
}

#[test]
fn equal_rounds_get_the_one_size() {
    let (file, all) = taken(&pair());
    assert_eq!((all.len(), all[0].size), (1, 3));
    assert_eq!(all[0].ask, "is it for all 2 equal rounds?");
    assert_eq!(file.dimensions[3].count, 2.0);
    // Its own words say for how many it is.
    let mut json = pair().file();
    json["dimensions"][3]["text"] = json!("1X \u{d8}6");
    says(seen(&json), "stands how often it is there");
    // The reader saw it in a text beside the size.
    let mut file = seen(&pair().file());
    file.counted.insert(3);
    says(file, "stands how often it is there");
    // Of three rounds one has the same size again: it is for the other two.
    let mut three = plate(&[[60.0, 60.0], [180.0, 60.0], [120.0, 60.0]]);
    let last = [X + 120.0, Y + 60.0];
    three.sizes.push(round("diameter", 6.0, last, 9.0, ALL));
    let mut file = seen(&three.file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!(all[0].ask, "is it for all 2 equal rounds?");
    // Another one has another size.
    let mut d = pair();
    let at = [X + 180.0, Y + 60.0];
    d.sizes.push(round("diameter", 6.1, at, 9.0, ALL));
    let (_, none) = taken(&d);
    assert!(none.is_empty());
}
