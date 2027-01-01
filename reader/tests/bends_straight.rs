//! A number that gets a bent line while a straight one is as near, or nearer, keeps its mark (#419). Every drawing is made up.
//! Provenance: original code.

mod common;

use common::page::{blank, dim, head, line, one, scaled, text};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::{Point, distance};
use pdf2sc_reader::sizes::{Doubt, Size};

const WIDTH: f64 = 600.0;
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

/// The page as in a mirror, its words as before.
fn mirrored(mut page: Page) -> Page {
    let to = |p: Point| [WIDTH - p[0], p[1]];
    page.lines.iter_mut().for_each(|l| l.0 = l.0.map(to));
    page.fills.iter_mut().flatten().for_each(|p| *p = to(*p));
    for t in &mut page.texts {
        t.at[0] = WIDTH - t.at[0] - t.width;
    }
    page
}

/// The page turned by a quarter: what was level is upright, and the words go up.
fn turned(mut page: Page) -> Page {
    let to = |p: Point| [p[1], WIDTH - p[0]];
    page.lines.iter_mut().for_each(|l| l.0 = l.0.map(to));
    page.fills.iter_mut().flatten().for_each(|p| *p = to(*p));
    for t in &mut page.texts {
        (t.at, t.along) = (to(t.at), [0.0, -1.0]);
    }
    (page.width, page.height) = (page.height, page.width);
    page
}

/// What becomes of the number, as it is drawn, in a mirror, upright, and both.
fn in_each_way(words: &str, draw: impl Fn() -> Page, mut check: impl FnMut(&str, &Size)) {
    let pages = [
        ("level", draw()),
        ("mirrored", mirrored(draw())),
        ("upright", turned(draw())),
        ("upright and mirrored", turned(mirrored(draw()))),
    ];
    for (name, page) in pages {
        let sizes = page.sizes().unwrap();
        check(name, one(&sizes, words));
    }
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
                    if !has_bent(size) || !size.doubts.contains(&Doubt::AsNear) {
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
                assert!(size.doubts.contains(&Doubt::AsNear), "{name}: {size:?}");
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
            assert!(size.doubts.contains(&Doubt::OnlyFits), "{name}: {size:?}");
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
                assert!(!size.doubts.contains(&Doubt::AsNear), "{name}: {size:?}");
            },
        );
    }
}
