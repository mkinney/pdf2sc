//! The plain sizes of small sheets that the tests make: what is sure, and what has to ask. That the library finds what the page's
//! own reader finds is tested on all drawings by web/tests/sizes.mjs. Original code.

mod common;

use common::drawn::{arm, leader, length, one, others_are_sure, read, round, sizes_of, two};
use common::{text, with};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::sizes::{Doubt, Kind, Sizes, State, Unit};

#[test]
fn plain_lengths_are_sure_and_give_the_scale() {
    let all = read("");
    others_are_sure(&all);
    assert_eq!(all.sizes.len(), 2);
    assert_eq!(
        (all.unit, &all.units[..]),
        (Some(Unit::Mm), &[Unit::Mm][..])
    );
    assert_eq!(all.scale.state, State::Lines);
    assert!((all.scale.per_point.unwrap() - 0.5).abs() < 0.001);
    assert_eq!((all.scale.fit, all.scale.of), (2, 2));
    let long = one(&all, "100");
    assert_eq!((long.kind, long.value), (Kind::Length, Some(100.0)));
    // On the page as it is shown, y down.
    assert_eq!(long.points.len(), 2);
    for (point, x) in long.points.iter().zip([60.0, 260.0]) {
        assert!((point[0] - x).abs() < 0.1 && (point[1] - 60.0).abs() < 0.1);
    }
}

#[test]
fn a_diameter_and_a_radius_stand_at_their_round() {
    let all = read(&(leader("\\3303", 100.0, 200.0, 3.0) + &leader("R20", 300.0, 200.0, 40.0)));
    let radius = one(&all, "R20");
    assert_eq!((radius.kind, radius.value), (Kind::Radius, Some(20.0)));
    assert!(radius.sure(), "{:?}", radius.doubts);
    assert_eq!(radius.points.len(), 3);
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure(), "{:?}", hole.doubts);
}

/// The sign and its number are two texts with a letter height between them (#126).
#[test]
fn a_sign_a_little_away_belongs_to_its_number() {
    let sign = leader("\\330", 100.0, 200.0, 3.0);
    let all = read(&(sign.clone() + &text("3", 164.0, 196.5)));
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure(), "{:?}", hole.doubts);
    // Three letter heights away it is no sign of this number.
    let all = read(&(sign + &text("3", 184.0, 196.5)));
    assert!(!all.sizes.iter().any(|s| s.kind == Kind::Diameter));
}

#[test]
fn the_letter_n_is_a_sign_only_where_a_circle_shows_it() {
    let all = read(&(leader("n3", 100.0, 200.0, 3.0) + &text("n7", 300.0, 200.0)));
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure() && hole.told.len() == 1, "{hole:?}");
    let alone = one(&all, "Ø7");
    assert_eq!(alone.kind, Kind::Diameter);
    assert!(alone.doubts.contains(&Doubt::LetterN) && !alone.sure());
    others_are_sure(&all);
}

/// A counterbore is drawn before a drawn Ø that stands apart from its number.
#[test]
fn a_counterbore_before_a_sign_apart_is_said() {
    for (at, away) in [(185.0, 14.0), (180.0, 9.0), (178.0, 7.0)] {
        let x = at - away;
        let bore = "155 201 m 155 196.5 l S 155 196.5 m 161 196.5 l S 161 196.5 m 161 201 l S\n";
        let slash = format!("{} 195.2 m {} 204.8 l S\n", x - 2.0, x + 2.0);
        let sign = round(x, 200.0, 3.1) + &slash;
        let all = read(&(arm(100.0, 200.0, 12.0) + bore + &sign + &text("12", at, 196.5)));
        let hole = one(&all, "Ø12");
        assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
        assert!(
            hole.told.iter().any(|t| t == "Of a counterbore."),
            "{hole:?}"
        );
    }
}

/// The letter n in a fit that carries its limits, and in a text that is no size at all.
#[test]
fn a_fit_with_its_limits_is_no_diameter() {
    let limits = text("+0.028", 95.0, 189.0) + &text("+0.015", 95.0, 178.0);
    let fit = |f: &str| length("30", 50.0, 180.0, 60.0) + &text(f, 80.0, 183.5) + &limits;
    let (n, k) = (read(&fit("n6")), read(&fit("k6")));
    assert!(!n.sizes.iter().any(|s| s.kind == Kind::Diameter), "{n:#?}");
    let kinds = |all: &Sizes| {
        all.sizes
            .iter()
            .map(|s| (s.kind, s.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&n), kinds(&k));
    let alone = read(&text("n7", 300.0, 200.0));
    assert!(one(&alone, "Ø7").told[0].contains("before this number: n7."));
}

/// Limits in brackets are limits of the fit too. Both limits of a fit n are more than 0: with others the n is a Ø (#197).
#[test]
fn the_letter_n_is_no_fit_with_a_limit_of_zero_or_less() {
    let beside =
        |t: &str| read(&(length("30", 50.0, 180.0, 300.0) + &text(&format!("n{t}"), 215.0, 183.0)));
    for fit in [
        "6 +0.028/+0.015",
        "6 \\(+0.028/+0.015\\)",
        "6 TYP \\(+0.028 +0.015\\)",
    ] {
        let all = beside(fit);
        let round = all.sizes.iter().any(|s| s.kind == Kind::Diameter);
        assert!(!round, "n{fit}: {all:#?}");
    }
    for (more, upper, lower) in [
        ("20 \\2610.1", 0.1, -0.1),
        ("20 +0.1/-0.2", 0.1, -0.2),
        ("20 +0.1 0", 0.1, 0.0),
    ] {
        let all = beside(more);
        let hole = one(&all, "Ø20");
        let limits = hole.tolerance.map(|t| (t.upper, t.lower));
        assert_eq!(limits, Some((upper, lower)), "n{more}: {hole:?}");
        assert!(hole.doubts.contains(&Doubt::LetterN) && !hole.sure());
    }
}

/// ½ is a number as 1/2 is, behind a sign that is a text and behind a drawn one (#197).
#[test]
fn a_fraction_in_one_letter_has_its_sign() {
    let slash = "169 195.2 m 173 204.8 l S\n";
    let drawn = arm(100.0, 200.0, 12.0) + &round(171.0, 200.0, 3.1) + slash;
    let sign = leader("\\330", 100.0, 200.0, 3.0);
    for (sign, at) in [(sign, 164.0), (drawn, 185.0)] {
        let all = read(&(sign + &text("\\275", at, 196.5)));
        assert_eq!(one(&all, "Ø1/2").kind, Kind::Diameter);
        others_are_sure(&all);
    }
}

/// The unit at a number wins over the one of the sheet, and the other number is a check (#125).
#[test]
fn of_two_units_the_one_of_the_sheet_is_taken() {
    let all = read(&length("1.57in [40mm]", 60.0, 200.0, 80.0));
    let size = one(&all, "40 mm");
    assert_eq!((size.value, size.fits), (Some(40.0), Some(true)));
    assert!(size.sure() && size.told.len() == 1, "{size:?}");
    let all = read(&length("1.77in [40mm]", 60.0, 200.0, 80.0));
    let other = one(&all, "40 mm");
    let not_same = |d: &Doubt| matches!(d, Doubt::NotTheSame { other, apart: Some(apart), .. } if other == "[1.77in]" && (apart - 4.958).abs() < 1e-9);
    assert!(other.doubts.iter().any(not_same) && !other.sure());
    others_are_sure(&all);
}

/// The unit behind a tolerance is that of its number. Only the inches have limits here: the size in mm is taken, and asks.
#[test]
fn a_tolerance_of_the_other_unit_is_told_and_asked_about() {
    let all = read(&length("0.63 \\261.01in [15.9mm]", 60.0, 200.0, 80.0));
    let size = one(&all, "15.9 mm");
    let other = |d: &Doubt| matches!(d, Doubt::OtherSays(text) if text.contains(".01in"));
    assert!(
        size.value == Some(15.9) && size.doubts.iter().any(other),
        "{size:?}"
    );
    others_are_sure(&all);
}

#[test]
fn a_number_that_does_not_fit_its_line_asks() {
    let all = read(&length("70", 60.0, 200.0, 100.0));
    let wrong = one(&all, "70");
    assert_eq!(wrong.fits, Some(false));
    assert!(wrong.doubts.contains(&Doubt::DoesNotFit) && !wrong.sure());
    others_are_sure(&all);
}

/// A place that is too narrow for its number: the arrows stand outside, and the number behind the right one.
fn narrow(number: &str, x: f64, y: f64, long: f64) -> String {
    let end = x + long;
    let (from, to) = (x - 24.0, end + 24.0);
    let (low, high) = (y + 1.2, y - 1.2);
    let (a, b) = (x - 7.0, end + 7.0);
    let mut out = format!("{from} {y} m {to} {y} l S\n");
    for at in [x, end] {
        out += &format!("{at} {} m {at} {} l S\n", y - 30.0, y + 4.0);
    }
    out +=
        &format!("{x} {y} m {a} {low} l {a} {high} l f {end} {y} m {b} {low} l {b} {high} l f\n");
    out + &text(number, to + 3.0, y - 3.5)
}

/// The number stands over the second place, and belongs to the first one (#78).
#[test]
fn one_number_for_two_equal_places_asks() {
    let first = narrow("10", 100.0, 200.0, 20.0);
    let all = read(&(first.clone() + &narrow("", 150.0, 200.0, 20.0)));
    let size = one(&all, "10");
    assert_eq!(size.fits, Some(true));
    assert!(
        size.doubts.contains(&Doubt::Twin) && !size.sure(),
        "{size:?}"
    );
    others_are_sure(&all);
    let alone = read(&first);
    assert!(one(&alone, "10").sure(), "{alone:#?}");
    let chain = [60.0, 140.0, 220.0].map(|x| length("40", x, 200.0, 80.0));
    let all = read(&chain.concat());
    assert_eq!(all.sizes.len(), 5);
    assert!(all.sizes.iter().all(pdf2sc_reader::sizes::Size::sure));
}

#[test]
fn a_size_in_brackets_is_only_for_reference() {
    let all = read(&length("\\(30\\)", 60.0, 200.0, 60.0));
    let size = one(&all, "30");
    assert!(size.reference && !size.sure());
}

#[test]
fn a_text_near_a_size_is_told() {
    let all = read(&(length("40", 60.0, 200.0, 80.0) + &text("SEE B", 108.0, 215.0)));
    let size = one(&all, "40");
    let near = |d: &Doubt| matches!(d, Doubt::Near(text) if text.contains("SEE"));
    assert!(size.doubts.iter().any(near), "{:?}", size.doubts);
    others_are_sure(&all);
}

#[test]
fn a_comment_of_the_file_at_a_size_is_told() {
    let mut sheet = with(&two());
    sheet.page = "/Annots [7 0 R]";
    let at = "/Rect [140 335 180 355]";
    sheet.more.push(format!(
        "<< /Type /Annot /Subtype /FreeText {at} /Contents (is 99 now) >>"
    ));
    let all = sizes_of(&sheet);
    let told = Doubt::Comment("is 99 now".into());
    assert!(one(&all, "100").doubts.contains(&told), "{all:#?}");
    assert!(one(&all, "50").sure());
}

/// A soft mask can hide each line that is drawn under it.
#[test]
fn a_size_at_lines_that_may_be_hidden_is_never_sure() {
    let mut sheet = with(&two());
    sheet.content = format!("/Mask gs\n{}", sheet.content);
    sheet.resources = "/Properties << /On 5 0 R /Off 6 0 R >> /ExtGState << /Mask << /SMask << /S /Alpha /G 7 0 R >> >> >>";
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 600 400] /Group << /S /Transparency >>";
    sheet.more.push(common::stream(form, "0 0 600 400 re f"));
    assert!(sheet.read().unwrap().unsure > 0);
    let all = sizes_of(&sheet);
    assert_eq!(all.sizes.len(), 2);
    for size in &all.sizes {
        assert!(size.doubts.contains(&Doubt::UnsureLines) && !size.sure());
    }
}

/// The clip cuts the last digit away: 40 can be a part of 405.
#[test]
fn a_text_that_is_seen_in_part_is_never_sure() {
    let number = length("40", 60.0, 200.0, 80.0);
    assert!(one(&read(&number), "40").sure());
    let (lines, letters) = number.split_at(number.find("BT").unwrap());
    let all = read(&format!("{lines}q 0 0 101 400 re W n {letters}Q\n"));
    assert!(!all.sizes.iter().any(|s| s.text == "40" && s.sure()));
}

/// The unit in words, also as IN, and of two units the one that does not stand in brackets (#135).
#[test]
fn a_unit_is_named_in_these_words() {
    let named = |words: &str| {
        let content = length("100", 60.0, 340.0, 200.0) + &text(words, 60.0, 60.0);
        sizes_of(&with(&content)).unit
    };
    for words in [
        "UNITS: IN",
        "DIMENSIONS \\(IN\\)",
        "DIMENSIONS IN IN.",
        "DIMENSIONS ARE IN INCHES [MM]",
        "DIMENSIONS ARE IN INCHES, DIMENSIONS IN BRACKETS ARE IN MILLIMETERS",
        "UNITS:  IN",
        "DIMENSIONS ARE IN \\(INCHES\\)",
        "UNITS: IN \\(INCHES\\)",
        "UNITS: IN [MM]",
        "DIMENSIONS \\(INCHES\\) [MM]",
        "DIMENSIONS ARE IN INCHES UNLESS SHOWN IN BRACKETS",
        "DIMENSIONS ARE IN INCHES - DIMENSIONS IN PARENTHESES ARE FOR REFERENCE",
        "DIMENSIONS ARE IN INCHES \\(DIMENSIONS IN BRACKETS ARE MILLIMETERS\\)",
        "\\(DIMENSIONS IN BRACKETS ARE MILLIMETERS\\) DIMENSIONS ARE IN INCHES",
    ] {
        assert_eq!(named(words), Some(Unit::Inch), "{words}");
    }
    // A note in two lines is two texts.
    let sheet = |notes: &[&str]| {
        let row = |(i, n): (usize, &&str)| text(n, 60.0, 80.0 - 12.0 * i as f64);
        let notes: String = notes.iter().enumerate().map(row).collect();
        sizes_of(&with(&(length("4.50", 60.0, 340.0, 200.0) + &notes)))
    };
    let two = ["DIMENSIONS ARE IN", "INCHES UNLESS OTHERWISE SPECIFIED"];
    assert_eq!(sheet(&two).unit, Some(Unit::Inch));
    // It names both, so which one it is stays a question.
    let film = sheet(&[two[0], two[1], "FILM THICKNESS IN MM: 0.02 TO 0.05"]);
    assert_eq!(film.unit, None);
    let general = sheet(&["TOLERANCES \\2610.005 INCHES"]);
    assert_eq!(
        (general.unit, general.general.unit),
        (None, Some(Unit::Inch))
    );
    for words in ["DIMENSIONS IN MM [INCH]", "ALL DIMENSIONS IN [MM]"] {
        assert_eq!(named(words), Some(Unit::Mm), "{words}");
    }
    for words in [
        "ALL DIMENSIONS SHOWN IN VIEW A",
        "DIMENSIONS IN BRACKETS ARE MILLIMETERS",
        "BORE AS SHOWN, 2 IN IN DEPTH",
    ] {
        assert_eq!(named(words), None, "{words}");
    }
}

/// Numbers in rows of cells, or before the words of a list that is numbered from below (#135).
#[test]
fn numbers_of_notes_and_parts_are_no_sizes() {
    let rows = |x: f64, rows: &[[&str; 2]]| -> String {
        let row = |(i, [a, b]): (usize, &[&str; 2])| {
            let y = 200.0 - 16.0 * i as f64;
            text(a, 60.0, y) + &text(b, x, y)
        };
        rows.iter().enumerate().map(row).collect()
    };
    let notes = rows(82.0, &[["2.", "PAINT"], ["1.", "10 PLACES"]]);
    let one_note =
        text("NOTES: UNLESS OTHERWISE SPECIFIED", 60.0, 216.0) + &text("1.", 60.0, 200.0);
    let one_note = one_note + &text("DEBURR .010", 82.0, 200.0);
    let parts = rows(
        130.0,
        &[["QTY", "PART NO"], ["1", "91251"], ["2", "10.250"]],
    );
    for more in [notes, one_note, parts] {
        let all = read(&more);
        assert_eq!(all.sizes.len(), 2, "{:#?}", all.sizes);
        others_are_sure(&all);
    }
    // Without such a head they may be sizes.
    let all = read(&rows(130.0, &[["PART", "SEE"], ["1", "91251"]]));
    assert!(all.sizes.iter().any(|s| s.text == "91251"));
}

#[test]
fn two_units_are_a_question() {
    let all = read(&text("DIMENSIONS IN INCHES", 300.0, 60.0));
    assert_eq!((all.unit, all.units.len()), (None, 2));
}

/// The lengths and the words agree only in mm: that is a proposal, and the sheet still names no unit.
#[test]
fn a_unit_that_only_the_scale_says_is_a_proposal() {
    // 1:1, and 1 mm is 72 / 25.4 points.
    let point = 72.0 / 25.4;
    let content = length("60", 60.0, 340.0, 60.0 * point)
        + &length("40", 340.0, 340.0, 40.0 * point)
        + &text("SCALE 1:1", 60.0, 60.0);
    let all = sizes_of(&with(&content));
    assert_eq!(all.scale.state, State::Unit, "{all:#?}");
    assert_eq!((all.unit, all.scale.unit), (None, Some(Unit::Mm)));
}

/// A crowd of small strokes on one place, each of which lies near thousands of others.
#[test]
fn a_page_that_takes_too_long_is_refused() {
    let lines: String = (0..18_000)
        .map(|i| {
            let x = 200.0 + f64::from(i * 7919 % 10_007) / 100.0;
            let y = 100.0 + f64::from(i * 104_729 % 10_009) / 100.0;
            format!("{x} {y} m {} {} l S\n", x + 4.0, y + 5.0)
        })
        .collect();
    let page = with(&(two() + &lines)).read().unwrap();
    assert_eq!(page.sizes().unwrap_err(), Refusal::Crowded);
}
