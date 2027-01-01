//! Thin bars of which only the end view shows the long sides (#78). A slanted side of less than half a point on the paper is in the
//! part, or a row says which side is not. The sheets are made up: tests/bars/make.py, and their truth is school arithmetic.
//! Provenance: original code.

use crate::part::Why;
use crate::plain_tests::made_with;
use crate::tried::{AT_FIRST, Doubt, Tried};

fn bar(name: &str) -> Result<Tried, Why> {
    chosen(name, AT_FIRST)
}

fn chosen(name: &str, doubt: Doubt) -> Result<Tried, Why> {
    let folder = env!("CARGO_MANIFEST_DIR");
    let path = format!("{folder}/../../tests/bars/sheets/{name}.pdf");
    made_with(std::fs::read(path).expect("the drawing"), doubt)
}

fn part(name: &str) -> Tried {
    bar(name).unwrap_or_else(|why| panic!("{name}: {}: {}", why.rule, why.about))
}

fn is_as_large(name: &str, tried: &Tried, volume: f64) {
    let got = tried.built.solid.volume();
    assert!((got / volume - 1.0).abs() < 2e-3, "{name}: {got}, {volume}");
}

#[test]
fn a_slanted_side_of_less_than_half_a_point_is_in_the_part() {
    let inch = 5.5 * 0.024 * 0.024 * 0.995 * 25.4 * 25.4 * 25.4;
    for (name, volume) in [
        // 0.085 points on the paper. Before, a full square came out, and no row said a word about it.
        ("chamfer-0.6mm-1to2-lean", 140.0 * (0.36 - 0.0018)),
        ("chamfer-0.024in-1to2-lean", inch),
        ("trapezoid-0.4mm-1to1-lean", 70.0 * 0.4 * 0.3),
        ("triangle-0.4mm-1to2-lean", 140.0 * 0.08),
        // Its corners stand out from a circle by less than a tenth of a point.
        ("hexagon-0.4mm-1to2-lean", 140.0 * 0.4 * 0.3),
    ] {
        let tried = part(name);
        is_as_large(name, &tried, volume);
        // No number says how far the side goes in: each such place is measured, and says so. A triangle needs none.
        let its = &tried.guesses;
        let is_said = its.measured > 0 || name.starts_with("triangle");
        assert!(its.straight.is_none() && is_said, "{name}: {its:?}");
    }
}

#[test]
fn a_side_that_can_not_be_built_is_straight_and_the_row_says_which_one() {
    let name = "chamfer-0.6mm-1to2-full";
    let tried = part(name);
    is_as_large(name, &tried, 140.0 * 0.36);
    let its = tried.guesses.straight.as_deref().expect("a guess");
    let is_told = its.contains("from its left end") && its.contains("0.54");
    assert!(is_told, "{its}");
    let title = tried.guesses.title(&tried.built, Some(name));
    assert!(title.starts_with("CHECK: "), "{title}");
    let line = tried.guesses.line(None, 400).expect("a line");
    assert!(line.contains("small slanted side is not in"), "{line}");
}

#[test]
fn a_hexagon_with_a_number_that_was_not_read_is_never_built_as_a_square() {
    let why = bar("hexagon-0.4mm-1to2-full").err().expect("a question");
    assert!(why.rule.contains("do not add up"), "{}", why.rule);
}

#[test]
fn a_thin_bar_without_a_slanted_side_gets_no_word_about_one() {
    for (name, volume) in [
        ("square-1mm-1to1-lean", 70.0),
        ("square-0.4mm-1to2-lean", 140.0 * 0.16),
        ("round-0.4mm-1to2-lean", 140.0 * 0.04 * std::f64::consts::PI),
        ("L-0.4mm-1to1-full", 70.0 * 0.1024),
    ] {
        let tried = part(name);
        is_as_large(name, &tried, volume);
        let its = &tried.guesses;
        let is_quiet = its.straight.is_none() && its.measured == 0;
        assert!(is_quiet, "{name}: {its:?}");
    }
}

/// Its hidden lines are single strokes, and its corner is cut off by less than a point of the paper. On a larger sheet the gaps between the
/// strokes were too wide for a hidden line, and the hole came out through. The other one has a round corner as well.
#[test]
fn a_hidden_floor_in_strokes_beside_a_small_side_stays_a_question() {
    let why = bar("blind-1").err().expect("a question");
    let says = why.about.contains("ends inside the part");
    assert!(says, "{}: {}", why.rule, why.about);
    let tried = part("through-3");
    // The box less the round, the hole and the cut corner.
    let (long, deep, high, r, wide, cut) = (145.0, 59.0, 76.0, 23.0, 15.0, 0.19);
    let pi = std::f64::consts::PI;
    let face = long * high - (1.0 - pi / 4.0) * r * r;
    let volume = face * deep - cut * cut / 2.0 * long - pi * wide * wide / 4.0 * high;
    let got = tried.built.solid.volume();
    assert!((got / volume - 1.0).abs() < 1e-6, "{got}, {volume}");
}

/// Who wants no guess gets a question about the side, and no full square without a word.
#[test]
fn with_stop_a_small_slanted_side_is_a_question() {
    for name in ["chamfer-0.6mm-1to2-lean", "chamfer-0.024in-1to2-lean"] {
        let why = chosen(name, Doubt::Stop).err().expect("a question");
        assert!(why.rule.contains("too small to be built"), "{}", why.rule);
        assert!(why.about.contains("from its left end"), "{}", why.about);
    }
    let square = chosen("square-1mm-1to1-lean", Doubt::Stop);
    let its = square.unwrap_or_else(|why| panic!("{}: {}", why.rule, why.about));
    is_as_large("the square", &its, 70.0);
}

/// Sides that go aside by less than the builder can tell apart, in files that are exact and in those whose lines do not meet: the part
/// is fuller than its drawing there, and before no row said so. The bar of 40 mm is built as a flat plate (tests/bars/slants.py).
#[test]
fn a_side_that_is_lost_is_named_whichever_way_the_part_was_built() {
    for name in [
        "lean-4mm-0.02pt-exact",
        "lean-4mm-0.06pt-loose1",
        "cut-4mm-0.1pt-loose1",
        "lean-40mm-0.06pt-exact",
        // The file draws the side in pieces, each of which leans by less than a side that is named.
        "lean-4mm-0.1pt-exact-5",
        "lean-4mm-0.1pt-loose1-3level",
    ] {
        let tried = part(name);
        let its = &tried.guesses;
        let told = its.straight.as_deref().unwrap_or_default();
        assert!(
            told.contains("points of the paper aslant"),
            "{name}: {its:?}"
        );
        let title = its.title(&tried.built, Some(name));
        assert!(title.starts_with("CHECK: "), "{name}: {title}");
        assert!(its.loose.is_none(), "{name}: {its:?}");
        // One row, and not a second one among what was assumed.
        let twice = tried.built.assumed.iter().any(|t| t.contains("aslant"));
        assert!(!twice, "{name}: {:?}", tried.built.assumed);
    }
    assert!(part("lean-40mm-0.06pt-exact").guesses.plate.is_some());
}

/// The ends of the lines of this file are off by as much as the side leans, so nobody can tell the one from the other.
#[test]
fn a_thin_view_of_a_file_that_is_not_exact_says_that_a_slant_would_not_be_seen() {
    let name = "lean-1mm-0.03pt-loose5";
    let tried = part(name);
    let told = tried.guesses.loose.as_deref().expect("a guess");
    assert!(told.contains("mm wide") && !told.contains('<'), "{told}");
    let title = tried.guesses.title(&tried.built, Some(name));
    assert!(title.starts_with("CHECK: "), "{title}");
}

#[test]
fn a_bar_that_is_drawn_straight_gets_no_word_about_a_slant() {
    for name in ["lean-4mm-0pt-exact", "lean-4mm-0pt-loose1"] {
        let tried = part(name);
        is_as_large(name, &tried, 70.0 * 16.0);
        let its = &tried.guesses;
        assert!(
            its.straight.is_none() && its.loose.is_none(),
            "{name}: {its:?}"
        );
    }
}

#[test]
fn with_stop_a_lost_side_is_a_question_also_in_a_file_that_is_not_exact() {
    for name in [
        "lean-4mm-0.02pt-exact",
        "lean-4mm-0.06pt-loose1",
        "lean-4mm-0.1pt-exact-5",
    ] {
        let why = chosen(name, Doubt::Stop).err().expect("a question");
        assert!(why.rule.contains("too small to be built"), "{}", why.rule);
    }
    let straight = chosen("lean-4mm-0pt-loose1", Doubt::Stop);
    assert!(straight.is_ok(), "{:?}", straight.err());
}
