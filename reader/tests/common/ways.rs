//! A made-up page in a mirror, turned by a quarter, and both: what holds for a level line holds for an upright one.
//! Provenance: original code.
#![allow(dead_code)]

use super::page::one;
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::Point;
use pdf2sc_reader::sizes::Size;

/// Of the pages of page.rs.
const WIDTH: f64 = 600.0;

pub fn in_mirror(p: Point) -> Point {
    [WIDTH - p[0], p[1]]
}

/// A point turned with its page by a quarter.
pub fn quarter(p: Point) -> Point {
    [p[1], WIDTH - p[0]]
}

/// The page as in a mirror, its words as before.
pub fn mirrored(mut page: Page) -> Page {
    let to = in_mirror;
    page.lines.iter_mut().for_each(|l| l.0 = l.0.map(to));
    page.fills.iter_mut().flatten().for_each(|p| *p = to(*p));
    // Only whole circles are drawn on these pages, so where an arc begins says nothing.
    page.arcs
        .iter_mut()
        .for_each(|a| a.0.centre = to(a.0.centre));
    for t in &mut page.texts {
        t.at[0] = WIDTH - t.at[0] - t.width;
    }
    page
}

/// The page turned by a quarter: what was level is upright, and the words go up.
pub fn turned(mut page: Page) -> Page {
    let to = quarter;
    page.lines.iter_mut().for_each(|l| l.0 = l.0.map(to));
    page.fills.iter_mut().flatten().for_each(|p| *p = to(*p));
    // Only whole circles are drawn on these pages, so where an arc begins says nothing.
    page.arcs
        .iter_mut()
        .for_each(|a| a.0.centre = to(a.0.centre));
    for t in &mut page.texts {
        (t.at, t.along) = (to(t.at), [0.0, -1.0]);
    }
    (page.width, page.height) = (page.height, page.width);
    page
}

/// The page as it is drawn, in a mirror, upright, and both.
pub fn each_way(draw: impl Fn() -> Page) -> [(&'static str, Page); 4] {
    [
        ("level", draw()),
        ("mirrored", mirrored(draw())),
        ("upright", turned(draw())),
        ("upright and mirrored", turned(mirrored(draw()))),
    ]
}

/// What becomes of the number in each way.
pub fn in_each_way(words: &str, draw: impl Fn() -> Page, mut check: impl FnMut(&str, &Size)) {
    for (name, page) in each_way(draw) {
        let sizes = page.sizes().unwrap();
        check(name, one(&sizes, words));
    }
}
