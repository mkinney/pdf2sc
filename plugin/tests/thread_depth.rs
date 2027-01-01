//! A thread whose note says how deep it is (#74): the hole gets that depth and says that the drill can go deeper, or the depth of
//! the drill when the note has both. What the note and the drawing do not say in one way is a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round, tapped_plate};
use common::{after, depth, made, told};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::tap_drill::POINT;
use pdf2sc_plugin::build::thread_depth::{CAN_BE_DEEPER, UNCLEAR};
use pdf2sc_plugin::file::read;

fn said(deep: f64, note: &'static str) -> String {
    told(&tapped_plate(deep, note).file())
}

#[test]
fn one_depth_is_that_of_the_hole_and_says_what_it_leaves_open() {
    for note in ["M3 x 6 DEEP", "M3 ↧6"] {
        let text = said(6.0, note);
        assert!(text.starts_with("Will be built: "), "{note}: {text}");
        assert!(text.contains("(6 mm deep) deep"), "{note}: {text}");
        assert!(after(&text, "Assumed: ").contains(CAN_BE_DEEPER), "{text}");
    }
}

#[test]
fn the_depth_is_a_parameter() {
    let all = made(&tapped_plate(6.0, "M3 x 6 DEEP").file());
    let depth = all.iter().find(|p| p.name == "hole_1_depth");
    assert_eq!(depth.and_then(|p| p.value), Some(6.0));
}

#[test]
fn a_depth_of_the_drill_wins_and_nothing_is_assumed_about_it() {
    let text = said(8.0, "M3 6 DEEP, DRILL 8 DEEP");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("(8 mm deep) deep"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_drill_that_goes_through_makes_the_hole_go_through() {
    let text = said(10.0, "M3 6 DEEP, DRILL THRU");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(", through"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_view_that_shows_another_depth_is_a_question() {
    // From face to face, also when the note names the drill.
    for note in ["M3 x 6 DEEP", "M3 6 DEEP, DRILL 8 DEEP"] {
        let text = said(10.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
        assert!(text.contains("walls from face to face"), "{note}: {text}");
    }
    // A floor where the note has none.
    let text = said(8.0, "M3 x 6 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_depth_that_is_not_clear_is_a_question() {
    for note in ["M3 THRU 6 DEEP", "M3 6 DEEP 8 DEEP", "M3 .25 IN DEEP"] {
        let text = said(6.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
    }
}

#[test]
fn a_note_that_does_not_fit_the_size_of_its_hole_is_a_question() {
    // The hole is Ø2.5 mm and 6 mm deep, or goes through.
    for (far, note, fits) in [
        (6.0, "M3 5 DEEP", true),
        (6.0, "M3 5 DEEP, DRILL 6 DEEP", true),
        (6.0, "M3 8 DEEP", false),
        (6.0, "M3 4 DEEP, DRILL 5 DEEP", false),
        (10.0, "M3 6 DEEP", true),
        (10.0, "M3 6 DEEP, DRILL 8 DEEP", false),
    ] {
        let mut d = tapped_plate(far, note);
        let hole = round("diameter", 2.5, [190.0, 210.0], 3.75, [0.3, 2.4, 4.5]);
        let through = if far < 10.0 { "" } else { "THRU" };
        d.sizes.push(hole.words(through));
        let mut file = d.file();
        if through.is_empty() {
            let its = d.sizes.len() - 1;
            depth(&mut file, "6 DEEP", its);
        }
        let text = told(&file);
        assert_eq!(text.starts_with("Will be built: "), fits, "{note}: {text}");
        assert_eq!(text.contains(UNCLEAR), !fits, "{note}: {text}");
    }
}

#[test]
fn a_depth_beyond_the_part_is_a_question() {
    let text = said(10.0, "M3 x 14 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(
        text.contains("deeper than the views show the part"),
        "{text}"
    );
}

#[test]
fn a_depth_that_nobody_has_confirmed_builds_nothing() {
    let mut file = tapped_plate(6.0, "M3 x 6 DEEP").file();
    let last = file["dimensions"].as_array().unwrap().len() - 1;
    file["dimensions"][last]["confirmed"] = serde_json::json!(false);
    assert!(told(&file).contains("nobody has confirmed"));
}

#[test]
fn a_thread_in_the_end_of_a_turned_part_is_as_deep_as_both_say() {
    // 40 mm wide and 30 long, 3 points for a mm, with a hole for M12 that is drawn 10 deep from the right.
    let (m, r) = (210.0, 15.45);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, m - 60.0, 190.0, m + 60.0));
    for wide in [60.0, r] {
        d.arcs.push([440.0, m, wide, 0.0, std::f64::consts::TAU]);
    }
    d.dashed
        .extend([-r, r].map(|off| [160.0, m + off, 190.0, m + off]));
    d.dashed.push([160.0, m - r, 160.0, m + r]);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 300.0),
        across(10.0, 160.0, 190.0, 285.0),
        round("diameter", 40.0, [60.0, m], 60.0, [0.3, 2.4, 4.5]),
    ]);
    for (note, says) in [
        ("M12 10 DEEP", CAN_BE_DEEPER),
        ("M12 8 DEEP", "a depth that no hole of the part has"),
    ] {
        let mut d = d.clone();
        d.notes.push((note, "thread", [460.0, m - 60.0]));
        let text = told(&d.file());
        assert!(text.contains(says), "{note}: {text}");
        assert_eq!(text.starts_with("Will be built"), says == CAN_BE_DEEPER);
    }
}

#[test]
fn a_word_that_forbids_thru_is_no_thru() {
    // HARM.md: the word is found, and the hole goes through where a floor has to stay.
    for note in ["M3 DO NOT DRILL THRU", "M3 6 DEEP, DO NOT DRILL THRU"] {
        let text = said(8.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains("DO NOT"), "{note}: {text}");
    }
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with a hole for M10x1.5. A size says that its drill goes 20 mm deep, and it ends in a
/// point of 118 degrees. Along the hole the two views from the side are drawn `by` times as long as they should be.
fn stretched(by: f64) -> Drawing {
    let (x, y, m) = (100.0, 150.0, 3.0);
    let long = 90.0 * by;
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(440.0, y, 440.0 + long, y + 120.0));
    d.solid.extend(box_of(x, 120.0 - long, x + 240.0, 120.0));
    let [a, b] = [x + m * 25.0, y + m * 18.0];
    d.arcs.push([a, b, m * 4.25, 0.0, std::f64::consts::TAU]);
    let tip = 20.0 + 4.25 / 59f64.to_radians().tan();
    for [deep, off, to, end] in [
        [0.0, 5.0, 14.0, 5.0],
        [14.0, 0.0, 14.0, 5.0],
        [0.0, 4.25, 20.0, 4.25],
        [20.0, 0.0, 20.0, 4.25],
        [20.0, 4.25, tip, 0.0],
    ] {
        let [deep, to] = [deep, to].map(|n| n * m * by);
        for side in [-m, m] {
            let (off, end) = (side * off, side * end);
            d.dashed.push([440.0 + deep, b + off, 440.0 + to, b + end]);
            d.dashed.push([a + off, 120.0 - deep, a + end, 120.0 - to]);
        }
    }
    d.sizes.extend([
        across(80.0, x, x + 240.0, 310.0),
        down(40.0, y, y + 120.0, 50.0),
        down(40.0, y, y + 120.0, 420.0),
        across(30.0, 440.0, 440.0 + long, 310.0),
        across(20.0, 440.0, 440.0 + long / 1.5, 295.0),
        across(25.0, x, a, 300.0),
        down(18.0, y, b, 70.0),
    ]);
    d.notes
        .push(("M10X1.5 TAPPED HOLE", "thread", [230.0, 180.0]));
    d
}

/// No size in the views from the side says their scale along the hole, so it is that of a view in line with them (#469).
#[test]
fn a_drill_that_is_measured_says_from_which_view_its_scale_is() {
    let mut d = stretched(1.0);
    // Without the depth of the drill and that of the block, no size runs along the hole.
    d.sizes.drain(3..5);
    let taken = |other_scale: bool| {
        let mut file = read(d.file().to_string().as_bytes()).expect("a file");
        (file.unread, file.other_scale) = (Some(Vec::new()), other_scale);
        assume(&mut file, true)
    };
    assert!(taken(false).is_err(), "no size says the scale");
    let all = taken(true).map_err(|why| why.about).expect("a part");
    let drill = all.iter().find(|t| t.ask.starts_with("does the drill go"));
    let whole = &drill.expect("its depth is measured").whole;
    assert!(whole.contains("and 20 mm was taken."), "{whole}");
    let says = "No size of its own view says the scale this way: that of the front view was taken";
    assert!(whole.contains(says), "{whole}");
}

#[test]
fn the_point_of_a_drill_is_a_question_in_a_view_that_is_stretched_one_way() {
    let taken = |by: f64| {
        let mut file = read(stretched(by).file().to_string().as_bytes()).ok();
        let file = file.as_mut().expect("a file");
        file.unread = Some(Vec::new());
        assume(file, true).map(|all| all.len())
    };
    // The angle is measured, and nothing else.
    assert_eq!(taken(1.0).ok(), Some(1));
    let why = taken(1.3).expect_err("a question");
    assert_eq!(why.rule, POINT);
    let lack = format!("{:?}", why.lack);
    assert!(lack.contains("are not drawn in one scale"), "{lack}");
}
