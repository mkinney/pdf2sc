//! What the page asks before it saves a SolidCraft file, and the file (#189).
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{one_view, pin, ring};
use common::{set, sheet, size};
use pdf2sc_page::make::{look, save};
use pdf2sc_plugin::build::floors::TOO_DEEP;
use pdf2sc_plugin::build::unseen::ONLY_END;
use serde_json::{Value, json};

fn asked(file: &Value) -> Vec<u8> {
    json!({"file": file}).to_string().into_bytes()
}

fn said(file: &Value) -> Value {
    look(&asked(file))
}

fn thick(file: &mut Value) {
    let n = size(file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
}

/// The plate with its hole in the middle, and all that the page asks answered.
fn answered() -> Value {
    let mut file = one_view(300.0);
    thick(&mut file);
    file["dimensions"][2]["words"] = json!("CENTERED");
    file
}

fn shop() -> Value {
    let text = include_str!("../../../format/examples/shop-sheet.pdf2sc.json");
    serde_json::from_str(text).unwrap()
}

fn is(said: &Value, state: &str, what: &str) {
    assert_eq!(said["state"], state, "{said}");
    let key = if state == "ask" { "what" } else { "rule" };
    assert_eq!(said[key], what, "{said}");
}

/// The files in a ZIP that is not compressed, by their local headers.
fn parts(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let two = |at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
    let mut at = 0;
    let mut out = Vec::new();
    while zip[at..].starts_with(b"PK\x03\x04") {
        let long = two(at + 18) + (two(at + 20) << 16);
        let name = at + 30..at + 30 + two(at + 26);
        let data = name.end + two(at + 28);
        let text = String::from_utf8(zip[name].to_vec()).unwrap();
        out.push((text, zip[data..data + long].to_vec()));
        at = data + long;
    }
    out
}

fn design(asked: &[u8], picture: &[u8]) -> Value {
    let parts = parts(&save(asked, picture));
    let named = parts.iter().find(|p| p.0 == "document.json");
    serde_json::from_slice(&named.unwrap().1).unwrap()
}

/// How many parameters have a comment that begins so.
fn marked(design: &Value, start: &str) -> usize {
    let all = design["params"].as_array().unwrap().iter();
    let comments = all.filter_map(|p| p["comment"].as_str());
    comments.filter(|c| c.starts_with(start)).count()
}

#[test]
fn a_plate_with_one_view_asks_for_its_thickness_and_then_for_the_middle() {
    let mut file = one_view(300.0);
    is(&said(&file), "ask", "thickness");
    // Without the answer nothing is saved.
    let out: Value = serde_json::from_slice(&save(&asked(&file), &[])).unwrap();
    is(&out, "ask", "thickness");
    thick(&mut file);
    let middle = said(&file);
    is(&middle, "ask", "middle");
    assert_eq!(middle["sizes"], json!([2]));
    assert_eq!(middle["choices"][0]["words"], "CENTERED");
    // Who says no has to say where it is.
    let no = json!({"file": file, "not_in_the_middle": true}).to_string();
    is(&look(no.as_bytes()), "ask", "place");
    let can = said(&answered());
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["measures"], "100 x 60 x 8 mm");
    assert_eq!(can["check"][0]["size"], 2);
}

#[test]
fn a_place_that_is_missing_is_asked_with_its_two_ends() {
    let mut file = one_view(200.0);
    thick(&mut file);
    let place = said(&file);
    is(&place, "ask", "place");
    assert_eq!(place["points"], json!([[100.0, 220.0], [200.0, 220.0]]));
    let text = place["text"].as_str().unwrap();
    assert!(
        text.contains("from the left edge of the front view"),
        "{text}"
    );
    // On a turned page they are where the file has them, and the end is that of the part as it lies now.
    file["drawing"]["turn"] = json!(90);
    let turned = said(&file);
    is(&turned, "ask", "place");
    assert_eq!(turned["points"][1], json!([200.0, 220.0]), "{turned}");
}

/// The page names both numbers, and the thickness that was typed is the size to look at first.
#[test]
fn a_thickness_that_the_depth_of_a_hole_contradicts_makes_no_part() {
    let mut file = answered();
    common::depth(&mut file, "30 DEEP", 2);
    let cannot = said(&file);
    is(&cannot, "cannot", TOO_DEEP);
    let about = cannot["about"].as_str().unwrap();
    let both = "Ø10: 30 DEEP, the part is 8 thick";
    assert!(about.starts_with(both), "{about}");
    assert_eq!(cannot["sizes"], json!([3, 2, 4]));
    let advice = cannot["advice"].as_str().unwrap();
    assert!(!advice.is_empty() && !advice.contains("web page"));
    no_part(&file);
    // Just as deep: it goes through, and that is a point to check.
    set(&mut file["dimensions"][4], json!({"text": "8 DEEP"}));
    let can = said(&file);
    assert_eq!(can["check"][0]["size"], 2, "{can}");
    let why = can["check"][0]["why"].as_str().unwrap();
    assert!(
        why.contains("with 8 DEEP it is as deep as the part"),
        "{why}"
    );
}

#[test]
fn a_size_that_does_not_fit_makes_no_part() {
    let mut file = answered();
    let wrong = json!({"value": 17, "text": "Ø17"});
    set(&mut file["dimensions"][2], wrong);
    let said = said(&file);
    assert_eq!(said["state"], "cannot", "{said}");
    no_part(&file);
    // Under the views lies the drawing, as large as they are: 4 points for a mm.
    let design = design(&asked(&file), &picture());
    let canvas = &design["canvases"][0];
    assert_eq!(canvas["visible"], true);
    let wide = file["drawing"]["page"]["width"].as_f64().unwrap() / 4.0;
    assert!((canvas["width"].as_f64().unwrap() / wide - 1.0).abs() < 1e-9);
}

/// What is saved instead of a part has its views and sizes, says that it is none, and has as much as the page promises (#201).
fn no_part(file: &Value) {
    let instead = said(file)["instead"].clone();
    let design = design(&asked(file), &[]);
    let name = design["name"].as_str().unwrap();
    assert!(name.starts_with("NOT A FINISHED PART"), "{name}");
    let features = design["features"].as_array().unwrap();
    assert!(features.iter().all(|f| f["type"] == "sketch"));
    assert_eq!(instead["views"], json!(features.len()));
    let all = design["params"].as_array().unwrap().iter();
    let (own, sizes): (Vec<_>, Vec<_>) = all.partition(|p| p["model"] == true);
    assert_eq!(instead["sizes"], json!(sizes.len()));
    assert!(own.len() * sizes.len() * features.len() > 0);
}

/// The person has chosen the unit, and the drawing says another one: the page hands that over, for the file does not have it.
#[test]
fn a_unit_against_the_drawing_makes_no_sketch_sure() {
    let mut file = answered();
    set(
        &mut file["dimensions"][2],
        json!({"value": 17, "text": "Ø17"}),
    );
    file["drawing"]["unit_from"] = json!("person");
    for (against, unsure, start) in [
        (false, 0, "View 1 (no part)"),
        (true, 1, "?? check this: size of view 1 (no part)"),
    ] {
        let asked = json!({"file": file, "against_unit": against}).to_string();
        let said = look(asked.as_bytes());
        assert_eq!(said["instead"]["unsure"], unsure, "{said}");
        let design = design(asked.as_bytes(), &[]);
        assert_eq!(design["features"][0]["name"], start);
    }
}

/// The first parameter of each file names the unit, with a part and without, and says so when nobody has said it (#201).
#[test]
fn the_file_names_its_unit() {
    let mut none = answered();
    let wrong = json!({"value": 17, "text": "Ø17"});
    set(&mut none["dimensions"][2], wrong);
    for (mut file, word) in [(shop(), "inches"), (answered(), "mm"), (none, "mm")] {
        for (from, against, start) in [
            ("drawing", false, "The drawing names this unit."),
            ("person", false, "A person chose this unit."),
            (
                "person",
                true,
                "?? check this: something on the drawing speaks",
            ),
            ("default", false, "?? check this: nobody has said the unit."),
        ] {
            file["drawing"]["unit_from"] = json!(from);
            let asked = json!({"file": file, "against_unit": against}).to_string();
            let design = design(asked.as_bytes(), &[]);
            let its = &design["text_params"][0];
            assert_eq!(its["text"], word);
            let note = its["comment"].as_str().unwrap();
            assert!(note.starts_with(start), "{note}");
            assert_eq!(design["favorites"], json!(["drawing_unit"]));
        }
    }
}

#[test]
fn the_shop_sheet_needs_no_answer() {
    let mut file = shop();
    let can = said(&file);
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["measures"], "5 x 1.75 x 3 in");
    assert_eq!(can["open"], json!([]));
    // The drawing does not say the drill of its thread: that is a point to check, also before anybody has looked (#206).
    let all = file["dimensions"].as_array().unwrap();
    let thread = all.iter().position(|d| d["about"] == "thread").unwrap();
    let drill = |said: &Value| {
        let mut all = said["check"].as_array().unwrap().iter();
        let its = all.find(|c| c["size"] == thread);
        its.is_some_and(|c| {
            c["why"]
                .to_string()
                .contains(".0890 in is the usual one for #4-40")
        })
    };
    assert!(drill(&can), "{can}");
    let mut unseen = file.clone();
    unseen["dimensions"][thread]["confirmed"] = json!(false);
    assert!(drill(&said(&unseen)));
    let its = design(&asked(&unseen), &[]);
    assert_eq!(marked(&its, "?? check this: The drawing does not say"), 1);
    assert_eq!(marked(&its, "not checked yet"), 0);
    // A size that nobody has looked at does not stop it, and says so.
    let of_part = |d: &Value| d["kind"] == "length" && d["reference"] != true;
    let all = file["dimensions"].as_array().unwrap();
    let n = all.iter().rposition(of_part).unwrap();
    file["dimensions"][n]["confirmed"] = json!(false);
    assert_eq!(said(&file)["open"], json!([n]));
    let design = design(&asked(&file), &[]);
    assert_eq!(marked(&design, "not checked yet"), 1);
}

#[test]
fn a_doubt_of_the_page_stands_at_the_size() {
    let why = "It can be read in two ways.";
    let asked = json!({"file": answered(), "doubts": {"0": [why]}});
    let asked = asked.to_string().into_bytes();
    let check = look(&asked)["check"].clone();
    assert_eq!(check[0], json!({"size": 0, "why": why}));
    let start = format!("?? check this: {why}");
    assert_eq!(marked(&design(&asked, &[]), &start), 1);
}

/// `2 X 2` can be two sizes, and the builder takes it for a chamfer where one is drawn that large (#104).
#[test]
fn a_chamfer_that_can_be_two_sizes_is_a_size_to_check() {
    for (note, n) in [
        ("2 X 2", 1),
        ("2 X 45°", 0),
        ("C2", 0),
        ("CHAMFER 2 X 2", 0),
    ] {
        let file = pin(Some(note)).file();
        let can = said(&file);
        assert_eq!(can["state"], "can", "{note}: {can}");
        let why = "It can be a chamfer, or two sizes.";
        assert_eq!(can["check"].to_string().matches(why).count(), n, "{can}");
        let start = format!("?? check this: {why}");
        assert_eq!(marked(&design(&asked(&file), &[]), &start), n, "{note}");
    }
}

/// Two pixels; only the header is read here.
fn picture() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x02\0\0\0\x01\x08\x02\0\0\0".to_vec();
    png.extend([0; 40]);
    png
}

#[test]
fn the_drawing_is_in_the_design_and_hidden() {
    let (file, png) = (asked(&shop()), picture());
    let design = design(&file, &png);
    assert_eq!(design["format"], "solidcraft/104");
    let canvas = &design["canvases"][0];
    assert_eq!(canvas["visible"], false);
    assert_eq!(canvas["name"], "Original drawing (does not change)");
    let all = parts(&save(&file, &png));
    let blob = all.iter().find(|p| canvas["image_blob"] == p.0.as_str());
    assert_eq!(blob.unwrap().1, png);
    // What is no picture is not written into a design.
    let out: Value = serde_json::from_slice(&save(&file, b"no picture")).unwrap();
    assert_eq!(out["state"], "cannot");
}

#[test]
fn what_is_no_question_of_the_page_ends_with_a_reason() {
    assert_eq!(look(b"no file")["state"], "cannot");
    assert_eq!(said(&sheet())["state"], "open");
}

#[test]
fn a_ring_whose_side_view_shows_no_bore_is_a_part_with_a_size_to_check() {
    let file = ring(None).file();
    let part = said(&file);
    assert_eq!(part["state"], "can", "{part}");
    assert_eq!(part["check"].as_array().unwrap().len(), 1, "{part}");
    let which = part["check"][0]["size"].as_u64().unwrap() as usize;
    assert_eq!(file["dimensions"][which]["value"], 40.0);
    let why = part["check"][0]["why"].as_str().unwrap();
    assert!(why.contains(ONLY_END), "{why}");
    let design = design(&asked(&file), &[]);
    assert_eq!(design["params"].as_array().unwrap().len(), 3);
    assert_eq!(marked(&design, "?? check this: "), 1);
}

/// What the page has read and put into no size can be the depth of the bore: it asks, and says why (#201).
#[test]
fn a_depth_that_stands_in_no_size_makes_the_bore_a_question() {
    let mut file = ring(None).file();
    let look_at = |file: &Value| {
        let texts = ["BREAK EDGES", "BORE DEPTH .50"];
        look(json!({"file": file, "texts": texts}).to_string().as_bytes())
    };
    // One that stands close to a size is in its words: here the outside of the ring.
    for (text, state) in [("TIEFE 5", "ask"), ("SEE NOTE 2", "can")] {
        let mut near = file.clone();
        near["dimensions"][1]["words"] = json!(text);
        assert_eq!(said(&near)["state"], state, "{text}");
    }
    let asks = look_at(&file);
    is(&asks, "ask", "through");
    let text = asks["text"].as_str().unwrap();
    let but = " But on the drawing stands \"BORE DEPTH .50\".";
    assert!(text.starts_with("Does the hole ") && text.ends_with(but));
    let which = asks["sizes"][0].as_u64().unwrap() as usize;
    file["dimensions"][which]["words"] = asks["choices"][0]["words"].clone();
    let part = look_at(&file);
    assert_eq!(part["state"], "can", "{part}");
    assert!(part["check"].as_array().unwrap().is_empty(), "{part}");
}

/// Without a center line the flat builder makes the part, and the page has nothing to ask about its hole either (#200).
#[test]
fn a_hole_of_a_flat_sheet_is_a_size_to_check_and_no_question() {
    let text = include_str!("../../../format/examples/flat-holes.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    let sizes = file["dimensions"].as_array().unwrap();
    let n = sizes.iter().position(|d| d["text"] == "Ø20").unwrap();
    file["dimensions"][n]["words"] = json!(null);
    is(&said(&file), "ask", "through"); // a picture
    file["drawing"]["kind"] = json!("pdf");
    file["drawing"]["page"]["unit"] = json!("pt");
    let can = said(&file);
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["check"].as_array().unwrap().len(), 1, "{can}");
    assert_eq!(can["check"][0]["size"], n);
    let design = design(&asked(&file), &[]);
    assert_eq!(marked(&design, "?? check this: "), 1);
}

/// Its outline goes by an angle. A thickness that is only for reference does not count, so the page asks for it (#200).
#[test]
fn a_flat_part_with_an_angle_is_asked_for_its_thickness() {
    let text = include_str!("../../../format/examples/flat-plate.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    assert_eq!(said(&file)["state"], "can");
    let sizes = file["dimensions"].as_array_mut().unwrap();
    let own = sizes.iter_mut().find(|d| d["name"] == "thickness");
    own.unwrap()["role"] = json!("reference");
    is(&said(&file), "ask", "thickness");
    thick(&mut file);
    let can = said(&file);
    assert_eq!(can["measures"], "80 x 58 x 8 mm", "{can}");
}

/// The page could not read a number in what stands at a hole: the reason quotes it as the drawing has it (#206).
#[test]
fn a_size_without_a_number_is_named_by_its_words() {
    let mut file = answered();
    let its = json!({"text": null, "value": null, "words": "Ø12 C'BORE X 15 DEEP"});
    set(&mut file["dimensions"][2], its);
    let cannot = said(&file);
    is(&cannot, "cannot", "a size without a number");
    assert_eq!(cannot["about"], "Ø12 C'BORE X 15 DEEP");
}
