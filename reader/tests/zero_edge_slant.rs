//! Lines of a row from a zero edge whose slant begins at the hole or at the edge itself (#533): the place of the number is where its line
//! ends at the part. The same with whole parts: tests/sheets/slant_first.py. Original code.

mod common;

use common::drawn::{one, round};
use common::zero::{LEFT, LOW, above, at, left, plate, read_in, row, side};
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit};

/// The hole of 6 points that is 60 from the left end and 40 above the lower edge.
const HOLE: [f64; 2] = [60.0, 40.0];
const R: f64 = 6.0;
/// The lower edge of the plate on the page, y down.
const DOWN: f64 = 400.0 - LOW;

/// A plate of 100 x 50 mm with the hole, both rows, and what else is drawn.
fn sheet(above: &[(&str, f64)], left: &[(&str, f64)], more: &str) -> Sizes {
    let hole = round(LEFT + HOLE[0], LOW + HOLE[1], R);
    let view = plate(LEFT, LOW, 200.0, 100.0) + &hole;
    read_in(Unit::Mm, &(view + &row(above) + &side(left) + more))
}

const ROW: [(&str, f64); 3] = [("0", 0.0), ("80", 160.0), ("100", 200.0)];
const SIDE: [(&str, f64); 3] = [("0", 0.0), ("35", 70.0), ("50", 100.0)];

type Path = Vec<[f64; 2]>;

/// Lines from the hole at (0, 0) to a number `far` away that stands `s` beside it: along the line, and across.
fn ways(far: f64, s: f64) -> Vec<(&'static str, Path)> {
    let bend = far - 24.0;
    let long = bend.hypot(s);
    let on = |d: f64| [bend * d / long, s * d / long];
    let end = [[bend, s], [far, s]];
    let and = |first: &[[f64; 2]]| [first, &end].concat();
    let two = vec![
        [0.0, 0.0],
        [8.0, -s],
        [bend - 12.0, -s],
        [bend, s],
        [far, s],
    ];
    vec![
        ("from the middle", and(&[[0.0, 0.0]])),
        ("from the rim", and(&[on(R)])),
        ("before the rim", and(&[on(R + 4.0)])),
        ("from the point level with the middle", and(&[[R, 0.0]])),
        ("in two pieces", and(&[[0.0, 0.0], on(long / 2.0)])),
        ("a level piece first", and(&[[0.0, 0.0], [R, 0.0]])),
        ("short", vec![[0.0, 0.0], [8.0, s], [far, s]]),
        ("steep", vec![[0.0, 0.0], [1.5, s], [far, s]]),
        ("two slants", two),
    ]
}

#[test]
fn a_slant_that_begins_at_the_hole_leads_to_the_place() {
    for s in [9.0, 4.0, -4.0, -9.0] {
        for (name, points) in ways(94.0, s) {
            let up = points.iter().map(|[u, v]| [HOLE[0] + v, u - 60.0]);
            let all = sheet(&ROW, &SIDE, &above("30", &up.collect::<Path>()));
            let size = at(&all, "30", 0, [LEFT, LEFT + 60.0]);
            assert!(size.sure(), "{name} {s}: {size:?}");

            let level = points.iter().map(|[u, v]| [HOLE[0] - u, HOLE[1] + v]);
            let all = sheet(&ROW, &SIDE, &left("20", &level.collect::<Path>()));
            let size = at(&all, "20", 1, [DOWN, DOWN - 40.0]);
            assert!(size.sure(), "{name} {s}: {size:?}");
        }
    }
}

#[test]
fn the_lines_of_both_rows_begin_in_the_middle_of_one_hole() {
    for bent in [9.0, -9.0] {
        for other in [0.0, 9.0] {
            let up = [[60.0, -60.0], [60.0 + other, 10.0], [60.0 + other, 34.0]];
            let level = [[60.0, 40.0], [-10.0, 40.0 + bent], [-34.0, 40.0 + bent]];
            let all = sheet(&ROW, &SIDE, &(above("30", &up) + &left("20", &level)));
            assert!(at(&all, "30", 0, [LEFT, LEFT + 60.0]).sure(), "{all:#?}");
            assert!(at(&all, "20", 1, [DOWN, DOWN - 40.0]).sure(), "{all:#?}");
        }
    }
}

/// Where the holes of a fan are: three of them 8 points apart.
const FAN: [f64; 3] = [24.0, 32.0, 40.0];

/// The lines of the second and the third one lead 8 and 16 points aside, so each ends level with the next hole or beyond it. `says`: what
/// stands at them.
fn fan(says: [&str; 3], side: &[(&str, f64)]) -> Sizes {
    let mut more = String::new();
    for (i, (said, y)) in says.into_iter().zip(FAN).enumerate() {
        let (x, end) = (100.0 + 40.0 * i as f64, y + 8.0 * i as f64);
        more += &round(LEFT + x, LOW + y, 3.0);
        more += &left(said, &[[x, y], [-10.0, end], [-34.0, end]]);
    }
    sheet(&ROW, side, &more)
}

#[test]
fn each_number_of_a_fan_keeps_its_own_place() {
    let all = fan(["12", "16", "20"], &SIDE);
    for (text, y) in ["12", "16", "20"].into_iter().zip(FAN) {
        assert!(at(&all, text, 1, [DOWN, DOWN - y]).sure(), "{all:#?}");
    }
}

#[test]
fn a_fan_says_where_its_zero_is_by_the_ends_at_the_part() {
    let all = fan(["12", "16", "20"], &SIDE[1..]);
    for (text, y) in ["12", "16", "20"].into_iter().zip(FAN) {
        let size = at(&all, text, 1, [DOWN, DOWN - y]);
        assert!(size.doubts.contains(&Doubt::ZeroPlaced), "{size:?}");
    }
}

#[test]
fn a_number_that_fits_only_where_its_line_bends_asks() {
    // The line of the second one leads to 16 and bends at the height of 20, where the third hole is.
    let all = fan(["12", "20", "28"], &SIDE);
    for text in ["20", "28"] {
        let size = one(&all, text);
        assert!(size.doubts.contains(&Doubt::OnlyBend), "{size:?}");
        assert!(!size.sure(), "{size:?}");
    }
    assert!(one(&all, "12").sure(), "{all:#?}");
}

#[test]
fn a_slant_at_a_corner_or_a_little_before_it() {
    // At the corner, before it, and beside it but level with the edge.
    for [u, v] in [[0.0, 0.0], [-4.0, 2.0], [-3.0, 0.0]] {
        for (said, y) in [("50", 100.0), ("0", 0.0)] {
            let line = [[u, y + v], [-14.0, y + 7.0], [-34.0, y + 7.0]];
            let others = SIDE.into_iter().filter(|n| n.0 != said);
            let others: Vec<(&str, f64)> = others.collect();
            let all = sheet(&ROW, &others, &left(said, &line));
            for (text, long) in [("50", 100.0), ("35", 70.0)] {
                let size = at(&all, text, 1, [DOWN, DOWN - long]);
                assert!(size.sure(), "{said} {u} {v}: {size:?}");
            }
        }
    }
}

/// A line of the part between two points, counted from the lower left corner.
fn edge(a: [f64; 2], b: [f64; 2]) -> String {
    let [[a, b], [c, d]] = [a, b].map(|p| [LEFT + p[0], LOW + p[1]]);
    format!("{a} {b} m {c} {d} l S\n")
}

#[test]
fn a_slanted_line_of_the_part_is_no_piece_of_a_line_that_touches_it() {
    let slanted = edge([60.0, 100.0], [75.0, 80.0]);
    let top = edge([0.0, 100.0], [60.0, 100.0]);
    let through = edge([0.0, 100.0], [200.0, 100.0]);
    let down = edge([60.0, 100.0], [60.0, 60.0]) + &edge([60.0, 60.0], [75.0, 40.0]);
    // A round corner that ends where the slanted side begins.
    let (x, y) = (LEFT + 60.0, LOW + 100.0);
    let (a, b) = (x - 10.0, y - 10.0);
    let bow = format!("{x} {y} m {} {y} {a} {} {a} {b} c S\n", x - 5.52, y - 4.48);
    for (name, more) in [
        ("a cut corner", top.clone() + &slanted),
        ("a hatch", through + &slanted),
        ("an edge in the same way", top + &down),
        ("a round corner", bow + &slanted),
    ] {
        let line = above("30", &[[60.0, 0.0], [60.0, 34.0]]);
        let all = read_in(Unit::Mm, &(row(&ROW) + &side(&SIDE) + &more + &line));
        let size = at(&all, "30", 0, [LEFT, LEFT + 60.0]);
        assert!(size.sure(), "{name}: {size:?}");
    }
}

/// A plate of 200 x 100 points through these upper corners, and a straight line that ends `gap` before its left side, at the height `y`.
fn cut_plate(top: &[[f64; 2]], said: &str, y: f64, gap: f64) -> Sizes {
    let corners = [&[[0.0, 0.0]], top, &[[200.0, 0.0], [0.0, 0.0]]].concat();
    let sides = corners.windows(2).map(|w| edge(w[0], w[1]));
    let touches = left(said, &[[-gap, y], [-34.0, y]]);
    let outline: String = sides.collect();
    let numbers = side(&[("0", 0.0), ("50", 100.0)]);
    read_in(Unit::Mm, &(outline + &row(&ROW) + &numbers + &touches))
}

#[test]
fn a_straight_line_that_touches_a_cut_corner_has_no_bend() {
    let mut asks = Vec::new();
    for cut in [3.0, 5.0, 10.0, 15.0] {
        let c = 2.0 * cut;
        let second = |d: f64| vec![[200.0 - d, 100.0], [200.0, 100.0 - d]];
        for (name, right) in [
            ("the same", second(c)),
            ("twice as large", second(2.0 * c)),
            ("half as large", second(c / 2.0)),
            ("a leaning side", vec![[170.0, 100.0]]),
        ] {
            for gap in [0.0, 0.5, 1.0, 4.0] {
                let top = [vec![[0.0, 100.0 - c], [c, 100.0]], right.clone()].concat();
                let said = format!("{}", 50.0 - cut);
                let all = cut_plate(&top, &said, 100.0 - c, gap);
                let size = at(&all, &said, 1, [DOWN, DOWN - 100.0 + c]);
                if !size.sure() {
                    asks.push(format!("{cut} {name} {gap}: {:?}", size.doubts));
                }
            }
        }
    }
    assert!(asks.is_empty(), "{} of 64: {asks:#?}", asks.len());
}

#[test]
fn a_number_that_fits_either_bend_of_a_line_with_two_asks() {
    // From the hole at 40 aslant to the first bend, level, and by a second slant to the number.
    for (first, second) in [(52.0, 64.0), (28.0, 16.0), (52.0, 30.0)] {
        let line = [
            [60.0, 40.0],
            [45.0, first],
            [10.0, first],
            [-10.0, second],
            [-34.0, second],
        ];
        for y in [first, second] {
            let said = format!("{}", y / 2.0);
            let all = sheet(&ROW, &SIDE, &left(&said, &line));
            let size = one(&all, &said);
            assert!(size.doubts.contains(&Doubt::OnlyBend), "{line:?}: {size:?}");
        }
        let all = sheet(&ROW, &SIDE, &left("20", &line));
        assert!(at(&all, "20", 1, [DOWN, DOWN - 40.0]).sure(), "{all:#?}");
    }
}

/// The size of this number, whose line begins in the middle of a hole.
fn bent(said: &str, line: &[[f64; 2]]) -> Size {
    let [x, y] = line[0];
    let view = plate(LEFT, LOW, 200.0, 100.0) + &round(LEFT + x, LOW + y, 4.0);
    let numbers = row(&ROW) + &side(&SIDE) + &left(said, line);
    one(&read_in(Unit::Mm, &(view + &numbers)), said).clone()
}

#[test]
fn a_number_that_fits_only_the_knee_between_two_slants_asks() {
    for [hole, knee, last] in [
        [[50.0, 39.0], [-8.0, 30.0], [-20.0, 22.0]],
        [[53.0, 28.0], [-7.0, 12.0], [-20.0, 4.0]],
        [[60.0, 40.0], [20.0, 48.0], [-10.0, 60.0]],
        [[60.0, 40.0], [-6.0, 56.0], [-18.0, 50.0]],
        [[60.0, 40.0], [-6.0, 44.0], [-18.0, 56.0]],
    ] {
        let line = [hole, knee, last, [-36.0, last[1]]];
        for at in [knee, last] {
            let size = bent(&format!("{}", at[1] / 2.0), &line);
            assert!(size.doubts.contains(&Doubt::OnlyBend), "{line:?}: {size:?}");
            assert!(!size.sure(), "{size:?}");
        }
    }
}

/// Whole numbers by chance, the same in each run (the linear congruential generator of the example in the C standard).
struct Luck(u32);

impl Luck {
    fn pick(&mut self, low: u32, high: u32) -> f64 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        f64::from(low + (self.0 >> 16) % (high - low + 1))
    }
}

#[test]
fn of_a_line_with_slants_one_after_another_only_the_place_at_the_part_can_be_sure() {
    let mut luck = Luck(533);
    let (mut lines, mut wrong) = (0, Vec::new());
    while lines < 120 {
        let mut height = || 2.0 * luck.pick(3, 47);
        let heights = [height(), height(), height(), height()];
        let [hole, first, second, last] = heights;
        let three = [
            [luck.pick(54, 90), hole],
            [luck.pick(25, 42), first],
            [luck.pick(0, 20) - 4.0, second],
            [-14.0, last],
            [-36.0, last],
        ];
        // Every second line has only two slants.
        let from = lines % 2;
        let line = &[&three[..1], &three[1 + from..]].concat();
        let is_apart = |w: &[f64]| (w[0] - w[1]).abs() >= 4.0;
        let pairs = [[hole, first], [hole, second], [hole, last]];
        let more = [[first, second], [first, last], [second, last]];
        let all_apart = pairs.iter().chain(&more).all(|w| is_apart(w));
        // Its number has room between the others, and none of them says the same.
        let has_room = SIDE.iter().all(|(_, y)| (last - y).abs() >= 12.0);
        let bends = line.windows(3).all(|w| {
            let steep = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]) / (b[0] - a[0]);
            (steep(w[0], w[1]) - steep(w[1], w[2])).abs() > 0.1
        });
        let is_new = !heights.contains(&70.0);
        if !(all_apart && has_room && is_new && bends) {
            continue;
        }
        lines += 1;
        for [_, y] in &line[..line.len() - 1] {
            let size = bent(&format!("{}", y / 2.0), line);
            let ends = size.points.iter().map(|p| (p[1] - DOWN).abs());
            let place = ends.fold(0.0, f64::max);
            if size.sure() && (*y != hole || (place - hole).abs() > 0.3) {
                wrong.push(format!("{} at {line:?}", y / 2.0));
            }
        }
    }
    assert!(wrong.is_empty(), "{} sure: {wrong:#?}", wrong.len());
}

#[test]
fn a_slant_that_the_file_draws_twice_is_one() {
    let line = [[60.0, 40.0], [-10.0, 49.0], [-34.0, 49.0]];
    let again = edge(line[1], line[0]);
    let all = sheet(&ROW, &SIDE, &(left("20", &line) + &again));
    assert!(at(&all, "20", 1, [DOWN, DOWN - 40.0]).sure(), "{all:#?}");
}

#[test]
fn a_slant_with_an_arrow_at_its_end_is_no_line_of_a_row() {
    let line = above("30", &[[60.0, -50.0], [69.0, 10.0], [69.0, 34.0]]);
    let (x, y) = (LEFT + 60.0, LOW + 50.0);
    let (u, v) = (9.0 / 60.67, 60.0 / 60.67);
    let back = |s: f64| [x + 8.0 * u - s * v, y + 8.0 * v + s * u];
    let ([a, b], [c, d]) = (back(1.5), back(-1.5));
    let arrow = format!("{x} {y} m {a} {b} l {c} {d} l h f\n");
    let all = sheet(&ROW, &SIDE, &(line + &arrow));
    assert!(all.sizes.iter().all(|s| s.text != "30" || !s.from_zero));
}
