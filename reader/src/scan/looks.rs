//! Small pictures, painted here, for what screenshots of CAD programs do to lines: each was seen on a drawing that somebody sent.
//! Original code. Whole sheets are in tests/looks.

use super::arrows::Arrow;
use super::continued::{completed, continued};
use super::fit::{Circle, Sums};
use super::grey::{Grey, Ink};
use super::joined::flattened;
use super::lines::{Bow, Found, Sight, Stroke};
use super::meet::joined;
use super::pens::{Pens, drawn};
use super::thin::thinned;
use super::tidy::{Slack, cornered, levelled, tipped};
use crate::shapes::{Point, distance};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const CAP: f64 = 24.0;

pub(super) enum Shape {
    Line(Point, Point),
    /// Its circle, and from where to where in radians.
    Round(Circle, f64, f64),
}
use Shape::{Line, Round};

fn round(centre: Point, radius: f64, from: f64, sweep: f64) -> Shape {
    Round(Circle { centre, radius }, from, sweep)
}

/// How far a place is from a line that ends bluntly, or from an arc.
fn off(s: &Shape, p: Point) -> f64 {
    match s {
        Line(a, b) => {
            let long = distance(*a, *b);
            let way = [0, 1].map(|k| (b[k] - a[k]) / long);
            let to = [p[0] - a[0], p[1] - a[1]];
            let along = to[0] * way[0] + to[1] * way[1];
            let beside = (to[0] * way[1] - to[1] * way[0]).abs();
            let on = (-0.5..=long + 0.5).contains(&along);
            if on { beside } else { f64::MAX }
        }
        Round(c, from, sweep) => {
            let on = (c.angle(p) - from).rem_euclid(TAU) <= *sweep;
            let gap = (distance(c.centre, p) - c.radius).abs();
            if on { gap } else { f64::MAX }
        }
    }
}

/// Each shape with how wide its line is. The edges are soft, as they are on a screen.
pub(super) fn painted(all: &[(Shape, f64)]) -> Grey {
    let (w, h) = (400, 300);
    let places = (0..h).flat_map(|y| (0..w).map(move |x| [x as f64, y as f64]));
    let dark = |p: Point| {
        let one = all.iter().map(|(s, wide)| wide / 2.0 + 0.5 - off(s, p));
        one.fold(0.0, f64::max).min(1.0)
    };
    let g = places.map(|p| (255.0 * (1.0 - dark(p))) as u8).collect();
    Grey { w, h, g }
}

/// The head of an arrow that points to the left.
fn head(x: f64, y: f64) -> impl Iterator<Item = (Shape, f64)> {
    (0..36).map(f64::from).map(move |k| {
        let x = x + k;
        (Line([x, y], [x + 1.0, y]), 1.0 + 0.35 * k)
    })
}

fn found(all: &[(Shape, f64)]) -> Found {
    traced(&painted(all))
}

fn sight<'a>(pic: &'a Grey, ink: &'a Ink) -> Sight<'a> {
    Sight {
        pic,
        ink,
        paper: 255.0,
        cap: CAP,
        frame: None,
    }
}

fn traced(pic: &Grey) -> Found {
    let ink = pic.ink(255, 3);
    let chains = thinned(&ink, |_| true).chains();
    sight(pic, &ink).lines_of(chains)
}

fn made_level(all: &mut Found, pic: &Grey) {
    let ink = pic.ink(255, 3);
    levelled(all, &Slack::of(CAP), &sight(pic, &ink));
}

/// The corner of a plate with a round of this radius, or a sharp one with a notch where the two strokes end.
fn corner(radius: f64) -> Vec<(Shape, f64)> {
    let mut out = vec![
        (Line([50.0 + radius, 30.0], [180.0, 30.0]), 1.5),
        (Line([50.0, 30.0 + radius], [50.0, 125.0]), 1.5),
    ];
    if radius > 0.0 {
        let c = [50.0 + radius, 30.0 + radius];
        out.push((round(c, radius, PI, FRAC_PI_2), 1.5));
    }
    out
}

/// A small screenshot is enlarged before it is read, so its lines are blurred.
#[test]
fn a_sharp_corner_of_wide_lines_is_no_round_and_a_small_round_is_one() {
    let large = |radius| painted(&corner(radius)).enlarged(2.4);
    let pic = large(0.0);
    let mut sharp = traced(&pic);
    assert!(sharp.bows.is_empty(), "{:?}", sharp.bows);
    made_level(&mut sharp, &pic);
    cornered(&mut sharp.strokes, &Slack::of(CAP));
    let ends: Vec<Point> = sharp.strokes.iter().flat_map(|s| [s.a, s.b]).collect();
    let met = ends.iter().filter(|p| distance(**p, [120.7, 72.7]) < 2.0);
    assert_eq!(met.count(), 2, "{ends:?}");
    let true_round = traced(&large(5.0));
    assert_eq!(true_round.bows.len(), 1, "{:?}", true_round.strokes);
}

/// The edge of a part, and in one line with it, without a gap, the line of a size.
#[test]
fn a_heavy_line_that_goes_on_as_a_thin_one_is_cut_there() {
    let all = found(&[
        (Line([40.0, 100.0], [220.0, 100.0]), 6.0),
        (Line([220.0, 100.0], [360.0, 100.0]), 2.0),
    ]);
    let mut ends: Vec<f64> = all.strokes.iter().flat_map(|s| [s.a[0], s.b[0]]).collect();
    ends.sort_by(f64::total_cmp);
    assert_eq!(ends.len(), 4, "{:?}", all.strokes);
    assert!((ends[1] - 220.0).abs() < 4.0 && (ends[2] - 220.0).abs() < 4.0);
}

/// An arrow grows from its tip: that is no change of the pen.
#[test]
fn an_arrow_does_not_cut_its_line() {
    let line = (Line([96.0, 100.0], [360.0, 100.0]), 2.0);
    let all = found(&head(60.0, 100.0).chain([line]).collect::<Vec<_>>());
    assert_eq!(all.strokes.len(), 1, "{:?}", all.strokes);
}

/// Two parts of one circle, as the sides of a disc with two flats: what is not drawn of it stays open.
#[test]
fn two_arcs_of_one_circle_stay_two() {
    let arc = |from| (round([200.0, 150.0], 90.0, from, 1.9), 3.0);
    let all = found(&[arc(0.6), arc(0.6 + PI)]);
    let sweeps: Vec<f64> = all.bows.iter().map(|b| b.sweep).collect();
    assert_eq!(sweeps.len(), 2, "{sweeps:?}");
    assert!(sweeps.iter().all(|s| (s - 1.9).abs() < 0.1), "{sweeps:?}");
}

/// One short dash lies a pixel beside the others: the line that they make is level all the same.
#[test]
fn level_dashes_make_a_level_line() {
    let mut dashes: Vec<(Shape, f64)> = (0..5)
        .map(|k| {
            let x = 60.0 + 30.0 * f64::from(k);
            (Line([x, 100.0], [x + 18.0, 100.0]), 2.0)
        })
        .collect();
    dashes.push((Line([210.0, 101.2], [220.0, 100.2]), 2.0));
    let pic = painted(&dashes);
    let mut all = traced(&pic);
    made_level(&mut all, &pic);
    let held = &super::held::Held::of(&all.strokes, &all.bows, CAP, None);
    let lines = drawn(&all, held, &Pens::of(&all), CAP);
    assert_eq!(lines.len(), 1, "{:?}", all.strokes);
    let [a, b] = lines[0].ends;
    assert!(lines[0].dash == "dash" && a[1] == b[1], "{a:?} {b:?}");
}

/// The pieces that can be letters, as [width, height], and how many as large as a letter were thrown away as barbs or edges.
fn letters_and_barbs(all: &[(Shape, f64)]) -> (Vec<[usize; 2]>, usize) {
    let ink: Ink = painted(all).ink(255, 3);
    let whole = ink.pieces().unwrap();
    let (pieces, barbs, _) = super::cut::letters(&ink, &whole, CAP).unwrap();
    let mut out: Vec<[usize; 2]> = pieces.list.iter().map(|p| [p.wide(), p.high()]).collect();
    out.sort_unstable();
    (out, barbs.len())
}

fn letters(all: &[(Shape, f64)]) -> Vec<[usize; 2]> {
    letters_and_barbs(all).0
}

/// A line that runs through a number takes nothing out of it. The two barbs of an arrow stay two, so none of them is a letter.
#[test]
fn a_line_does_not_cut_a_number_and_an_arrow_is_none() {
    let line = || (Line([20.0, 100.0], [380.0, 100.0]), 2.0);
    let zero = letters(&[line(), (round([200.0, 100.0], 12.0, 0.0, TAU), 3.0)]);
    assert_eq!(zero.len(), 1, "{zero:?}");
    assert!(zero[0].iter().all(|n| (25..=29).contains(n)), "{zero:?}");
    let (arrow, barbs) = letters_and_barbs(&head(180.0, 100.0).chain([line()]).collect::<Vec<_>>());
    assert!(arrow.is_empty(), "{arrow:?}");
    // They are handed on: beside a number one of them can be a digit (beside.rs).
    assert_eq!(barbs, 2);
}

/// A 1 that touches the line beside it is a letter.
#[test]
fn a_1_beside_a_line_stays() {
    let side = (Line([100.0, 20.0], [100.0, 280.0]), 2.0);
    let one = (Line([103.5, 100.0], [103.5, 123.0]), 3.0);
    let all = letters(&[side, one]);
    assert_eq!(all.len(), 1, "{all:?}");
}

fn stroke(a: Point, b: Point) -> Stroke {
    Stroke {
        a,
        b,
        weight: Some(2.0),
        sums: Sums::of(&[a, b]),
    }
}

/// The ink of an arrow smears over the edge that it stands on, so its tip is found some pixels behind that. A slanted line is no such edge.
#[test]
fn the_tip_of_an_arrow_goes_to_the_edge_that_it_stands_on() {
    let slack = Slack::of(CAP);
    let tip = |edge: Stroke| {
        let mut all = [Arrow::at([105.0, 100.0], [1.0, 0.0], 20.0)];
        tipped(
            &mut all,
            &[stroke([20.0, 100.0], [105.0, 100.0]), edge],
            &slack,
        );
        all[0].tip
    };
    assert_eq!(tip(stroke([110.0, 40.0], [110.0, 160.0])), [110.0, 100.0]);
    assert_eq!(tip(stroke([172.0, 40.0], [52.0, 160.0])), [105.0, 100.0]);
}

/// What is left of a side beside an arrow is hardly bent, and no round corner.
#[test]
fn a_nearly_straight_arc_behind_a_side_is_more_of_it() {
    let pic = painted(&[]);
    let ink = pic.ink(255, 3);
    let sight = Sight {
        pic: &pic,
        ink: &ink,
        paper: 255.0,
        cap: CAP,
        frame: None,
    };
    let left = |radius: f64, long: f64| {
        let circle = Circle {
            centre: [202.0, 100.0 + radius],
            radius,
        };
        let mut bows = vec![Bow {
            circle,
            from: -FRAC_PI_2,
            sweep: long / radius,
            weight: Some(2.0),
        }];
        let mut sides = [stroke([60.0, 100.0], [200.0, 100.0])];
        flattened(&mut sides, &mut bows, sight.slip(), &sight);
        (bows.len(), sides[0].b[0])
    };
    let (bows, end) = left(150.0, 15.0);
    assert!(bows == 0 && (end - 217.0).abs() < 0.5, "{bows} {end}");
    assert_eq!(left(10.0, 15.0), (1, 200.0));
}

/// Two slots beside a hole, along two circles around its middle. The inner arc of one and the outer arc of the other lie on one circle
/// too, to half a pixel, but not around the hole.
#[test]
fn the_arcs_of_two_slots_go_around_the_hole_between_them() {
    let c = [200.0, 150.0];
    let arc = |radius: f64, from: f64| (round(c, radius, from - 0.28, 0.56), 3.0);
    let hole = (round(c, 60.0, 0.0, TAU), 3.0);
    let all = found(&[
        hole,
        arc(150.0, 0.0),
        arc(150.0, PI),
        arc(165.0, 0.0),
        arc(165.0, PI),
    ]);
    let mut slots: Vec<Circle> = all.bows.iter().map(|b| b.circle).collect();
    slots.retain(|b| b.radius > 100.0);
    assert_eq!(slots.len(), 4, "{slots:?}");
    for b in slots {
        let off = (b.radius - 150.0).abs().min((b.radius - 165.0).abs());
        assert!(off < 1.0 && distance(b.centre, c) < 1.0, "{b:?}");
    }
}

/// Pieces along a circle around [200, 400] that begin and end at these angles from its highest point.
fn on_circle(from: f64, to: f64, wide: f64) -> (Shape, f64) {
    let c = [200.0, 400.0];
    (round(c, 300.0, from - FRAC_PI_2, to - from), wide)
}

/// The edge is heavy, and what goes on along its circle is thin and has a gap where another edge crosses it.
#[test]
fn thin_pieces_on_the_circle_of_an_edge_are_one_arc() {
    let after = |pieces: &[(Shape, f64)]| {
        let mut all = found(pieces);
        let edge = Bow {
            circle: Circle {
                centre: [200.0, 400.0],
                radius: 300.0,
            },
            from: -FRAC_PI_2 - 0.4,
            sweep: 0.4,
            weight: Some(4.0),
        };
        let before = all.strokes.len();
        continued(&mut all, &[edge], 1.6, CAP);
        (before, all.strokes.len(), all.bows)
    };
    let (before, left, bows) = after(&[on_circle(0.05, 0.17, 1.5), on_circle(0.21, 0.35, 1.5)]);
    assert!(before == 2 && left == 0, "{before} {left}");
    assert!(
        bows.len() == 1 && (bows[0].sweep - 0.3).abs() < 0.02,
        "{bows:?}"
    );
    // A line that leaves the circle at the end of the edge. So short it is as near to the circle as to a straight line.
    let (before, left, bows) = after(&[(Line([202.0, 100.0], [225.0, 100.0]), 1.5)]);
    assert!(
        before == 1 && left == 1 && bows.is_empty(),
        "{before} {left} {bows:?}"
    );
}

/// The same on a whole picture, whose letters are three times a 7.
#[test]
fn a_picture_with_a_thin_line_along_an_edge_has_it_as_an_arc() {
    let mut all = vec![
        on_circle(-0.4, 0.0, 4.0),
        on_circle(0.05, 0.17, 1.5),
        on_circle(0.21, 0.35, 1.5),
    ];
    for x in [40.0, 60.0, 80.0] {
        all.push((Line([x, 230.0], [x + 13.0, 230.0]), 2.5));
        all.push((Line([x + 12.0, 230.0], [x + 4.0, 253.0]), 2.5));
    }
    let pic = painted(&all);
    let ink = pic.ink(255, 3);
    let inked = super::specks::Inked {
        all: ink.pieces().unwrap(),
        ink,
        specked: false,
    };
    let seen = super::letters::lettered(&pic, inked, 255, &mut Default::default()).unwrap();
    let trace = super::traced(&pic, seen, 255, (&pic, 1.0), 1.0).unwrap();
    let is_thin = |b: &&Bow| b.weight.is_none_or(|w| w < 3.0) && (b.sweep - 0.3).abs() < 0.02;
    assert_eq!(trace.bows.iter().filter(is_thin).count(), 1);
}

/// A side touches a round. Where a leader crosses that place, both stop before it.
#[test]
fn a_side_and_the_round_that_it_touches_meet_across_a_small_gap() {
    let left = |height: f64| {
        let side = (Line([208.0, height], [350.0, height]), 3.0);
        let mut all = found(&[
            (round([200.0, 150.0], 60.0, FRAC_PI_2, PI - 0.05), 3.0),
            side,
        ]);
        joined(&mut all, &Slack::of(CAP));
        let ends = [all.strokes[0].a, all.strokes[0].b, all.bows[0].at(1.0)];
        ends.map(|p| distance(p, [200.0, 90.0]))
    };
    let near = left(90.0);
    assert!(near[0].min(near[1]) < 1.0 && near[2] < 1.0, "{near:?}");
    // It passes beside the round, and stays as it is.
    let past = left(94.0);
    assert!((past[0].min(past[1]) - 8.9).abs() < 1.0, "{past:?}");
    // Three pixels above the round it does not touch it: neither moves to the other across the gap.
    let above = left(87.0);
    assert!((above[0].min(above[1]) - 8.5).abs() < 1.0, "{above:?}");
}

/// Two short pieces on the circle of an arc belong to it. One straight side that begins at its end does not.
#[test]
fn an_arc_takes_the_pieces_on_its_circle_and_no_side() {
    let on = |t: f64| [200.0 + 300.0 * t.sin(), 400.0 - 300.0 * t.cos()];
    let after = |pieces: &[[Point; 2]]| {
        let lines: Vec<_> = pieces.iter().map(|[a, b]| (Line(*a, *b), 3.0)).collect();
        let mut all = found(&lines);
        all.bows = vec![Bow {
            circle: Circle {
                centre: [200.0, 400.0],
                radius: 300.0,
            },
            from: -FRAC_PI_2 - 0.4,
            sweep: 0.4,
            weight: Some(3.0),
        }];
        completed(&mut all, 1.6);
        (all.strokes.len(), all.bows[0].sweep)
    };
    let (left, sweep) = after(&[[on(0.0), on(0.12)], [on(0.12), on(0.24)]]);
    assert!(left == 0 && (sweep - 0.64).abs() < 0.02, "{left} {sweep}");
    assert_eq!(after(&[[[200.0, 100.0], [225.0, 100.0]]]), (1, 0.4));
}
