//! A sheet that mixes inch and mm (#301): the report says it once and names the sizes, and no other size is asked about. Original code.

use crate::both_tests::common;
use crate::points::ROW;
use crate::sizes::{Source, read};
use crate::tests::StandIn;
use crate::tried::Doubt;
use crate::{Want, open};
use common::drawn::length;
use common::text;
use pdf2sc_plugin::file::Dimension;
use pdf2sc_plugin::general::Role;
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

/// Two points are one mm. Each number with its true length in mm.
fn sheet(sizes: &[(&str, f64)], words: &str) -> Vec<u8> {
    sheet_with(sizes, words, "")
}

fn sheet_with(sizes: &[(&str, f64)], words: &str, more: &str) -> Vec<u8> {
    let place = |i: usize| ([60.0, 330.0][i % 2], 350.0 - 60.0 * (i / 2) as f64);
    let mut content = text(words, 60.0, 40.0) + more;
    for (i, (number, mm)) in sizes.iter().enumerate() {
        let (x, y) = place(i);
        content += &length(number, x, y, 2.0 * mm);
    }
    common::with(&content).bytes()
}

fn rows(sizes: &[(&str, f64)], words: &str, want: Want) -> Vec<[String; 2]> {
    let built = crate::tests::built_from(crate::tests::sheet());
    let pdf = sheet(sizes, words);
    let opened = open(pdf, "x.pdf", want, &mut StandIn::new(&built.solid)).expect("opened");
    let items = opened.report["items"].as_array().expect("items").clone();
    let text = |v: &Value| v.as_str().expect("a text").to_string();
    let of_unit = items.iter().filter(|i| i["code"] == "unit");
    of_unit
        .map(|i| [text(&i["title"]), text(&i["message"])])
        .collect()
}

const MM: &str = "ALL DIMENSIONS IN MM";
const NAMED: [(&str, f64); 5] = [
    ("100", 100.0),
    ("60", 60.0),
    ("40", 40.0),
    ("2.5\"", 63.5),
    ("1/2\"", 12.7),
];

#[test]
fn a_mixed_sheet_is_told_once_with_its_sizes() {
    let rows = rows(&NAMED, MM, Want::default());
    let [[row, more]] = rows.as_slice() else {
        panic!("{rows:#?}");
    };
    assert_eq!(
        row,
        "This drawing mixes inch and mm: 2 sizes were taken in inch"
    );
    assert!(row.chars().count() <= ROW, "{row}");
    assert!(more.contains("2.5\"") && more.contains("1/2\""), "{more}");
    assert!(more.contains("all others in mm"), "{more}");
}

#[test]
fn a_size_by_its_line_alone_is_named_to_look_at() {
    let sizes = [("100", 100.0), ("60", 60.0), ("40", 40.0), (".500", 12.7)];
    let rows = rows(&sizes, MM, Want::default());
    let [[row, more]] = rows.as_slice() else {
        panic!("{rows:#?}");
    };
    assert_eq!(
        row,
        "This drawing mixes inch and mm: 1 size was taken in inch"
    );
    assert!(more.contains("so look at each: .500"), "{more}");
}

#[test]
fn a_fraction_that_its_line_does_not_prove_is_named_to_look_at() {
    let sizes = [("100", 100.0), ("60", 60.0), ("40", 40.0), ("1/2", 33.0)];
    let rows = rows(&sizes, MM, Want::default());
    let [[_, more]] = rows.as_slice() else {
        panic!("{rows:#?}");
    };
    assert!(more.contains("fractions, so look at each: 1/2"), "{more}");
}

/// A depth that names its unit is built in it, and the one row of the sheet names it.
#[test]
fn a_depth_in_its_own_unit_is_named_in_the_row() {
    let hole = common::drawn::leader("\\3308 X .25\" DEEP", 150.0, 180.0, 8.0);
    let sizes = [("100", 100.0), ("60", 60.0)];
    let mut content = text(MM, 60.0, 40.0) + &hole;
    for (i, (number, mm)) in sizes.iter().enumerate() {
        content += &length(number, 60.0, 350.0 - 50.0 * i as f64, 2.0 * mm);
    }
    let sheet = Drawing::open(common::with(&content).bytes()).expect("a drawing");
    let all = sheet.read(0).expect("a page").sizes().expect("sizes");
    let [row, more] = crate::mixed::row(&all.kinds, Unit::Mm).expect("a row");
    assert!(row.ends_with("1 size was taken in inch"), "{row}");
    assert!(more.contains("at the number: .25\" DEEP."), "{more}");
}

#[test]
fn a_sheet_of_one_unit_says_nothing_about_it() {
    let sizes = [("100", 100.0), ("60", 60.0), ("40", 40.0)];
    assert!(rows(&sizes, MM, Want::default()).is_empty());
}

/// The person chose the unit of the sizes without one. What says inches itself stays in inches, and that is told too.
#[test]
fn the_choice_of_the_person_leaves_a_size_with_its_own_unit_alone() {
    let want = Want {
        unit: Some(Unit::Mm),
        ..Want::default()
    };
    let rows = rows(&NAMED, "PLATE", want);
    let all = rows.concat().join(" ");
    assert!(
        all.contains("mixes inch and mm: 2 sizes were taken in inch"),
        "{all}"
    );
    let [[_, more]] = rows.as_slice() else {
        panic!("{rows:#?}");
    };
    assert_eq!(more.matches("mixes inch and mm").count(), 1, "{more}");
}

/// The plate is in inches, and its length stands there as 101,6 mm: the part has the right size, and it is said once.
#[test]
fn a_part_is_built_from_a_mixed_sheet() {
    let read = crate::unit_tests::read_in("inch-one-size-in-mm", None);
    let read = read.unwrap_or_else(|w| panic!("{}", w.rule));
    let row = read.unit.clone().expect("a row")[0].clone();
    assert_eq!(
        row,
        "This drawing mixes inch and mm: 1 size was taken in mm"
    );
    let part =
        crate::not_to_scale::part(read).unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
    let [least, most] = part.solid.ends;
    let mut box_mm = [0, 1, 2].map(|k| most[k] - least[k]);
    box_mm.sort_by(f64::total_cmp);
    for (is, right) in box_mm.iter().zip([12.7, 63.5, 101.6]) {
        assert!((is - right).abs() < 1e-6, "{box_mm:?}");
    }
}

/// The words name the unit, and each size of the other one says it itself: nothing is left to check about the unit of the design.
#[test]
fn a_unit_in_words_is_not_asked_because_of_a_few_sizes_in_the_other_one() {
    for (words, is_said) in [(MM, true), ("PLATE", false)] {
        let pdf = sheet(&NAMED, words);
        let page = Drawing::open(pdf).expect("a PDF").read(0).expect("a page");
        let source = Source {
            name: "x.pdf",
            sha256: &"a".repeat(64),
            pages: 1,
            kind: "pdf",
        };
        let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
        let read = read(&page, &sizes, &source, None, Doubt::Build);
        let read = read.unwrap_or_else(|w| panic!("{}", w.rule));
        assert_eq!(read.guesses.unit_is_said, is_said, "{words}");
        assert_eq!(read.guesses.of_the_sheet, !is_said, "{words}");
    }
}

/// The plugin takes 12.7 mm for "1/2" only when the text says that it is inches, and the size asks for a look.
#[test]
fn a_fraction_gets_its_unit_and_a_mark_in_the_file() {
    for long in [12.7, 33.0] {
        let sizes = [("100", 100.0), ("60", 60.0), ("40", 40.0), ("1/2", long)];
        let page = Drawing::open(sheet(&sizes, MM)).expect("a PDF");
        let page = page.read(0).expect("a page");
        let source = Source {
            name: "x.pdf",
            sha256: &"a".repeat(64),
            pages: 1,
            kind: "pdf",
        };
        let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
        let read = read(&page, &sizes, &source, None, Doubt::Build);
        let read = read.unwrap_or_else(|w| panic!("{}", w.rule));
        let mut all = read.file.dimensions.iter().enumerate();
        let found = all.find(|(_, d)| d.text.as_deref() == Some("1/2 in"));
        let (at, half) = found.expect("the half inch");
        assert!((half.value.expect("a value") - 12.7).abs() < 1e-9);
        assert!(!read.doubts[&at].is_empty());
    }
}

/// The one word on the sheet and its numbers do not agree, so its unit is a guess. A size that names its own unit has that one all
/// the same, whichever of the two is taken, also one that the report leaves out, such as a reamed hole. The lines are not to scale, so that they say no unit.
#[test]
fn a_size_with_its_own_unit_keeps_it_when_the_unit_of_the_sheet_is_a_guess() {
    let decimals = [".875", "1.125", "2.375", "3.625"];
    let fractions = ["7/8", "1 1/8", "2 3/8", "3 5/8"];
    let whole = ["22", "31", "47", "90"];
    for (word, numbers, own, mm) in [
        ("METRIC", decimals, "1.375\"", 34.925),
        ("METRIC", fractions, "20 mm", 20.0),
        ("INCH", whole, "1.375\"", 34.925),
        ("METRIC", fractions, "\\3308 mm REAM", 8.0),
        ("INCH", whole, "\\3301.375\" REAM", 34.925),
    ] {
        let what = format!("{own} under {word} beside {}", numbers[0]);
        let mut sizes: Vec<_> = numbers.into_iter().zip([30.0, 70.0, 50.0, 95.0]).collect();
        sizes.push((own, 41.0));
        let page = Drawing::open(sheet(&sizes, word)).expect("a PDF");
        let page = page.read(0).expect("a page");
        let source = Source {
            name: "x.pdf",
            sha256: &"a".repeat(64),
            pages: 1,
            kind: "pdf",
        };
        let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
        assert_eq!(sizes.unit, None, "{what}");
        let read = read(&page, &sizes, &source, None, Doubt::Build);
        let read = read.unwrap_or_else(|w| panic!("{what}: {}: {}", w.rule, w.about));
        // REAM stands among the words of the size, not in its text.
        let own = own.replace("\\330", "Ø").replace(" REAM", "");
        let its = |d: &&Dimension| d.text.as_deref().is_some_and(|t| t.starts_with(&own));
        let its: Vec<_> = read.file.dimensions.iter().filter(its).collect();
        let [size] = its[..] else {
            panic!("{what}: {} sizes", its.len());
        };
        let is = size.value.expect("a value") * size.unit.expect("a unit").factor();
        assert!((is - mm).abs() < 1e-6, "{what}: {is} mm");
    }
}

/// Numbers of inches under the word METRIC, so the unit is a guess, and one size in its own unit: the sheet is read twice.
const GUESSED: [(&str, f64); 5] = [
    (".875", 30.0),
    ("1.125", 70.0),
    ("2.375", 50.0),
    ("3.625", 95.0),
    ("1.375\"", 41.0),
];

/// The 7 in its circle can be a hole of the outline around it, and the question has to be there after the second reading too.
#[test]
fn a_circle_that_can_be_a_hole_is_asked_about_when_the_unit_is_a_guess() {
    let outline = "50 335 100 45 re S\n";
    let circle = crate::circles_tests::numbered("7", 112.0, 356.5, 5.8);
    let pdf = sheet_with(&GUESSED, "METRIC", &(outline.to_string() + &circle));
    let mut page = Drawing::open(pdf).expect("a PDF").read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
    assert_eq!(sizes.unit, None);
    assert_eq!(sizes.numbered.len(), 1, "{:#?}", sizes.numbered);
    page.without_numbers(&sizes.numbered);
    let read = read(&page, &sizes, &source, None, Doubt::Build);
    let read = read.unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
    let told = read.unit.as_ref().expect("a row about the unit");
    assert!(told[1].contains("By the unit at the number"), "{told:#?}");
    let asked = read.guesses.circles.as_ref().expect("a question");
    assert!(asked[0].starts_with("The circle with 7 in"), "{asked:#?}");
}

/// The second reading calls the plain sizes basic as well, when a note does (#430).
#[test]
fn a_note_about_basic_sizes_counts_when_the_unit_is_a_guess() {
    let note = text("UNTOLERANCED DIMENSIONS ARE BASIC", 330.0, 40.0);
    let pdf = sheet_with(&GUESSED, "METRIC", &note);
    let page = Drawing::open(pdf).expect("a PDF").read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
    assert_eq!(sizes.unit, None);
    let read = read(&page, &sizes, &source, None, Doubt::Build);
    let read = read.unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
    let told = read.unit.as_ref().expect("a row about the unit");
    assert!(told[1].contains("By the unit at the number"), "{told:#?}");
    assert!(read.file.drawing.all_basic);
    for (number, _) in GUESSED {
        let its = |d: &&Dimension| d.text.as_deref().is_some_and(|t| t.starts_with(number));
        let size = read.file.dimensions.iter().find(its).expect(number);
        assert_eq!(size.role, Some(Role::Basic), "{number}");
    }
}
