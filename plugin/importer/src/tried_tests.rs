//! "When something is missing or does not fit" (#188) on made-up sheets: which guesses are tried, in which order, and how the part says
//! them. Each volume is school arithmetic.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{
    Drawing, across, angle, box_of, clamp, down, plate_among_views, round_corner, step_in_lines,
};
use crate::answers_tests::said;
use crate::circles::NO_ROUND;
use crate::part::{ODD, Why};
use crate::report::Report;
use crate::sizes::Read;
use crate::tests::StandIn;
use crate::tried::{AT_FIRST, Answers, Doubt, STOP, Tried, one_text, tried, two};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// The sheet as the web page saves it when a person has confirmed each size.
fn bytes(d: &Drawing) -> Vec<u8> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file.to_string().into_bytes()
}

pub fn made(d: &Drawing, thickness: Option<f64>, doubt: Doubt) -> Result<Tried, Why> {
    let mut file = pdf2sc_plugin::file::read(&bytes(d)).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    tried(read, Answers { thickness, doubt }, &[]).1
}

/// The design, the first line and the rows. SolidCraft's part is that of `d` itself.
pub fn opened(d: &Drawing, options: Value) -> (Value, String, Vec<String>) {
    let solid = made(d, None, Doubt::Build).ok().map(|t| t.built.solid);
    let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
    let out = crate::saved::open(&bytes(d), &options.to_string(), &mut host).expect("opened");
    said(&out.design, &out.report)
}

pub fn is_about(got: f64, right: f64) {
    assert!((got / right - 1.0).abs() < 1e-3, "{got}, not {right}");
}

fn hole(deep: f64) -> f64 {
    FRAC_PI_4 * 36.0 * deep
}

/// 80 x 40 x 30 mm with a hole and a round corner of 8 mm at its long edge.
fn with_its_corner() -> f64 {
    80.0 * 40.0 * 30.0 - hole(30.0) - 64.0 * (1.0 - FRAC_PI_4) * 80.0
}

/// That block with the view from above, whose edge says that it is 30 mm thick. No text gives the round corner.
fn corner_and_edge() -> Drawing {
    let mut d = round_corner();
    d.solid.extend(box_of(200.0, 100.0, 440.0, 190.0));
    d.sizes.push(down(30.0, 100.0, 190.0, 170.0));
    d
}

/// The angle of 60 x 40 x 30 mm with one line that does not fit, and a round corner of 8 mm at its leg, which only the view from the
/// left shows and no text gives.
fn angle_with_a_corner() -> Drawing {
    let mut d = angle(false, &[6.0], &[]);
    d.solid.truncate(d.solid.len() - 4);
    d.solid.extend([
        [60.0, 250.0, 150.0, 250.0],
        [150.0, 250.0, 150.0, 346.0],
        [126.0, 370.0, 60.0, 370.0],
        [60.0, 370.0, 60.0, 250.0],
    ]);
    d.arcs.push([126.0, 346.0, 24.0, 0.0, FRAC_PI_2]);
    d.sizes.push(across(30.0, 60.0, 150.0, 400.0));
    d
}

/// Measured from the lines the corner is in the part, and a flat plate has none. It takes one guess too, whether its thickness was
/// typed or stands at its edge: but it would lose what the view from the right shows, so it is no other part that fits as well.
#[test]
fn a_plate_that_loses_a_corner_does_not_block_the_part_of_the_views() {
    for (d, typed) in [
        (round_corner(), Some(30.0)),
        (corner_and_edge(), None),
        (corner_and_edge(), Some(30.0)),
    ] {
        let tried = made(&d, typed, Doubt::Build).map_err(|w| w.rule);
        let tried = tried.expect("a part");
        let its = &tried.guesses;
        assert_eq!((its.measured, its.steps, &its.plate), (1, 1, &None));
        is_about(tried.built.solid.volume(), with_its_corner());
    }
}

/// The corner is measured and one line does not fit: two guesses. The plate takes one, and loses the corner all the same.
#[test]
fn a_plate_with_fewer_guesses_does_not_win_over_what_it_loses() {
    let d = angle_with_a_corner();
    let tried = made(&d, None, Doubt::Build).map_err(|w| w.rule);
    let tried = tried.expect("a part");
    let its = &tried.guesses;
    assert_eq!((its.measured, its.steps, &its.plate), (1, 2, &None));
    assert!(tried.built.odd.is_some());
    let corner = 64.0 * (1.0 - FRAC_PI_4) * 6.0;
    let right = (60.0 + 34.0) * 6.0 * 30.0 - corner;
    is_about(tried.built.solid.volume(), right);
}

/// A plate that loses nothing and needs as many guesses as the views, which make another part: the person would get one by chance.
#[test]
fn two_parts_that_fit_equally_well_are_none_and_both_are_named() {
    let part = |d: Drawing| {
        made(&d, None, Doubt::Build)
            .map_err(|w| w.rule)
            .expect("a part")
    };
    let why = two(&part(round_corner()), &part(plate_among_views()));
    assert_eq!(why.rule, "two different parts that fit equally well");
    let both = [
        "By its views it is 80 x 30 x 40 mm, with 1 size measured",
        "As a flat plate it is 80 x 10 x 40 mm, cut right through",
    ];
    assert_eq!(why.about, format!("{}.", both.join(". ")));
    // A saved file has nothing measured, so the report is asked by itself.
    let mut report = Report::of_a_file();
    report.no_part(&why, None, Default::default());
    let report = report.json();
    let row = |i: usize| report["items"][i]["title"].as_str().expect("a row");
    assert_eq!(row(0), "No part: two different parts fit this drawing.");
    assert_eq!(row(1), format!("Look here: {}", both[0]));
    assert_eq!(row(2), both[1]);
}

/// Nobody typed how thick it is, and no edge says it: then only the views make a part, and its corner is measured.
#[test]
fn what_is_missing_is_measured_and_marked() {
    let tried = made(&round_corner(), None, AT_FIRST).map_err(|w| w.rule);
    let tried = tried.expect("a part");
    assert_eq!((tried.guesses.measured, tried.guesses.steps), (1, 1));
    is_about(tried.built.solid.volume(), with_its_corner());
    let asks = |c: &&crate::params::Check| c.ask.starts_with("measured ");
    assert_eq!(tried.built.params.checks.iter().filter(asks).count(), 1);
}

/// One note about a chamfer at a plate whose four corners are cut off that far. The guess has words of its own, not those of equal
/// rounds, and it is taken with either choice.
#[test]
fn one_note_for_all_chamfers_is_named_as_that() {
    let mut d = Drawing::new();
    let [x0, x1, x2, x3] = [100.0, 112.0, 358.0, 370.0];
    let [y0, y1, y2, y3] = [140.0, 152.0, 308.0, 320.0];
    let around = [
        [x1, y0],
        [x2, y0],
        [x3, y1],
        [x3, y2],
        [x2, y3],
        [x1, y3],
        [x0, y2],
        [x0, y1],
    ];
    let edge = |i: usize| {
        let (a, b) = (around[i], around[(i + 1) % 8]);
        [a[0], a[1], b[0], b[1]]
    };
    d.solid.extend((0..8).map(edge));
    d.solid.extend(box_of(440.0, y0, 476.0, y3));
    d.solid.extend([y1, y2].map(|y| [440.0, y, 476.0, y]));
    d.solid.extend(box_of(x0, 60.0, x3, 96.0));
    d.solid.extend([x1, x2].map(|x| [x, 60.0, x, 96.0]));
    d.sizes.extend([
        across(90.0, x0, x3, 350.0),
        down(60.0, y0, y3, 60.0),
        across(12.0, 440.0, 476.0, 350.0),
    ]);
    d.notes.push(("4 X 45\u{b0}", "other", [108.0, 148.0]));
    for doubt in [Doubt::Build, Doubt::Stop] {
        let tried = made(&d, None, doubt).map_err(|w| w.rule);
        let tried = tried.expect("a part");
        // Each corner lacks a triangle of 4 x 4 mm.
        is_about(tried.built.solid.volume(), (90.0 * 60.0 - 4.0 * 8.0) * 12.0);
        let its = &tried.guesses;
        assert_eq!((its.chamfers, its.equal, its.steps), (1, 0, 0));
        assert_eq!(
            its.line(None, 200).expect("a line"),
            "Built, but 1 note is taken for all chamfers that are drawn this large."
        );
        let rows = its.rows(None).items();
        assert_eq!(
            rows[0]["title"],
            "Guess: 1 note taken for all chamfers drawn this large"
        );
        assert_eq!(its.title(&tried.built, None), "CHECK: part");
    }
}

/// With all its sizes the views need no guess, and nobody hears of a plate, also when a thickness was typed.
#[test]
fn no_guess_comes_before_all_others() {
    for typed in [None, Some(60.0)] {
        let tried = made(&clamp(8.0, true), typed, Doubt::Build).map_err(|w| w.rule);
        let guesses = tried.expect("a part").guesses;
        assert_eq!((guesses.steps, guesses.plate), (0, None));
    }
}

/// The first opening, with nothing chosen: a part, and it says what was taken in its name, in the first line, in the first rows and
/// at the size.
#[test]
fn a_plate_comes_from_the_first_opening_and_says_so_everywhere() {
    let d = plate_among_views();
    let tried = made(&d, None, AT_FIRST)
        .map_err(|w| w.rule)
        .expect("a part");
    let right = 10.0 * (80.0 * 40.0 - 20.0 * 12.0) - hole(10.0);
    is_about(tried.built.solid.volume(), right);
    let (design, summary, rows) = opened(&d, json!({}));
    assert_eq!(design["name"], "CHECK: part");
    let line = "Built as one flat plate, 10 mm thick. ";
    assert!(summary.starts_with(line), "{summary}");
    assert_eq!(rows[0], "Guess: it is one flat plate, 10 mm thick");
    let all = design["params"].as_array().expect("parameters").iter();
    let thick = all.clone().find(|p| p["name"] == "thickness");
    let comment = thick.and_then(|p| p["comment"].as_str());
    let comment = comment.expect("a comment");
    assert!(comment.starts_with("?? check this: "), "{comment}");
    assert!(comment.contains("one flat plate"), "{comment}");
}

#[test]
fn stop_builds_none_of_them_and_says_which_choice_does() {
    for (d, word) in [
        (plate_among_views(), "it could be a flat plate"),
        (
            angle(false, &[6.0], &[]),
            "one line does not fit the others",
        ),
    ] {
        assert!(made(&d, None, Doubt::Stop).is_err());
        let (design, summary, rows) = opened(&d, json!({"if_missing": STOP}));
        let name = design["name"].as_str().expect("a name");
        assert!(name.starts_with("NOT A FINISHED PART"), "{name}");
        let first = &rows[0];
        assert!(
            first.starts_with("No part: ") && first.contains(word),
            "{first}"
        );
        let choice = "choose \"Build it, and mark each guess\"";
        assert!(summary.contains(choice), "{summary}");
    }
}

/// Views that make a part with one odd line, and no plate: the line is a guess too, and it is the last one.
#[test]
fn one_odd_line_is_built_over_and_counted() {
    let d = angle(false, &[6.0], &[]);
    let stop = made(&d, None, Doubt::Stop).err().expect("a question");
    assert_eq!(stop.rule, ODD);
    let tried = made(&d, None, Doubt::Build).map_err(|w| w.rule);
    let tried = tried.expect("a part");
    assert_eq!((tried.guesses.steps, tried.guesses.plate), (1, None));
    is_about(tried.built.solid.volume(), (60.0 + 34.0) * 6.0 * 30.0);
}

/// Nothing on the sheet says how thick it is: that is the one thing that is still asked for, and typed it gives the plate. The person
/// reads before that why the views make no part, and that it will be a plate.
#[test]
fn a_thickness_that_is_nowhere_is_asked_for() {
    let mut d = plate_among_views();
    d.sizes.remove(d.sizes.len() - 2);
    let (_, summary, rows) = opened(&d, json!({}));
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    let next = "Next: is it a flat plate? Then open this file again and type its thickness.";
    assert!(summary.ends_with(next), "{summary}");
    let why = [
        "Look here: Its views alone make no part",
        "One length stands at no view of the part",
        "With a thickness it is built as one flat plate, cut right through",
    ];
    assert_eq!(rows[1..4], why);
    let tried = made(&d, Some(7.0), Doubt::Build).map_err(|w| w.rule);
    let right = 7.0 * (80.0 * 40.0 - 20.0 * 12.0) - hole(7.0);
    is_about(tried.expect("a part").built.solid.volume(), right);
}

/// Two numbers at the edge: which one is no guess that anybody could check in the part.
#[test]
fn two_thicknesses_at_the_edge_are_a_question() {
    let mut d = plate_among_views();
    d.sizes.push(across(12.0, 440.0, 470.0, 320.0));
    assert!(made(&d, None, Doubt::Build).is_err());
}

/// With "Build it" and with "Stop", with a part and without: no row is about a choice that did nothing, and none is cut into several.
#[test]
fn each_row_is_whole_and_about_the_drawing() {
    let sheets = [
        plate_among_views(),
        step_in_lines(),
        angle(false, &[6.0], &[]),
        angle(true, &[6.0], &[34.0]),
        angle(false, &[6.0], &[6.0]),
    ];
    for d in &sheets {
        for options in [json!({}), json!({"if_missing": STOP})] {
            let (_, _, rows) = opened(d, options);
            for row in &rows {
                assert!(row.chars().count() <= 68, "{row}");
                for bad in ["\u{2026}", "not used", " tick"] {
                    assert!(!row.contains(bad), "{row}");
                }
            }
        }
    }
}

/// The cross of a hole that the drawing does not show (#384): a mark, and with "Stop" a question.
#[test]
fn where_a_hole_can_be_missing_is_marked_and_with_stop_asked() {
    let mut d = angle(false, &[], &[]);
    assert!(made(&d, None, Doubt::Stop).is_ok());
    let cross = [[80.0, 330.0, 100.0, 330.0], [90.0, 320.0, 90.0, 340.0]];
    d.chain.extend(cross);
    let stop = made(&d, None, Doubt::Stop).err().expect("a question");
    assert_eq!(stop.rule, NO_ROUND);
    let there = "On the drawing two middle lines cross in ";
    assert!(stop.about.starts_with(there), "{}", stop.about);
    let tried = made(&d, None, Doubt::Build).map_err(|w| w.rule);
    let checks = tried.expect("a part").built.params.checks;
    assert!(checks.iter().any(|c| c.ask == "is a hole missing near it?"));
}

/// The same at a block that only the way for places of different height builds (#362), 3 points for a mm: 80 x 60 mm, 40 high at the left,
/// and at the right 12 high in front and 24 behind. Its cross is on the high place.
#[test]
fn stop_asks_where_a_hole_can_be_missing_in_a_block_of_three_heights_too() {
    let mut d = Drawing::new();
    d.solid.extend([
        [200.0, 370.0, 440.0, 370.0],
        [440.0, 370.0, 440.0, 298.0],
        [440.0, 298.0, 290.0, 298.0],
        [290.0, 334.0, 290.0, 250.0],
        [290.0, 250.0, 200.0, 250.0],
        [200.0, 250.0, 200.0, 370.0],
        [290.0, 334.0, 440.0, 334.0],
    ]);
    d.solid.extend(box_of(200.0, 40.0, 440.0, 220.0));
    d.solid
        .extend([[290.0, 40.0, 290.0, 220.0], [290.0, 145.0, 440.0, 145.0]]);
    d.solid.extend(box_of(520.0, 250.0, 700.0, 370.0));
    d.solid.extend([
        [520.0, 334.0, 595.0, 334.0],
        [595.0, 334.0, 595.0, 298.0],
        [595.0, 298.0, 700.0, 298.0],
    ]);
    d.sizes.extend([
        across(80.0, 200.0, 440.0, 410.0),
        across(30.0, 200.0, 290.0, 390.0),
        down(40.0, 250.0, 370.0, 160.0),
        down(24.0, 298.0, 370.0, 460.0),
        down(12.0, 334.0, 370.0, 480.0),
        down(60.0, 40.0, 220.0, 160.0),
        down(25.0, 145.0, 220.0, 460.0),
    ]);
    for doubt in [Doubt::Build, Doubt::Stop] {
        let tried = made(&d, None, doubt).map_err(|w| w.rule);
        let built = tried.expect("a part").built;
        assert!(built.levels.is_some_and(|its| its.others.is_empty()));
        let right = 30.0 * 60.0 * 40.0 + 50.0 * (25.0 * 12.0 + 35.0 * 24.0);
        is_about(built.solid.volume(), right);
    }
    d.chain
        .extend([[235.0, 85.0, 255.0, 85.0], [245.0, 75.0, 245.0, 95.0]]);
    let tried = made(&d, None, Doubt::Build).map_err(|w| w.rule);
    let checks = tried.expect("a part").built.params.checks;
    assert!(checks.iter().any(|c| c.ask == "is a hole missing near it?"));
    let stop = made(&d, None, Doubt::Stop).err().map(|why| why.rule);
    assert_eq!(stop.as_deref(), Some(NO_ROUND));
}

/// When only a whole view is thin, no side of the first look is there to be named, and the text begins with the next one.
#[test]
fn where_the_small_sides_are_is_one_text_without_empty_places() {
    let gone = ["Ø2".to_string()];
    let text = |its, more, gone| one_text(its, more, gone).unwrap_or_default();
    assert_eq!(one_text("", "", &[]), None);
    assert_eq!(text("", "b; c", &[]), "b; c");
    assert_eq!(text("a", "", &[]), "a");
    assert_eq!(text("a", "a; b", &gone), "a; b; not used there: \"Ø2\"");
}
