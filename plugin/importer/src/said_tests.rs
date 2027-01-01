//! What stands on the sheet and is not in the part is in the report, with the part and with "Review first": the shop sheet with
//! one text or line more. With SolidCraft itself: ci/test_import.py. Original code.

use crate::points::ROW;
use crate::tests::{MODEL, REVIEW, StandIn, built_from, sheet};
use crate::{Want, open};
use serde_json::Value;

/// The shop sheet with more on it. Its content is the last object of the file, and not compressed.
fn with(more: &str) -> Vec<u8> {
    onto(sheet(), more)
}

/// The same with another sheet whose content is its last object, and not compressed.
pub fn onto(old: Vec<u8>, more: &str) -> Vec<u8> {
    // WinAnsi: these signs are one byte each.
    let more: Vec<u8> = more.chars().map(|c| c as u8).collect();
    let find = |what: &[u8]| old.windows(what.len()).rposition(|w| w == what);
    let begin = find(b"/Length ").expect("a length") + 8;
    let end = begin
        + old[begin..]
            .iter()
            .position(|c| *c == b' ')
            .expect("its end");
    let long: usize = String::from_utf8_lossy(&old[begin..end])
        .parse()
        .expect("a number");
    let stop = find(b"\nendstream").expect("the end of the content");
    let table = find(b"xref\n0 ").expect("a table");
    let (long, at) = (long + more.len(), table + more.len());
    let tail = String::from_utf8_lossy(&old[table..]).into_owned();
    let start = tail.find("startxref").expect("its place");
    [
        &old[..begin],
        long.to_string().as_bytes(),
        &old[end..stop],
        more.as_slice(),
        &old[stop..table],
        &tail.as_bytes()[..start],
        format!("startxref\n{at}\n%%EOF\n").as_bytes(),
    ]
    .concat()
}

/// A text in an empty corner of the sheet, `row` lines down.
pub fn text(words: &str, row: u32) -> String {
    format!(
        "\nBT /F1 8 Tf 1 0 0 1 40 {} Tm ({words}) Tj ET",
        80 - 14 * row
    )
}

/// What the report says, as [code, row, what stands behind it], with the part and without one.
fn reports(more: &str) -> [(String, Vec<[String; 3]>); 2] {
    let bytes = with(more);
    [MODEL, REVIEW].map(|want| {
        let mut host = StandIn::new(&built_from(bytes.clone()).solid);
        let report = open(bytes.clone(), "x.pdf", want, &mut host)
            .expect("opened")
            .report;
        let word = |v: &Value| v.as_str().expect("words").to_string();
        let items = report["items"].as_array().expect("items");
        let word_of = |i: &Value| ["code", "title", "message"].map(|k| word(&i[k]));
        let items = items.iter().map(word_of);
        let summary = word(&report["summary"]);
        let is_built = summary.starts_with("The part is built");
        assert_eq!(is_built, want == MODEL, "{summary}");
        (summary, items.collect())
    })
}

/// Both reports say this under this code, and their first line sends the person there.
fn is_said(more: &str, code: &str, words: &[&str]) {
    for (summary, items) in reports(more) {
        assert!(summary.contains("Next: check the points below"));
        assert!(items.iter().all(|i| i[1].chars().count() <= ROW));
        let rows = items.iter().filter(|i| i[0] == code);
        // A long text is whole behind its row.
        let rows: Vec<String> = rows.map(|i| i[1..].join(" ")).collect();
        let all = rows.join(" ");
        assert!(!rows.is_empty(), "no {code}: {items:#?}");
        for w in words {
            assert!(all.contains(w), "{w}: {all}");
        }
    }
}

#[test]
fn a_note_that_is_not_built_is_said() {
    let note = "BREAK ALL EDGES 1 X 45°";
    is_said(&text(note, 0), "notes", &[note]);
}

#[test]
fn an_open_general_tolerance_is_said_with_its_reason() {
    let two = text("GENERAL TOLERANCE ±.01", 0) + &text("GENERAL TOLERANCE ±.02", 2);
    is_said(
        &two,
        "general",
        &["±.01", "the sheet says more than one thing"],
    );
    let except = "UNLESS OTHERWISE SPECIFIED TOLERANCES ±.01 EXCEPT HOLES";
    is_said(&text(except, 0), "general", &["EXCEPT HOLES"]);
    is_said(
        &text("TOLERANCES: SEE NOTE 3", 0),
        "general",
        &["SEE NOTE 3"],
    );
}

#[test]
fn a_loose_tolerance_is_said() {
    is_said(
        &text("±.005", 0),
        "tolerances",
        &["±.005", "which size is it for?"],
    );
}

#[test]
fn a_dimension_line_without_a_number_is_said() {
    let head = |x: f64, way: f64| {
        let back = x + 9.0 * way;
        format!("\n{x} 80 m {back} 81.5 l {back} 78.5 l h f")
    };
    let line = format!(
        "\n0.25 w [] 0 d 60 80 m 204 80 l S 60 60 m 60 84 l S 204 60 m 204 84 l S{}{}",
        head(60.0, 1.0),
        head(204.0, -1.0)
    );
    // 144 points at 1:1.
    is_said(
        &line,
        "no_number",
        &["A size may be missing: a line of 2.00 inch has no number"],
    );
}

#[test]
fn a_text_that_nobody_sees_is_said() {
    let more = format!("\nq 3 Tr{} Q", text("Ø.20 THRU", 0));
    is_said(&more, "unseen", &["1 text that nobody can see"]);
}

/// However many notes a sheet has, they are one row behind all others, and never hide a question about a size (#211, #188).
#[test]
fn many_notes_are_one_row_behind_each_question() {
    let note = |i: usize| {
        let (x, y) = (890 + 50 * (i % 6), 200 + 12 * (i / 6));
        let name = |n: usize| char::from(b'A' + u8::try_from(n).expect("a letter"));
        let words = format!("PAINT {}{}", name(i / 26), name(i % 26));
        format!("\nBT /F1 5 Tf 1 0 0 1 {x} {y} Tm ({words}) Tj ET")
    };
    let notes: String = (0..245).map(note).collect();
    let others = |items: &[[String; 3]]| -> Vec<[String; 3]> {
        let all = items.iter().filter(|i| i[0] != "notes");
        all.cloned().collect()
    };
    for ((_, few), (_, items)) in reports("").into_iter().zip(reports(&notes)) {
        assert!(few.iter().filter(|i| i[0] == "check").count() > 3);
        assert_eq!(others(&few), others(&items));
        let last = items.last().expect("a row");
        assert_eq!(last[0], "notes");
        // Those that have no room behind the row are counted.
        let more = last[2].split(", and ").nth(1).expect("how many more");
        let more: usize = more
            .split(' ')
            .next()
            .and_then(|n| n.parse().ok())
            .expect("a number");
        let all: usize = last[1]
            .split(' ')
            .nth(4)
            .and_then(|n| n.parse().ok())
            .expect("a number");
        assert!(
            all >= 245 && more > 0 && last[2].chars().count() < 900,
            "{last:?}"
        );
        assert_eq!(last[2].matches(", \"").count() + 1 + more, all, "{last:?}");
    }
}

/// The 5.000 is there with an O in the place of a zero: it is not missing on the drawing, and it is named.
#[test]
fn a_size_that_cannot_be_read_is_named_when_there_is_no_part() {
    let mut bytes = sheet();
    let find = |what: &[u8]| bytes.windows(what.len()).position(|w| w == what);
    let at = find(b"(5.000) Tj").expect("the size");
    bytes[at + 4] = b'O';
    let mut host = StandIn::new(&built_from(sheet()).solid);
    let report = open(bytes, "x.pdf", MODEL, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items");
    let rows: Vec<&str> = items.iter().filter_map(|i| i["title"].as_str()).collect();
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    assert!(!rows[0].contains("missing"), "{rows:#?}");
    assert!(
        rows.contains(&"The text \"5.0O0\": is it a size? It was not read as one"),
        "{rows:#?}"
    );
}

/// The rows about the test plate, which has one view, with another text in the place of one of its own.
fn plate(old: &str, new: &str, want: Want) -> Vec<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/drawings/01-plate.pdf"
    );
    let mut bytes = std::fs::read(path).expect("the drawing");
    let at = bytes
        .windows(old.len())
        .position(|w| w == old.as_bytes())
        .expect("the text");
    let new = format!("{new:<long$}", long = old.len());
    bytes[at..at + old.len()].copy_from_slice(new.as_bytes());
    let mut host = StandIn::new(&built_from(sheet()).solid);
    let report = open(bytes, "x.pdf", want, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items").iter();
    items
        .filter_map(|i| i["title"].as_str().map(String::from))
        .collect()
}

/// The report never says that the drawing lacks its thickness: it names the texts that can say it (#196). One note that says
/// it for sure, or names the stock with a unit, is taken with "Build it", and the thickness says "check this" (#301).
#[test]
fn a_text_that_can_be_the_thickness_is_named() {
    const NOTE: &str = "2. ALL HOLES THROUGH";
    const EDGES: &str = "1. BREAK SHARP EDGES 0.5 MAX";
    const NOT_FOUND: &str = "No part: how thick it is was not found.";
    let asks = "does it say how thick the part is?";
    let said = plate(NOTE, NOTE, MODEL);
    assert_eq!(said[0], NOT_FOUND);
    assert!(!said.iter().any(|r| r.contains("text \"")), "{said:#?}");
    for (old, new) in [
        (NOTE, "8 THK"),
        (NOTE, "DICKE 8"),
        (NOTE, "PLATE 8 MM"),
        (EDGES, "MATERIAL: 8 MM STEEL PLATE"),
    ] {
        let said = plate(old, new, MODEL);
        let taken = "Check the thickness: 8 mm, by the note \"";
        assert!(said.iter().any(|r| r.starts_with(taken)), "{said:#?}");
        // The stand-in for SolidCraft has the part of another thickness: only what is said of the thickness counts here.
        assert!(
            !said.iter().any(|r| r.contains("how thick it is")),
            "{said:#?}"
        );
    }
    // The drawing is in mm. The number of a list is no part of the thickness, a fraction is inch stock, and .25 is a question.
    for (new, its) in [("3. 8 THK", "8 mm"), ("1. 1/4 PLATE", "6.35 mm")] {
        let said = plate(NOTE, new, MODEL);
        let row = format!("Check the thickness: {its}, by the note \"{new}\"");
        assert!(said.contains(&row), "{said:#?}");
    }
    assert_eq!(plate(NOTE, ".25 STOCK", MODEL)[0], NOT_FOUND);
    for (old, new) in [
        (NOTE, "T=8"),
        (NOTE, "t = 8"),
        (NOTE, "PLATE 8"),
        // Beside MATERIAL in the title block.
        ("S235", "PL 8"),
        ("S235", "8 MM"),
    ] {
        let said = plate(old, new, MODEL);
        assert_eq!(said[0], NOT_FOUND, "{new}");
        let rows: Vec<&String> = said.iter().filter(|r| r.contains(new)).collect();
        let begin = format!("The text \"{new}\": {}", &asks[..10]);
        assert!(rows.len() == 1 && rows[0].starts_with(&begin), "{said:#?}");
    }
}

/// So does the check of the thickness that the person typed.
#[test]
fn a_typed_thickness_is_compared_with_what_the_sheet_can_say() {
    let mut want = MODEL;
    want.answers.thickness = Some(10.0);
    for text in ["PL 8", "8 MM"] {
        let said = plate("S235", text, want);
        let row = format!("Check the thickness: you typed 10 mm, the sheet says \"{text}\"");
        let rows = said.iter().filter(|r| **r == row).count();
        assert_eq!(rows, 1, "{said:#?}");
    }
}

/// Nothing is said of a sheet that does not have it.
#[test]
fn only_what_is_there_is_said() {
    for (_, items) in reports("") {
        for code in ["general", "tolerances", "no_number", "unseen", "marks"] {
            assert!(items.iter().all(|i| i[0] != code), "{items:#?}");
        }
    }
}

/// A chamfer at no edge is no parameter, and the person who reviews the sizes is told.
#[test]
fn a_note_that_is_no_parameter_is_said_in_the_review() {
    let mut host = StandIn::new(&built_from(sheet()).solid);
    let bytes = with(&text("2 X 45°", 0));
    let report = open(bytes, "x.pdf", REVIEW, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items");
    let left = items.iter().find(|i| i["code"] == "left");
    let left = left.unwrap_or_else(|| panic!("{report:#}"));
    let is = "Compare the note \"2 X 45°\": it is not used";
    assert_eq!(left["title"], is);
}

/// A note of the sheet is only a loss when it is about the shape. The questions come first (#211).
#[test]
fn a_note_stands_behind_the_questions() {
    let edge = "\n0.25 w [] 0 d 40 50 m 90 50 l S";
    let bytes = with(&(text("PAINT IT GRAY", 0) + edge));
    let mut host = StandIn::new(&built_from(sheet()).solid);
    let report = open(bytes, "x.pdf", MODEL, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items");
    let at = |is: &dyn Fn(&Value) -> bool| items.iter().rposition(is).expect("a row");
    let note = at(&|i| i["code"] == "notes");
    assert_eq!(note + 1, items.len(), "{items:#?}");
    let all = items[note]["message"].as_str().expect("a text");
    assert!(all.contains("\"PAINT IT GRAY\""), "{all}");
    assert_eq!(items[note]["severity"], "info");
    assert!(note > at(&|i| i["code"] == "check"), "{items:#?}");
    assert!(note > at(&|i| i["severity"] == "dropped"), "{items:#?}");
}

/// All about one thing is one row, whatever the sheet has: nothing goes on in the next one (#211).
#[test]
fn no_row_goes_on_in_the_next_one() {
    let long = "ALL SURFACES OF THIS PART ARE TO BE CLEANED AND PAINTED GRAY BY THE SHOP";
    for (_, items) in reports(&text(long, 0)) {
        assert!(
            items.iter().all(|i| !i[1].starts_with('\u{2026}')),
            "{items:#?}"
        );
        let its = items
            .iter()
            .filter(|i| i[0] != "check" && i[2].contains(long));
        assert_eq!(its.count(), 1, "{items:#?}");
    }
}

/// What is never a part of the shape has no row, also the drawn signs of the sizes (#358). What can be has one:
/// what the sheet has in brackets, also the angle (70°), whose side is no line that belongs to nothing (#148).
#[test]
fn only_what_can_matter_has_a_row() {
    let [(_, items), _] = reports("");
    let rows: Vec<&str> = items.iter().map(|i| i[1].as_str()).collect();
    for idle in [
        "\"SECTION A-A\"",
        "SCRIPT",
        "of the sheet",
        "small marks",
        "beside the views",
    ] {
        let named = rows
            .iter()
            .any(|r| !r.starts_with("Check ") && r.contains(idle));
        assert!(!named, "{idle}: {rows:#?}");
    }
    let says = |row: &str| assert!(rows.iter().any(|r| r.starts_with(row)), "{row}: {rows:#?}");
    says("1.750 in, 70 deg, which the drawing has for reference only");
    says("Check R.25 in: how many places have it? (TYP)");
    says("Assumed: R.25 in counts for 2 equal rounds");
}

/// A note about a coat says how the part is made. It stands with the other texts, behind the questions, and is never a row
/// without words: SolidCraft shows a row by its title (#311).
#[test]
fn a_note_about_a_coat_is_one_of_the_texts() {
    let coat = "CHROME PLATE .0002";
    for (_, items) in reports(&text(coat, 0)) {
        assert!(items.iter().all(|i| !i[1].is_empty()), "{items:#?}");
        let its = items.iter().filter(|i| i[2].contains(coat));
        assert_eq!(its.count(), 1, "{items:#?}");
    }
}
