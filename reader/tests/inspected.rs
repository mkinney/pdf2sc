//! What must not be passed over as a number of an inspection (#366): the signs of the notes, the same letter at two sizes, and a circle
//! that an outline can be around. Original code, own made-up sheets.

mod common;

use common::drawn::{leader, length, round, sizes_of, strokes, two};
use common::{text, with};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Doubt, Sizes, Unit};

fn mark(number: &str, x: f64, y: f64) -> String {
    let half = 2.78 * number.len() as f64;
    round(x, y, if number.len() > 1 { 7.6 } else { 5.8 }) + &text(number, x - half, y - 3.5)
}

/// Turned to the left by a quarter: a size that is read from the right.
fn upright(content: &str) -> String {
    format!("q 0 1 -1 0 560 100 cm {content} Q\n")
}

/// Sizes of 100, 50, 40 and 20 that are read from below, and one of 30 that is read from the right.
fn plate() -> String {
    two()
        + &length("40", 60.0, 220.0, 80.0)
        + &leader("4X \\33020", 300.0, 200.0, 20.0)
        + &upright(&length("30", 20.0, 20.0, 60.0))
}

fn read(content: &str) -> Sizes {
    sizes_of(&with(content))
}

/// Beside the 40, the 30 in its own direction, and the 20.
const AT_40: [f64; 2] = [114.0, 226.5];
const AT_30: [f64; 2] = [66.0, 26.5];
const AT_20: [f64; 2] = [405.5, 200.0];

/// A sign of 4 x 8 in a circle.
fn signed(sign: &str, [x, y]: [f64; 2]) -> String {
    let path = |points: &[[f64; 2]]| {
        let one = |(k, p): (usize, &[f64; 2])| {
            let step = if k == 0 { 'm' } else { 'l' };
            format!("{} {} {step} ", x - 2.0 + p[0], y - 4.0 + p[1])
        };
        points.iter().enumerate().map(one).collect::<String>() + "S\n"
    };
    let e = [[4.0, 8.0], [0.0, 8.0], [0.0, 0.0], [4.0, 0.0]];
    let drawn = match sign {
        "E" => path(&e) + &path(&[[0.0, 4.0], [3.0, 4.0]]),
        "M" => path(&[[0.0, 0.0], [0.0, 8.0], [2.0, 4.0], [4.0, 8.0], [4.0, 0.0]]),
        digit => strokes(digit, x - 2.0, y - 4.0),
    };
    round(x, y, 6.5) + &drawn
}

/// An E at a level size and an E at an upright one are the same letter: these signs are no digits, and the sizes ask.
#[test]
fn the_same_letter_in_two_directions_is_no_number() {
    let signs = signed("E", AT_40) + &upright(&signed("E", AT_30)) + &signed("M", AT_20);
    let all = read(&(plate() + &signs));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
    let its = all.sizes.iter().find(|s| s.text.contains("40")).unwrap();
    assert!(!its.sure(), "{its:#?}");
}

/// Three numbers are known at an upright size too, whether they turn with it or stay level.
#[test]
fn drawn_digits_at_an_upright_size_are_numbers() {
    let turned = upright(&signed("4", AT_30));
    let level = signed("4", [560.0 - AT_30[1], 100.0 + AT_30[0]]);
    for own in [turned, level] {
        let signs = signed("3", AT_40) + &own + &signed("2", AT_20);
        let all = read(&(plate() + &signs));
        assert_eq!(all.numbered.len(), 3);
        assert!(all.numbered.iter().all(|n| n.number.is_empty()));
    }
}

/// The same digit in two circles, one a hair wider: 4 of 6.1 is 0.656 of the radius and 4 of 6.25 is 0.64, on two sides of a step.
#[test]
fn signs_that_differ_by_a_hair_are_the_same_sign() {
    let one = |r: f64, [x, y]: [f64; 2]| round(x, y, r) + &strokes("3", x - 2.0, y - 4.0);
    let signs = one(6.1, AT_40) + &one(6.25, AT_20) + &upright(&signed("4", AT_30));
    let all = read(&(plate() + &signs));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
}

/// These circles are the signs of the notes, and note 2 changes what its size means.
#[test]
fn notes_with_a_bare_number_have_their_signs_in_circles() {
    let one_text = text("1 BREAK EDGES", 300.0, 80.0) + &text("2 SIZE AFTER PLATING", 300.0, 60.0);
    let apart = text("1", 300.0, 80.0)
        + &text("BREAK EDGES", 320.0, 80.0)
        + &text("2", 300.0, 60.0)
        + &text("SIZE AFTER PLATING", 320.0, 60.0);
    let signs = mark("1", 113.0, 226.5) + &mark("2", 405.0, 200.0);
    for notes in [one_text, apart] {
        let all = read(&(plate() + &signs + &notes));
        assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
        let its = all.sizes.iter().find(|s| s.text.contains("40")).unwrap();
        assert!(!its.sure(), "{its:#?}");
    }
}

/// A count is no number of a note, and a list that ends before the circles do is another list.
#[test]
fn a_count_or_a_shorter_list_takes_no_number_away() {
    let signs = mark("1", 113.0, 226.5) + &mark("2", 405.0, 200.0);
    for note in ["2 HOLES EQUALLY SPACED", "1 BREAK EDGES"] {
        let all = read(&(plate() + &signs + &text(note, 300.0, 70.0)));
        assert_eq!(all.numbered.len(), 2, "{note}");
    }
}

/// A plate of 100 x 50 in a frame, with its sizes around it and one inside.
fn framed(more: &str) -> String {
    let plate = "60 200 200 100 re S 8 8 584 384 re S\n";
    let high = format!(
        "q 0 1 -1 0 330 200 cm {} Q\n",
        length("50", 0.0, 0.0, 100.0)
    );
    let inside = length("40", 80.0, 240.0, 80.0);
    let notes = text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    length("100", 60.0, 340.0, 200.0) + &high + &inside + &notes + plate + more
}

/// How many arcs the page has with the circles and without them.
fn arcs(content: &str) -> [usize; 2] {
    let mut page = with(content).read().unwrap();
    let sizes = page.sizes().unwrap();
    let all = page.arcs.len();
    page.without_numbers(&sizes.numbered);
    [all, page.arcs.len()]
}

/// The importer reads a page once more when its unit is a guess, and then the circles are out already. The number of one would be a size
/// without its circle, and the sizes beside a sign would lose their doubt.
#[test]
fn a_page_without_its_circles_still_has_their_numbers() {
    let signs = signed("3", AT_40) + &upright(&signed("4", AT_30)) + &signed("2", AT_20);
    for content in [
        framed(&mark("7", 106.0, 246.5)),
        framed(&mark("7", 180.0, 346.5)),
        plate() + &signs,
    ] {
        let mut page = with(&content).read().unwrap();
        let all = |page: &Page| {
            let chosen = [None, Some(Unit::Mm), Some(Unit::Inch)].map(|u| page.sizes_in(u));
            let guessed = [Unit::Mm, Unit::Inch].map(|u| page.sizes_guessed(u));
            format!("{:#?}", (chosen, guessed))
        };
        let sizes = page.sizes().unwrap();
        assert!(!sizes.numbered.is_empty(), "{content}");
        let before = all(&page);
        page.without_numbers(&sizes.numbered);
        assert!(before == all(&page), "{content}");
    }
}

/// The frame is around everything and is no outline. A circle in the plate can be a hole, wherever it stands there.
#[test]
fn only_a_circle_that_no_outline_can_be_around_is_outside() {
    // Beside the 100 above the view, and beside the 50 at its right.
    for [x, y] in [[180.0, 346.5], [323.0, 266.0]] {
        let all = read(&framed(&mark("7", x, y)));
        assert_eq!(all.numbered.len(), 1, "{x} {y}");
        assert!(all.numbered[0].outside, "{x} {y}");
        assert_eq!(arcs(&framed(&mark("7", x, y))), [1, 0]);
    }
    // On each side of the 40.
    for [x, y] in [[106.0, 246.5], [136.0, 246.5], [120.0, 259.0]] {
        let all = read(&framed(&mark("7", x, y)));
        assert_eq!(all.numbered.len(), 1, "{x} {y}");
        assert!(!all.numbered[0].outside, "{x} {y}");
        assert_eq!(arcs(&framed(&mark("7", x, y))), [1, 0]);
    }
}

/// All sizes are on one side of three of these edges, as they are of a frame. But a frame is near the edge of the page.
#[test]
fn an_edge_far_from_the_edge_of_the_page_is_no_frame() {
    let mark = mark("7", 323.0, 266.0);
    let all = read(&framed(&format!("{mark}40 100 340 258 re S\n")));
    assert_eq!(all.numbered.len(), 1);
    assert!(!all.numbered[0].outside);
}

/// A letter in a circle, such as M, changes what a size means: only the sizes beside such a sign are in doubt.
#[test]
fn a_size_with_an_unread_sign_beside_it_is_in_doubt() {
    let signs = signed("3", AT_40) + &upright(&signed("4", AT_30)) + &signed("2", AT_20);
    let all = read(&(plate() + &signs));
    for size in &all.sizes {
        let is_beside = ["40", "30", "20"].iter().any(|t| size.text.contains(t));
        let is_marked = size.doubts.contains(&Doubt::UnreadSign);
        assert_eq!(is_marked, is_beside, "{size:#?}");
    }
    // A number that was read is no such sign.
    let all = read(&(plate() + &mark("7", AT_40[0], AT_40[1])));
    assert_eq!(all.numbered.len(), 1);
    assert!(
        all.sizes
            .iter()
            .all(|s| !s.doubts.contains(&Doubt::UnreadSign))
    );
}
