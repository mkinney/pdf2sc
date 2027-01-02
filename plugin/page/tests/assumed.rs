//! What the page takes when a size is missing (#201): the same as the importer, and the person reads it before saving.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::key::key;
use common::middle::PAPERS;
use common::sheet::{Drawing, across, box_of, clamp, down, round, tapped_plate};
use pdf2sc_page::make::{look, save};
use pdf2sc_plugin::build::bites::AS_THE_EDGE;
use pdf2sc_plugin::build::thread_depth::{CAN_BE_DEEPER, UNCLEAR};
use pdf2sc_plugin::build::unseen::ONLY_END;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm with a hole that has no place, 3 points for a mm.
fn plate_drawing(at: [f64; 2]) -> Drawing {
    let ([x, y], r) = (at, 9.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([x, y, r, 0.0, TAU]);
    d.dashed
        .extend([y - r, y + r].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, at, r, [0.3, 2.4, 4.5]),
    ]);
    d
}

fn plate(at: [f64; 2]) -> Value {
    plate_drawing(at).file()
}

/// A round that is drawn a little flatter than round (#598): the page says it before it saves, and the design has it.
#[test]
fn a_round_that_no_size_proves_is_named_in_the_design() {
    let mut file = plate(BESIDE);
    let text = "1 round is drawn 3 % flatter than round, and no size proves that it is a circle.";
    file["drawing"]["assumed"] = json!([{"about": "rounds", "text": text}]);
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert!(can["assumed"].to_string().contains("3 % flatter"), "{can}");
    let saved = save(
        json!({"file": file, "unread": [], "texts": []})
            .to_string()
            .as_bytes(),
        &[],
    );
    let saved = String::from_utf8_lossy(&saved);
    assert!(saved.contains("\"flat_rounds\""));
    assert!(saved.contains(&format!("?? check this: {text}")));
}

const BESIDE: [f64; 2] = [190.0, 190.0];
const MIDDLE: [f64; 2] = [220.0, 210.0];

/// As the page asks: it has read the sheet, and `more` is what else it says.
fn said(file: &Value, more: Value) -> Value {
    let mut asked = json!({"file": file, "unread": [], "texts": []});
    common::set(&mut asked, more);
    look(asked.to_string().as_bytes())
}

fn asks_for_a_place(said: &Value) {
    let is = [&said["state"], &said["what"]];
    assert_eq!(is, [&json!("ask"), &json!("place")], "{said}");
}

#[test]
fn a_measured_place_is_said_and_no_size_of_the_page_is_named_for_it() {
    let can = said(&plate(BESIDE), json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["measures"], "80 x 40 x 10 mm");
    let assumed = can["assumed"].to_string();
    assert!(assumed.contains("and 30 mm was taken"), "{assumed}");
    // The page has four sizes, and opens the one with the number that stands here.
    let given = |c: &Value| c["size"].as_u64().is_some_and(|i| i < 4);
    assert!(can["check"].as_array().unwrap().iter().all(given), "{can}");
}

/// The cross of a hole that is not drawn (#384), between the edges and a hole whose two places were measured: no size of the page leads
/// there, and the page says it all the same.
#[test]
fn a_hole_that_can_be_missing_is_said_beside_measured_sizes_too() {
    let of = |chain: &[[f64; 4]]| {
        let mut d = plate_drawing(BESIDE);
        d.chain.extend(chain);
        let can = said(&d.file(), json!({}));
        assert_eq!(can["state"], "can", "{can}");
        can
    };
    let crosses = |can: &Value| {
        can["not"]
            .to_string()
            .contains("two middle lines cross in ")
    };
    assert!(!crosses(&of(&[])));
    let can = of(&[[120.0, 165.0, 140.0, 165.0], [130.0, 155.0, 130.0, 175.0]]);
    assert!(!can["check"].to_string().contains("middle lines"), "{can}");
    assert!(crosses(&can), "{can}");
}

/// The same cross beside sizes that lead to the hole: the mark stands at these, and the page does not say it twice.
#[test]
fn a_hole_that_can_be_missing_is_said_once() {
    let mut d = plate_drawing(BESIDE);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 130.0),
        down(40.0 / 3.0, 150.0, 190.0, 370.0),
    ]);
    d.chain
        .extend([[120.0, 165.0, 140.0, 165.0], [130.0, 155.0, 130.0, 175.0]]);
    let can = said(&d.file(), json!({}));
    assert_eq!(can["state"], "can", "{can}");
    let words = "two middle lines cross in ";
    assert!(can["check"].to_string().contains(words), "{can}");
    assert!(!can["not"].to_string().contains(words), "{can}");
}

#[test]
fn what_speaks_against_it_reaches_the_rule() {
    let file = plate(BESIDE);
    let line = json!([[100.0, 130.0], [190.0, 130.0]]);
    for more in [
        json!({"texts": ["DO NOT SCALE"]}),
        json!({"texts": ["SCALE", "NONE"], "boxes": [
            [[500.0, 400.0], [530.0, 400.0], [530.0, 392.0], [500.0, 392.0]],
            [[540.0, 400.0], [565.0, 400.0], [565.0, 392.0], [540.0, 392.0]],
        ]}),
        json!({"unread": [line]}),
        json!({"unread": null}),
    ] {
        asks_for_a_place(&said(&file, more));
    }
}

#[test]
fn a_count_of_one_reaches_the_rule() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    for x in [160.0, 280.0] {
        d.arcs.push([x, 210.0, 9.0, 0.0, TAU]);
    }
    d.dashed
        .extend([201.0, 219.0].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [160.0, 210.0], 9.0, [0.3, 2.4, 4.5]),
        across(20.0, 100.0, 160.0, 130.0),
        across(60.0, 100.0, 280.0, 120.0),
        down(20.0, 150.0, 210.0, 370.0),
    ]);
    let file = d.file();
    assert_eq!(said(&file, json!({}))["state"], "can");
    let once = said(&file, json!({"counted": [3]}));
    assert_ne!(once["state"], "can", "{once}");
}

#[test]
fn a_hole_in_the_middle_is_marked_and_a_no_is_kept() {
    let file = plate(MIDDLE);
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["check"][0]["size"], 3);
    let why = can["check"][0]["why"].as_str().unwrap();
    assert!(why.contains("drawn in the middle of its view"), "{why}");
    asks_for_a_place(&said(&file, json!({"not_in_the_middle": true})));
}

#[test]
fn a_thread_with_one_depth_is_marked_at_its_note() {
    // The page has six sizes. The depth in the note is none of them, so no number of it may reach the page.
    let mut file = tapped_plate(6.0, "M3 x 6 DEEP").file();
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    let checks = can["check"].as_array().unwrap();
    let sizes: Vec<_> = checks.iter().map(|c| c["size"].as_u64()).collect();
    assert_eq!(sizes, [Some(5)], "{can}");
    let why = checks[0]["why"].as_str().unwrap();
    assert!(why.contains(CAN_BE_DEEPER), "{why}");
    file["dimensions"][5]["confirmed"] = json!(false);
    assert_eq!(said(&file, json!({}))["open"], json!([5]));
    // The walls go on to the other face.
    let cannot = said(&tapped_plate(10.0, "M3 x 6 DEEP").file(), json!({}));
    assert_eq!(cannot["rule"], UNCLEAR, "{cannot}");
    assert_eq!(cannot["sizes"], json!([5]), "{cannot}");
    // Deeper than the plate: the numbers named are again those of the page.
    let cannot = said(&tapped_plate(10.0, "M3 x 14 DEEP").file(), json!({}));
    let on_page = |i: &Value| i.as_u64().is_some_and(|i| i < 6);
    let sizes = cannot["sizes"].as_array().unwrap();
    assert!(!sizes.is_empty() && sizes.iter().all(on_page), "{cannot}");
}

/// The page marks it as the importer does (#201): in its own list, and at the size in the saved design.
#[test]
fn a_round_that_was_cut_as_deep_as_its_edge_is_marked_in_the_design() {
    let file = clamp(12.0, true).file();
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    let last = file["dimensions"].as_array().unwrap().len() - 1;
    let check = can["check"].as_array().unwrap();
    assert_eq!(check.len(), 1, "{can}");
    assert_eq!(check[0]["size"], last);
    assert!(check[0]["why"].as_str().unwrap().contains(AS_THE_EDGE));
    let saved = save(json!({"file": file}).to_string().as_bytes(), &[]);
    let saved = String::from_utf8_lossy(&saved);
    let marked: Vec<&str> = saved.split("?? check this: ").skip(1).collect();
    assert_eq!(marked.len(), 1, "{marked:?}");
    assert!(marked[0].starts_with("Taken so: the round "));
}

/// Nothing on the sheet says that the window goes through (#201): the page marks one of its sizes, as the importer does.
#[test]
fn a_window_that_only_its_own_view_shows_is_marked_in_the_design() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(220.0, 192.0, 280.0, 228.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.solid.extend(box_of(100.0, 60.0, 340.0, 90.0));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        across(40.0, 100.0, 220.0, 120.0),
        across(20.0, 220.0, 280.0, 120.0),
        down(14.0, 150.0, 192.0, 80.0),
        down(12.0, 192.0, 228.0, 80.0),
    ]);
    let file = d.file();
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    let check = can["check"].as_array().unwrap();
    assert_eq!(check.len(), 1, "{can}");
    assert_eq!(check[0]["size"], 6, "{can}");
    assert!(check[0]["why"].as_str().unwrap().contains(ONLY_END));
    let saved = save(json!({"file": file}).to_string().as_bytes(), &[]);
    let saved = String::from_utf8_lossy(&saved);
    let marked: Vec<&str> = saved.split("?? check this: ").skip(1).collect();
    assert_eq!(marked.len(), 1, "{marked:?}");
    let says = "Taken so: in the front view, the window at 12 goes through: ";
    assert!(marked[0].starts_with(says), "{marked:?}");
}

/// One size for two arcs that the file draws with two radii (#188): the page marks it as the importer does.
#[test]
fn a_size_for_two_radii_is_marked_in_the_design() {
    for (off, marks) in [([0.0, 0.0], 0), ([0.01, 0.05], 1)] {
        let file = key(off, 0.0).file();
        let can = said(&file, json!({}));
        assert_eq!(can["state"], "can", "{can}");
        assert_eq!(can["check"].as_array().unwrap().len(), marks, "{can}");
        let saved = save(json!({"file": file}).to_string().as_bytes(), &[]);
        let saved = String::from_utf8_lossy(&saved);
        assert_eq!(saved.matches("?? check this: ").count(), marks);
    }
}

/// Two holes with a size from the middle line each (#383): a number that is not as long as its line has its mark at that size, on the page
/// and in the saved design, and a right one has none.
#[test]
fn a_number_off_its_line_is_marked_at_its_size() {
    for (more, marks) in [(0.0, vec![]), (0.3, vec![4, 5]), (-0.3, vec![4, 5])] {
        let mut d = PAPERS[0].beside_line(&[25.0, -20.0], more);
        // From the right: 8 mm thick.
        d.solid.extend(box_of(200.0, 100.0, 204.8, 136.0));
        for y in [106.0, 112.0] {
            d.dashed.push([200.0, y, 204.8, y]);
        }
        d.sizes.push(across(8.0, 200.0, 204.8, 176.0));
        let file = d.file();
        let can = said(&file, json!({}));
        assert_eq!(can["state"], "can", "{can}");
        let words = "does not fit its line, which is ";
        let check = can["check"].as_array().unwrap().iter();
        let check = check.filter(|c| c["why"].as_str().unwrap().contains(words));
        let sizes: Vec<_> = check.map(|c| c["size"].as_u64().unwrap()).collect();
        assert_eq!(sizes, marks, "{more}: {can}");
        let asked = json!({"file": file, "unread": [], "texts": []});
        let saved = save(asked.to_string().as_bytes(), &[]);
        let saved = String::from_utf8_lossy(&saved);
        let marked = saved.split("?? check this: ").skip(1);
        let its = marked.filter(|t| t.split('"').next().unwrap().contains(words));
        assert_eq!(its.count(), marks.len(), "{more}");
    }
}
