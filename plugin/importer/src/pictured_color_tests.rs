//! A picture that draws all of its long lines in one width, with its sizes in red (#361), all the way to the part. The sheet is the
//! made-up plate with a step of `color_tests`, taken for a picture. Strokes of letters that nobody could read can have a pen of
//! their own there, and no such stroke may hide what the color decided. Original code.

use crate::both_tests::common::{self as sheet, drawn::round};
use crate::color_tests::{
    FRAME, Leads, ONE_LINE, STEP_VOLUME, built, bytes, head, size, thickness, with_a_step,
};
use crate::opened::Seen;
use crate::second::{End, Look, Way};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, one_way};
use pdf2sc_reader::{Drawing, Page};
use serde_json::Value;

/// The same plate, with nearly all of its sizes inside of the view, from edge to edge. So hardly any line of a size is in line with
/// the end of one, as the edges are: the edges are found by that, whatever pen they have.
pub fn from_edge_to_edge(more: &str) -> Vec<u8> {
    let plate = "100 150 m 300 150 l 300 200 l 200 200 l 200 250 l 100 250 l h S 380 150 20 100 re S 380 200 m 400 200 l S\n[6 3] 0 d 380 165 m 400 165 l S 380 185 m 400 185 l S [] 0 d\n";
    let hole = round(250.0, 175.0, 10.0);
    let mut sizes = thickness(Leads::Closed);
    for (number, ends) in [
        ("100", [[100.0, 157.0], [300.0, 157.0]]),
        ("50", [[115.0, 150.0], [115.0, 250.0]]),
        ("25", [[285.0, 150.0], [285.0, 200.0]]),
        ("25", [[180.0, 200.0], [180.0, 250.0]]),
        ("50", [[100.0, 240.0], [200.0, 240.0]]),
        ("75", [[100.0, 175.0], [250.0, 175.0]]),
        ("12.5", [[222.0, 150.0], [222.0, 175.0]]),
    ] {
        sizes += &size(number, ends, ends, Leads::Closed);
    }
    let s = 0.5_f64.sqrt();
    let [x, y] = [250.0 + 10.0 * s, 175.0 - 10.0 * s];
    sizes += &format!("{x} {y} m 335 90 l 345 90 l S\n");
    sizes += &(head([x, y], [-s, s]) + &sheet::text("\\33010 THRU", 348.0, 86.5));
    let red = "0.6 0 0 RG 0.6 0 0 rg";
    bytes(&format!("{FRAME}{plate}{hole}{red} {sizes}{more}"))
}

/// The two sheets. `more`: in the color of the sizes. `strokes`: in black, each with its own width.
fn pages(more: &str, strokes: &str) -> [Page; 2] {
    let more = format!("{more}0 0 0 RG {strokes}");
    [with_a_step(340.0, &more), from_edge_to_edge(&more)].map(pictured)
}

fn pictured(bytes: Vec<u8>) -> Page {
    let drawing = Drawing::open(bytes).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    page.scanned = true;
    page
}

/// Whether there is a part, the rows about color, and the name of the design.
fn opened(page: Page) -> (bool, Vec<String>, String) {
    let plate = built(with_a_step(340.0, "")).expect("a part");
    assert!((plate.solid.volume() / STEP_VOLUME - 1.0).abs() < 1e-3);
    let mut host = StandIn::new(&plate.solid);
    let seen = Seen {
        page,
        painted: None,
        pages: 1,
        kind: "png",
    };
    let made = one_way(
        seen,
        &"a".repeat(64),
        Look::default(),
        "x.png",
        MODEL,
        &mut host,
    );
    let Way { opened, end, .. } = made.expect("opened");
    let Opened { design, report } = opened;
    let items = report["items"].as_array().expect("rows").iter();
    let titles = items.filter_map(|i| i["title"].as_str());
    let rows = titles.filter(|t| t.contains("color") || t.starts_with("No part"));
    let design: Value = serde_json::from_str(&design).expect("a design");
    let name = design["name"].as_str().unwrap_or_default().to_string();
    (end == End::Part, rows.map(String::from).collect(), name)
}

/// The edge of a step in the color of the sizes.
const EDGE: &str = "197 225 m 100 225 l S\n";

/// One short stroke beside the views: in the wide pen of a picture, in its thin one, and as a round.
const STROKES: [&str; 4] = [
    "",
    "1 w 30 300 m 37 300 l S\n",
    "0.2 w 30 300 m 37 300 l S\n",
    "1 w 30 300 m 30 303 33 306 36 306 c S\n",
];

#[test]
fn a_short_stroke_of_another_pen_hides_no_edge_in_the_color_of_the_sizes() {
    let mut wrong = Vec::new();
    for strokes in STROKES {
        for (i, page) in pages(EDGE, strokes).into_iter().enumerate() {
            let (is_part, rows, name) = opened(page);
            if !is_part || rows != [ONE_LINE] || !name.starts_with("CHECK: ") {
                wrong.push((i, strokes, is_part, rows, name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A small round is no letter for sure: what it is may not be settled by the color without a word.
#[test]
fn a_small_hole_in_a_wider_pen_is_not_passed_over_in_silence() {
    let hole = format!("1 w {}", round(130.0, 215.0, 1.5));
    for page in pages("", &hole) {
        let (is_part, rows, name) = opened(page);
        assert!(!is_part, "{name}: {rows:?}");
    }
}
