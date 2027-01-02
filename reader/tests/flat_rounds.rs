//! A closed ring that is drawn 1 to 4 % flatter or narrower than round (#598): when it is a circle, when that is marked, and when it is
//! none. All sheets are made up here.
//! Provenance: original code.

mod common;

use common::{text, with};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes};
use std::f64::consts::{PI, TAU};

/// The middle of the ring, in points from the left and from below.
const AT: [f64; 2] = [300.0, 200.0];
/// Half of it: the sheets are 1:1 in mm, so it is Ø11.
const HALF: f64 = 5.5 * 72.0 / 25.4;

fn is_whole(sweep: f64) -> bool {
    sweep > TAU - 0.02
}

/// Lines from place to place, closed.
fn closed(points: &[[f64; 2]]) -> String {
    let mut out = String::new();
    for (i, [x, y]) in points.iter().enumerate() {
        out += &format!("{x:.3} {y:.3} {} ", if i == 0 { "m" } else { "l" });
    }
    out + "h S\n"
}

/// An ellipse of 32 strokes; `wide` and `high`: half of its size.
fn ring([wide, high]: [f64; 2]) -> String {
    let on = |i: u32| {
        let t = TAU * f64::from(i) / 32.0;
        [AT[0] + wide * t.cos(), AT[1] + high * t.sin()]
    };
    closed(&(0..32).map(on).collect::<Vec<_>>())
}

/// Two arcs of the right radius, each a little less than a half circle, as an SVG with rounded places has them: each is two curves.
fn lens(radius: f64, flat: f64) -> String {
    let off = flat * radius;
    let begin = (off / radius).asin();
    let mut out = String::new();
    for (turn, up) in [(0.0, -off), (PI, off)] {
        let step = (PI - 2.0 * begin) / 2.0;
        let k = 4.0 / 3.0 * (step / 4.0).tan() * radius;
        let place = |t: f64, ahead: f64| {
            let (sin, cos) = (t + turn).sin_cos();
            let x = AT[0] + radius * cos - ahead * sin;
            format!("{x:.3} {:.3} ", AT[1] + up + radius * sin + ahead * cos)
        };
        if turn == 0.0 {
            out += &(place(begin, 0.0) + "m ");
        }
        for i in 0..2 {
            let t = begin + f64::from(i) * step;
            out += &(place(t, k) + &place(t + step, -k) + &place(t + step, 0.0) + "c ");
        }
    }
    out + "S\n"
}

/// A level length with filled arrows, its number above it. The part has one of 60 and one of 40 mm, so the scale is known.
fn length(said: &str, x: f64, y: f64, long: f64) -> String {
    let to = x + long;
    let (l, r) = (x + 8.0, to - 8.0);
    format!(
        "{x} {y} m {to} {y} l S\n{x} {y} m {l} {} l {l} {} l h f\n{to} {y} m {r} {} l {r} {} l h f\n{x} {} m {x} {} l S\n{to} {} m {to} {} l S\n",
        y + 1.5,
        y - 1.5,
        y + 1.5,
        y - 1.5,
        y - 20.0,
        y + 4.0,
        y - 20.0,
        y + 4.0,
    ) + &text(said, x + long / 2.0 - 5.0, y + 3.0)
}

/// The same, upright.
fn height(said: &str, x: f64, y: f64, long: f64) -> String {
    let to = y + long;
    let (l, r) = (y + 8.0, to - 8.0);
    format!(
        "{x} {y} m {x} {to} l S\n{x} {y} m {} {l} l {} {l} l h f\n{x} {to} m {} {r} l {} {r} l h f\n",
        x + 1.5,
        x - 1.5,
        x + 1.5,
        x - 1.5,
    ) + &text(said, x + 4.0, y + long / 2.0 - 3.0)
}

fn mm(n: f64) -> f64 {
    n * 72.0 / 25.4
}

fn scaled() -> String {
    length("60", 60.0, 340.0, mm(60.0)) + &length("40", 340.0, 340.0, mm(40.0))
}

/// A leader that comes straight from the middle, at 45 degrees from below on the left. `half`: the ring there.
fn leader(said: &str, half: f64) -> String {
    let u = 0.5_f64.sqrt();
    let on = |s: f64, aside: f64| {
        format!(
            "{:.3} {:.3}",
            AT[0] - s * u - aside * u,
            AT[1] - s * u + aside * u
        )
    };
    // Ø is one letter of the font, written as \330.
    let letters = said.replace("\\330", "O").len();
    let (tip, back, end) = (half, half + 8.0, half + 40.0);
    let [x, y] = [0, 1].map(|k| AT[k] - end * u);
    format!(
        "{} m {} l {:.3} {y:.3} l S\n{} m {} l {} l h f\n",
        on(tip, 0.0),
        on(end, 0.0),
        x - 12.0,
        on(tip, 0.0),
        on(back, 1.5),
        on(back, -1.5),
    ) + &text(said, x - 15.0 - 5.6 * letters as f64, y - 3.5)
}

/// Where the leader of a ring ends: between its two halves.
fn between([wide, high]: [f64; 2]) -> f64 {
    wide * high / (0.5 * (wide * wide + high * high)).sqrt()
}

fn read(content: &str) -> (Page, Sizes) {
    let mut page = with(content).read().unwrap();
    let sizes = page.sizes_settled(None).unwrap();
    (page, sizes)
}

fn rounds(page: &Page) -> usize {
    page.arcs.iter().filter(|(a, _)| is_whole(a.sweep)).count()
}

fn at_ring(all: &Sizes) -> &Size {
    let found = all.sizes.iter().find(|s| s.kind == Kind::Diameter);
    found.unwrap_or_else(|| panic!("{:#?}", all.sizes))
}

fn is_flat(d: &Doubt) -> bool {
    matches!(d, Doubt::DrawnFlat(_))
}

#[test]
fn a_ring_up_to_4_percent_off_has_its_diameter() {
    for percent in 0..=4 {
        let less = HALF * (1.0 - f64::from(percent) / 100.0);
        for sides in [[HALF, less], [less, HALF]] {
            let (page, all) = read(&(scaled() + &ring(sides) + &leader("\\33011", between(sides))));
            let what = format!("{percent} {sides:?}");
            assert_eq!(rounds(&page), 1, "{what}");
            let size = at_ring(&all);
            assert_eq!((size.value, size.fits), (Some(11.0), Some(true)), "{what}");
            assert!(!size.points.is_empty(), "{what}: {size:?}");
            // The number fits both ways as long as they are less than 0.6 points apart.
            let is_marked = size.doubts.iter().any(is_flat);
            assert_eq!(is_marked, percent > 1, "{what}: {:?}", size.doubts);
            assert_eq!(size.sure(), percent <= 1, "{what}: {:?}", size.doubts);
            assert!(all.flat_alone().is_none(), "{what}");
            assert_eq!(all.flat.len(), usize::from(is_marked), "{what}");
        }
    }
}

/// The holes of DraftForge: no stroke is in the file, and each half has the radius that the number says.
#[test]
fn two_arcs_that_are_a_little_less_than_half_a_circle_are_one() {
    for flat in [0.01, 0.0177, 0.03, 0.04] {
        let (page, all) = read(&(scaled() + &lens(HALF, flat) + &leader("\\33011", HALF)));
        assert_eq!(rounds(&page), 1, "{flat}");
        let arc = &page.arcs.iter().find(|(a, _)| is_whole(a.sweep)).unwrap().0;
        assert!((arc.radius - HALF).abs() < 0.05, "{flat}: {}", arc.radius);
        let size = at_ring(&all);
        assert!(!size.points.is_empty(), "{flat}: {size:?}");
        assert_eq!(size.sure(), flat < 0.019, "{flat}: {:?}", size.doubts);
    }
}

#[test]
fn the_mark_says_how_flat_it_is() {
    let said = |sides: [f64; 2]| {
        let (_, all) = read(&(scaled() + &ring(sides) + &leader("\\33011", between(sides))));
        let size = at_ring(&all);
        let its = size.doubts.iter().find(|d| is_flat(d)).unwrap();
        its.to_string()
    };
    let flat = said([HALF, 0.97 * HALF]);
    assert!(flat.contains("drawn 3 % flatter than round"), "{flat}");
    let narrow = said([0.96 * HALF, HALF]);
    assert!(narrow.contains("drawn 4 % narrower than round"), "{narrow}");
}

#[test]
fn a_number_that_does_not_fit_makes_no_sure_circle() {
    let sides = [HALF, 0.98 * HALF];
    let (_, all) = read(&(scaled() + &ring(sides) + &leader("\\33014", between(sides))));
    let size = at_ring(&all);
    assert!(size.doubts.iter().any(is_flat), "{:?}", size.doubts);
    assert!(!size.sure());
}

#[test]
fn without_a_scale_nothing_confirms_it() {
    let sides = [HALF, 0.98 * HALF];
    let (page, all) = read(&(ring(sides) + &leader("\\33011", between(sides))));
    assert_eq!(rounds(&page), 1);
    assert!(at_ring(&all).doubts.iter().any(is_flat));
}

#[test]
fn a_ring_without_a_size_is_named() {
    let (page, all) = read(&(scaled() + &ring([HALF, 0.98 * HALF])));
    assert_eq!((rounds(&page), all.flat.len()), (1, 1));
    let said = all.flat_said().unwrap();
    assert!(said.contains("2 % flatter than round"), "{said}");
}

/// Of four equal holes one has the number: it speaks for the others too, and a flat one among them is not passed over.
#[test]
fn a_number_for_several_holes_speaks_for_each() {
    let other = |flat: f64| {
        let all: String = [60.0, 120.0]
            .map(|x| format!("q 1 0 0 1 {x} 0 cm {}Q\n", ring([HALF, flat * HALF])))
            .concat();
        let round = ring([HALF, HALF]) + &leader("3X \\33011", HALF);
        let (_, all) = read(&(scaled() + &round + &all));
        assert!(all.flat_alone().is_none(), "{flat}");
        at_ring(&all).doubts.iter().any(is_flat)
    };
    assert!(!other(0.985));
    assert!(other(0.965));
}

#[test]
fn a_clear_ellipse_is_no_circle() {
    for flat in [0.5, 0.8, 0.9, 0.94] {
        let (page, _) = read(&(scaled() + &ring([HALF, flat * HALF])));
        assert_eq!(rounds(&page), 0, "{flat}");
    }
}

/// Two half circles with a short straight piece between them: a slot, however short that is.
#[test]
fn a_short_slot_is_no_circle() {
    let half = |turn: f64, right: f64| {
        (0..=16).map(move |i| {
            let t = turn + PI * f64::from(i) / 16.0;
            [AT[0] + right + HALF * t.cos(), AT[1] + HALF * t.sin()]
        })
    };
    for long in [0.02, 0.03, 0.04] {
        let by = long * HALF;
        let points: Vec<_> = half(-PI / 2.0, by).chain(half(PI / 2.0, -by)).collect();
        let (page, _) = read(&(scaled() + &closed(&points)));
        assert_eq!(rounds(&page), 0, "{long}");
    }
}

#[test]
fn two_different_sizes_at_it_say_that_it_is_no_circle() {
    let sides = [HALF, 0.96 * HALF];
    let [left, low] = [0, 1].map(|k| AT[k] - sides[k]);
    let at = |high: &str| {
        scaled()
            + &ring(sides)
            + &length("11", left, AT[1] + HALF + 20.0, 2.0 * HALF)
            + &height(high, AT[0] + HALF + 20.0, low, 2.0 * sides[1])
    };
    let (page, all) = read(&at("10.56"));
    assert_eq!(rounds(&page), 0, "{:#?}", all.sizes);
    assert!(all.flat.is_empty());
    // The same number both ways is no second size.
    assert_eq!(rounds(&read(&at("11")).0), 1);
}

/// The outline around the ring, and a second view to the right of it.
fn two_views(sides: [f64; 2], second: &str) -> String {
    let [l, b, r, t] = [AT[0] - 40.0, AT[1] - 40.0, AT[0] + 40.0, AT[1] + 40.0];
    scaled() + &ring(sides) + &closed(&[[l, b], [r, b], [r, t], [l, t]]) + second
}

#[test]
fn a_second_view_that_shows_a_slot_says_so_too() {
    let sides = [HALF, 0.96 * HALF];
    let side = |half: f64| {
        let edge = |y: f64| format!("400 {y:.3} m 440 {y:.3} l S\n");
        format!(
            "[4 2] 0 d {}{}[] 0 d\n",
            edge(AT[1] - half),
            edge(AT[1] + half)
        ) + &closed(&[
            [400.0, 160.0],
            [440.0, 160.0],
            [440.0, 240.0],
            [400.0, 240.0],
        ])
    };
    // As high as it is drawn there, and then as a true circle is.
    assert_eq!(rounds(&read(&two_views(sides, &side(sides[1]))).0), 0);
    assert_eq!(rounds(&read(&two_views(sides, &side(HALF))).0), 1);
}

#[test]
fn a_face_at_a_slant_makes_no_circle() {
    let sides = [HALF, 0.97 * HALF];
    let lean = |angle: f64| {
        let x = 400.0 + 80.0 * angle.tan();
        let corners = [[400.0, 160.0], [470.0, 160.0], [470.0, 240.0], [x, 240.0]];
        two_views(sides, &closed(&corners))
    };
    // Seen so, a circle on that face is 0.97 as high as it is wide.
    assert_eq!(rounds(&read(&lean(0.97_f64.acos())).0), 0);
    // On a face that leans more or stands upright it is not.
    for angle in [0.0, 0.5] {
        assert_eq!(rounds(&read(&lean(angle)).0), 1, "{angle}");
    }
    // A slanted edge of the same view is no face that is seen from the side.
    let own = closed(&[
        [260.0, 150.0],
        [360.0, 150.0],
        [340.0, 232.0],
        [260.0, 250.0],
    ]);
    assert_eq!(rounds(&read(&(scaled() + &ring(sides) + &own)).0), 1);
}

/// Letters that are drawn as strokes: an O beside an N, a 0 behind a 1, and the sign Ø.
#[test]
fn a_drawn_letter_is_no_circle() {
    let sides = [8.65, 9.0];
    let n = "315 191 m 315 209 l 325 191 l 325 209 l S\n";
    let one = "280 205 m 285 209 l 285 191 l S\n";
    let slash = "291 189 m 309 211 l S\n";
    for more in [n, one, slash] {
        let (page, all) = read(&(scaled() + &ring(sides) + more));
        assert!(rounds(&page) == 0 && all.flat.is_empty(), "{more}");
    }
    // The middle lines of a small hole are no letter, and neither is an edge that only begins beside it.
    let cross = "285 200 m 315 200 l S\n300 185 m 300 215 l S\n";
    let edge = "315 191 m 315 260 l S\n";
    // Nor is a leader that points at the middle, the middle lines of a hole in a round pattern, and what another pen draws beside it.
    let to_it = "309 211 m 324 229.3 l S\n";
    let radial = "291 189 m 309 211 l S\n289 209 m 311 191 l S\n";
    let thin = format!("q 0.2 w {n}{slash}Q\n");
    for more in ["", cross, edge, to_it, radial, &thin] {
        assert_eq!(rounds(&read(&(scaled() + &ring(sides) + more)).0), 1);
    }
}
