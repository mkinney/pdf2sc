//! A drawing all the way to the design, with a stand-in for SolidCraft that says what the part has, or something else.
//! What SolidCraft itself makes of it is in ci/test_import.py. Original code.

use crate::compare::Host;
use crate::edges::Skin;
use crate::not_to_scale::part;
use crate::part::Built;
use crate::sizes::{Read, Source, read};
use crate::solid::Solid;
use crate::tried::{AT_FIRST, Answers, BUILD, Doubt, STOP};
use crate::{Opened, Then, Want, open};
use pdf2sc_plugin::{file, mark::NAME};
use pdf2sc_reader::Drawing;
use serde_json::{Value, json};

const SHEET: &str = "../../tests/drawings/15-shop-sheet.pdf";
/// Cubic inches and mm: `volume(0.089)` and the box of tests/drawings/shop.py: wide, deep and high, as the front view stands.
const VOLUME: f64 = 8.938_070;
const BOX: [f64; 3] = [127.0, 76.2, 44.45];

pub fn sheet() -> Vec<u8> {
    std::fs::read(format!("{}/{SHEET}", env!("CARGO_MANIFEST_DIR"))).expect("the drawing")
}

fn built() -> Built {
    built_from(sheet())
}

pub fn read_from(bytes: Vec<u8>) -> Read {
    let drawing = Drawing::open(bytes).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    read(&page, &sizes, &source, None, crate::tried::Doubt::Build).expect("read")
}

pub fn built_from(bytes: Vec<u8>) -> Built {
    part(read_from(bytes)).expect("a part")
}

/// What the form has when nothing is typed.
pub const MODEL: Want = Want {
    then: Then::Model,
    unit: None,
    answers: Answers {
        thickness: None,
        doubt: AT_FIRST,
    },
};
pub const REVIEW: Want = Want {
    then: Then::Review,
    ..MODEL
};

/// It answers as SolidCraft does, about this part. `change` makes another part of it.
#[derive(Default)]
pub struct StandIn {
    measured: Value,
    edges: Value,
    staged: usize,
}

impl StandIn {
    pub fn new(solid: &Solid) -> Self {
        let skin = Skin::new(solid);
        let ends = skin.ends().expect("a box");
        let pieces = skin.edges();
        let edges: Vec<Value> = pieces
            .iter()
            .map(|p| json!({"mid": p.path.at((p.from + p.to) / 2.0), "length": p.long()}))
            .collect();
        StandIn {
            measured: json!({"bodies": [{
                "volume_mm3": solid.volume(), "bbox": {"min": ends[0], "max": ends[1]},
            }]}),
            edges: json!({"edges": edges}),
            staged: 0,
        }
    }

    /// SolidCraft with the part standing: what lies along X goes up.
    pub fn upright(solid: &Solid) -> Self {
        let up = |v: &Value| json!([-v[2].as_f64().expect("z"), v[1], v[0]]);
        let mut out = Self::new(solid);
        let its = &mut out.measured["bodies"][0]["bbox"];
        let (low, high) = (up(&its["min"]), up(&its["max"]));
        *its = json!({"min": [high[0], low[1], low[2]], "max": [low[0], high[1], high[2]]});
        for edge in out.edges["edges"].as_array_mut().expect("edges") {
            edge["mid"] = up(&edge["mid"]);
        }
        out
    }

    /// From now on it makes a part with two bodies, which is never the one of the drawing.
    pub fn is_another(&mut self) {
        let one = self.measured["bodies"][0].clone();
        let bodies = self.measured["bodies"].as_array_mut();
        bodies.expect("bodies").push(one);
    }
}

impl Host for StandIn {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        self.staged += 1;
        Ok(())
    }

    fn run(&mut self, command: &str, _: &Value) -> Result<Value, String> {
        match command {
            "inspect.measure" => Ok(self.measured.clone()),
            "model.edges" => Ok(self.edges.clone()),
            other => Err(format!("an importer may not run {other}")),
        }
    }
}

fn opened(want: Want, host: &mut dyn Host) -> (Value, Value) {
    let Opened { design, report } = open(sheet(), "x.pdf", want, host).expect("opened");
    (serde_json::from_str(&design).expect("JSON"), report)
}

fn marked(design: &Value) -> usize {
    let params = design["params"].as_array().expect("parameters");
    let comments = params.iter().filter_map(|p| p["comment"].as_str());
    comments
        .filter(|c| c.starts_with("?? check this: "))
        .count()
}

#[test]
fn one_drop_gives_the_part_alone_and_the_sheet_hidden() {
    let built = built();
    let inches = built.solid.volume() / 25.4_f64.powi(3);
    assert!((inches / VOLUME - 1.0).abs() < 1e-3, "{inches}");
    let ends = Skin::new(&built.solid).ends().expect("a box");
    for k in 0..3 {
        assert!((ends[1][k] - ends[0][k] - BOX[k]).abs() < 1e-6, "{ends:?}");
    }

    let mut host = StandIn::new(&built.solid);
    let (design, report) = opened(MODEL, &mut host);
    assert_eq!(host.staged, 1, "SolidCraft was asked");
    let features = design["features"].as_array().expect("features");
    assert_eq!(features[1]["operation"], "new_body");
    // The original is one picture, hidden from the start, and says what it is (#188).
    assert_eq!(design["canvases"].as_array().map(Vec::len), Some(1));
    assert_eq!(design["canvases"][0]["name"], NAME);
    assert_eq!(design["canvases"][0]["visible"], false);
    assert!(features.iter().all(|f| f["name"] != NAME), "no lines of it");
    // It lies beside the part, not in it.
    let canvas = &design["canvases"][0];
    let number = |v: &Value| v.as_f64().expect("a number");
    let right = number(&canvas["center"][0]) + number(&canvas["width"]) / 2.0;
    assert!(right < ends[0][0], "{right}");

    // Ids once each, and each solid from the sketch before it.
    let ids: Vec<u64> = features.iter().filter_map(|f| f["id"].as_u64()).collect();
    let mut once = ids.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), features.len());
    assert!(design["next_id"].as_u64() > ids.iter().max().copied());
    for solid in features.iter().filter(|f| f["sketch"].is_u64()) {
        let its = features.iter().find(|f| f["id"] == solid["sketch"]);
        assert_eq!(its.expect("its sketch")["type"], "sketch");
    }

    // Each doubtful size is marked, and the report has a row with its question.
    let doubtful = marked(&design);
    assert!(doubtful > 0);
    let summary = report["summary"].as_str().expect("a line");
    // The design has parameters for its own use too: they are no sizes of the drawing.
    let sizes = built.params.all.len();
    let line = format!(
        "The part is built, but nobody has checked it yet. {doubtful} of its {sizes} sizes are doubtful: look for \"Check\" below. Next: check the points below against the drawing, which is hidden: press its eye under Canvases."
    );
    assert_eq!(summary, line);
    let rows = report["items"].as_array().expect("rows").iter();
    let rows = rows.filter(|i| i["code"] == "check");
    let mut asked: Vec<&str> = rows
        .filter_map(|i| i["message"].as_str()?.split(". ").next())
        .collect();
    asked.dedup();
    assert_eq!(asked.len(), doubtful, "{asked:?}");
    let drill = |p: &&Value| p["expr"] == ".0890 in";
    let drill = design["params"]
        .as_array()
        .expect("some")
        .iter()
        .find(drill);
    let comment = &drill.expect("the drill")["comment"];
    assert!(
        comment
            .as_str()
            .expect("words")
            .starts_with("?? check this: ")
    );
}

/// How many views are there as sketches. Nothing else is, but all lines of the sheet, hidden, and the name says that it is no part.
pub fn only_views(design: &Value) -> usize {
    let name = design["name"].as_str().expect("a name");
    assert!(name.starts_with("NOT A FINISHED PART"), "{name}");
    let features = design["features"].as_array().expect("features");
    assert!(features.iter().all(|f| f["type"] == "sketch"));
    let views = features.iter().filter(|f| f["name"] != NAME);
    let ids: Vec<&Value> = features.iter().map(|f| &f["id"]).collect();
    assert!(
        ids.iter()
            .all(|id| id.as_u64() < design["next_id"].as_u64())
    );
    views.count()
}

/// How many sizes of the drawing are in Parameters. The dimensions of the sketches have parameters of their own beside them.
pub fn sizes_there(design: &Value) -> usize {
    let all = design["params"].as_array().map_or(&[][..], Vec::as_slice);
    all.iter().filter(|p| p["model"] != true).count()
}

/// What SolidCraft makes of the design is another part: only its views and sizes are there, and one line says why.
#[test]
fn another_part_is_not_kept() {
    let solid = built().solid;
    type Change = fn(&mut StandIn);
    let changes: [(&str, Change); 5] = [
        ("volume", |h| {
            let v = &mut h.measured["bodies"][0]["volume_mm3"];
            *v = json!(v.as_f64().expect("a number") * 1.05);
        }),
        ("box", |h| {
            h.measured["bodies"][0]["bbox"]["max"][0] = json!(200.0)
        }),
        ("not one body", |h| {
            let one = h.measured["bodies"][0].clone();
            h.measured["bodies"].as_array_mut().expect("some").push(one);
        }),
        ("an edge at another place", |h| {
            h.edges["edges"][3]["mid"] = json!([1.0, 2.0, 3.0])
        }),
        ("longer or shorter", |h| {
            h.edges["edges"].as_array_mut().expect("some").truncate(9)
        }),
    ];
    for (what, change) in changes {
        let mut host = StandIn::new(&solid);
        change(&mut host);
        let (design, report) = opened(MODEL, &mut host);
        assert_eq!(only_views(&design), 3);
        assert!(design["params"].as_array().is_some_and(|p| p.len() > 15));
        assert_eq!(design["canvases"][0]["visible"], true, "the sheet is shown");
        assert_eq!(design["features"][0]["name"], NAME);
        assert_eq!(design["visibility"]["hidden_sketches"], json!([1]));
        let summary = report["summary"].as_str().expect("a line");
        assert!(summary.starts_with("There is no part yet, only sketches of 3 views and "));
        assert_eq!(
            report["items"][0]["title"],
            "No part: SolidCraft made another shape than the drawing shows."
        );
        let items = report["items"].to_string();
        assert!(items.contains(what), "{what}: {items}");
    }
}

#[test]
fn review_first_shows_the_sizes_and_no_part() {
    let mut host = StandIn::new(&built().solid);
    let (design, report) = opened(REVIEW, &mut host);
    assert_eq!(host.staged, 0, "nothing was built");
    assert_eq!(design["features"].as_array().map(Vec::len), Some(1));
    let sizes = design["params"].as_array().map_or(0, Vec::len);
    assert!(sizes > 15, "{sizes}");
    let summary = report["summary"].as_str().expect("a line");
    let doubtful = marked(&design);
    assert!(doubtful > 1);
    let line = format!(
        "The sheet is open, with {sizes} sizes in Parameters and no part. {doubtful} of its {sizes} sizes are doubtful: look for \"Check\" below. Next: check "
    );
    assert!(summary.starts_with(&line), "{summary}");
}

/// SolidCraft takes no plugin with a longer one (docs/plugins.md, v0.75.0).
#[test]
fn the_descriptions_are_short_enough() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    let entries = manifest["runtime"]["entries"].as_array().expect("entries");
    for one in entries.iter().chain([&manifest]) {
        let text = one["description"].as_str().expect("a description");
        assert!(text.chars().count() <= 240, "{text}");
    }
}

/// The options come as SolidCraft writes them, by the schema of the manifest.
#[test]
fn the_choice_is_that_of_the_manifest() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    let fields = &manifest["runtime"]["entries"][0]["input_schema"]["properties"];
    let then = &fields["then"];
    let read = |v: &Value| Want::new(&json!({"then": v}).to_string());
    assert_eq!(read(&then["default"]), MODEL);
    let all = then["enum"].as_array().expect("choices");
    let all: Vec<Want> = all.iter().map(read).collect();
    assert_eq!(all, [MODEL, REVIEW]);
    assert_eq!(Want::new(""), MODEL);
    // One choice for all that is missing or does not fit, in both forms, and what is chosen at first is the constant (#188).
    let entries = manifest["runtime"]["entries"].as_array().expect("entries");
    for entry in entries {
        let fields = &entry["input_schema"]["properties"];
        assert!(fields["how_thick"].is_object());
        let its = &fields["if_missing"];
        assert_eq!(its["enum"], json!([BUILD, STOP]));
        let read = |v: &Value| {
            Want::new(&json!({"if_missing": v}).to_string())
                .answers
                .doubt
        };
        assert_eq!(read(&its["default"]), AT_FIRST);
        assert_eq!(
            [read(&json!(BUILD)), read(&json!(STOP))],
            [Doubt::Build, Doubt::Stop]
        );
    }
    assert_eq!(Answers::default().doubt, AT_FIRST);
    let typed = Want::new(&json!({"how_thick": 9.525, "if_missing": STOP}).to_string()).answers;
    assert_eq!((typed.thickness, typed.doubt), (Some(9.525), Doubt::Stop));
    // One below zero is kept, so that it is said. SolidCraft may write a field that is left empty as 0.
    let below = Want::new(r#"{"how_thick": -3}"#).answers;
    assert_eq!(below.thickness, Some(-3.0));
    for bad in ["0", "\"8\"", "null"] {
        let typed = Want::new(&format!(r#"{{"how_thick": {bad}}}"#)).answers;
        assert_eq!(typed.thickness, None, "{bad}");
    }
}

/// A file of dimensions that a person has saved, with the volume in mm³ by school arithmetic.
#[test]
fn a_plate_has_its_volume() {
    let text = include_str!("../../../format/examples/plate-with-lines.pdf2sc.json");
    let read = Read {
        file: file::read(text.as_bytes()).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let built = part(read).map_err(|w| w.rule).expect("a part");
    let round = |d: f64, long: f64| std::f64::consts::FRAC_PI_4 * d * d * long;
    let right = 64.0 * 48.0 * 14.0 - round(5.5, 14.0) - round(22.0, 9.0);
    let volume = built.solid.volume();
    assert!((volume / right - 1.0).abs() < 1e-3, "{volume}, not {right}");
    let ends = Skin::new(&built.solid).ends().expect("a box");
    assert_eq!(ends, [[0.0; 3], [64.0, 14.0, 48.0]]);
}
