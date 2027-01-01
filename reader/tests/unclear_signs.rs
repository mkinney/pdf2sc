//! A sign of a picture that was not clear goes with its text (#309): wherever a rule moves, cuts or joins the rows, and whatever it takes
//! from them, the doubt is there too. The pages are made up, so each test says itself what was not clear. Original code.

mod common;

use common::drawn::sizes_of;
use common::holes::{HEADS, ROWS, sheet};
use common::page::{arc, blank, dim, head, line, one, scaled, text, unclear};
use common::zero::{LEFT, LOW, plate, row, sheet_in};
use pdf2sc_reader::sizes::{Doubt, Open, Sizes, Unit};
use pdf2sc_reader::{Drawing, Page};

fn read(page: &Page) -> Sizes {
    page.sizes().map_err(|e| e.to_string()).expect("its sizes")
}

/// A hole with its counterbore, and one row of text with a line to it.
fn with_a_counterbore(row: &str) -> Page {
    let mut page = scaled();
    page.scanned = true;
    text(&mut page, row, [300.0, 200.0], 10.0);
    let centre = [200.0, 240.0];
    for radius in [5.0, 9.0] {
        arc(&mut page, centre, radius, 0.0, std::f64::consts::TAU);
    }
    let way = [-0.9487, 0.3162];
    let tip = [centre[0] - 9.0 * way[0], centre[1] - 9.0 * way[1]];
    line(&mut page, tip, [298.0, 240.0 - 98.0 / 3.0]);
    head(&mut page, tip, way);
    page
}

/// The counterbore is read as if it stood in a line of its own, below the row (two_lines.rs). There no unclear sign was found.
#[test]
fn a_counterbore_in_the_row_of_its_hole_keeps_the_doubts_of_the_row() {
    let row = "Ø5 THRU ⌴Ø9 ↧6";
    for second in [false, true] {
        let mut page = with_a_counterbore(row);
        let nine = Doubt::Sign('9', Some('8'));
        let six = Doubt::Sign('6', Some('8'));
        assert!(!one(&read(&page), "Ø9").doubts.contains(&nine));
        unclear(&mut page, row, '9', '8', second);
        unclear(&mut page, row, '6', '8', second);
        let all = read(&page);
        assert!(one(&all, "Ø9").doubts.contains(&nine), "{all:#?}");
        let depth = all.notes.iter().find(|n| n.text == "↧6");
        assert!(depth.expect("its depth").doubts.contains(&six), "{all:#?}");
        // The hole itself was clear.
        let hole = one(&all, "Ø5");
        assert!(!hole.doubts.contains(&nine) && !hole.doubts.contains(&six));
    }
}

#[test]
fn a_general_tolerance_with_an_unclear_number_is_asked() {
    for row in ["TOLERANCE ±0.1", "GENERAL TOLERANCES ISO 2768-m"] {
        let sign = if row.contains('±') { '1' } else { 'm' };
        for second in [false, true] {
            let mut page = scaled();
            page.scanned = true;
            text(&mut page, row, [60.0, 330.0], 10.0);
            assert!(read(&page).general.sure(), "{row}");
            unclear(&mut page, row, sign, '7', second);
            let general = read(&page).general;
            assert!(!general.sure(), "{general:?}");
            let one = &general.questions[0];
            assert_eq!(one.why, Open::Unclear);
            assert!(row.contains(&one.text), "{one:?}");
        }
    }
}

/// The value is offered for a person to choose. A letter that can be another letter changes no number, and says nothing here.
#[test]
fn a_value_of_the_title_block_with_an_unclear_number_is_offered() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/drawings/15-shop-sheet.pdf"
    );
    let drawing = Drawing::open(std::fs::read(path).expect("a file")).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    page.scanned = true;
    unclear(&mut page, "RIBBED BASE", 'B', 'R', false);
    let title = read(&page).title;
    assert_eq!(title.part_name.text.as_deref(), Some("RIBBED BASE"));
    assert_eq!(title.material.text.as_deref(), Some("6061-T6"));
    unclear(&mut page, "6061-T6", '1', '7', false);
    unclear(&mut page, "REV 3", '3', '8', true);
    let title = read(&page).title;
    for (field, value) in [(title.material, "6061-T6"), (title.revision, "3")] {
        assert_eq!(field.text, None);
        assert_eq!(field.others, [value]);
    }
}

/// The first reader reads a size and the second one another that names a unit: its letters have no doubt that a person would see.
#[test]
fn a_text_that_only_the_second_reader_saw_does_not_say_the_unit() {
    let mut page = blank();
    page.scanned = true;
    dim(&mut page, Some("100"), 60.0, 60.0, 200.0);
    dim(&mut page, Some("50"), 340.0, 60.0, 100.0);
    dim(&mut page, Some("25 MM"), 60.0, 160.0, 50.0);
    assert_eq!(read(&page).unit, Some(Unit::Mm));
    unclear(&mut page, "25 MM", '5', '6', true);
    assert_eq!(read(&page).unit, None);
}

/// Each number of a picture has a doubt, so a table of holes places none: its numbers would have no place for a doubt.
#[test]
fn a_table_of_holes_on_a_picture_places_no_hole() {
    let bytes = sheet(HEADS, &ROWS);
    assert!(sizes_of(&bytes).holes.is_some());
    let drawing = Drawing::open(bytes.bytes()).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    page.scanned = true;
    assert!(read(&page).holes.is_none());
}

/// How many holes there are stands only at the size in the other unit: the size has the doubt of that number, and none of a number that
/// only says the same as its own.
#[test]
fn a_count_from_the_size_in_the_other_unit_has_its_doubt() {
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
    text(&mut page, "Ø10.0", [420.0, 200.0], 10.0);
    text(&mut page, "[4X Ø.394]", [420.0, 212.0], 10.0);
    unclear(&mut page, "[4X Ø.394]", '4', '1', false);
    unclear(&mut page, "[4.72]", '7', '1', false);
    unclear(&mut page, "70.0", '7', '1', false);
    unclear(&mut page, "[2.76]", '6', '8', false);
    let all = read(&page);
    let hole = one(&all, "Ø10.0");
    assert_eq!(hole.count, 4, "{all:#?}");
    let doubt = Doubt::Sign('4', Some('1'));
    assert!(hole.doubts.contains(&doubt), "{all:#?}");
    let is_sign = |d: &Doubt| matches!(d, Doubt::Sign(..));
    assert!(!one(&all, "120.0").doubts.iter().any(is_sign), "{all:#?}");
    // One with an unclear sign of its own keeps that one alone.
    let its = one(&all, "70.0").doubts.iter().filter(|d| is_sign(d));
    let its: Vec<&Doubt> = its.collect();
    assert_eq!(its, [&Doubt::Sign('7', Some('1'))]);
}

/// A row of numbers from a zero edge gives each of them another place (zero_edge.rs), also one behind a minus, which was set aside before.
#[test]
fn a_number_from_a_zero_edge_keeps_its_doubt() {
    let numbers = [("-40", 0.0), ("0", 80.0), ("22", 124.0), ("60", 200.0)];
    let more = plate(LEFT, LOW, 200.0, 100.0) + &row(&numbers);
    let mut page = sheet_in(Unit::Mm, &more).read().expect("a page");
    page.scanned = true;
    unclear(&mut page, "-40", '4', '1', true);
    unclear(&mut page, "22", '2', '7', true);
    let all = read(&page);
    for (text, doubt) in [("40", ('4', '1')), ("22", ('2', '7'))] {
        let size = one(&all, text);
        assert!(size.from_zero, "{size:?}");
        let doubt = Doubt::Sign(doubt.0, Some(doubt.1));
        assert!(size.doubts.contains(&doubt), "{size:?}");
    }
    let is_sign = |d: &Doubt| matches!(d, Doubt::Sign(..));
    assert!(!one(&all, "60").doubts.iter().any(is_sign));
}
