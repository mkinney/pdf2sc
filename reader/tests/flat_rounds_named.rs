//! Which rings that are drawn a little flatter than round are named, when no size proves that they are circles (#598): all but those of a
//! symbol of the projection. And a drawn OO, which is two letters. All sheets are made up here.
//! Provenance: original code.

mod common;

use common::with;
use pdf2sc_reader::sizes::Sizes;
use std::f64::consts::{PI, TAU};

/// An ellipse of 32 strokes around `at`; `wide` and `high`: half of its size.
fn ring(at: [f64; 2], [wide, high]: [f64; 2]) -> String {
    let on = |i: u32| {
        let t = TAU * f64::from(i) / 32.0;
        let begin = if i == 0 { "m" } else { "l" };
        let [x, y] = [at[0] + wide * t.cos(), at[1] + high * t.sin()];
        format!("{x:.3} {y:.3} {begin} ")
    };
    (0..32).map(on).collect::<String>() + "h S\n"
}

/// Two arcs of this radius, each a little less than a half circle, as the holes of DraftForge are: each is two curves.
fn lens([x, y]: [f64; 2], radius: f64, flat: f64) -> String {
    let begin = flat.asin();
    let step = (PI - 2.0 * begin) / 2.0;
    let k = 4.0 / 3.0 * (step / 4.0).tan() * radius;
    let mut out = String::new();
    for (turn, up) in [(0.0, -flat * radius), (PI, flat * radius)] {
        let place = |t: f64, ahead: f64| {
            let (sin, cos) = (t + turn).sin_cos();
            let [dx, dy] = [radius * cos - ahead * sin, radius * sin + ahead * cos];
            format!("{:.3} {:.3} ", x + dx, y + up + dy)
        };
        if out.is_empty() {
            out += &(place(begin, 0.0) + "m ");
        }
        for t in [begin, begin + step] {
            out += &(place(t, k) + &place(t + step, -k) + &place(t + step, 0.0) + "c ");
        }
    }
    out + "S\n"
}

/// How many whole circles the page has, and its sizes.
fn read(content: &str) -> (usize, Sizes) {
    let mut page = with(content).read().unwrap();
    let sizes = page.sizes_settled(None).unwrap();
    let rounds = page.arcs.iter().filter(|(a, _)| a.sweep > TAU - 0.02);
    (rounds.count(), sizes)
}

/// The middle of the circles of the symbol.
const SYMBOL: [f64; 2] = [480.0, 330.0];

/// The third angle: two circles, which are 3 % flatter than round too, and a cone to the right of them.
fn symbol() -> String {
    let [x, y] = SYMBOL;
    let circles = [4.0, 8.0].map(|r| ring(SYMBOL, [r, 0.97 * r])).concat();
    let [near, far] = [x + 16.0, x + 36.0];
    let [a, b, c, d] = [y - 4.0, y - 8.0, y + 8.0, y + 4.0];
    format!("0.5 w {circles}{near} {a} m {far} {b} l {far} {c} l {near} {d} l h S\n")
}

#[test]
fn the_circles_of_a_symbol_are_not_named() {
    let (rounds, all) = read(&symbol());
    assert_eq!((rounds, all.projections.len()), (2, 1));
    assert!(all.flat.is_empty(), "{:?}", all.flat);
}

/// However large the ring is, and however near to the symbol: one 170 points wide, and one of 40 close to it.
#[test]
fn a_ring_near_a_symbol_is_named() {
    for (at, half) in [([330.0, 230.0], 85.0), ([490.0, 280.0], 20.0)] {
        let (rounds, all) = read(&(symbol() + "1 w " + &lens(at, half, 0.03)));
        assert_eq!((rounds, all.projections.len()), (3, 1), "{half}");
        assert_eq!(all.flat.len(), 1, "{half}: {:?}", all.flat);
        assert!((all.flat[0].long - 2.0 * half).abs() < 0.2);
        assert!(all.flat_said().is_some() && all.flat_alone().is_some());
    }
}

/// Two rings side by side that are narrower than high are a drawn OO, level or running up. Two that are flatter are holes.
#[test]
fn a_drawn_double_o_is_no_circle() {
    let two = |by: [f64; 2], sides: [f64; 2]| {
        let other = [300.0 + by[0], 200.0 + by[1]];
        read(&(ring([300.0, 200.0], sides) + &ring(other, sides)))
    };
    let (narrow, flat) = ([8.65, 9.0], [9.0, 8.65]);
    let (level, up) = ([20.0, 0.0], [0.0, 20.0]);
    for (by, sides, circles) in [
        (level, narrow, 0),
        (up, flat, 0),
        (level, flat, 2),
        (up, narrow, 2),
    ] {
        let (rounds, all) = two(by, sides);
        assert_eq!(
            (rounds, all.flat.len()),
            (circles, circles),
            "{by:?} {sides:?}"
        );
    }
    // Farther apart than letters are.
    assert_eq!(two([40.0, 0.0], narrow).0, 2);
}
