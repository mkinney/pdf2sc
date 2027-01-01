//! Tests for #302: CHECK stays in the body name when saved, and red rows only appear when the part can be wrong. Original code.

use crate::open;
use crate::points::LEFT;
use crate::report::Report;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from, sheet as shop_sheet};
use crate::unit_tests::sheet;
use pdf2sc_reader::Drawing;
use serde_json::Value;

fn open_sheet(bytes: Vec<u8>) -> (Value, Value) {
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let out = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&out.design).expect("JSON");
    (design, out.report)
}

fn body_names(design: &Value) -> (String, String) {
    let reserved = design["reserved_body_names"][0]
        .as_str()
        .expect("reserved body name")
        .to_string();
    let features = design["features"].as_array().expect("features");
    let new_body = features
        .iter()
        .find(|f| f["operation"] == "new_body")
        .expect("new_body feature");
    let feature_name = new_body["body_names"][0]
        .as_str()
        .expect("feature body name")
        .to_string();
    (reserved, feature_name)
}

/// Saving in SolidCraft renames the design to its file name, while the body keeps its name: so `CHECK: ` stands in the body name too.
#[test]
fn check_stays_in_the_body_name() {
    let (sure_design, _) = open_sheet(sheet("forms-fractions"));
    assert_eq!(sure_design["name"], "");
    let (reserved, feature) = body_names(&sure_design);
    assert_eq!(reserved, "PLATE, from x.pdf");
    assert_eq!(feature, reserved);

    for doubt in [
        onto(sheet("forms-fractions"), &text("KEYWAY 5 WIDE", 0)),
        shop_sheet(),
    ] {
        let (design, _) = open_sheet(doubt);
        let title = design["name"].as_str().expect("design name");
        assert!(title.starts_with("CHECK: "), "{title}");
        let (reserved, feature) = body_names(&design);
        assert!(reserved.starts_with("CHECK: "), "{reserved}");
        assert_eq!(feature, reserved);
    }
}

fn severity_of(report: &Value, needle: &str) -> String {
    let items = report["items"].as_array().expect("items");
    let item = items
        .iter()
        .find(|i| {
            i["title"].as_str().is_some_and(|t| t.contains(needle))
                || i["message"].as_str().is_some_and(|m| m.contains(needle))
        })
        .unwrap_or_else(|| panic!("no row with {needle:?} in {items:#?}"));
    item["severity"].as_str().expect("severity").to_string()
}

fn with_stamp(bytes: Vec<u8>) -> Vec<u8> {
    let needle = b"/Type /Page ";
    let at = bytes
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("page");
    let stamp =
        b"/Annots [<< /Type /Annot /Subtype /Stamp /Rect [10 10 80 40] /Contents (APPROVED) >>] ";
    [
        &bytes[..at + needle.len()],
        stamp,
        &bytes[at + needle.len()..],
    ]
    .concat()
}

/// Only things that can make the part wrong are red (`dropped`); harmless things are notes (`info`).
#[test]
fn red_rows_only_when_the_part_can_be_wrong() {
    let edge = "\n0.25 w [] 0 d 40 50 m 90 50 l S";
    let (_, shop_report) = open_sheet(onto(shop_sheet(), edge));
    assert_eq!(severity_of(&shop_report, "for reference only"), "info");
    assert_eq!(
        severity_of(&shop_report, "1 line beside the views"),
        "dropped"
    );

    let (_, stamp_report) = open_sheet(with_stamp(sheet("forms-fractions")));
    assert_eq!(severity_of(&stamp_report, "Comments and stamps"), "info");

    let logo = "\nq 20 0 0 20 40 40 cm\nBI /W 1 /H 1 /BPC 8 /CS /G ID A\nEI Q";
    let (_, logo_report) = open_sheet(onto(sheet("forms-fractions"), logo));
    assert_eq!(severity_of(&logo_report, "pictures on the page"), "info");

    let small_sign = "\n0.25 w [] 0 d 40 40 12 12 re S";
    let (_, sign_report) = open_sheet(onto(sheet("forms-fractions"), small_sign));
    assert_eq!(severity_of(&sign_report, "beside the views: is "), "info");

    let large_table = "\n0.25 w [] 0 d 40 40 50 40 re S";
    let (_, table_report) = open_sheet(onto(sheet("forms-fractions"), large_table));
    assert_eq!(
        severity_of(&table_report, "beside the views: is "),
        "dropped"
    );

    let (_, note_report) = open_sheet(onto(sheet("forms-fractions"), &text("2 X 45°", 0)));
    assert_eq!(severity_of(&note_report, "2 X 45°"), "dropped");

    // Fallback to line sketch when no picture was painted cannot make the part wrong.
    let page = Drawing::open(sheet("forms-fractions"))
        .expect("a PDF")
        .read(0)
        .expect("a page");
    let report = Report::new(&page, 1, false).json();
    assert_eq!(severity_of(&report, "only its lines are here"), "info");
    assert_ne!(LEFT, "info");
}
