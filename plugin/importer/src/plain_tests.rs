//! Home drawings (#301): the simplest parts that a person at home draws become a part. tests/plain/seven has one plate, 1 x 1 x 1/4
//! inch with a hole of 6 mm in its middle, drawn in seven ways, and two more whose hole is not in the middle. What SolidCraft
//! makes of them, with the hole at its place: ci/test_plain.py.
//! Provenance: original code.

use crate::both_tests::common;
use crate::part::Why;
use crate::sizes::{Source, read};
use crate::tried::{AT_FIRST, Answers, Doubt, Tried, tried};
use common::drawn::{leader, length, round};
use common::text;
use pdf2sc_reader::{Drawing, Page};
use std::f64::consts::PI;

const INCH: f64 = 25.4;
pub const IN_THE_MIDDLE: [&str; 7] = [
    "a-inch-marks-and-6mm",
    "b-decimals-inches-stated",
    "c-no-scale-given",
    "d-no-units-at-all",
    "e-drill-in-words",
    "f-mm-sheet-inch-plate",
    "g-no-units-no-scale",
];
pub const ELSEWHERE: [&str; 2] = [
    "h-hole-off-center-no-position",
    "i-hole-off-center-both-ways",
];

pub fn sheet(name: &str) -> Vec<u8> {
    let folder = env!("CARGO_MANIFEST_DIR");
    let path = format!("{folder}/../../tests/plain/seven/{name}.pdf");
    std::fs::read(path).expect("the drawing")
}

/// As `open` of lib.rs does it, without SolidCraft.
pub fn made(bytes: Vec<u8>) -> Result<Tried, Why> {
    made_with(bytes, AT_FIRST)
}

/// The same with this choice of the form.
pub fn made_with(bytes: Vec<u8>, doubt: Doubt) -> Result<Tried, Why> {
    let answers = Answers {
        thickness: None,
        doubt,
    };
    made_from(bytes, answers, |_| ())
}

/// The same with these answers, after this change to the page.
pub fn made_from(
    bytes: Vec<u8>,
    answers: Answers,
    change: impl FnOnce(&mut Page),
) -> Result<Tried, Why> {
    let drawing = Drawing::open(bytes).map_err(|e| Why::new(e.to_string()))?;
    let (mut page, _) = drawing
        .read_upright(0)
        .map_err(|e| Why::new(e.to_string()))?;
    change(&mut page);
    let sizes = page.sizes_in(None).map_err(|e| Why::new(e.to_string()))?;
    page.thin_by_color(&sizes);
    let asides = page.asides(&sizes);
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let read = read(&page, &sizes, &source, None, answers.doubt)?;
    tried(read, answers, &asides).1
}

/// The plate with its hole, and that something says "check this".
fn is_the_plate(name: &str, tried: &Tried) {
    let volume = INCH * INCH * INCH / 4.0 - PI * 9.0 * INCH / 4.0;
    let built = &tried.built;
    let got = built.solid.volume();
    assert!((got / volume - 1.0).abs() < 1e-4, "{name}: {got}");
    let [low, high] = built.solid.ends;
    let mut box_of = [0, 1, 2].map(|k| high[k] - low[k]);
    box_of.sort_by(f64::total_cmp);
    let right = [INCH / 4.0, INCH, INCH];
    let is_box = (0..3).all(|k| (box_of[k] - right[k]).abs() < 1e-6);
    assert!(is_box, "{name}: {box_of:?}");
    let title = tried.guesses.title(built, Some(name));
    assert!(title.starts_with("CHECK: "), "{name}: {title:?}");
}

#[test]
fn the_plate_with_a_hole_in_its_middle_is_built_and_marked_in_each_of_seven_ways() {
    let mut wrong = Vec::new();
    for name in IN_THE_MIDDLE {
        match made(sheet(name)) {
            Ok(tried) => {
                is_the_plate(name, &tried);
                // No sheet says where the hole is.
                assert!(tried.guesses.middle > 0, "{name}: {:?}", tried.guesses);
            }
            Err(why) => wrong.push(format!("{name}: {}: {}", why.rule, why.about)),
        }
    }
    assert!(wrong.is_empty(), "no part:\n{}", wrong.join("\n"));
}

#[test]
fn a_hole_that_is_not_drawn_in_the_middle_is_measured_and_never_put_there() {
    for name in ELSEWHERE {
        let tried = made(sheet(name)).unwrap_or_else(|why| panic!("{name}: {}", why.rule));
        is_the_plate(name, &tried);
        let its = &tried.guesses;
        assert!(its.middle == 0 && its.measured > 0, "{name}: {its:?}");
    }
}

/// A plate of one view in mm, its thickness in a note, and a hole that was taken in inch, also as a fraction. No view shows
/// the floor of the hole, so only the mark at the depth sends the person to it (#301).
#[test]
fn the_depth_of_a_hole_that_was_taken_in_inch_says_check_this_in_the_part() {
    let outline = "2 w\n60 150 m 260 150 l 260 270 l 60 270 l h S\n";
    for (said, wide, is_marked) in [
        ("\\330.500 X .25 DEEP", 12.7, true),
        ("\\3303/8 X .5 DEEP", 9.525, true),
        ("\\33012 X 6 DEEP", 12.0, false),
    ] {
        let sheet = outline.to_string()
            + &round(140.0, 210.0, wide)
            + "0.5 w\n"
            + &length("100", 60.0, 303.0, 200.0)
            + &format!("q 0 1 -1 0 27 0 cm\n{}Q\n", length("60", 150.0, 0.0, 120.0))
            + &leader(said, 140.0, 210.0, wide)
            + &text("ALL DIMENSIONS IN MM", 60.0, 60.0)
            + &text("20 MM THK", 60.0, 40.0);
        let tried = made(common::with(&sheet).bytes());
        let tried = tried.unwrap_or_else(|why| panic!("{said}: {}: {}", why.rule, why.about));
        let all = &tried.built.params.all;
        let depth = all.iter().find(|p| p["name"] == "hole_1_depth");
        let depth = depth.unwrap_or_else(|| panic!("{said}: {all:#?}"));
        let comment = depth["comment"].as_str().expect("a comment");
        let asks = comment.contains("check this") && comment.contains("names no unit");
        assert_eq!(asks, is_marked, "{said}: {comment}");
    }
}

/// For a person who wants to see what the sheets of a folder give, and why one stops:
/// `PLAIN_SHEETS=<folder> cargo test -p pdf2sc-importer what_a_folder -- --ignored --nocapture`
#[test]
#[ignore = "prints what each PDF of the folder PLAIN_SHEETS gives"]
fn what_a_folder_of_sheets_gives() {
    let Ok(folder) = std::env::var("PLAIN_SHEETS") else {
        return;
    };
    let all = std::fs::read_dir(&folder).expect("a folder").flatten();
    let mut all: Vec<_> = all.map(|e| e.path()).collect();
    all.sort();
    let is_pdf = |p: &&std::path::PathBuf| p.extension().is_some_and(|e| e == "pdf");
    for path in all.iter().filter(is_pdf) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match std::fs::read(path)
            .map_err(|e| Why::new(e.to_string()))
            .and_then(made)
        {
            Ok(t) => {
                let [low, high] = t.built.solid.ends;
                let box_of = [0, 1, 2].map(|k| high[k] - low[k]);
                let volume = t.built.solid.volume();
                println!("{name}: PART {volume:.3} mm3, {box_of:?}; {:?}", t.guesses);
            }
            Err(why) => println!("{name}: NO PART: {}: {}", why.rule, why.about),
        }
    }
}
