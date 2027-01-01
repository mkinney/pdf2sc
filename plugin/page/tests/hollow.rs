//! The page says at the size of a hole across a hollow part that it can be one wall or both, before the person saves (#378), and so
//! does the saved design. All drawings are made up.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::tube::{Body, THRU, hollow};
use pdf2sc_page::make::look;
use pdf2sc_plugin::build::far_wall::{ONE_OR_BOTH, ONE_WALL};
use serde_json::{Value, json};

/// What the page says at the size with this number.
fn at_size(file: &Value, size: usize) -> String {
    let asked = json!({"file": file, "unread": [], "texts": []});
    let can = look(asked.to_string().as_bytes());
    assert_eq!(can["state"], "can", "{can}");
    let all = can["check"].as_array().unwrap();
    let its = all.iter().filter(|c| c["size"] == json!(size));
    its.map(Value::to_string).collect()
}

#[test]
fn the_page_marks_the_size_of_the_hole() {
    for (body, size) in [(Body::Tube, 3), (Body::Square, 8)] {
        let hole = [(50.0, 2, THRU)];
        let unseen = at_size(&hollow(body, &hole, false, false).file(), size);
        assert!(unseen.contains(ONE_OR_BOTH), "{unseen}");
        let seen = at_size(&hollow(body, &hole, true, false).file(), size);
        assert!(!seen.contains(ONE_OR_BOTH), "{seen}");
    }
    let one = hollow(Body::Tube, &[(50.0, 1, THRU)], true, false);
    let one = at_size(&one.file(), 3);
    assert!(one.contains(ONE_WALL), "{one}");
}
