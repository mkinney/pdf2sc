//! A circle with a number in it (#366) on the way over the web page: the page's answer about a PDF, the file that is saved from it, and the
//! part that the file makes. A circle inside of a view stays in the lines, so the builder asks for its size. Original code; the file is
//! made as `web/page/proposals.js` makes it, with each size confirmed.

use crate::both_tests::common::{
    drawn::{length, round, strokes},
    text, with,
};
use crate::circles_tests::{broken_off, numbered, plate_sheet};
use crate::color_tests::built;
use crate::saved;
use crate::tests::StandIn;
use pdf2sc_reader_page::answer::answer;
use serde_json::{Value, json};

/// The file that the page saves when the person confirms all that was read.
pub fn file_of(answer: &Value) -> Value {
    let sizes = answer["sizes"].as_array().expect("sizes").iter();
    let sizes = sizes.enumerate().map(|(i, s)| {
        let unit = match s["kind"].as_str() {
            Some("note") => &Value::Null,
            Some("angle") => &json!("degree"),
            _ => &answer["unit"],
        };
        let sure = s["sure"].as_f64().unwrap_or(0.0);
        json!({
            "id": format!("d{}", i + 1), "kind": s["kind"], "about": s["about"], "name": null, "text": s["text"], "words": s["words"],
            "belongs_to": null, "value": s["value"], "unit": unit, "tolerance": s["tolerance"], "count": s["count"],
            "points": s["points"], "view": null, "read_by": {"who": "reader", "name": answer["reader"]}, "confidence": s["sure"],
            "doubtful": sure < 0.6, "other_readings": s["others"], "corrected_from": null, "confirmed": true,
        })
    });
    json!({
        "format": "pdf2sc-dimensions", "version": 2,
        "drawing": {
            "sha256": "a".repeat(64), "file_name": "x.pdf", "kind": "pdf", "turn": 0, "unit": answer["unit"], "unit_from": "drawing",
            "page": {"number": 1, "of": 1, "width": answer["width"], "height": answer["height"], "unit": "pt"},
            "scale": null, "projection": answer["projection"], "lines": answer["lines"], "assumed": answer["assumed"], "views": [],
            "title_block": {"part_name": null, "drawing_number": null, "revision": null, "material": null, "scale": null},
        },
        "dimensions": sizes.collect::<Vec<_>>(),
    })
}

/// What the page saves about a sheet, and what the file makes of it.
struct Saved {
    /// The circles that are as small as those of an inspection.
    circles: usize,
    name: String,
    report: Value,
}

/// `host`: SolidCraft. With one that makes nothing, "another shape" is the reason when the builder itself was done.
fn saved_from(pdf: Vec<u8>, host: &mut StandIn) -> Saved {
    let answer = answer(pdf, 0);
    assert_eq!(answer["state"], "read", "{answer:#}");
    let kinds = answer["lines"].as_array().expect("lines").iter();
    let arcs = kinds.flat_map(|k| k["arcs"].as_array().expect("arcs"));
    let circles = arcs.filter(|a| a[2].as_f64().is_some_and(|r| r < 7.0));
    let circles = circles.count();
    let bytes = file_of(&answer).to_string();
    let out = saved::open(bytes.as_bytes(), "{}", host).expect("opened");
    let design: Value = serde_json::from_str(&out.design).expect("a design");
    Saved {
        circles,
        name: design["name"].as_str().unwrap_or_default().into(),
        report: out.report,
    }
}

impl Saved {
    /// The first row of the report with these words.
    fn row(&self, words: &str) -> String {
        let rows = self.report["items"].as_array().expect("rows").iter();
        let mut rows = rows.filter_map(|i| i["title"].as_str());
        rows.find(|t| t.contains(words)).unwrap_or_default().into()
    }

    fn says(&self, words: &str) -> bool {
        self.report.to_string().contains(words)
    }
}

const NO_SIZE: &str = "the size of one circle was not found";

/// An upright 40 at the left of the front view.
fn high() -> String {
    format!("q 0 1 -1 0 40 120 cm {} Q\n", length("40", 0.0, 0.0, 80.0))
}

/// A block of 100 x 40 x 35, two points for each mm: from the front, from above over it, and from the right. The width stands under the
/// front view, the height at its left, the depth under the view from the right only: no size is above the view from above.
fn three_views(more: &str) -> Vec<u8> {
    let views =
        "1.4 w 60 120 200 80 re S 60 250 200 70 re S 330 120 70 80 re S 0.4 w 8 8 584 384 re S\n";
    let sizes = length("100", 60.0, 90.0, 200.0) + &high() + &length("35", 330.0, 90.0, 70.0);
    let notes =
        text("ALL DIMENSIONS IN MM", 60.0, 30.0) + &text("THIRD ANGLE PROJECTION", 300.0, 30.0);
    // An inspector's numbers beside the 100 and the 35.
    let numbers = numbered("1", 180.0, 96.5, 5.8) + &numbered("2", 385.0, 96.5, 5.8);
    with(&format!("{views}{sizes}{notes}{numbers}{more}")).bytes()
}

/// With SolidCraft making the block.
fn block(more: &str) -> Saved {
    let block = built(three_views("")).expect("a part");
    let volume = block.solid.volume();
    assert!(
        (volume / (100.0 * 40.0 * 35.0) - 1.0).abs() < 1e-3,
        "{volume}"
    );
    saved_from(three_views(more), &mut StandIn::new(&block.solid))
}

#[test]
fn numbers_beside_the_sizes_are_in_no_saved_line() {
    let its = block("");
    assert_eq!(its.circles, 0);
    assert!(its.says("The part is built"), "{:#}", its.report);
}

/// In the view from above no size is on the other side of its upper edge, so the reader alone took that edge for the frame. The builder asks
/// for the size of a circle that is drawn as wide as the outline; a thinner one has a row, and the name says "CHECK: ".
#[test]
fn a_circle_in_a_view_stays_in_the_saved_lines_and_is_told() {
    let views = [
        (120.0, 290.0, "from above"),
        (120.0, 160.0, "front view"),
        (365.0, 160.0, "right"),
    ];
    for (x, y, view) in views {
        let circle = numbered("6", x, y, 5.8);
        let its = block(&format!("1.4 w {circle}"));
        assert_eq!(its.circles, 1, "{view}: {:#}", its.report);
        assert!(its.says(NO_SIZE), "{view}: {:#}", its.report);
        let its = block(&circle);
        assert_eq!(its.circles, 1, "{view}: {:#}", its.report);
        let row = its.row("inside of the");
        assert!(row.contains(view), "{view}: {:#}", its.report);
        assert!(its.name.starts_with("CHECK: "), "{view}: {:#}", its.report);
    }
}

/// The plate of `color_tests` with this beside it, and with SolidCraft making that plate.
fn beside_the_plate(more: &str) -> Saved {
    let plate = built(plate_sheet("")).expect("a part");
    saved_from(plate_sheet(more), &mut StandIn::new(&plate.solid))
}

/// Through its open side the way to the edge of the sheet is free. The builder tells of the circle beside the views.
#[test]
fn a_circle_in_an_outline_that_does_not_close_stays_in_the_saved_lines() {
    let open = "490 100 m 435 100 l 435 140 l 490 140 l S\n";
    let its = beside_the_plate(&format!("{open}{}", numbered("7", 470.0, 120.0, 5.8)));
    assert_eq!(its.circles, 1, "{:#}", its.report);
    assert_eq!(
        its.row("closed shape"),
        "Compare 1 closed shape beside the views: is it a view of the part?"
    );
    let its = beside_the_plate(&numbered("7", 200.0, 104.0, 5.8));
    assert_eq!(its.circles, 0, "beside the 100, in no view");
    assert!(its.says("The part is built"), "{:#}", its.report);
    assert_eq!(its.row("closed shape"), "");
}

/// Its two edges enclose nothing, so the view finder has no shape there.
#[test]
fn a_circle_in_a_view_that_is_broken_off_stays_in_the_saved_lines() {
    for (x, y) in [(443.0, 300.0), (150.0, 325.0)] {
        let whole = broken_off(x, y);
        let empty = whole.replace(&numbered("7", x + 55.0, y + 20.0, 5.8), "");
        assert_ne!(whole, empty);
        let its = beside_the_plate(&whole);
        assert_eq!(its.circles, 1, "{x} {y}: {:#}", its.report);
        assert_eq!(
            its.row("closed shape"),
            "Compare 2 closed shapes beside the views: is one a view of the part?"
        );
        // Without the circle there is one less.
        let its = beside_the_plate(&empty);
        assert_eq!(its.circles, 0);
        assert_eq!(
            its.row("closed shape"),
            "Compare 1 closed shape beside the views: is it a view of the part?"
        );
    }
}

/// Signs that nobody has read stand beside three sizes: the page says so at each, and the file has them as doubtful.
#[test]
fn a_size_with_an_unread_sign_beside_it_is_doubtful_in_the_saved_file() {
    let at = [("3", 180.0, 96.5), ("4", 385.0, 96.5), ("2", 32.5, 178.0)];
    let one = |(n, x, y): (&str, f64, f64)| round(x, y, 6.5) + &strokes(n, x - 2.0, y - 4.0);
    let views = "1.4 w 60 120 200 80 re S 330 120 70 80 re S 0.4 w 8 8 584 384 re S\n";
    let sizes = length("100", 60.0, 90.0, 200.0) + &high() + &length("35", 330.0, 90.0, 70.0);
    let far = length("20", 440.0, 300.0, 40.0);
    let notes = text("ALL DIMENSIONS IN MM", 60.0, 30.0);
    let signs = at.map(one).concat();
    let answer = answer(
        with(&format!("{views}{sizes}{far}{notes}{signs}")).bytes(),
        0,
    );
    let file = file_of(&answer);
    let all = file["dimensions"].as_array().expect("sizes");
    let read = answer["sizes"].as_array().expect("sizes");
    for (text, is_marked) in [("100", true), ("35", true), ("40", true), ("20", false)] {
        let i = all.iter().position(|d| d["text"] == text);
        let i = i.unwrap_or_else(|| panic!("no {text}: {answer:#}"));
        assert_eq!(all[i]["doubtful"], is_marked, "{text}: {:#}", read[i]);
        let told = read[i]["hints"].to_string().contains("nobody has read");
        assert_eq!(told, is_marked, "{text}: {:#}", read[i]);
    }
}
