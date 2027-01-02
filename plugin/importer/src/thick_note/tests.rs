//! What a note says about the thickness (thick_note.rs), text by text. Original code; all texts are made up.

use super::*;

#[test]
fn a_note_with_one_number_and_known_words_says_the_thickness() {
    let inch = Some(Unit::Inch);
    for (text, sheet, mm) in [
        ("THK .1875", inch, 4.7625),
        ("1/4 THK", inch, 6.35),
        ("THICKNESS: 6", Some(Unit::Mm), 6.0),
        ("3MM THK", inch, 3.0),
        ("1/4\" THICK", None, 6.35),
        ("1 1/2 IN THICK", Some(Unit::Mm), 38.1),
        (".125 THK [3.17]", inch, 3.175),
        ("THK .500 [12.70]", inch, 12.7),
        ("2,5 DICK", Some(Unit::Mm), 2.5),
    ] {
        let got = said(text, sheet).unwrap_or_else(|| panic!("{text}"));
        assert!((got.mm - mm).abs() < 1e-9 && got.by == By::Word, "{text}");
    }
    for text in [
        "1/4 PLATE",
        "MATL .25 ALUM",
        ".25 STOCK",
        "MAT'L: 1/4 STEEL",
        "1/4 FLAT STOCK",
        "MATL 1/4 IN ALUM",
        "MATL: 1/4\u{201d} STEEL",
        "MATERIAL: 6.35 MM STEEL",
    ] {
        let got = said(text, inch).unwrap_or_else(|| panic!("{text}"));
        let is_it = (got.mm - 6.35).abs() < 1e-9 && got.by == By::Stock;
        assert!(is_it, "{text}: {got:?}");
    }
}

fn sheet_in(unit: Unit, notes: &[&str], material: Option<&str>) -> Option<Noted> {
    let each = notes.iter().map(|n| [n.to_string(), "a note".to_string()]);
    let aside = Aside {
        topic: Topic::Notes,
        text: notes.join("; "),
        each: each.collect(),
    };
    of_notes(Some(unit), material.map(String::from).as_ref(), &[aside])
}

fn sheet_with(notes: &[&str], material: Option<&str>) -> Option<Noted> {
    sheet_in(Unit::Inch, notes, material)
}

/// The whole way from the notes of a sheet: the stock with a unit word is the thickness, beside a title and a count.
#[test]
fn the_stock_with_a_unit_a_fraction_or_a_point_gives_the_thickness() {
    let got = sheet_with(&["MATL 3/16 IN ALUM", "PLATE", "QTY 2"], None).expect("a thickness");
    assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
    assert_eq!(got.text, "MATL 3/16 IN ALUM");
    for note in ["1/4 PLATE", "MATL .25 ALUM", ".25 STOCK", "6.35 MM STEEL"] {
        let got = sheet_with(&[note, "BREAK ALL EDGES"], None).unwrap_or_else(|| panic!("{note}"));
        assert!((got.mm - 6.35).abs() < 1e-9, "{note}: {got:?}");
    }
    let got = sheet_with(&["DEBURR"], Some("1/4 ALUM")).expect("by the field MATERIAL");
    assert!(
        (got.mm - 6.35).abs() < 1e-9 && got.text == "1/4 ALUM",
        "{got:?}"
    );
    let got = sheet_with(&["MATL 3/16 IN ALUM", "6061 ALUM"], None).expect("beside an alloy");
    assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
    // A note about the thickness that has words that are not known stops all.
    let got = sheet_with(&["1/4 PLATE", "MILL TO 3/16 THK"], None);
    assert_eq!(got, None, "MILL and TO are not known");
    // A word for the thickness goes before the stock.
    let got = sheet_with(&["1/4 PLATE", "3/16 THK"], None).expect("the word");
    assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
}

/// 25 THICK whose 2 touches a line is 5 THICK (#492): where the sheet says that ink beside a note was not read, no number is taken from it.
#[test]
fn a_note_that_can_have_lost_a_digit_is_no_thickness() {
    let of = |topic: Topic, text: &str| Aside {
        topic,
        text: text.into(),
        each: vec![[text.into(), String::new()]],
    };
    let note = of(Topic::Notes, "5 THICK");
    let of_sheet = |all: &[Aside]| of_notes(Some(Unit::Mm), None, all);
    assert!(of_sheet(std::slice::from_ref(&note)).is_some());
    let lost = of(Topic::Unread, "beside \"5 THICK\"");
    assert_eq!(of_sheet(&[note, lost]), None);
}

/// Then no thickness is measured by the scale of another view (#469): read or not, what is written is asked about.
#[test]
fn any_words_about_the_thickness_are_heard() {
    let heard = |note: &str, material: Option<&str>| {
        let asides = [Aside {
            topic: Topic::Notes,
            text: note.into(),
            each: vec![[note.into(), String::new()]],
        }];
        let material = material.map(String::from);
        [Unit::Mm, Unit::Inch].map(|u| is_heard(Some(u), material.as_ref(), &asides))
    };
    for note in [
        "8 THK",
        "WALL 3 THK MIN",
        "T = 8",
        "T: 8",
        "t8",
        "2. T 8",
        "S235 t8",
        "PL 8",
        "5 PLATE",
        "MATL 4 ALUM",
        "MATERIAL: 3 SHEET STEEL",
        "1/4 PLATE",
        "8 MM STEEL PLATE",
        "Blech 2,5",
        "2,5 DICK",
        "Blechdicke 3 verzinkt",
    ] {
        assert_eq!(heard(note, None), [true; 2], "{note}");
    }
    for field in [
        "8 THK HOT ROLLED",
        "8 PLATE HOT ROLLED",
        "PLATE 8 HOT ROLLED",
        "1/4 PLATE HOT ROLLED",
        "ALUMINIUM t3",
        "3 SHEET, COLD ROLLED",
        "STEEL 8 MM",
        "1/4 ALUM",
        "Blech 3 verzinkt",
    ] {
        assert_eq!(heard("DEBURR", Some(field)), [true; 2], "{field}");
    }
    for (note, field) in [
        ("DEBURR", None),
        ("SHEET 1 OF 2", Some("S235")),
        ("6061-T6", Some("6061 T6 ALUMINUM")),
        ("2. ALL HOLES THROUGH", Some("ALUMINUM T6")),
        ("PLATE 4711", Some("A36 STEEL PLATE")),
        ("BREAK SHARP EDGES 0.5 MM", Some("304 STAINLESS SHEET")),
        ("3. MATERIAL: STEEL PLATE", Some("C45")),
    ] {
        assert_eq!(heard(note, field), [false; 2], "{note}, {field:?}");
    }
}

#[test]
fn a_bare_whole_number_beside_the_stock_stays_a_question() {
    for note in ["MATL 4 ALUM", "5 PLATE", "6061 ALUM", "304 STEEL", "2 PL"] {
        assert_eq!(sheet_with(&[note], None), None, "{note}");
    }
    assert_eq!(sheet_with(&["DEBURR"], Some("6061 ALUM")), None);
    // Two notes that differ, and a bare number that says another thickness than a clear note.
    assert_eq!(sheet_with(&["1/4 PLATE", "MATL .375 ALUM"], None), None);
    assert_eq!(sheet_with(&["MATL 3/16 IN ALUM", "5 PLATE"], None), None);
    assert_eq!(sheet_with(&["PLATE", "QTY 2"], None), None);
}

#[test]
fn a_note_with_two_numbers_an_unknown_word_or_no_unit_says_nothing() {
    for text in [
        "6 THK",
        "THK 6 TO 8",
        "0.0002 THK CHROME",
        "6061 ALUM",
        "304 STEEL",
        "6 PLATE",
        "PLATE 3 X 40",
        "SHEET 1",
        "THK",
        "0 THK",
        "1/0 THK",
        "WALL 3 THK MIN",
    ] {
        let sheet = (text != "6 THK").then_some(Unit::Mm);
        // A bare whole number beside the stock is known as such, and never taken.
        let taken = said(text, sheet).filter(|s| s.by != By::Bare);
        assert!(taken.is_none(), "{text}");
    }
}

/// Notes mostly stand in a list. The number of one in it is no part of the thickness.
#[test]
fn the_number_of_a_note_in_its_list_is_not_added() {
    for (text, inches) in [
        ("1. 1/4 PLATE", 0.25),
        ("3. 1/2 THK", 0.5),
        ("2) .25 STOCK", 0.25),
        ("(4) 3/16 THK", 0.1875),
        ("12. THK .500", 0.5),
        ("1. 1 1/2 THK", 1.5),
        ("1 1/2 PLATE", 1.5),
        ("1.25 PLATE", 1.25),
        ("THK 1.25.", 1.25),
    ] {
        let got = sheet_with(&[text], None).unwrap_or_else(|| panic!("{text}"));
        assert!((got.mm - 25.4 * inches).abs() < 1e-9, "{text}: {got:?}");
    }
    for text in [
        "1.1/4 PLATE",
        "THK 1. 1/4",
        "5. PLATE",
        "PLATE 5.",
        "2. 5 PLATE",
    ] {
        assert_eq!(sheet_with(&[text], None), None, "{text}");
    }
}

#[test]
fn on_a_sheet_in_mm_a_fraction_is_inch_stock_and_a_point_is_a_question() {
    for (text, mm, as_inch) in [
        ("1/4 PLATE", 6.35, true),
        ("1. 1/4 THK", 6.35, true),
        ("1 1/2 THK", 38.1, true),
        ("MATL 3/16 IN ALUM", 4.7625, false),
        (".25 IN STOCK", 6.35, false),
        ("0.5 THK", 0.5, false),
    ] {
        let got = sheet_in(Unit::Mm, &[text], None).unwrap_or_else(|| panic!("{text}"));
        assert!((got.mm - mm).abs() < 1e-9, "{text}: {got:?}");
        assert_eq!(got.as_inch, as_inch, "{text}");
    }
    for text in [".25 STOCK", ".25 THK", "1. .25 PLATE", "10/3 THK"] {
        assert_eq!(sheet_in(Unit::Mm, &[text], None), None, "{text}");
    }
    // It stays a doubt: beside it no note that says another thickness is taken.
    assert_eq!(sheet_in(Unit::Mm, &["6 THK", ".25 STOCK"], None), None);
    assert!(sheet_in(Unit::Mm, &["1/4 THK", ".25 STOCK"], None).is_some());
    let inch = sheet_with(&["1/4 PLATE"], None).expect("on a sheet in inches");
    assert!(!inch.as_inch);
}

/// A length, a flat on a pin, a tolerance, the number of a gauge and a coat.
#[test]
fn what_a_letter_or_a_sign_makes_another_thing_is_no_thickness() {
    for text in [
        "2.50 L",
        "PLATE .25 L",
        ".25 FLAT",
        "THK \u{b1}.010",
        "THK +.010",
        "THK -.010",
        "THK 5\u{b0}",
        "PLATE #10",
        ".0002 THK",
    ] {
        assert_eq!(sheet_with(&[text], None), None, "{text}");
    }
    // The words of the coat stand in another row, and this one stops the plate too.
    assert_eq!(sheet_with(&["1/4 PLATE", ".0002 THK"], None), None);
}
