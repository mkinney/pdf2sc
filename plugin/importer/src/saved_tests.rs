//! A file that the web page saved, and what the report says about its sizes and about a typed thickness (#195).
//! With SolidCraft itself: ci/test_import.py. Original code.

use crate::answers_tests::{deep_file, said};
use crate::saved;
use crate::sizes::Read;
use crate::solid::Solid;
use crate::tests::StandIn;
use crate::tried::{Answers, tried};
use pdf2sc_plugin::file;
use serde_json::{Value, json};

const FLAT: &str = include_str!("../../../format/examples/flat-plate.pdf2sc.json");
/// The area of that plate by school arithmetic: plugin/ci/flat.py, 36820 mm3 with a thickness of 10.
const AREA: f64 = 3682.0;

fn flat(change: fn(&mut Vec<Value>)) -> Vec<u8> {
    let mut file: Value = serde_json::from_str(FLAT).expect("JSON");
    change(file["dimensions"].as_array_mut().expect("sizes"));
    file.to_string().into_bytes()
}

fn solid(bytes: &[u8], thickness: Option<f64>) -> Solid {
    let read = Read {
        file: file::read(bytes).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let typed = Answers {
        thickness,
        ..Answers::default()
    };
    let made = tried(read, typed, &[]).1.map_err(|w| w.rule);
    made.expect("a part").built.solid
}

fn open(bytes: &[u8], options: &Value) -> (Value, String, Vec<String>) {
    let mut host = StandIn::new(&solid(FLAT.as_bytes(), None));
    let out = saved::open(bytes, &options.to_string(), &mut host).expect("opened");
    said(&out.design, &out.report)
}

#[test]
fn a_flat_part_is_as_thick_as_typed() {
    let bytes = flat(|sizes| sizes.retain(|d| d["name"] != "thickness"));
    let solid = solid(&bytes, Some(7.0));
    let volume = solid.volume();
    assert!((volume / (AREA * 7.0) - 1.0).abs() < 1e-4, "{volume}");
    let typed = json!({"how_thick": 7}).to_string();
    let out = saved::open(&bytes, &typed, &mut StandIn::new(&solid)).expect("opened");
    let (_, summary, rows) = said(&out.design, &out.report);
    assert!(summary.starts_with("The part is built"), "{summary}");
    let row = "Thickness 7 mm: you typed it, no size says it";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    let (_, summary, _) = open(&bytes, &json!({}));
    assert!(
        summary.ends_with("open this file again and type its thickness."),
        "{summary}"
    );
}

/// The thickness of the file counts. The form cannot change it, so nobody is sent back to the form.
#[test]
fn a_typed_thickness_beside_the_one_of_the_file_is_said() {
    let bytes = deep_file("12 DEEP", Some(10.0));
    let (design, summary, rows) = open(&bytes, &json!({"how_thick": 15}));
    assert!(crate::tests::only_views(&design) > 0, "no part");
    let next = "correct the depth of the hole or the size of the part.";
    assert!(summary.ends_with(next), "{summary}");
    assert_eq!(
        rows[0],
        "No part: one hole is deeper than the part is thick."
    );
    let row = "The thickness that you typed, 15 mm, was not used";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
}

#[test]
fn only_sizes_that_are_there_are_promised() {
    let sizes = |bytes: &[u8]| {
        let (design, summary, rows) = open(bytes, &json!({}));
        let there = crate::tests::sizes_there(&design);
        (there, summary, rows)
    };
    let none = flat(|sizes| {
        for d in sizes {
            d["confirmed"] = json!(false);
        }
    });
    let (there, summary, _) = sizes(&none);
    assert_eq!(there, 0);
    let line = "There is no part yet, and none of its sizes could go into Parameters. Next: ";
    assert!(summary.starts_with(line), "{summary}");

    let (there, summary, _) = sizes(&flat(Vec::clear));
    assert_eq!(there, 0);
    let line = "There is no part yet, and the file has no sizes. Next: ";
    assert!(summary.starts_with(line), "{summary}");

    let some = flat(|sizes| {
        for d in &mut sizes[..3] {
            d["confirmed"] = json!(false);
        }
    });
    let (there, summary, rows) = sizes(&some);
    assert_eq!(there, 8);
    let line = "There is no part yet, and only 8 of its 11 sizes are in Parameters. Next: ";
    assert!(summary.starts_with(line), "{summary}");
    for size in ["135", "33.94", "80 mm"] {
        assert!(
            rows.iter().any(|r| r.starts_with(size)),
            "{size}: {rows:#?}"
        );
    }
}

/// What the report says of the dimensions in the sketch of that file (#359).
const IN_THE_SKETCH: [&str; 2] = [
    "A change of 2 sizes moves nothing: the others say them",
    "Or extrude the sketch: it has the dimensions of the drawing",
];

/// One sentence, and no row of zeros.
#[test]
fn a_thickness_beyond_any_size_is_refused() {
    let bytes = flat(|sizes| sizes.retain(|d| d["name"] != "thickness"));
    let (design, _, rows) = open(&bytes, &json!({"how_thick": 1e300}));
    assert!(crate::tests::only_views(&design) > 0, "no part");
    let first = "No part: the thickness that you typed is too large.";
    // In this file the unit is only filled in.
    let unit = "Check the unit: mm was filled in, and nobody has chosen it";
    let scale = "Check the sketches: their scale is not sure";
    assert_eq!(rows[..3], [first, unit, scale]);
    assert_eq!(rows[3..], IN_THE_SKETCH);
}

/// The page fills in the unit of the drawing before. Only when a person chose it, or the drawing says it, a sketch is sure.
#[test]
fn a_unit_that_was_only_filled_in_is_said_and_marks_the_sketches() {
    for (from, unit, row) in [
        (
            "last_time",
            "mm",
            "mm was filled in, and nobody has chosen it",
        ),
        (
            "last_time",
            "inch",
            "inches was filled in, and nobody has chosen it",
        ),
        ("", "mm", "the file does not say who chose mm"),
        ("person", "mm", ""),
    ] {
        let mut file: Value = serde_json::from_str(FLAT).expect("JSON");
        let drawing = file["drawing"].as_object_mut().expect("a drawing");
        drawing.insert("unit".into(), json!(unit));
        drawing.insert("unit_from".into(), json!(from));
        if from.is_empty() {
            drawing.remove("unit_from");
        }
        let sizes = file["dimensions"].as_array_mut().expect("sizes");
        sizes.retain(|d| d["name"] != "thickness");
        for d in sizes.iter_mut().filter(|d| d["unit"] == "mm") {
            d["unit"] = json!(unit);
        }
        let (design, _, rows) = open(file.to_string().as_bytes(), &json!({}));
        let about = rows
            .iter()
            .filter_map(|r| r.strip_prefix("Check the unit: "));
        let sure = row.is_empty();
        let right = if sure { vec![] } else { vec![row] };
        assert_eq!(about.collect::<Vec<_>>(), right, "{rows:#?}");
        let features = design["features"].as_array().expect("features");
        let names: Vec<&str> = features.iter().filter_map(|f| f["name"].as_str()).collect();
        assert!(!names.is_empty());
        let marked = |n: &&str| n.starts_with("?? check this: ");
        assert_eq!(
            names.iter().filter(|n| !marked(n)).count(),
            if sure { names.len() } else { 0 }
        );
    }
}

/// All lines of one kind, and no word about the depth of one hole: it goes through, is marked, and is asked (#200).
#[test]
fn a_hole_of_a_flat_sheet_goes_through_and_is_asked() {
    let text = include_str!("../../../format/examples/flat-holes.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).expect("JSON");
    file["drawing"]["kind"] = json!("pdf");
    file["drawing"]["page"]["unit"] = json!("pt");
    let sizes = file["dimensions"].as_array_mut().expect("sizes");
    let hole = sizes.iter_mut().find(|d| d["text"] == "Ø20");
    hole.expect("the hole")["words"] = json!(null);
    let bytes = file.to_string().into_bytes();
    let solid = solid(&bytes, None);
    let holes = std::f64::consts::FRAC_PI_4 * (4.0 * 81.0 + 400.0);
    let right = 10.0 * (90.0 * 60.0 - holes);
    let volume = solid.volume();
    assert!((volume / right - 1.0).abs() < 1e-3, "{volume}, not {right}");
    let out = saved::open(&bytes, "{}", &mut StandIn::new(&solid)).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    assert!(summary.starts_with("The part is built"), "{summary}");
    let asks = rows.iter().filter(|r| r.contains("does it go through?"));
    assert_eq!(asks.count(), 1, "{rows:#?}");
    let params = design["params"].as_array().expect("parameters");
    let comments = params.iter().filter_map(|p| p["comment"].as_str());
    let marked: Vec<&str> = comments
        .filter(|c| c.starts_with("?? check this: "))
        .collect();
    assert!(marked.len() == 1 && marked[0].contains("Ø20"), "{marked:?}");
}

/// As on every other sheet, a thickness that is only for reference does not count on a flat one: it is asked, and what is typed
/// makes the part (#200).
#[test]
fn a_thickness_of_a_flat_part_for_reference_is_asked() {
    let bytes = flat(|sizes| {
        let thick = sizes.iter_mut().find(|d| d["name"] == "thickness");
        thick.expect("the thickness")["role"] = json!("reference");
    });
    let (design, summary, _) = open(&bytes, &json!({}));
    assert_eq!(crate::tests::only_views(&design), 1, "no part");
    assert!(
        summary.ends_with("open this file again and type its thickness."),
        "{summary}"
    );
    let solid = solid(&bytes, Some(7.0));
    let volume = solid.volume();
    assert!((volume / (AREA * 7.0) - 1.0).abs() < 1e-4, "{volume}");
    let typed = json!({"how_thick": 7}).to_string();
    let out = saved::open(&bytes, &typed, &mut StandIn::new(&solid)).expect("opened");
    let (_, summary, rows) = said(&out.design, &out.report);
    assert!(summary.starts_with("The part is built"), "{summary}");
    let row = "Thickness 7 mm: you typed it, no size says it";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    assert!(
        !rows.iter().any(|r| r.contains("was not used")),
        "{rows:#?}"
    );
}

/// The number is in the form, so nobody is sent to the web page for it. A foil is thin and still a part (#200).
#[test]
fn a_thickness_of_next_to_nothing_is_refused() {
    let bytes = flat(|sizes| sizes.retain(|d| d["name"] != "thickness"));
    for mm in [1e-9, 1e-6, 1e-4, 0.004] {
        let (design, summary, rows) = open(&bytes, &json!({"how_thick": mm}));
        assert_eq!(crate::tests::only_views(&design), 1, "no part");
        assert!(
            summary.ends_with("open this file again and type its thickness."),
            "{mm}: {summary}"
        );
        assert_eq!(rows[3..], IN_THE_SKETCH);
        assert_eq!(
            rows[..3],
            [
                "No part: the thickness that you typed is too small.",
                "Check the unit: mm was filled in, and nobody has chosen it",
                "Check the sketches: their scale is not sure",
            ],
            "{mm}"
        );
    }
    let foil = solid(&bytes, Some(0.01)).volume();
    assert!((foil / (AREA * 0.01) - 1.0).abs() < 1e-4, "{foil}");
}
