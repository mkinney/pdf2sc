//! The sheet in the design, and the report, for drawings that give no part. A part is in src/tests.rs. Original code.

use pdf2sc_importer::compare::Host;
use pdf2sc_importer::{Opened, Want};
use pdf2sc_reader::Refusal;
use serde_json::Value;
use std::collections::BTreeMap;

/// Here SolidCraft builds nothing: what would be a part stops there, and the sheet has to be shown all the same.
struct Nobody;

impl Host for Nobody {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

fn open(bytes: Vec<u8>) -> Result<Opened, Refusal> {
    pdf2sc_importer::open(bytes, "x.pdf", Want::default(), &mut Nobody)
}

fn drawing(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the drawing")
}

#[test]
fn the_lines_and_the_picture_of_a_shop_sheet() {
    let opened = open(drawing("drawings/15-shop-sheet.pdf")).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let sketch = &design["features"][0]["sketch"];
    let points = sketch["points"].as_array().expect("points");
    let curves = sketch["curves"].as_array().expect("curves");
    let count = |kind: &str| curves.iter().filter(|c| c["type"] == kind).count();
    assert_eq!((count("line"), count("arc"), count("circle")), (196, 7, 6));
    let canvas = &design["canvases"][0];
    let width = canvas["width"].as_f64().expect("a width");
    // The sheet stands beside its views, which lie on their own planes.
    let left = canvas["center"][0].as_f64().expect("a place") - width / 2.0;
    assert!(left + width < 0.0, "beside the views: {left}");
    for curve in curves {
        assert_eq!(curve["construction"], true, "no profile for a part");
        for end in ["a", "b", "c"] {
            if let Some(i) = curve[end].as_u64() {
                assert!((i as usize) < points.len());
            }
        }
    }
    // The first one is the origin of the sketch.
    for point in &points[1..] {
        let x = point["pos"][0].as_f64().expect("a place");
        assert!((left..=left + width).contains(&x), "on the sheet: {x}");
    }
    let png = canvas["data"].as_str().expect("a picture");
    assert!(png.starts_with("iVBORw0KGgo"), "the first bytes of a PNG");
    // Two pixels for each point of 1/72 inch.
    let pixels = canvas["pixels"][0].as_f64().expect("a size");
    assert!((pixels - width / 25.4 * 144.0).abs() <= 1.0);
}

/// The sizes of the drawing. A dimension of a sketch has a parameter of its own beside them (#359).
fn sizes(design: &Value) -> Vec<&Value> {
    let all = design["params"].as_array().into_iter().flatten();
    all.filter(|p| p["model"] != true).collect()
}

/// The name says that it is no part, and the sheet's lines are hidden under its one view (#201).
#[test]
fn without_a_part_the_view_and_the_sizes_are_there() {
    let opened = open(drawing("drawings/01-plate.pdf")).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let name = design["name"].as_str().expect("a name");
    assert!(name.starts_with("NOT A FINISHED PART"), "{name}");
    assert_eq!(sizes(&design).len(), 7);
    let own = |c: &&Value| c["param"].is_string();
    let rules = design["features"][1]["sketch"]["constraints"].as_array();
    assert_eq!(rules.map(|all| all.iter().filter(own).count()), Some(7));
    assert_eq!(design["features"].as_array().map(Vec::len), Some(2));
    assert_eq!(design["features"][1]["name"], "View 1 (no part)");
    let hidden = &design["visibility"]["hidden_sketches"];
    assert_eq!(hidden, &serde_json::json!([1]));
}

/// SolidCraft shows the report in a box after each import: the first row says why there is no part, and the line above it what to
/// do. `null` in samples.json: the drawing gives one, once SolidCraft has built it.
#[test]
fn each_drawing_says_why_there_is_no_part() {
    let samples = include_str!("samples.json");
    let samples: BTreeMap<String, Option<String>> = serde_json::from_str(samples).expect("JSON");
    let samples: Vec<_> = samples.into_iter().collect();
    // A few at a time: each of them is painted.
    std::thread::scope(|all| {
        for some in samples.chunks(samples.len().div_ceil(4)) {
            all.spawn(|| some.iter().for_each(says_why));
        }
    });
}

/// Only the second look, for a sheet with one pen, gives a part here (#582). Nothing builds it in this test, and then the reason of
/// the first look stands.
const BY_ONE_PEN: (&str, &str) = (
    "cadcraft/plain-one-pen.pdf",
    "it has a slanted face that is not made yet",
);

fn says_why((name, why): &(String, Option<String>)) {
    let opened = open(drawing(name)).expect("opened");
    let built = match BY_ONE_PEN {
        (sheet, first) if sheet == name => first,
        _ => "SolidCraft made another shape than the drawing shows",
    };
    let why = why.as_deref().unwrap_or(built);
    let summary = opened.report["summary"].as_str().expect("a line");
    assert!(
        summary.contains("There is no part yet") && summary.contains(" Next: "),
        "{name}: {summary}"
    );
    // With more letters SolidCraft opens nothing.
    assert!(summary.chars().count() <= 240, "{name}: {summary}");
    let rows = opened.report["items"].as_array().expect("rows");
    assert_eq!(rows[0]["title"], format!("No part: {why}."), "{name}");
    for row in rows {
        // What SolidCraft shows whole, and what it takes at all.
        let long = |key: &str| row[key].as_str().map_or(0, |t| t.chars().count());
        assert!((1..=68).contains(&long("title")), "{name}: {row}");
        assert!((1..=1024).contains(&long("message")), "{name}: {row}");
    }
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    assert!(
        design["canvases"][0].is_object(),
        "{name}: the sheet is shown"
    );
    // The first line promises what is there.
    let sizes = sizes(&design).len();
    let said = summary.contains(&format!("{sizes} size"));
    assert_eq!(said, sizes > 0, "{name}: {summary}");
}

/// One page of 600 x 400 units with this content.
fn made(page: &str, content: &str) -> Vec<u8> {
    format!(
        "%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents 4 0 R {page} >>\nendobj\n\
         4 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n",
        content.len()
    )
    .into_bytes()
}

/// `UserUnit`: how many points of 1/72 inch one unit of the page is.
#[test]
fn the_sheet_has_the_size_of_the_paper() {
    let opened = open(made("/UserUnit 10", "0 0 m 600 400 l S")).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let width = design["canvases"][0]["width"].as_f64().expect("a width");
    assert!((width - 6000.0 / 72.0 * 25.4).abs() < 0.01, "{width}");
    let end = &design["features"][0]["sketch"]["points"][2]["pos"][0];
    assert!(
        (end.as_f64().expect("a place") - width).abs() < 0.01,
        "{end}"
    );
}

#[test]
fn lines_that_may_be_wrong_are_said() {
    let rule = "/Resources << /Properties << /Rule << /Type /OCMD >> >> >>";
    let content = "0 0 m 60 40 l S /OC /Rule BDC 0 0 m 40 60 l S EMC";
    let report = open(made(rule, content)).expect("opened").report;
    assert_eq!(report["items"][0]["code"], "unsure");
    let items = report["items"].as_array().expect("items");
    assert_eq!(items.iter().filter(|i| i["code"] == "unsure").count(), 1);
}

/// hayro stops where it cannot read how a path goes on, and says nothing. The text behind it is not in the picture either.
#[test]
fn a_page_that_is_damaged_is_said() {
    let rows = |content: &str| {
        let report = open(made("", content)).expect("opened").report;
        let items = report["items"].as_array().expect("items").clone();
        items.iter().filter(|i| i["code"] == "damaged").count()
    };
    assert_eq!(rows("0 0 m 60 40 l S 5 m 9 9 l S 0 0 m 40 60 l S"), 1);
    assert_eq!(rows("0 0 m 60 40 l S 5 5 m 9 9 l S 0 0 m 40 60 l S"), 0);
}

/// Each size says that it was read from a picture, and the report says it once. SolidCraft would build this part.
#[test]
fn a_picture_opens_with_its_sizes() {
    for (file_name, opened_name, kind) in [
        ("plate.png", "plate.png", "PNG"),
        ("plate.jpg", "plate.jpg", "JPEG"),
        ("plate.png", "plate.pdf", "PNG as .pdf"),
        ("plate.jpg", "plate.pdf", "JPEG as .pdf"),
    ] {
        let bytes = drawing(&format!("pictures/{file_name}"));
        let want = Want {
            unit: Some(pdf2sc_reader::sizes::Unit::Mm),
            ..Want::default()
        };
        let opened = pdf2sc_importer::open(bytes, opened_name, want, &mut Nobody).expect("opened");
        let rows = opened.report["items"].as_array().expect("rows");
        let with = |code: &str| rows.iter().filter(|r| r["code"] == code).count();
        assert_eq!(with("scanned"), 1, "{kind}: {rows:?}");
        let built = "No part: SolidCraft made another shape than the drawing shows.";
        assert!(rows.iter().any(|r| r["title"] == built), "{kind}: {rows:?}");
        let design: Value = serde_json::from_str(&opened.design).expect("JSON");
        let all = sizes(&design);
        assert_eq!(all.len(), 8, "{kind}");
        for p in all {
            let said = p["comment"].as_str().expect("a comment");
            let marked = said.starts_with("?? check this:") && said.contains("read from a picture");
            assert!(marked, "{kind}: {said}");
        }
        let canvas = &design["canvases"][0];
        assert!(
            canvas["data"]
                .as_str()
                .is_some_and(|d| d.starts_with("iVBORw0KGgo"))
        );
    }
}

/// What stands in the file counts, and its name only says which sentence helps.
#[test]
fn a_picture_that_cannot_be_read_says_so() {
    let why = |bytes: &[u8], name: &str| {
        let opened = pdf2sc_importer::open(bytes.to_vec(), name, Want::default(), &mut Nobody);
        opened.map(|_| ()).expect_err("refused")
    };
    assert_eq!(why(b"60 x 40 x 8", "part.PNG"), Refusal::BadPicture);
    assert_eq!(why(b"60 x 40 x 8", "part.pdf"), Refusal::NoPdf);
    let cut = &drawing("pictures/plate.png")[..9000];
    assert_eq!(why(cut, "part.png"), Refusal::BadPicture);
    assert_eq!(why(cut, "part.pdf"), Refusal::BadPicture);
    let words = Refusal::BadPicture.to_string();
    assert!(words.contains("Save it again as PNG"), "{words}");
}

#[test]
fn the_manifest_has_the_version_of_the_code() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    let runtime = &manifest["runtime"];
    assert_eq!(
        runtime["commands"],
        serde_json::json!([]),
        "it runs no command"
    );
    assert!(runtime["permissions"].is_null(), "and asks for no right");
}
