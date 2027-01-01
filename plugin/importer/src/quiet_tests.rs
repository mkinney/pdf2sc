//! A red row is about the part (#358): what is known for a sign of the sheet has none, and a line or a shape that nobody can place has
//! one, also when it looks like a sign or stands beside one. Original code.

use crate::open;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from, sheet};

/// The red rows of the shop sheet with this on it.
fn red(more: &str) -> Vec<String> {
    red_on(sheet(), more)
}

fn red_on(sheet: Vec<u8>, more: &str) -> Vec<String> {
    let bytes = onto(sheet, more);
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let report = open(bytes, "x.pdf", MODEL, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items").iter();
    let red = items.filter(|i| i["severity"] == "dropped");
    red.map(|i| i["title"].as_str().expect("words").to_string())
        .collect()
}

/// Thin lines from each place to the next one, on the paper: from below.
fn path(corners: &[[f64; 2]], end: &str) -> String {
    let mut out = "\n0.5 w [] 0 d".to_string();
    for (i, [x, y]) in corners.iter().enumerate() {
        out += &format!(" {x} {y} {}", if i == 0 { "m" } else { "l" });
    }
    format!("{out} {end}")
}

fn boxed([x0, y0, x1, y1]: [f64; 4]) -> String {
    path(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], "s")
}

const EDGE: &str = "Compare 1 line beside the views: is it an edge of the part?";
const VIEW: &str = "Compare 1 closed shape beside the views: is it a view of the part?";

#[test]
fn a_sign_of_the_sheet_has_no_red_row() {
    assert!(red("").is_empty(), "{:#?}", red(""));
    let stamp = text("CHECKED", 0) + &boxed([36.0, 76.0, 80.0, 90.0]);
    assert!(red(&stamp).is_empty(), "{:#?}", red(&stamp));
    let letter = text("B", 0);
    let revision = letter + &path(&[[32.0, 77.0], [53.0, 77.0], [42.5, 95.2]], "s");
    assert!(red(&revision).is_empty(), "{:#?}", red(&revision));
}

/// The hard line of the issue: what was not used stays to be seen.
#[test]
fn a_loose_edge_and_another_view_stay_red() {
    let edge = path(&[[40.0, 50.0], [90.0, 50.0]], "S");
    assert_eq!(red(&edge), [EDGE]);
    let view = boxed([40.0, 40.0, 90.0, 90.0]);
    assert_eq!(red(&view), [VIEW]);
    let both = red(&(edge + &boxed([40.0, 60.0, 90.0, 95.0])));
    assert_eq!(both, [VIEW, EDGE]);
}

/// A sign takes nothing with it that only stands beside it or looks like it.
#[test]
fn what_looks_like_a_sign_stays_red() {
    let stamp = text("CHECKED", 0) + &boxed([36.0, 76.0, 80.0, 90.0]);
    let edge = path(&[[40.0, 50.0], [90.0, 50.0]], "S");
    assert_eq!(red(&(stamp.clone() + &edge)), [EDGE]);
    let view = boxed([36.0, 36.0, 86.0, 66.0]);
    assert_eq!(red(&(stamp + &view)), [VIEW]);
    let words_in_a_view = text("CHECKED", 0) + &boxed([36.0, 50.0, 100.0, 110.0]);
    assert_eq!(red(&words_in_a_view), [VIEW]);
    let wedge = text("B", 0) + &path(&[[36.0, 77.0], [86.0, 77.0], [36.0, 92.0]], "s");
    assert_eq!(red(&wedge), [VIEW]);
}

/// A size of this many points across, above a shape in the empty corner: its extension lines begin 3 points from it.
fn wide(x0: f64, x1: f64, top: f64) -> String {
    let (from, to, at) = (top + 3.0, top + 26.0, top + 22.0);
    let line = |a: [f64; 2], b: [f64; 2]| path(&[a, b], "S");
    let head = |x: f64, way: f64| {
        let back = x + 7.0 * way;
        path(&[[x, at], [back, at + 1.2], [back, at - 1.2]], "h f")
    };
    line([x0, from], [x0, to])
        + &line([x1, from], [x1, to])
        + &line([x0, at], [x1, at])
        + &(head(x0, 1.0) + &head(x1, -1.0))
}

/// A view with a word in it looks like a stamp, and is one only when nothing is measured at it.
#[test]
fn a_view_that_looks_like_a_stamp_stays_red_when_it_is_measured() {
    let stamp = text("CHECKED", 2) + &boxed([36.0, 48.0, 80.0, 62.0]);
    assert!(red(&stamp).is_empty(), "{:#?}", red(&stamp));
    let measured = red(&(stamp + &wide(36.0, 80.0, 62.0)));
    assert!(measured.contains(&VIEW.to_string()), "{measured:#?}");
}

fn ring([x, y]: [f64; 2], r: f64) -> String {
    let k = 0.5523 * r;
    let mut out = format!("\n0.5 w [] 0 d {} {y} m", x + r);
    for [a, b] in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
        // From this side a quarter to the next one.
        let (from, to) = ([x + r * a, y + r * b], [x - r * b, y + r * a]);
        out += &format!(
            " {} {} {} {} {} {} c",
            from[0] - k * b,
            from[1] + k * a,
            to[0] + k * a,
            to[1] + k * b,
            to[0],
            to[1]
        );
    }
    out + " s"
}

/// What stands beside the sign of the projection, between its long centre lines, does not go with it.
#[test]
fn a_shape_beside_the_sign_of_the_projection_stays_red() {
    let at = [900.0, 500.0];
    let to = |u: f64, v: f64| [at[0] + u, at[1] + v];
    let cone = [to(16.0, -4.0), to(36.0, -8.0), to(36.0, 8.0), to(16.0, 4.0)];
    let sign = ring(at, 4.0) + &ring(at, 8.0) + &path(&cone, "s");
    let short = path(&[to(-12.0, 0.0), to(40.0, 0.0)], "S");
    let alone = red(&(sign.clone() + &short));
    assert!(alone.is_empty(), "{alone:#?}");
    let long = path(&[to(-200.0, 0.0), to(200.0, 0.0)], "S")
        + &path(&[to(0.0, -200.0), to(0.0, 200.0)], "S");
    let shape = path(&[to(70.0, 3.0), to(100.0, 3.0), to(70.0, 40.0)], "s");
    let all = red(&(sign + &long + &shape));
    assert!(all.contains(&VIEW.to_string()), "{all:#?}");
    assert!(all.iter().any(|r| r.contains("2 lines")), "{all:#?}");
}

/// The shop sheet with thinner lines of its frame: its own are as wide as the edges of the part.
fn thin() -> Vec<u8> {
    let mut thin = sheet();
    let pen = b"1.0 w [] 0 d 24.000 24.000 m";
    let from = thin.windows(pen.len()).position(|w| w == pen);
    for i in from.expect("its frame")..thin.len() - 5 {
        if thin[i..].starts_with(b"1.0 w") {
            thin[i..i + 3].copy_from_slice(b"0.7");
        }
    }
    thin
}

/// Views with this text in them, at each place of the title block and of the frame, in lines of each width.
fn hang_with(word: &str) {
    let thin = thin();
    for (place, at) in [
        ("on top", [980.0, 143.0, 1040.0, 185.0]),
        ("on top, at its left end", [950.0, 143.0, 1010.0, 185.0]),
        ("on top, at the frame", [1140.0, 143.0, 1200.0, 185.0]),
        ("at its left side", [905.0, 50.0, 950.0, 80.0]),
        ("at its left side, on the frame", [905.0, 24.0, 950.0, 60.0]),
        ("at the left side of the frame", [24.0, 440.0, 70.0, 500.0]),
        ("at its right side", [1150.0, 440.0, 1200.0, 500.0]),
        ("below its upper side", [500.0, 720.0, 560.0, 768.0]),
        ("below the frame", [500.0, 3.0, 560.0, 24.0]),
    ] {
        let [x, y] = [at[0] + 6.0, (at[1] + at[3]) / 2.0 - 3.0];
        let words = format!("\nBT /F1 8 Tf 1 0 0 1 {x} {y} Tm ({word}) Tj ET");
        let view = boxed(at) + &words;
        let wide = view.replace("0.5 w", "1.0 w");
        for (how, all) in [
            ("thin", red_on(thin.clone(), &view)),
            ("thin on wide", red(&view)),
            ("wide", red(&wide)),
        ] {
            let is_told = all.iter().any(|r| r.contains("closed shape"));
            assert!(is_told, "{place}, {how}, {word}: {all:#?}");
        }
    }
}

/// A text of a view proves nothing about it: the lines of a view that hangs on the block make the block larger for the reader, so that
/// its text is one of the title block.
#[test]
fn a_view_with_a_word_that_hangs_on_the_title_block_or_the_frame_stays_red() {
    hang_with("COVER");
}

#[test]
fn a_view_with_a_number_that_hangs_on_the_title_block_or_the_frame_stays_red() {
    hang_with("12");
}

#[test]
fn a_view_with_a_letter_that_hangs_on_the_title_block_or_the_frame_stays_red() {
    hang_with("A");
}

/// The shop sheet has a frame, and in its lower right corner a title block from 950 on and up to 143. What touches it is one shape with it
/// and with the frame.
#[test]
fn a_view_that_hangs_on_the_title_block_stays_red() {
    let thin = thin();
    assert!(red_on(thin.clone(), "").is_empty());
    let slanted = path(&[[980.0, 143.0], [1010.0, 185.0], [1040.0, 143.0]], "S");
    let level = |[x0, x1]: [f64; 2]| {
        let corners = [[x0, 143.0], [x0, 185.0], [x1, 185.0], [x1, 143.0]];
        path(&corners, "S")
    };
    let on_top = level([980.0, 1040.0]);
    let of_two = level([980.0, 1040.0]) + &path(&[[1010.0, 143.0], [1010.0, 185.0]], "S");
    let at_the_side = [[950.0, 80.0], [925.0, 80.0], [925.0, 50.0], [950.0, 50.0]];
    let at_the_side = path(&at_the_side, "S");
    let on_the_frame = [[24.0, 500.0], [70.0, 500.0], [70.0, 440.0], [24.0, 440.0]];
    let on_the_frame = path(&on_the_frame, "S");
    for view in [slanted, on_top, of_two, at_the_side, on_the_frame] {
        assert_eq!(red_on(thin.clone(), &view), [VIEW], "{view}");
        assert!(!red(&view).is_empty(), "{view}");
        let wide = view.replace("0.5 w", "1.0 w");
        assert_eq!(red(&wide), [VIEW], "{wide}");
    }
    // One more row of the block, with a text or without one.
    let row = level([950.0, 1200.0]) + &path(&[[1075.0, 143.0], [1075.0, 185.0]], "S");
    assert!(red(&row).is_empty(), "{:#?}", red(&row));
    let both = red_on(thin, &row);
    assert!(both.is_empty(), "{both:#?}");
}

/// The cell of a title block in which only the sign of the projection stands is known by it, and the same cell without it is not.
#[test]
fn the_sign_of_the_projection_makes_a_cell_of_the_title_block() {
    let cell = [
        [950.0, 143.0],
        [950.0, 185.0],
        [1200.0, 185.0],
        [1200.0, 143.0],
    ];
    let cell = path(&cell, "S");
    assert_eq!(red(&cell), [VIEW]);
    let to = |u: f64, v: f64| [1100.0 + u, 164.0 + v];
    let cone = [to(16.0, -4.0), to(36.0, -8.0), to(36.0, 8.0), to(16.0, 4.0)];
    let sign = ring(to(0.0, 0.0), 4.0) + &ring(to(0.0, 0.0), 8.0) + &path(&cone, "s");
    let with = red(&(cell + &sign));
    assert!(with.is_empty(), "{with:#?}");
}

/// The name of the part begins with CHECK, and the first line says why.
#[test]
fn the_first_line_says_why_the_name_says_check() {
    let read = crate::unit_tests::read_in("forms-fractions", None).expect("read");
    let made = crate::tried::tried(read, crate::tried::Answers::default(), &[]).1;
    let mut made = made.expect("tried");
    assert_eq!(made.guesses.why(&made.built, None), None);
    let row = "All its lines are equally wide: not each one was compared";
    made.guesses.unproved = vec![[row.into(), row.into()]];
    let why = made.guesses.why(&made.built, None).expect("a reason");
    assert_eq!(why, "not all of it could be held against the drawing");
    made.guesses.unproved.clear();
    made.built.can_be_edge = true;
    let why = made.guesses.why(&made.built, None).expect("a reason");
    assert_eq!(why, "a line inside of a view can be an edge that it lacks");
    made.guesses.lacks = true;
    let why = made.guesses.why(&made.built, None).expect("a reason");
    assert!(why.ends_with(", and more below"), "{why}");
    let mut report = crate::report::Report::of_a_file();
    report.part(&made);
    let line = report.json()["summary"].to_string();
    let is = "The part is built, but check it: a text asks for a shape that it does not have";
    assert!(line.contains(is), "{line}");
    // What was assumed about the whole sheet is said in the words of its row.
    let mut read = crate::unit_tests::read_in("forms-fractions", None).expect("read");
    crate::one_pen::mark(&mut read, 3, false);
    let made = crate::tried::tried(read, crate::tried::Answers::default(), &[]).1;
    let made = made.expect("tried");
    let mut report = crate::report::Report::of_a_file();
    report.part(&made);
    let line = report.json()["summary"].to_string();
    let is = "check it. Assumed: the lines that end with an arrow are no edges of the part.";
    assert!(line.contains(is), "{line}");
}
