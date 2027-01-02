//! Which texts that are no size are marks by their place (#383): any other text with a
//! number puts a mark on what only a middle line says.
//! Provenance: original code.

mod common;

use common::{text, with};
use pdf2sc_reader::sizes::{Left, Why};

fn is_mark(text: &str, why: Why, used: bool) -> bool {
    let corners = [[0.0; 2]; 4];
    let text = text.to_string();
    Left {
        text,
        why,
        corners,
        used,
        lined: why == Why::Title,
    }
    .is_of_the_sheet()
}

#[test]
fn a_mark_is_known_by_its_place() {
    for (text, why) in [
        ("3", Why::Zone),
        ("12", Why::Letter),
        ("2", Why::Flag),
        ("1.6", Why::Finish),
        ("0", Why::Nil),
        ("1 OF 2", Why::Zone),
        ("2026-12-31", Why::Zone),
    ] {
        assert!(is_mark(text, why, false), "{text}");
    }
}

#[test]
fn a_text_that_can_be_a_length_is_no_mark() {
    for (text, why) in [
        ("52.1", Why::Letter),
        ("52,1", Why::Flag),
        ("HOLE PITCH 52.07", Why::Finish),
        ("52", Why::Note),
        ("1 OF 2", Why::Note),
        ("PITCH 52", Why::Zone),
        ("52", Why::Table),
        ("52", Why::Strange),
    ] {
        assert!(!is_mark(text, why, false), "{text}");
    }
}

/// What is asked as the general tolerance can speak of a distance all the same.
#[test]
fn a_text_that_is_asked_as_the_tolerance_is_no_mark() {
    let text = "TOLERANCE ON HOLE PITCH 52.07 \u{b1}0.1";
    assert!(!is_mark(text, Why::Note, true));
    assert!(is_mark("52.07", Why::Title, false));
}

/// A scale is one only when nothing else stands in its text.
#[test]
fn only_a_whole_scale_is_read_as_one() {
    for text in ["SCALE 1:2", "1:1", "SCALE 1/2", "DETAIL A SCALE 2:1"] {
        assert!(is_mark(text, Why::Scale, false), "{text}");
    }
    for text in ["SCALE 1:2, 52.07", "1/4", "1/4 APART", "1:2 PITCH 52"] {
        assert!(!is_mark(text, Why::Scale, false), "{text}");
    }
}

/// A title block as wide as the frame of the sheet, or one in its corner, and notes with words of a title block right above it.
#[test]
fn a_note_beside_the_title_block_is_not_in_it() {
    let frame = "10 10 m 590 10 l 590 390 l 10 390 l 10 10 l S\n";
    let wide = "10 25 m 590 25 l S 10 40 m 590 40 l S 200 10 m 200 40 l S 400 10 m 400 40 l S\n";
    let corner =
        "400 25 m 590 25 l S 400 40 m 590 40 l S 400 10 m 400 40 l S 500 10 m 500 40 l S\n";
    let notes = ["FINISH 125 ALL OVER", "HOLE PITCH 52.07", "REV 2"];
    let fields = ["DWG NO 4591", "DATE 2026", "SHEET 7", "SCALE 1:1"];
    for (lines, [a, b]) in [(wide, [204.0, 404.0]), (corner, [404.0, 504.0])] {
        let mut all = format!("{frame}{lines}");
        for (i, t) in notes.iter().enumerate() {
            all += &text(t, a, 46.0 + 12.0 * i as f64);
        }
        for (t, [x, y]) in fields
            .iter()
            .zip([[a, 28.0], [b, 28.0], [a, 13.0], [b, 13.0]])
        {
            all += &text(t, x, y);
        }
        let sizes = with(&all).read().unwrap().sizes().unwrap();
        let own = |t: &str| {
            let its = sizes.left.iter().find(|l| l.text == t);
            its.map(Left::is_of_the_sheet)
        };
        for t in notes {
            assert_ne!(own(t), Some(true), "{t}: {:?}", sizes.left);
        }
        for t in fields {
            assert_eq!(own(t), Some(true), "{t}: {:?}", sizes.left);
        }
    }
}
