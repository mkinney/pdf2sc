//! What the page asks when the sizes alone make no part (#201), and what each answer makes. All drawings are made up.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::post::{ABOVE, AT, standing, with_signs, without_signs};
use common::sheet::{Drawing, angle, plate_among_views, round_corner, step_in_lines};
use common::{set, size};
use pdf2sc_page::make::look;
use serde_json::{Value, json};

/// What the page says to this file, with these answers of the person.
fn said(file: &Value, answers: &Value) -> Value {
    let mut asked = json!({"file": file, "unread": []});
    set(&mut asked, answers.clone());
    look(asked.to_string().as_bytes())
}

fn is(said: &Value, state: &str, what: &str) {
    let key = if state == "ask" { "what" } else { "state" };
    assert_eq!(said["state"], state, "{said}");
    assert_eq!(said[key], what, "{said}");
}

fn typed(file: &mut Value, thick: f64) {
    let n = size(file, "length", thick, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
}

/// Without the places of the hole and of the window, and without how large the hole is.
fn without_places() -> Drawing {
    let mut d = plate_among_views();
    d.sizes.drain(2..9);
    d
}

#[test]
fn one_flat_plate_among_other_views_is_asked_with_its_thickness() {
    let mut file = plate_among_views().file();
    let asks = said(&file, &json!({}));
    is(&asks, "ask", "plate");
    let text = asks["text"].as_str().unwrap();
    let words = "Is this one flat plate, cut right through? How thick is it?";
    assert!(text.starts_with(words) && text.ends_with("without what the other views show."));
    // The edge has the size, and the outline is lit up: four lines.
    assert_eq!(asks["value"], 10.0);
    assert_eq!(asks["points"].as_array().map(Vec::len), Some(8));
    assert_eq!(asks["points"][0], json!([100.0, 150.0]));
    typed(&mut file, 10.0);
    let yes = said(&file, &json!({"plate": asks["plate"]}));
    is(&yes, "can", "can");
    assert_eq!(yes["measures"], "80 x 40 x 10 mm");
    let not = yes["not"].to_string();
    assert!(not.contains("what the other views show"), "{not}");
    // A no is an answer too, and it is not asked again.
    let no = said(&file, &json!({"not_a_plate": true}));
    assert_ne!(no["what"], "plate", "{no}");
    assert_ne!(no["state"], "can");
}

#[test]
fn all_missing_sizes_are_one_list_and_a_no_asks_for_the_first() {
    let mut file = without_places().file();
    typed(&mut file, 10.0);
    let plate = said(&file, &json!({}));
    is(&plate, "ask", "plate");
    let yes = json!({"plate": plate["plate"]});
    let asks = said(&file, &yes);
    is(&asks, "ask", "lengths");
    let items = asks["items"].as_array().unwrap();
    assert_eq!(items.len(), 7, "{asks}");
    assert_eq!(asks["points"].as_array().map(Vec::len), Some(14));
    // What goes into the mark of each: the measured number and the one that was taken.
    for item in items {
        let whole = item["whole"].as_str().unwrap();
        let taken = format!("and {} mm was taken.", item["text"].as_str().unwrap());
        let is = whole.contains("The lines measure ") && whole.ends_with(&taken);
        assert!(is, "{item}");
        assert_eq!(item["by"], "measured from the lines");
    }
    let one = said(&file, &json!({"plate": plate["plate"], "one_by_one": true}));
    // How large the hole is, the person marks on the drawing.
    is(&one, "cannot", "cannot");
    assert_eq!(one["rule"], "a circle without a size");
    // As the page puts them into its work.
    for item in items {
        let kind = item["kind"].as_str().unwrap();
        let n = size(&mut file, kind, 1.0, &[], None);
        for key in ["text", "value", "points"] {
            file["dimensions"][n][key] = item[key].clone();
        }
        let by = json!({"read_by": {"who": "reader", "name": "measured from the lines"}});
        set(&mut file["dimensions"][n], by);
    }
    is(&said(&file, &yes), "can", "can");
}

/// The page keeps the yes to one odd line while the sizes change. It is none to a size whose number was not read (#469).
#[test]
fn a_yes_to_one_line_measures_nothing_at_a_line_without_its_number() {
    let mut file = without_places().file();
    typed(&mut file, 10.0);
    let plate = said(&file, &json!({}))["plate"].clone();
    // From the left edge to the hole.
    let unread = json!([[[100.0, 130.0], [160.0, 130.0]]]);
    for despite in [Value::Null, json!([[532.0, 150.0], [532.0, 270.0]])] {
        let answers = json!({"plate": plate, "unread": unread, "despite": despite});
        let asks = said(&file, &answers);
        assert_eq!(asks["state"], "cannot", "{despite}: {asks}");
    }
}

#[test]
fn a_line_that_does_not_fit_is_named_and_lit_up() {
    let file = angle(false, &[6.0], &[]).file();
    let asks = said(&file, &json!({}));
    is(&asks, "ask", "line");
    let text = asks["text"].as_str().unwrap();
    let named = "View 2 (from above) has a line that no other view shows. It is 30 mm long, and 6 mm from the left end of the view.";
    assert!(text.contains(named), "{text}");
    let ends = json!([[218.0, 100.0], [218.0, 190.0]]);
    assert_eq!(asks["points"], ends);
    let yes = said(&file, &json!({"despite": ends}));
    is(&yes, "can", "can");
    assert_eq!(yes["check"].as_array().map(Vec::len), Some(1), "{yes}");
    // Another line than the one that was asked about is another question.
    let other = json!({"despite": [[300.0, 100.0], [300.0, 190.0]]});
    is(&said(&file, &other), "ask", "line");
    let no = json!({"not_despite": true});
    is(&said(&file, &no), "cannot", "cannot");
}

/// A length without a sign, or circles out of line: no part is there before the yes (#188).
#[test]
fn what_is_taken_for_a_round_part_is_asked() {
    let beside = [400.0, 90.0];
    is(
        &said(&with_signs(standing(AT, ABOVE), AT).file(), &json!({})),
        "can",
        "can",
    );
    let (signs, end) = ("have no sign for a diameter", "do not stand in line");
    for (d, sizes, has) in [
        (without_signs(standing(AT, ABOVE), AT), 2, [true, false]),
        (with_signs(standing(AT, beside), AT), 0, [false, true]),
        (without_signs(standing(AT, beside), AT), 2, [true, true]),
    ] {
        let file = d.file();
        let asks = said(&file, &json!({}));
        is(&asks, "ask", "round");
        let text = asks["text"].as_str().unwrap();
        assert!(text.starts_with("Is this one round part?"), "{text}");
        assert_eq!([signs, end].map(|w| text.contains(w)), has, "{text}");
        // The lengths are lit up: two ends for each.
        assert_eq!(asks["points"].as_array().map(Vec::len), Some(2 * sizes));
        let answer = &asks["choices"][0]["round"];
        let yes = said(&file, &json!({"round": answer}));
        is(&yes, "can", "can");
        assert_eq!(yes["check"].as_array().map(Vec::len), Some(sizes), "{yes}");
        // A yes to something else is none to this, and after a no there is no such part.
        let other = json!({"round": {"signs": ["d1"], "end": true}});
        is(&said(&file, &other), "ask", "round");
        let no = said(&file, &json!({"not_round": true}));
        assert!(no["state"] != "can" && no["what"] != "round", "{no}");
    }
}

/// The reader took the lengths as diameters itself (#301): the same question, before anything can be saved. The way from the PDF to it
/// is tested in web/tests/no-sign.mjs.
#[test]
fn what_the_reader_took_as_a_diameter_is_asked_too() {
    let mut file = with_signs(standing(AT, ABOVE), AT).file();
    for d in file["dimensions"].as_array_mut().unwrap() {
        d["confirmed"] = json!(false);
    }
    let last = file["dimensions"].as_array().map_or(0, Vec::len) - 1;
    for i in [last - 1, last] {
        let text = file["dimensions"][i]["text"].as_str().unwrap();
        let text = format!("\u{d8}{text}");
        file["dimensions"][i]["text"] = json!(text);
    }
    let ends = [
        [[150.0, 140.0], [210.0, 140.0]],
        [[162.0, 270.0], [198.0, 270.0]],
    ];
    let no_sign = json!({(last - 1).to_string(): ends[0], last.to_string(): ends[1]});
    is(&said(&file, &json!({})), "can", "can");
    let asks = said(&file, &json!({"no_sign": no_sign}));
    is(&asks, "ask", "round");
    let text = asks["text"].as_str().unwrap();
    let says = "Is this one round part? The sizes 20, 12 have no sign for a diameter, and are taken as such.";
    assert_eq!(text, says);
    assert_eq!(asks["points"], json!(ends.concat()));
    let answer = asks["choices"][0]["round"].clone();
    let yes = json!({"no_sign": no_sign, "round": answer});
    is(&said(&file, &yes), "can", "can");
    // Who confirms one of them is not asked again after the yes, and one is still open before it.
    file["dimensions"][last]["confirmed"] = json!(true);
    is(&said(&file, &yes), "can", "can");
    is(&said(&file, &json!({"no_sign": no_sign})), "ask", "round");
    // Who has confirmed each of them has said it.
    file["dimensions"][last - 1]["confirmed"] = json!(true);
    is(&said(&file, &json!({"no_sign": no_sign})), "can", "can");
}

/// The same two sheets as in the importer's tests: both go by plugin/src/first.rs.
#[test]
fn a_plate_that_would_lose_something_is_not_asked_about_first() {
    let mut file = step_in_lines().file();
    file["drawing"]["projection"] = Value::Null;
    is(&said(&file, &json!({})), "ask", "projection");
    let asks = said(&round_corner().file(), &json!({}));
    is(&asks, "ask", "lengths");
    assert_eq!(asks["items"][0]["text"], "8");
}
