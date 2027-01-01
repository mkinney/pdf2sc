//! The words of a sheet state its unit, and the scale that it names is that of its lines only in the other one (#421): then the unit is a
//! question, and the one that fits comes first. A sheet whose words are right keeps them. All sheets are made up. Original code.

mod common;

use common::drawn::length;
use common::{text, with};
use pdf2sc_reader::sizes::{Sizes, State, Sure, Unit, sheet_facts};

/// The true length of a point on paper at 1:1, in mm and in inches.
const MM: f64 = 25.4 / 72.0;
const INCH: f64 = 1.0 / 72.0;
const INCHES: &str = "ALL DIMENSIONS ARE IN INCHES";
const MILLIMETERS: &str = "DIMENSIONS IN MILLIMETERS";

/// The unit that is taken, how sure it is, and the sizes. `per_point`: the true length of a point, in the unit of the numbers.
fn read(
    numbers: &[&str],
    per_point: f64,
    notes: &[&str],
    chosen: Option<Unit>,
) -> (Option<Unit>, Sure, Sizes) {
    let rows = numbers.iter().enumerate().map(|(i, n)| {
        let plain = n.trim_end_matches('"').replace(',', ".");
        let long = plain.parse::<f64>().unwrap() / per_point;
        length(n, 60.0, 340.0 - 55.0 * i as f64, long)
    });
    let notes = notes.iter().enumerate();
    let notes = notes.map(|(i, n)| text(n, 60.0, 80.0 - 14.0 * i as f64));
    let page = with(&rows.chain(notes).collect::<String>()).read().unwrap();
    let sizes = page.sizes_in(chosen).unwrap();
    let fact = sheet_facts(&page, &sizes).unit;
    (fact.value.map(|v| v.unit), fact.sure, sizes)
}

#[test]
fn the_unit_that_fits_the_stated_scale_comes_first() {
    let plate = ["90", "55", "12"];
    let decimals = ["90.00", "55.00", "12.50"];
    let small = ["3.50", "2.25", "1.50"];
    let point = [".50", "2.25", "1.75"];
    for (numbers, per_point, notes, unit) in [
        (plate, MM, [INCHES, "SCALE 1:1"], Unit::Mm),
        (plate, 2.0 * MM, [INCHES, "SCALE 1:2"], Unit::Mm),
        (decimals, MM, ["UNITS: INCHES", "SCALE: 1/1"], Unit::Mm),
        (small, INCH, [MILLIMETERS, "SCALE 1:1"], Unit::Inch),
        (small, 2.0 * INCH, [MILLIMETERS, "SCALE 1:2"], Unit::Inch),
        (point, INCH / 2.0, ["UNITS: MM", "SCALE 2:1"], Unit::Inch),
    ] {
        let (taken, sure, sizes) = read(&numbers, per_point, &notes, None);
        let what = format!("{numbers:?} {notes:?}");
        assert_eq!((taken, sure), (Some(unit), Sure::Marked), "{what}");
        // No unit is named for sure: the page asks for it, and the scale says which one it proposes.
        assert_eq!((sizes.unit, sizes.units.len()), (None, 0), "{what}");
        let its = (sizes.scale.state, sizes.scale.unit);
        assert_eq!(its, (State::Unit, Some(unit)), "{what}");
        let word = sizes.word.expect("what the sheet says");
        assert!(word.is_stated && word.unit != unit, "{what}: {word:?}");
    }
    // The general tolerance of the title block belongs to the words that are left over there.
    let notes = [INCHES, "SCALE 1:1", "TOLERANCES .XXX \\261.005"];
    let (taken, sure, _) = read(&plate, MM, &notes, None);
    assert_eq!((taken, sure), (Some(Unit::Mm), Sure::Marked));
    // So does a size that is bought in inches: it is 6.35 mm long on this sheet, and the others are in mm.
    let notes = text(INCHES, 60.0, 80.0) + &text("SCALE 1:1", 60.0, 66.0);
    let rows = ["90", "55", "12"].map(|n| n.parse::<f64>().unwrap());
    let rows = rows.iter().enumerate();
    let rows = rows.map(|(i, n)| length(&n.to_string(), 60.0, 340.0 - 55.0 * i as f64, n / MM));
    let own = length("1/4\"", 400.0, 340.0, 18.0);
    let page = with(&(rows.collect::<String>() + &own + &notes));
    let page = page.read().unwrap();
    let sizes = page.sizes().unwrap();
    let fact = sheet_facts(&page, &sizes).unit;
    assert_eq!(fact.value.map(|v| v.unit), Some(Unit::Mm));
    assert_eq!(fact.sure, Sure::Marked);
}

#[test]
fn words_that_the_scale_fits_or_cannot_judge_hold() {
    let plate = ["90", "55", "40"];
    let small = ["3.50", "2.25", "1.50"];
    let inches = ["3.500", ".250", ".875"];
    for (numbers, per_point, notes, unit, sure) in [
        (plate, MM, [MILLIMETERS, "SCALE 1:1"], Unit::Mm, Sure::Sure),
        (small, INCH, [INCHES, "SCALE 1:1"], Unit::Inch, Sure::Sure),
        (
            small,
            2.0 * INCH,
            [INCHES, "SCALE 1:2"],
            Unit::Inch,
            Sure::Sure,
        ),
        // The scale is not true: a sheet that was printed smaller, and one with the scale of another sheet.
        (
            plate,
            MM / 0.94,
            [MILLIMETERS, "SCALE 1:1"],
            Unit::Mm,
            Sure::Sure,
        ),
        (
            small,
            2.0 * INCH,
            [INCHES, "SCALE 1:1"],
            Unit::Inch,
            Sure::Sure,
        ),
        // 25 times is not 25.4 times. It was marked before, and it still is.
        (
            plate,
            25.0 * INCH,
            [INCHES, "SCALE 1:1"],
            Unit::Inch,
            Sure::Marked,
        ),
        // No sheet in mm has such numbers: the lines are wrong, and that is marked as before.
        (
            inches,
            MM / 40.0,
            [INCHES, "SCALE 40:1"],
            Unit::Inch,
            Sure::Marked,
        ),
        (
            ["3.50\"", "2.25", "1.50"],
            MM / 40.0,
            [INCHES, "SCALE 40:1"],
            Unit::Inch,
            Sure::Marked,
        ),
        (
            ["3,5", "2,2", "1,5"],
            INCH,
            [MILLIMETERS, "SCALE 1:1"],
            Unit::Mm,
            Sure::Marked,
        ),
    ] {
        let (taken, its, sizes) = read(&numbers, per_point, &notes, None);
        let what = format!("{numbers:?} {notes:?} {per_point}");
        assert_eq!((taken, its), (Some(unit), sure), "{what}");
        assert_eq!(sizes.unit, Some(unit), "{what}");
    }
    // A person has the last word.
    let notes = [INCHES, "SCALE 1:1"];
    let (.., sizes) = read(&plate, MM, &notes, Some(Unit::Inch));
    assert_eq!(sizes.sizes[0].value, Some(90.0));
    assert!(sizes.word.is_none());
}
