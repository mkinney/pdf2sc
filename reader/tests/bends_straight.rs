//! A number that gets a bent line while a straight one, or one that leads to a circle, is as near or nearer, keeps its mark (#419).
//! Every drawing is made up. bends_by_chance.rs asks the same of thousands of scenes.
//! Provenance: original code.

mod common;

use common::page::{arc, blank, dim, head, line, one, scaled, text};
use common::ways::{each_way, in_each_way};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::{Point, distance};
use pdf2sc_reader::sizes::{Doubt, Size};

/// How long the place of the bent line is. The straight one is 17 points long: on a sheet with a scale the 8 fits both.
const LONG: f64 = 16.0;

/// Arrows from outside at p and at `long` further along `way`. The line goes on over p, straight on to the last point or over these points.
fn outside(page: &mut Page, p: Point, way: Point, long: f64, on: &[Point]) {
    let at = |s: f64| [p[0] + s * way[0], p[1] + s * way[1]];
    let q = at(long);
    for [x, y] in [p, q] {
        let out = [-way[1], way[0]];
        line(
            page,
            [x - 4.0 * out[0], y - 4.0 * out[1]],
            [x + 30.0 * out[0], y + 30.0 * out[1]],
        );
    }
    line(page, q, at(long + 15.0));
    head(page, p, way);
    head(page, q, [-way[0], -way[1]]);
    let mut last = p;
    for next in on {
        line(page, last, *next);
        last = *next;
    }
}

/// The place of 16 points at x = 100 whose bent line ends so far before the left side of the number.
fn bent(page: &mut Page, gap: f64) {
    let on = [[85.0 + LONG + 30.0, 200.0], [200.0 - gap, 170.0]];
    outside(page, [100.0 + LONG, 200.0], [-1.0, 0.0], LONG, &on);
}

type Scene = (&'static str, f64, fn(&mut Page));

/// The ways to stand at a straight line, each with how far away the bent line ends. The number stands from x = 200 to 216.8 and from
/// y = 166.4 to 173.6.
const WAYS: [Scene; 6] = [
    ("over the line that goes on", 5.0, |p| {
        outside(p, [240.0, 177.6], [1.0, 0.0], 17.0, &[[190.0, 177.6]]);
    }),
    ("over the line", 8.0, |p| {
        dim(p, None, 199.9, 180.0, 17.0);
    }),
    ("behind the line that goes on", 5.0, |p| {
        outside(p, [240.0, 170.0], [1.0, 0.0], 17.0, &[[222.0, 170.0]]);
    }),
    ("behind the line that ends at its arrow", 5.0, |p| {
        dim(p, None, 221.0, 170.0, 17.0);
    }),
    ("at the corner of an upright end", 5.0, |p| {
        outside(p, [218.5, 200.0], [0.0, 1.0], 17.0, &[[218.5, 176.5]]);
    }),
    ("at the corner of a slanted end", 5.0, |p| {
        let way = [-0.28, 0.96];
        let at = |s: f64| [218.5 + s * way[0], 176.0 + s * way[1]];
        outside(p, at(30.0), way, 17.0, &[at(0.0)]);
    }),
];

/// Marked, and the other line is named.
fn is_as_near(size: &Size) -> bool {
    let names = |d: &Doubt| matches!(d, Doubt::AsNear(Some(_)));
    size.doubts.iter().any(names)
}

fn has_bent(size: &Size) -> bool {
    size.points.len() == 2 && (distance(size.points[0], size.points[1]) - LONG).abs() < 0.1
}

fn sheet(start: fn() -> Page, gap: f64, straight: impl Fn(&mut Page)) -> Page {
    let mut page = start();
    bent(&mut page, gap);
    straight(&mut page);
    text(&mut page, "8.0", [200.0, 173.6], 10.0);
    page
}

#[test]
fn a_straight_line_that_is_nearer_is_told() {
    let mut bad = Vec::new();
    for (start, kind) in [(blank as fn() -> Page, "blank"), (scaled, "scaled")] {
        for (way, gap, straight) in WAYS {
            in_each_way(
                "8.0",
                || sheet(start, gap, straight),
                |name, size| {
                    if !has_bent(size) || !is_as_near(size) {
                        let said = (has_bent(size), &size.doubts);
                        bad.push(format!("{kind}, {way}, {name}: {said:?}"));
                    }
                },
            );
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The example of the review of #474, word for word: the bent line ends 5 points from the number, the straight one is 3 below it.
#[test]
fn a_number_over_a_line_of_its_neighbour_is_told() {
    let draw = |start: fn() -> Page| {
        let mut page = start();
        let on = [[131.0, 200.0], [195.0, 168.0]];
        outside(&mut page, [116.0, 200.0], [-1.0, 0.0], LONG, &on);
        outside(
            &mut page,
            [240.0, 177.6],
            [1.0, 0.0],
            17.0,
            &[[190.0, 177.6]],
        );
        text(&mut page, "8", [200.0, 173.6], 10.0);
        page
    };
    for start in [blank as fn() -> Page, scaled] {
        in_each_way(
            "8",
            || draw(start),
            |name, size| {
                assert!(has_bent(size), "{name}: {size:?}");
                assert!(is_as_near(size), "{name}: {size:?}");
            },
        );
    }
}

/// On a sheet with a scale the number does not fit the straight line here: the length must not hide that this one is nearer.
#[test]
fn the_length_does_not_hide_a_nearer_straight_line() {
    let straight = |p: &mut Page| {
        outside(p, [240.0, 177.6], [1.0, 0.0], 24.0, &[[190.0, 177.6]]);
    };
    in_each_way(
        "8.0",
        || sheet(scaled, 5.0, straight),
        |name, size| {
            assert!(has_bent(size), "{name}: {size:?}");
            assert!(is_as_near(size), "{name}: {size:?}");
        },
    );
}

/// The bent line ends right at the number, and the straight one is about 9 points below it.
#[test]
fn a_straight_line_that_is_clearly_farther_away_is_no_doubt() {
    let straight = |p: &mut Page| {
        outside(p, [240.0, 183.5], [1.0, 0.0], 17.0, &[[190.0, 183.5]]);
    };
    for start in [blank as fn() -> Page, scaled] {
        in_each_way(
            "8.0",
            || sheet(start, 1.5, straight),
            |name, size| {
                assert!(has_bent(size), "{name}: {size:?}");
                assert!(!is_as_near(size), "{name}: {size:?}");
            },
        );
    }
}

/// The letters of "8.0" end at x = 216.8 and at y = 174.6, those of "8.000" at x = 228. So far below them, or at their corner, the straight
/// line is nearest: on both sides of 0.6 and 1.1 text heights, up to which the reader looks for a line there by itself.
#[test]
fn a_nearer_straight_line_is_told_also_where_it_is_looked_for_no_more() {
    type Way = (&'static str, f64, &'static [f64], fn(&mut Page, f64));
    let ways: [Way; 3] = [
        ("8.0", 12.0, &[5.7, 6.5, 8.5, 11.9], |p, far| {
            let (way, off) = ([-0.28, 0.96], far / 2.0_f64.sqrt());
            let at = |s: f64| [216.8 + off + s * way[0], 174.6 + off + s * way[1]];
            outside(p, at(30.0), way, 17.0, &[at(0.0)]);
        }),
        ("8.000", 12.0, &[5.8, 6.2, 8.0, 11.9], |p, far| {
            let end = 174.6 + far;
            outside(p, [226.0, end + 24.0], [0.0, 1.0], 17.0, &[[226.0, end]]);
        }),
        ("8.0", 12.5, &[10.8, 11.2, 12.4], |p, far| {
            dim(p, None, 199.9, 174.6 + far, 17.0);
        }),
    ];
    for (words, gap, all, straight) in ways {
        for far in all {
            for start in [blank as fn() -> Page, scaled] {
                let draw = || {
                    let mut page = start();
                    bent(&mut page, gap);
                    straight(&mut page, *far);
                    text(&mut page, words, [200.0, 173.6], 10.0);
                    page
                };
                in_each_way(words, draw, |name, size| {
                    assert!(
                        has_bent(size) && is_as_near(size),
                        "{words}, {far}, {name}: {size:?}"
                    );
                });
            }
        }
    }
}

/// The line on the right leads to a whole circle that is 17 across, the bent one ends on the left.
#[test]
fn a_leader_that_is_as_near_is_told() {
    for (far, gap, is_told) in [
        (2.0, 2.0, true),
        (4.0, 6.0, true),
        (5.0, 7.0, true),
        (12.0, 2.0, false),
    ] {
        for start in [blank as fn() -> Page, scaled] {
            let draw = || {
                let mut page = start();
                bent(&mut page, gap);
                let (end, way) = ([211.2 + far, 170.0], [0.8, -0.6]);
                let at = |s: f64| [end[0] + s * way[0], end[1] + s * way[1]];
                line(&mut page, end, at(40.0));
                head(&mut page, at(40.0), way);
                arc(&mut page, at(48.5), 8.5, 0.0, std::f64::consts::TAU);
                text(&mut page, "\u{d8}8", [200.0, 173.6], 10.0);
                page
            };
            in_each_way("\u{d8}8", draw, |name, size| {
                let names = |d: &Doubt| matches!(d, Doubt::AsNear(Some(t)) if t.contains("circle"));
                let has = size.doubts.iter().any(names);
                assert_eq!(has, is_told, "{far}, {gap}, {name}: {size:?}");
            });
        }
    }
}

/// Two numbers side by side, each with a line. The 8.0 stands 2 points over what goes on past the arrow of the line of the 8.4, and the bent
/// line ends 12 points from both: they could change places, and the scores alone did not say so.
#[test]
fn two_numbers_that_could_change_places_are_both_told() {
    for start in [blank as fn() -> Page, scaled] {
        let draw = || {
            let mut page = start();
            let on = [[145.0, 110.0], [225.4, 157.2]];
            outside(&mut page, [116.0, 110.0], [-1.0, 0.0], LONG, &on);
            outside(
                &mut page,
                [234.0, 176.6],
                [1.0, 0.0],
                17.0,
                &[[195.0, 176.6]],
            );
            text(&mut page, "8.0", [200.0, 173.6], 10.0);
            text(&mut page, "8.4", [234.0, 173.6], 10.0);
            page
        };
        for (name, page) in each_way(draw) {
            let sizes = page.sizes().unwrap();
            let [a, b] = ["8.0", "8.4"].map(|t| one(&sizes, t));
            assert!(has_bent(a) && !has_bent(b), "{name}: {a:?} {b:?}");
            for size in [a, b] {
                assert!(
                    size.doubts.contains(&Doubt::AsNear(None)),
                    "{name}: {size:?}"
                );
            }
        }
    }
}
