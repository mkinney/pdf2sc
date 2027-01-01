//! The page names the size that is probably the wrong one, and lights it first (#301). The design that it saves has a mark at both
//! sizes of a rounded chain that are not as the sheet says it alone (#431).
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::stepped::rounded;
use pdf2sc_page::make::{look, save};
use serde_json::{Value, json};

#[test]
fn the_size_that_is_probably_wrong_is_named_and_lit_first() {
    let text = include_str!("../../../format/examples/plate-with-lines.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    // 14 mm thick, and its point is lost.
    let thick = &mut file["dimensions"][0];
    (thick["text"], thick["value"]) = (json!("140"), json!(140.0));
    let said = look(json!({"file": file}).to_string().as_bytes());
    assert_eq!(said["state"], "cannot", "{said}");
    let about = said["about"].as_str().unwrap();
    assert!(about.contains("140 does not fit: "), "{about}");
    let end = " its line says 14 mm (the decimal point may be missing).";
    assert!(about.ends_with(end), "{about}");
    assert_eq!(said["sizes"][0], 0, "{said}");
}

/// The parameters of the saved design that are marked: the number, and the comment. The ZIP is not compressed.
fn marked(asked: &[u8]) -> Vec<(String, String)> {
    let zip = save(asked, &[]);
    let text = String::from_utf8_lossy(&zip);
    let from = text.find("document.json").expect("a design") + "document.json".len();
    let mut all = serde_json::Deserializer::from_str(&text[from..]).into_iter::<Value>();
    let design = all.next().expect("a design").expect("JSON");
    let params = design["params"].as_array().unwrap().iter();
    let text = |p: &Value, key: &str| p[key].as_str().unwrap_or_default().to_string();
    let all = params.map(|p| (text(p, "expr"), text(p, "comment")));
    all.filter(|p| p.1.starts_with("?? check this: ")).collect()
}

#[test]
fn a_saved_design_marks_the_total_and_the_member_that_follows() {
    for (unit, sign) in [("mm", "mm"), ("inch", "in")] {
        for uneven in [false, true] {
            let asked = json!({"file": rounded(unit, uneven)}).to_string();
            let said = look(asked.as_bytes());
            let check = said["check"].as_array().unwrap_or_else(|| panic!("{said}"));
            let sizes: Vec<&Value> = check.iter().map(|c| &c["size"]).collect();
            assert_eq!(sizes, [2, 3], "{unit} {uneven}: {said}");
            let all = marked(asked.as_bytes());
            let [member, total] = &all[..] else {
                panic!("{unit} {uneven}: {all:?}")
            };
            assert_eq!(member.0, format!("1.5 {sign}"));
            assert_eq!(total.0, format!("4.8 {sign}"));
            let says = format!("the sheet says 1.5 {sign}, and it is 1.8 {sign} on the part");
            assert!(member.1.contains(&says), "{}", member.1);
        }
    }
}
