//! Ends of a dimension line that stand on its way, and not where it stops: a short length whose line runs on to the number beside it
//! (#562), and a radius whose line runs from the middle of its arc through the end to the R (#587). What only looks like one stays
//! none: a small hole on a middle line, a section line, a leader, a hatched edge. Original code.

mod common;

use common::drawn::{one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes};
use std::f64::consts::FRAC_1_SQRT_2;

const R: f64 = 1.77;

/// How an end at a place is drawn; the third number is the way of its line, and the last one on which side of it an arrow has its back.
type End = (&'static str, fn([f64; 2], [f64; 2], f64) -> String);

fn slash([x, y]: [f64; 2], [u, v]: [f64; 2], _: f64) -> String {
    let (a, b) = (
        4.25 * (u - v) * FRAC_1_SQRT_2,
        4.25 * (u + v) * FRAC_1_SQRT_2,
    );
    format!("{} {} m {} {} l S\n", x - a, y - b, x + a, y + b)
}

fn open([x, y]: [f64; 2], [u, v]: [f64; 2], back: f64) -> String {
    let (a, b) = (x + 8.5 * back * u, y + 8.5 * back * v);
    let leg = |s: f64| format!("{} {} m {x} {y} l S\n", a - s * v, b + s * u);
    leg(1.5) + &leg(-1.5)
}

fn dot([x, y]: [f64; 2], _: [f64; 2], _: f64) -> String {
    round(x, y, R).replace("c S", "c f")
}

fn circle([x, y]: [f64; 2], _: [f64; 2], _: f64) -> String {
    round(x, y, R)
}

/// A filled bar at 45 degrees over a level line (#577).
fn thick([x, y]: [f64; 2], _: [f64; 2], _: f64) -> String {
    let at = |a: f64, b: f64| format!("{} {}", x + a, y + b);
    let (p, q) = (at(-3.6, -2.4), at(-2.4, -3.6));
    format!("{p} m {q} l {} l {} l h f\n", at(3.6, 2.4), at(2.4, 3.6))
}

/// Two strokes at a right angle (#578).
fn right_angled([x, y]: [f64; 2], _: [f64; 2], back: f64) -> String {
    let leg = |s: f64| format!("{} {} m {x} {y} l S\n", x + 4.0 * back, y + 4.0 * s);
    leg(1.0) + &leg(-1.0)
}

const ENDS: [End; 3] = [("slash", slash), ("open arrow", open), ("dot", dot)];
const CIRCLE: End = ("open circle", circle);

const LEVEL: [f64; 2] = [1.0, 0.0];

/// A level line with an end at each of these places, and a line across each from 30 below to 5.7 above. The line goes on 15 beyond.
fn row(at: &[f64], y: f64, (_, end): End) -> String {
    let (first, last) = (at[0], at[at.len() - 1]);
    let mut out = format!("{} {y} m {} {y} l S\n", first - 15.0, last + 15.0);
    for x in at {
        let back = if *x == first { -1.0 } else { 1.0 };
        out += &end([*x, y], LEVEL, back);
        out += &format!("{x} {} m {x} {} l S\n", y - 30.0, y + 5.7);
    }
    out
}

fn is_from_to(size: &Size, from: f64, to: f64) -> bool {
    let mut at: Vec<f64> = size.points.iter().map(|p| p[0]).collect();
    at.sort_by(f64::total_cmp);
    matches!(at[..], [a, b] if (a - from).abs() < 0.1 && (b - to).abs() < 0.1)
}

/// Sure, but for the strokes of an open arrow close to its number, which are still taken for a sign that nobody can read (#626).
fn is_told(size: &Size, what: &str) -> bool {
    let is_sign = |d: &Doubt| *d == Doubt::OddSign && what == "open arrow";
    size.doubts.iter().all(is_sign)
}

fn has_no_line(all: &Sizes, number: &str) -> bool {
    let mut sizes = all.sizes.iter().filter(|s| s.text == number);
    sizes.all(|s| s.points.is_empty())
}

/// 20 points are 10 mm on this sheet.
#[test]
fn a_short_length_has_its_number_beside_the_line() {
    for end in ENDS {
        for x in [137.0, 74.0] {
            let all = read(&(row(&[100.0, 120.0], 200.0, end) + &text("10", x, 196.5)));
            others_are_sure(&all);
            let size = one(&all, "10");
            assert_eq!((size.kind, size.value), (Kind::Length, Some(10.0)));
            let is = is_told(size, end.0) && is_from_to(size, 100.0, 120.0);
            assert!(is, "{}, {x}: {size:?}", end.0);
        }
    }
}

/// The 9 of the block in #562: its line ends under the number.
#[test]
fn the_nine_of_the_block_is_read() {
    for end in ENDS {
        let all = read(&(row(&[100.0, 118.0], 200.0, end) + &text("9", 130.0, 196.5)));
        let size = one(&all, "9");
        let is = is_told(size, end.0) && is_from_to(size, 100.0, 118.0);
        assert!(is, "{}: {size:?}", end.0);
    }
}

/// The number can also stand over the piece that goes on.
#[test]
fn a_short_length_has_its_number_over_the_end_of_the_line() {
    for end in ENDS {
        let line = "135 200 m 150 200 l S\n";
        let all = read(&(row(&[100.0, 120.0], 200.0, end) + line + &text("10", 138.0, 203.0)));
        let size = one(&all, "10");
        assert!(is_from_to(size, 100.0, 120.0), "{}: {size:?}", end.0);
    }
}

/// It can stand between the ends too, where there is just room for it, and the line still goes on over both.
#[test]
fn a_short_length_has_its_number_between_the_ends() {
    for end in ENDS {
        let all = read(&(row(&[100.0, 120.0], 200.0, end) + &text("10", 104.5, 203.0)));
        let size = one(&all, "10");
        let is = size.fits == Some(true) && is_from_to(size, 100.0, 120.0);
        assert!(is, "{}: {size:?}", end.0);
        // Beside the middle it belongs to something else.
        let all = read(&(row(&[100.0, 140.0], 200.0, end) + &text("20", 97.0, 203.0)));
        assert!(has_no_line(&all, "20"), "{}: {all:#?}", end.0);
    }
}

/// An upright length, whose number is turned with it.
#[test]
fn an_upright_short_length_is_read() {
    for (what, end) in ENDS {
        let way = [0.0, 1.0];
        let mut sheet = String::from("200 165 m 200 215 l S\n");
        for (y, back) in [(180.0, -1.0), (200.0, 1.0)] {
            sheet += &end([200.0, y], way, back);
            sheet += &format!("230 {y} m 194 {y} l S\n");
        }
        sheet += "BT /F1 10 Tf 0 1 -1 0 203.5 217 Tm (10) Tj ET\n";
        let all = read(&sheet);
        let size = one(&all, "10");
        let is = is_told(size, what) && size.fits == Some(true) && size.points.len() == 2;
        assert!(is, "{what}: {size:?}");
    }
}

/// Two short sizes in one row, whose line is drawn once. None of them goes over the end between the two.
#[test]
fn a_row_of_two_short_lengths_keeps_them_apart() {
    for end in [ENDS[0], ENDS[2]] {
        let words = text("10", 157.0, 196.5) + &text("10", 105.0, 203.0);
        let all = read(&(row(&[100.0, 120.0, 140.0], 200.0, end) + &words));
        let found: Vec<&Size> = all.sizes.iter().filter(|s| s.text == "10").collect();
        let is = |from: f64| found.iter().any(|s| is_from_to(s, from, from + 20.0));
        assert!(
            found.len() == 2 && is(100.0) && is(120.0),
            "{}: {found:#?}",
            end.0
        );
    }
}

/// An end that nothing goes through takes the whole row with it: else the number would get the length of two sizes.
#[test]
fn a_refused_end_takes_its_row_with_it() {
    for end in [ENDS[0], ENDS[2]] {
        let sheet = row(&[100.0, 120.0, 140.0], 200.0, end);
        let sheet = sheet.replace("120 170 m 120 205.7 l S\n", "");
        let all = read(&(sheet + &text("20", 157.0, 196.5)));
        assert!(has_no_line(&all, "20"), "{}: {all:#?}", end.0);
    }
}

/// So does one of another kind, as a dot between two slashes.
#[test]
fn an_end_of_another_kind_between_two_takes_them_with_it() {
    let wide: [End; 2] = [
        ("thick slash", thick),
        ("arrow of 90 degrees", right_angled),
    ];
    let mixed = [(ENDS[0], ENDS[2]), (ENDS[2], ENDS[0]), (ENDS[0], CIRCLE)];
    let with_wide = wide.map(|inner| (ENDS[0], inner));
    for (outer, inner) in mixed.into_iter().chain(with_wide) {
        let sheet = row(&[100.0, 140.0], 200.0, outer) + &inner.1([120.0, 200.0], LEVEL, 1.0);
        let all = read(&(sheet + "120 170 m 120 205.7 l S\n" + &text("20", 157.0, 196.5)));
        assert!(has_no_line(&all, "20"), "{}: {all:#?}", inner.0);
    }
}

/// The ends of two rows that stop at one extension line are theirs, also when a number stands at the end of that line.
#[test]
fn the_ends_of_other_lines_are_none_of_an_extension_line() {
    let mut sheet = String::from("200 150 m 200 220 l S\n");
    for y in [180.0, 200.0] {
        sheet += &format!(
            "200 {y} m 280 {y} l S\n280 {} m 280 {} l S\n",
            y - 9.0,
            y + 9.0
        );
        sheet += &(slash([200.0, y], LEVEL, 1.0) + &slash([280.0, y], LEVEL, 1.0));
    }
    sheet += "BT /F1 10 Tf 0 1 -1 0 203.5 222 Tm (10) Tj ET\n";
    let all = read(&sheet);
    assert!(has_no_line(&all, "10"), "{all:#?}");
}

/// A sheet with very many short strokes keeps its other sizes, and this one.
#[test]
fn many_short_strokes_cost_no_size() {
    let mut sheet = row(&[100.0, 120.0], 200.0, ENDS[0]) + &text("10", 137.0, 196.5);
    for i in 0..6000 {
        let (x, y) = (
            220.0 + 4.0 * f64::from(i % 90),
            80.0 + 3.0 * f64::from(i / 90),
        );
        sheet += &format!("{x} {y} m {} {} l S\n", x + 2.0, y + 2.0);
    }
    let all = read(&sheet);
    assert!(
        is_from_to(one(&all, "10"), 100.0, 120.0),
        "{:?}",
        one(&all, "10")
    );
}

/// Two rows over each other share an extension line, which goes through an end of each: it is no dimension line.
#[test]
fn an_extension_line_through_two_rows_is_no_size() {
    for end in ENDS {
        let mut sheet = String::new();
        for y in [200.0, 222.7] {
            sheet += &(row(&[100.0, 120.0], y, end) + &text("10", 137.0, y - 3.5));
        }
        let all = read(&sheet);
        let found: Vec<&Size> = all.sizes.iter().filter(|s| s.text == "10").collect();
        assert_eq!(found.len(), 2, "{}: {all:#?}", end.0);
        for s in found {
            assert!(is_from_to(s, 100.0, 120.0), "{}: {s:?}", end.0);
            assert!((s.points[0][1] - s.points[1][1]).abs() < 0.1, "{s:?}");
        }
    }
}

/// A number between the ends of two lines can belong to each of them: it gets a mark.
#[test]
fn a_number_between_two_lines_is_marked() {
    for end in ENDS {
        let first = row(&[100.0, 120.0], 200.0, end);
        let next = row(&[166.0, 186.0], 200.0, end);
        let all = read(&(first + &next + &text("10", 137.5, 196.5)));
        let size = one(&all, "10");
        assert!(!size.sure(), "{}: {size:?}", end.0);
    }
}

/// A plate with a round corner of 15 mm, and the line of its R from the middle of the corner to the number. `back`: where an arrow has
/// its back.
fn corner(said: &str, (_, end): End, back: f64) -> String {
    let k = 30.0 * 0.5523;
    let (x, y, s) = (300.0, 200.0, FRAC_1_SQRT_2);
    let mut out = format!("{} {y} m {} {} ", x + 30.0, x + 30.0, y + k);
    out += &format!("{} {} {x} {} c S\n", x + k, y + 30.0, y + 30.0);
    out += "300 230 m 220 230 l S\n330 200 m 330 120 l S\n";
    let tip = [x + 30.0 * s, y + 30.0 * s];
    let far = [x + 70.0 * s, y + 70.0 * s];
    out += &format!("{x} {y} m {} {} l S\n", far[0], far[1]);
    out + &end(tip, [s, s], back) + &text(said, far[0] + 3.0, far[1] - 3.5)
}

fn is_at_the_corner(size: &Size) -> bool {
    let is_on = |p: &[f64; 2]| ((p[0] - 300.0).hypot(p[1] - 200.0) - 30.0).abs() < 0.1;
    size.kind == Kind::Radius && size.points.len() == 3 && size.points.iter().all(is_on)
}

#[test]
fn a_radius_has_its_line_from_the_middle_through_the_end() {
    for end in [ENDS[0], ENDS[1], ENDS[2], CIRCLE] {
        for back in [-1.0, 1.0] {
            let all = read(&corner("R15", end, back));
            others_are_sure(&all);
            let size = one(&all, "R15");
            let is = size.sure() && size.fits == Some(true) && is_at_the_corner(size);
            assert!(is, "{}, {back}: {size:?}", end.0);
        }
    }
}

/// Without an R, or from a place that is not the middle of the arc, it is a line over an edge.
#[test]
fn only_an_r_and_the_middle_make_it_a_radius() {
    for end in [ENDS[0], ENDS[1], ENDS[2], CIRCLE] {
        let all = read(&corner("15", end, -1.0));
        assert_eq!(all.arrows.len(), read("").arrows.len(), "{}", end.0);
        assert!(has_no_line(&all, "15"), "{}: {all:#?}", end.0);
        let moved = corner("R15", end, -1.0).replace("300 200 m ", "306 206 m ");
        let all = read(&moved);
        assert!(has_no_line(&all, "R15"), "{}: {all:#?}", end.0);
    }
}

/// Small holes on a round, with a line from its middle through one of them: the R of that hole is not the one of the round.
#[test]
fn a_small_hole_on_a_round_is_no_end_of_a_radius() {
    let s = FRAC_1_SQRT_2;
    let middle = |x: f64, y: f64| {
        format!(
            "[6 2 1 2] 0 d\n{} {y} m {} {y} l S\n[] 0 d\n",
            x - 4.0,
            x + 4.0
        )
    };
    let at = [300.0 + 30.0 * s, 200.0 + 30.0 * s];
    let more = [
        round(300.0 + 30.0 * 0.966, 200.0 + 30.0 * 0.2588, R),
        middle(at[0], at[1]),
    ];
    let full = middle(at[0], at[1]).replace("[6 2 1 2]", "[]");
    for sign in more.into_iter().chain([full]) {
        let all = read(&(corner("R1", CIRCLE, -1.0) + &sign));
        assert!(has_no_line(&all, "R1"), "{sign}: {:?}", one(&all, "R1"));
    }
}

/// Two small holes on a middle line, and a line of a row from a zero with its number at the end: neither is a length.
#[test]
fn small_holes_on_a_line_are_no_ends() {
    for dash in ["[6 2 1 2] 0 d\n", ""] {
        let holes = row(&[100.0, 120.0], 200.0, CIRCLE);
        let all = read(&(format!("{dash}{holes}[] 0 d\n") + &text("35", 137.0, 196.5)));
        others_are_sure(&all);
        assert!(has_no_line(&all, "35"), "{all:#?}");
    }
    // The same with slashes, when only the line itself is a middle line.
    let marks = row(&[100.0, 120.0], 200.0, ENDS[0]).replacen("l S\n", "l S\n[] 0 d\n", 1);
    let all = read(&(format!("[12 2 2 2] 0 d\n{marks}") + &text("10", 137.0, 196.5)));
    assert!(has_no_line(&all, "10"), "a middle line: {all:#?}");
}

/// The ends of a section line have letters, and the line of a leader has one end only.
#[test]
fn a_section_line_and_a_leader_are_no_lengths() {
    for end in ENDS {
        let plain = read("").arrows.len();
        let all = read(&(row(&[100.0, 120.0], 200.0, end) + &text("A", 137.0, 196.5)));
        assert_eq!(all.arrows.len(), plain, "{}: {:?}", end.0, all.arrows);
        let all = read(&(row(&[100.0], 200.0, end) + &text("10", 117.0, 196.5)));
        assert!(has_no_line(&all, "10"), "{}: {all:#?}", end.0);
    }
}

/// The strokes of a hatch stand on the edge that they end at, or go over it without another line there.
#[test]
fn a_hatched_edge_is_no_row_of_slashes() {
    for shift in [0.0, 3.0] {
        let mut out = String::from("85 200 m 155 200 l S\n");
        for i in 0..8 {
            let x = 90.0 + 8.0 * f64::from(i) - shift;
            let y = 200.0 - shift;
            out += &format!("{x} {y} m {} {} l S\n", x + 6.0, y + 6.0);
        }
        let all = read(&(out + "94 170 m 94 206 l S\n" + &text("10", 157.0, 196.5)));
        assert!(has_no_line(&all, "10"), "{shift}: {all:#?}");
        others_are_sure(&all);
    }
}
