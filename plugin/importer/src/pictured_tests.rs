//! What was read from a picture, up to the comments of the parameters. The pages are those of made-up PDF files that are taken for
//! pictures, so each test knows what the reader saw. Original code.

use crate::choice::Choice;
use crate::part::{Built, Why};
use crate::sizes::{Read, Source, read};
use crate::tried::{AT_FIRST, Answers, tried};
use pdf2sc_plugin::build::true_scale::limit;
use pdf2sc_reader::scan::{Doubtful, Shot};
use pdf2sc_reader::sizes::{Doubt, Says, Sizes, Topic, Unit};
use pdf2sc_reader::{Drawing, Page, Text};

/// As a picture shows it, and nothing on it was unclear.
pub fn page(name: &str) -> Page {
    let path = format!("{}/../../tests/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    let drawing = Drawing::open(std::fs::read(path).expect("a file")).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    page.scanned = true;
    page
}

fn sizes(page: &Page, unit: Unit) -> Sizes {
    let sizes = page.sizes_in(Some(unit)).map_err(|e| e.to_string());
    sizes.expect("its sizes")
}

fn as_read(page: &Page, unit: Unit) -> Read {
    let source = Source {
        name: "x.png",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "png",
    };
    let choice = Choice::new(page, unit).map_err(|e| e.to_string());
    let choice = choice.expect("a choice");
    let read = read(page, &sizes(page, unit), &source, Some(&choice), AT_FIRST);
    read.map_err(|w| w.rule).expect("read")
}

pub fn built(page: &Page, unit: Unit) -> Result<Built, Why> {
    let answers = Answers {
        thickness: None,
        doubt: AT_FIRST,
    };
    let made = tried(as_read(page, unit), answers, &[]).1;
    made.map(|t| t.built)
}

/// A depth, a thread and its drill come from notes, and they are sizes of the part as the others are.
#[test]
fn each_parameter_says_that_it_is_from_a_picture() {
    let mut page = page("drawings/15-shop-sheet");
    let notes = sizes(&page, Unit::Inch).notes;
    let thread = notes.iter().find(|n| n.text.contains("#4-40"));
    let at = thread.expect("the thread").at;
    let here = |t: &&mut Text| t.text.contains("4-40") && (t.at[1] - at[1]).abs() < t.height;
    let text = page.texts.iter_mut().find(here).expect("its text");
    text.unclear = vec![Doubtful {
        at,
        sign: '4',
        other: Some('9'),
        lost: false,
        second: false,
    }];
    for note in sizes(&page, Unit::Inch).notes {
        assert!(note.doubts.contains(&Doubt::Picture), "{note:?}");
    }
    let built = built(&page, Unit::Inch)
        .map_err(|w| w.rule)
        .expect("a part");
    let all: Vec<&str> = (built.params.all.iter())
        .filter_map(|p| p["comment"].as_str())
        .collect();
    for comment in &all {
        let is_marked = comment.starts_with("?? check this:");
        assert!(
            is_marked && comment.contains("read from a picture"),
            "{comment}"
        );
    }
    assert!(all.iter().any(|c| c.contains("a depth")), "{all:#?}");
    // What was not clear in the note is said at its drill.
    let sign = Doubt::Sign('4', Some('9')).to_string();
    let drill = all.iter().find(|c| c.contains("the usual drill"));
    assert!(drill.expect("the drill").contains(&sign), "{drill:?}");
}

/// The paper of a picture has no known size: neither its lines nor its title block tell the unit, or that a scale is wrong.
#[test]
fn a_scale_on_a_picture_proves_nothing() {
    for name in [
        "mm-by-lines",
        "mm-by-title",
        "mm-by-title-alone",
        "inch-by-title-alone",
        "inch-weak-sign-at-its-scale",
        "mm-numbers-usual-inch-lines",
    ] {
        let page = page(&format!("unit/{name}"));
        let sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
        assert_eq!((sizes.scale.unit, sizes.scale.per_words), (None, None));
        let signs = page.unit_signs(&sizes);
        let all = [Unit::Mm, Unit::Inch]
            .map(|u| signs.of(u).join(" "))
            .concat();
        assert!(!all.contains("scale"), "{name}: {all}");
        assert!(!matches!(signs.says(), Says::Likely(_)), "{name}");
    }
    let about = as_read(&page("unit/mm-by-title"), Unit::Inch).about;
    let is_scale = |a: &crate::sheet::About| a.row[0].contains("does not fit the lines");
    assert!(!about.iter().any(is_scale), "{about:?}");
}

/// The number is on the sheet, so nothing is measured in its place (docs/decisions/201-assumed.md).
#[test]
fn a_number_whose_line_was_not_found_speaks_against_measuring() {
    for text in ["8", "60", "30", "70", "100"] {
        let mut page = page("unit/mm-by-tolerance");
        assert!(built(&page, Unit::Mm).is_ok());
        lose(&mut page, text);
        let left = sizes(&page, Unit::Mm).sizes;
        assert!(left.iter().all(|s| s.text != text), "{text} is no size");
        let why = built(&page, Unit::Mm).err().expect("a question");
        let said = format!("the size \"{text}\" can be about this");
        assert!(why.about.contains(&said), "{}", why.about);
    }
}

/// The dimension line of this size was not found: neither the line nor its arrows.
fn lose(page: &mut Page, text: &str) {
    let all = sizes(page, Unit::Mm).sizes;
    let size = all.iter().find(|s| s.text == text).expect("the size");
    let [p, q] = size.points[..] else {
        return;
    };
    let on = |a: &[f64; 2]| {
        let k = usize::from((p[0] - q[0]).abs() < 0.5);
        let ends = [p[k].min(q[k]), p[k].max(q[k])];
        (a[1 - k] - p[1 - k]).abs() < 4.0 && ends[0] - 1.0 < a[k] && a[k] < ends[1] + 1.0
    };
    page.lines.retain(|(l, _)| !l.iter().all(on));
    page.fills.retain(|f| !f.iter().all(on));
}

/// A picture of which pieces of lines were left out can lack a size that no other size knows of: the name of the part begins with
/// "CHECK: " for that alone, and the report has a row that says what to do.
#[test]
fn a_crowded_picture_marks_the_part_and_says_so() {
    let mut page = page("drawings/15-shop-sheet");
    assert!(!as_read(&page, Unit::Inch).guesses.of_the_sheet);
    page.lines_left = 500;
    assert!(as_read(&page, Unit::Inch).guesses.of_the_sheet);
    let said = page.asides(&sizes(&page, Unit::Inch));
    let crowded = said.iter().find(|a| a.topic == Topic::Crowded);
    let rows = crate::rows::of_topic(crowded.expect("it is said"));
    let row = "Sizes may be missing: 500 small pieces of the picture were left out. Compare with the drawing";
    assert_eq!(rows, [row]);
    assert_eq!(crate::rows::behind(Topic::Crowded).0, "crowded");
}

/// What was taken out of a picture before it was read is said in one row, which has room for all of it.
#[test]
fn a_watermark_that_was_taken_out_is_a_row_of_the_report() {
    let mut page = page("drawings/15-shop-sheet");
    let rows = |page: &Page| {
        let said = page.asides(&sizes(page, Unit::Inch));
        let its = said.iter().filter(|a| a.topic == Topic::Washed);
        its.flat_map(crate::rows::of_topic).collect::<Vec<_>>()
    };
    assert!(rows(&page).is_empty());
    page.washed = true;
    let all = rows(&page);
    assert!(
        all.len() == 1 && all[0].chars().count() <= crate::points::ROW,
        "{all:?}"
    );
    assert_eq!(crate::rows::behind(Topic::Washed).0, "washed");
}

/// The row of the report says what to look at, for a line without arrows and for a point that can be lost, each in its own words.
#[test]
fn a_bare_line_and_a_lost_point_ask_for_what_is_to_be_looked_at() {
    let mut page = page("unit/mm-by-tolerance");
    let all = sizes(&page, Unit::Mm).sizes;
    let size = |text: &str| all.iter().find(|s| s.text == text).expect("the size");
    let [p, q] = size("60").points[..] else {
        panic!("a length has two ends");
    };
    page.bare = vec![[p, q]];
    let corners = size("100").corners;
    let middle = [0, 1].map(|k| corners.iter().map(|c| c[k]).sum::<f64>() / 4.0);
    page.scanned = true;
    let its = page.texts.iter_mut().find(|t| t.text == "100");
    its.expect("the text").unclear = vec![Doubtful {
        at: middle,
        sign: '.',
        other: None,
        lost: true,
        second: false,
    }];
    let built = built(&page, Unit::Mm).map_err(|w| w.rule).expect("a part");
    let asks = |text: &str| {
        let own = built.params.checks.iter().filter(|c| c.size.contains(text));
        own.map(|c| c.ask.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(asks("60"), ["is its line a dimension line, or an edge?"]);
    assert_eq!(asks("100"), ["is a decimal point lost between its digits?"]);
}

/// A general tolerance with an unclear number is no size of the file: each size that it can be for says so.
#[test]
fn an_unclear_general_tolerance_is_asked_and_not_written() {
    let mut page = page("unit/mm-by-title");
    let mut row = page.texts[0].clone();
    row.text = "TOLERANCE ±0.1".into();
    row.at = [40.0, 40.0];
    (row.along, row.width) = ([1.0, 0.0], 0.56 * row.height * 14.0);
    let at = [row.at[0] + 0.96 * row.width, row.at[1] - 0.35 * row.height];
    page.texts.push(row);
    let clear = sizes(&page, Unit::Mm);
    assert!(
        crate::sheet::general(&clear).is_some(),
        "{:?}",
        clear.general
    );
    let its = page.texts.iter_mut().last().expect("the row");
    its.unclear = vec![Doubtful {
        at,
        sign: '1',
        other: Some('7'),
        lost: false,
        second: true,
    }];
    let sizes = sizes(&page, Unit::Mm);
    assert_eq!(crate::sheet::general(&sizes), None);
    let open = crate::sheet::general_open(&sizes).expect("a question");
    assert!(
        open.contains("TOLERANCE ±0.1") && open.contains("not clear on the picture"),
        "{open}"
    );
}

/// A line on a picture is as exact as its pixels: the picture says how many points one is, and the builder goes by that.
#[test]
fn a_picture_says_how_large_its_pixels_are() {
    let path = format!(
        "{}/../../tests/pictures/plate.png",
        env!("CARGO_MANIFEST_DIR")
    );
    let shot = Shot::open(&std::fs::read(path).expect("a file")).expect("a picture");
    let page = shot.read().expect("a page");
    let pixel = page.quality.expect("its pixels").pixel;
    let wide = shot.picture().0[0] as f64;
    assert!((pixel * wide - page.width).abs() < 1e-3 * page.width);
    let its = limit(&as_read(&page, Unit::Mm).file.drawing);
    assert!((its - 0.4 * pixel).abs() < 1e-9, "{its} {pixel}");
    // A PDF is as exact as before.
    let page = self::page("unit/mm-by-tolerance");
    assert_eq!(limit(&as_read(&page, Unit::Mm).file.drawing), 0.2);
}
