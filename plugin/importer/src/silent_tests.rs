//! A wrong part never comes without a mark (#301): a sheet that is sure, with one thing more on it that says that the part is not all.
//! Then the name of the design says "CHECK: ". Each trap beside it leaves the name as it is. With SolidCraft itself: tests/hunt.
//! Provenance: original code.

use crate::points::ROW;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from};
use crate::{Opened, open};
use serde_json::Value;

const SHEET: &str = "../../tests/unit/forms-fractions.pdf";

fn sheet() -> Vec<u8> {
    std::fs::read(format!("{}/{SHEET}", env!("CARGO_MANIFEST_DIR"))).expect("the drawing")
}

/// Whether the name of its part has the mark, and the rows of the report with what stands behind each.
fn is_marked(bytes: Vec<u8>) -> (bool, Vec<[String; 2]>) {
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let Opened { design, report } = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&design).expect("JSON");
    let name = design["name"].as_str().unwrap_or_default();
    assert!(!name.starts_with("NOT A FINISHED PART"), "{report}");
    let rows = report["items"].as_array().expect("rows").iter();
    let word = |i: &Value, key: &str| i[key].as_str().expect("words").to_string();
    let rows: Vec<[String; 2]> = rows
        .map(|i| [word(i, "title"), word(i, "message")])
        .collect();
    assert!(rows.iter().all(|r| r[0].chars().count() <= ROW));
    (name.starts_with("CHECK: "), rows)
}

fn with(words: &str) -> (bool, Vec<[String; 2]>) {
    is_marked(onto(sheet(), &text(words, 0)))
}

#[test]
fn the_sheet_itself_has_no_mark() {
    assert!(!is_marked(sheet()).0);
}

#[test]
fn a_second_page_is_named_and_marks_the_part() {
    // Two empty pages behind the one of the sheet. Without its table the file is read object by object.
    let mut bytes = sheet();
    let find = |bytes: &[u8], what: &[u8]| {
        let at = bytes.windows(what.len()).position(|w| w == what);
        at.expect("what each of these files has")
    };
    let table = find(&bytes, b"xref\n0 ");
    bytes.truncate(table);
    for number in [7, 8] {
        let page = "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] >>";
        bytes.extend(format!("{number} 0 obj\n{page}\nendobj\n").bytes());
    }
    bytes.extend(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    let old = b"/Kids [3 0 R] /Count 1";
    let at = find(&bytes, old);
    let new = b"/Kids [3 0 R 7 0 R 8 0 R] /Count 3";
    bytes.splice(at..at + old.len(), new.iter().copied());
    let (is, rows) = is_marked(bytes);
    let row = "Look here: pages 2 and 3 were not read and are not in the part";
    assert!(is && rows[0][0] == row, "{rows:#?}");
    assert!(rows[0][1].contains("What the others show is not in the part"));
}

/// The sheet can show the flat piece, before it is folded.
#[test]
fn a_fold_marks_the_part_and_a_material_does_not() {
    for words in [
        "FOLD LINE",
        "FOLD UP 90",
        "ROLL TO 150 RAD",
        "FLAT PATTERN",
        "TITLE: BRACKET, FLAT PATTERN",
    ] {
        let (is, rows) = with(words);
        let row = format!("Not in the part: the text \"{words}\"");
        assert!(is && rows.iter().any(|r| r[0] == row), "{words}: {rows:#?}");
    }
    for words in [
        "FORMED IN ONE PIECE",
        "COLD ROLLED STEEL",
        "ROLL PIN",
        "THREAD ROLLING",
    ] {
        let (is, rows) = with(words);
        assert!(!is, "{words}: {rows:#?}");
    }
}

#[test]
fn a_sheet_that_says_there_are_more_is_marked() {
    let (is, rows) = with("SHEET 1 OF 2");
    let row = "Look here: sheet 2 was not read and is not in the part";
    assert!(is && rows[0][0] == row, "{rows:#?}");
    let looks = |rows: &[[String; 2]]| {
        rows.iter()
            .filter(|r| r[0].starts_with("Look here"))
            .count()
    };
    assert_eq!(looks(&rows), 1, "one row for one thing: {rows:#?}");
    let (is, rows) = with("CONTINUED ON SHEET 2");
    assert!(is && rows[0][0] == row && looks(&rows) == 1, "{rows:#?}");
    let (is, rows) = with("SHEET 1 OF 1");
    assert!(!is, "{rows:#?}");
    assert!(rows.iter().all(|r| !r[0].starts_with("Look here")));
}

/// The sheet is a solid part, and its stock has a bore.
#[test]
fn a_solid_part_that_is_made_from_tube_is_marked() {
    for (words, wall) in [
        ("TUBE 40 OD X 3 WALL", "3"),
        ("MATERIAL: ERW TUBE 40 X 3", "3"),
        ("RECT TUBE 60 X 40 X 2.5", "2.5"),
        ("PIPE SCH 40", "SCH 40"),
        ("MATERIAL TO BE STEEL TUBE 40 X 3", "3"),
        ("TUBE 40 X 3, WELD TO PIPE FLANGE", "3"),
    ] {
        let (is, rows) = with(words);
        let row = format!("Look here: made from tube with a wall of {wall}, but built solid");
        let its = rows.iter().find(|r| r[0] == row);
        let behind = its.map(|r| r[1].as_str()).unwrap_or_default();
        let text = words.trim_start_matches("MATERIAL: ");
        assert!(is && behind.contains(text), "{words}: {rows:#?}");
    }
    let (is, rows) = with("MATERIAL: STEEL TUBE");
    let row = "Look here: it is made from tube, and this part is solid";
    assert!(is && rows.iter().any(|r| r[0] == row), "{rows:#?}");
    for words in [
        "FITS TUBE 40 X 3",
        "WELD TO STEEL TUBE 40 X 3",
        "PIPE CLAMP",
        "MATERIAL: STEEL BAR",
    ] {
        let (is, rows) = with(words);
        assert!(!is, "{words}: {rows:#?}");
    }
}

/// Lines in the empty middle of the plate, thinner than its edges. Only then a row asks about them (#358).
#[test]
fn a_line_inside_of_a_view_marks_the_part_when_it_can_be_an_edge() {
    let line = |[a, b, c, d]: [f64; 4]| format!("\n0.5 w [] 0 d {a} {b} m {c} {d} l S");
    let head = "\n300 350 m 305.35 357.38 l 307.38 355.35 l h f";
    let aslant = |many: u32| -> String {
        let at = |i: u32| 250.0 + 12.0 * f64::from(i);
        (0..many)
            .map(|i| line([at(i), 330.0, at(i) + 20.0, 370.0]))
            .collect()
    };
    let leader = line([300.0, 350.0, 340.0, 390.0]);
    let window = [
        [250.0, 330.0, 370.0, 330.0],
        [370.0, 330.0, 370.0, 370.0],
        [370.0, 370.0, 250.0, 370.0],
        [250.0, 370.0, 250.0, 330.0],
    ];
    for (what, more, is_asked) in [
        ("a step", line([250.0, 350.0, 380.0, 350.0]), true),
        ("a window", window.map(line).concat(), true),
        ("a line without an arrow", leader.clone(), true),
        ("a leader", format!("{leader}{head}"), false),
        (
            "a leader and a step",
            format!("{leader}{head}{}", line([250.0, 340.0, 380.0, 340.0])),
            true,
        ),
        ("a middle line", line([180.0, 404.0, 232.0, 404.0]), false),
        ("two slanted lines", aslant(2), true),
        ("hatching", aslant(6), false),
    ] {
        let (is, rows) = is_marked(onto(sheet(), &more));
        let row = |r: &[String; 2]| r[0].contains("inside of the front view: ");
        assert_eq!(rows.iter().any(row), is_asked, "{what}: {rows:#?}");
        assert_eq!(is, is_asked, "{what}: {rows:#?}");
    }
}
