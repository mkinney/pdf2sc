//! Two values of a title block that contradict each other are both offered, whether one of them was read unclearly or not (#309): for each
//! field of it. A doubt may order them, and drops none. The pages are made up. Original code.

mod common;

use common::page::{blank, dim, line, rect, scaled, text, unclear};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Doubt, Field, Sizes, Sure, Title, Unit, sheet_facts};

fn read(page: &Page) -> Sizes {
    page.sizes().map_err(|e| e.to_string()).expect("its sizes")
}

/// The ways in which two rows can be read: which of them has an unclear sign, and whether only the second reader saw it.
const WAYS: [[Option<bool>; 2]; 9] = [
    [None, None],
    [None, Some(false)],
    [None, Some(true)],
    [Some(false), None],
    [Some(true), None],
    [Some(false), Some(false)],
    [Some(false), Some(true)],
    [Some(true), Some(false)],
    [Some(true), Some(true)],
];

/// A picture with these two rows, and in each the last digit unclear as `way` says it.
fn picture(rows: [&str; 2], way: [Option<bool>; 2]) -> Page {
    let mut page = scaled();
    page.scanned = true;
    for ((row, y), how) in rows.into_iter().zip([340.0, 370.0]).zip(way) {
        text(&mut page, row, [330.0, y], 10.0);
        if let Some(second) = how {
            let sign = row.chars().rfind(char::is_ascii_digit);
            unclear(&mut page, row, sign.expect("a digit"), '8', second);
        }
    }
    page
}

type Of = fn(&Title) -> &Field;

const FIELDS: [(&str, [&str; 2], Of); 4] = [
    ("MATERIAL: ", ["6061-T6", "5052-H32"], |t| &t.material),
    ("DRAWING NO: ", ["4711-02", "4712-05"], |t| {
        &t.drawing_number
    }),
    ("PART NAME: ", ["BEARING PLATE 2", "BEARING PLATE 3"], |t| {
        &t.part_name
    }),
    ("REV: ", ["2", "3"], |t| &t.revision),
];

#[test]
fn two_values_of_a_field_are_both_offered() {
    for (label, values, of) in FIELDS {
        let rows = values.map(|v| format!("{label}{v}"));
        for way in WAYS {
            let all = read(&picture([&rows[0], &rows[1]], way));
            let field = of(&all.title);
            assert_eq!(field.text, None, "{label} {way:?}: {field:?}");
            for value in values {
                let is_there = field.others.iter().any(|o| o == value);
                assert!(is_there, "{label} {way:?}: {field:?}");
            }
            // The doubt puts one behind the other.
            if let [Some(_), None] = way {
                assert_eq!(field.others[0], values[1], "{label} {way:?}");
            }
        }
    }
}

#[test]
fn the_same_value_twice_stays_sure_when_it_was_clear_once() {
    for (label, [value, _], of) in FIELDS {
        let row = format!("{label}{value}");
        // `unclear` finds the first of two equal texts.
        for way in [[None, None], [Some(false), None], [Some(true), None]] {
            let all = read(&picture([&row, &row], way));
            assert_eq!(of(&all.title).text.as_deref(), Some(value), "{label}");
        }
    }
}

#[test]
fn a_value_with_a_sign_that_was_not_read_contradicts_too() {
    let rows = ["MATERIAL: 6061-T6", "MATERIAL: 5\u{fffd}52-H32"];
    let mut page = picture(rows, [None, None]);
    let field = read(&page).title.material;
    assert_eq!(field.text, None);
    assert_eq!(field.others, ["6061-T6", "5?52-H32"]);
    // In a PDF it is a sign of a font without a name for it, and all stays as it was.
    page.scanned = false;
    let field = read(&page).title.material;
    assert_eq!(field.text.as_deref(), Some("6061-T6"));
}

#[test]
fn two_scales_are_both_offered() {
    for way in WAYS {
        let all = read(&picture(["SCALE 1:2", "SCALE 1:4"], way));
        assert_eq!(all.scale.said, None, "{way:?}");
        assert_eq!(all.scale.unsure, ["1:2", "1:4"], "{way:?}");
    }
}

/// The space behind a label is lost on many pictures, and a colon is read as a point.
#[test]
fn values_with_a_glued_label_or_a_lost_sign_contradict_too() {
    for (rows, unsure) in [
        (["SCALE1:2", "SCALE 1:4"], ["1:2", "1:4"]),
        (["SCALE 1:2", "SCALE1:4"], ["1:2", "1:4"]),
        (["SCALE 1:2", "SCALE 1.4"], ["1:2", "1?4"]),
        (["SCALE 1\u{fffd}4", "SCALE 1:2"], ["1:2", "1?4"]),
        (["SCALE14", "SCALE 1:2"], ["1:2", "14"]),
    ] {
        let all = read(&picture(rows, [None, None]));
        assert_eq!(all.scale.said, None, "{rows:?}");
        assert_eq!(all.scale.unsure, unsure, "{rows:?}");
    }
    let same = read(&picture(["SCALE 1:4", "SCALE 1.4"], [None, None]));
    assert_eq!(same.scale.said.as_deref(), Some("1:4"));

    for one in [
        "SHEET1 OF 2",
        "SHEET 1:OF2",
        "SHEET \u{fffd} OF 2",
        "SHEET 110:F 2",
    ] {
        let page = picture([one, "SHEET 1 OF 3"], [None, None]);
        let said = sheet_facts(&page, &read(&page)).sheets;
        assert_eq!((said.value, said.sure), (None, Sure::Asked), "{one}");
    }

    for inches in [
        "3.ALL DIMENSIONSININCHES",
        "3. ALL DIMENSIONS ±.004INCHES",
        "3. ALL DIMENSIONS ±.0041NCHES",
    ] {
        let all = read(&picture(["DATE", inches], [None, None]));
        assert_eq!(all.units, [Unit::Mm, Unit::Inch], "{inches}");
    }

    let revision = read(&picture(["REV: 2\" .", "REV: 3"], [None, None]))
        .title
        .revision;
    assert_eq!(revision.others, ["3", "2"]);

    let rows = ["GENERAL TOLERANCE ±0.2", "GENERAL TOLERANCE ±\u{fffd}.5"];
    let general = read(&picture(rows, [None, None])).general;
    assert!(!general.sure(), "{general:?}");
}

#[test]
fn two_numbers_of_the_sheet_are_both_offered() {
    let rows = ["SHEET 1 OF 2", "SHEET 1 OF 3"];
    for way in WAYS {
        let page = picture(rows, way);
        let said = sheet_facts(&page, &read(&page)).sheets;
        assert_eq!((said.value, said.sure), (None, Sure::Asked), "{way:?}");
        assert_eq!(said.by, rows, "{way:?}");
    }
}

#[test]
fn two_general_tolerances_are_both_offered() {
    let rows = ["GENERAL TOLERANCE ±0.2", "GENERAL TOLERANCE ±0.5"];
    for way in WAYS {
        let general = read(&picture(rows, way)).general;
        assert!(!general.sure(), "{way:?}");
        for row in rows {
            let mut all = general.questions.iter();
            assert!(all.any(|q| q.text.contains(row)), "{way:?}: {general:?}");
        }
    }
}

/// `scaled` says ALL DIMENSIONS IN MM. Words that only the second reader saw do not say the unit alone, but they speak against it.
#[test]
fn two_units_are_both_offered() {
    let inches = "3. ALL DIMENSIONS IN INCHES";
    for way in WAYS {
        let all = read(&picture(["REV: 2", inches], way));
        assert_eq!(all.unit, None, "{way:?}");
        assert_eq!(all.units, [Unit::Mm, Unit::Inch], "{way:?}");
    }
    // The same unit again is no contradiction.
    let same = picture(["REV: 2", "3. ALL DIMENSIONS IN MM"], [None, Some(true)]);
    assert_eq!(read(&same).unit, Some(Unit::Mm));
}

/// Each size stands there in both units, and the numbers say mm: a note for inches is told as a sign against it.
#[test]
fn a_note_against_the_unit_of_a_sheet_with_both_is_told() {
    let note = "3. ALL DIMENSIONS IN INCHES";
    for second in [None, Some(false), Some(true)] {
        let mut page = blank();
        page.scanned = true;
        for (y, mm, inch, long) in [
            (60.0, "120.0", "[4.72]", 240.0),
            (140.0, "70.0", "[2.76]", 140.0),
            (220.0, "30.0", "[1.18]", 60.0),
        ] {
            dim(&mut page, Some(mm), 60.0, y, long);
            text(&mut page, inch, [60.0 + long / 2.0 - 12.0, y - 17.0], 10.0);
        }
        text(&mut page, note, [330.0, 370.0], 10.0);
        if let Some(second) = second {
            unclear(&mut page, note, '3', '8', second);
        }
        let all = read(&page);
        assert_eq!(all.unit, Some(Unit::Mm));
        let against = all.both.map(|b| b.against.len());
        assert_eq!(against, Some(1), "{second:?}");
    }
}

/// A number that only the second reader saw stands below a note and takes its words. The material is still read.
#[test]
fn a_number_of_the_second_reader_leaves_the_material() {
    let mut page = scaled();
    page.scanned = true;
    text(&mut page, "MATERIAL: 1018", [330.0, 200.0], 10.0);
    text(&mut page, "1045", [350.0, 212.0], 8.0);
    assert_eq!(read(&page).title.material, Field::default(), "both saw it");
    unclear(&mut page, "1045", '4', '9', true);
    let all = read(&page);
    assert_eq!(all.title.material.text.as_deref(), Some("1018"), "{all:#?}");
    // The number names the note in its doubt.
    let near = Doubt::Near("MATERIAL: 1018".into());
    let mut sizes = all.sizes.iter().chain(&all.loose);
    assert!(sizes.any(|s| s.text.starts_with("1045") && s.doubts.contains(&near)));
}

/// The cell beside MATERIAL, and the row behind it without cells: the value is offered with the number that only the second reader saw.
#[test]
fn a_number_of_the_second_reader_in_the_cell_of_a_value_is_offered_with_it() {
    for has_cells in [true, false] {
        let mut page = scaled();
        page.scanned = true;
        if has_cells {
            rect(&mut page, 330.0, 330.0, 590.0, 390.0);
            line(&mut page, [330.0, 360.0], [590.0, 360.0]);
            line(&mut page, [390.0, 330.0], [390.0, 390.0]);
        } else {
            // Three labels together make a block without lines, and this one lies at its right end.
            text(&mut page, "SCALE 1:2", [520.0, 365.0], 8.0);
        }
        text(&mut page, "DRAWING NO:", [335.0, 380.0], 8.0);
        text(&mut page, "4711-02", [440.0, 380.0], 8.0);
        text(&mut page, "MATERIAL:", [335.0, 350.0], 8.0);
        text(&mut page, "6061-T6", [440.0, 350.0], 8.0);
        let field = read(&page).title.material;
        assert_eq!(field.text.as_deref(), Some("6061-T6"), "{has_cells}");
        text(&mut page, "1045", [400.0, 350.0], 8.0);
        unclear(&mut page, "1045", '4', '9', true);
        let field = read(&page).title.material;
        assert_eq!(field.text, None, "{has_cells}");
        assert_eq!(field.others, ["6061-T6", "1045"], "{has_cells}");
    }
}
