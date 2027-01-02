//! Made-up `Page` drawings for tests that work directly on `Page::sizes()` without PDF encoding.
//! Provenance: original code.
#![allow(dead_code)]

use pdf2sc_reader::scan::Doubtful;
use pdf2sc_reader::shapes::{Arc, Point};
use pdf2sc_reader::sizes::{Size, Sizes};
use pdf2sc_reader::{Page, Pen, Text};

pub fn pen() -> Pen {
    Pen {
        width: 0.5,
        dash: "none",
        color: None,
    }
}

pub fn blank() -> Page {
    let mut page = Page::default();
    page.width = 600.0;
    page.height = 400.0;
    page
}

pub fn line(page: &mut Page, a: Point, b: Point) {
    page.lines.push(([a, b], Some(pen())));
}

pub fn rect(page: &mut Page, x0: f64, y0: f64, x1: f64, y1: f64) {
    line(page, [x0, y0], [x1, y0]);
    line(page, [x1, y0], [x1, y1]);
    line(page, [x1, y1], [x0, y1]);
    line(page, [x0, y1], [x0, y0]);
}

pub fn arc(page: &mut Page, centre: Point, radius: f64, from: f64, sweep: f64) {
    page.arcs.push((
        Arc {
            centre,
            radius,
            from,
            sweep,
            off: 0.0,
            flat: None,
        },
        pen(),
    ));
}

/// Filled arrow head of length 7 and width 2.4 pointing along unit vector `way` with its tip at `tip`.
pub fn head(page: &mut Page, tip: Point, way: Point) {
    let foot = [tip[0] - 7.0 * way[0], tip[1] - 7.0 * way[1]];
    let perp = [-way[1], way[0]];
    let a = [foot[0] + 1.2 * perp[0], foot[1] + 1.2 * perp[1]];
    let b = [foot[0] - 1.2 * perp[0], foot[1] - 1.2 * perp[1]];
    page.fills.push(vec![tip, a, b]);
}

/// Horizontal text at baseline `at` (y-down page) with Helvetica-like width.
pub fn text(page: &mut Page, s: &str, at: Point, height: f64) {
    let width = 0.56 * height * s.chars().count() as f64;
    text_wide(page, s, at, width, height);
}

pub fn text_wide(page: &mut Page, s: &str, at: Point, width: f64, height: f64) {
    page.texts.push(Text {
        text: s.into(),
        at,
        along: [1.0, 0.0],
        width,
        height,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    });
}

/// Horizontal inside dimension line `[x, y]..[x + long, y]` with extension lines, arrow heads, and optional number above it.
pub fn dim(page: &mut Page, number: Option<&str>, x: f64, y: f64, long: f64) {
    let end = x + long;
    line(page, [x, y], [end, y]);
    for at in [x, end] {
        line(page, [at, y - 4.0], [at, y + 30.0]);
    }
    head(page, [x, y], [-1.0, 0.0]);
    head(page, [end, y], [1.0, 0.0]);
    if let Some(s) = number {
        let w = 0.56 * 10.0 * s.chars().count() as f64;
        text(page, s, [x + long / 2.0 - w / 2.0, y - 4.0], 10.0);
    }
}

/// A 600x400 sheet with mm unit and two sure lengths establishing a scale of 0.5 mm per point.
pub fn scaled() -> Page {
    let mut page = blank();
    dim(&mut page, Some("100"), 60.0, 60.0, 200.0);
    dim(&mut page, Some("50"), 340.0, 60.0, 100.0);
    text(&mut page, "ALL DIMENSIONS IN MM", [60.0, 350.0], 10.0);
    page
}

pub fn one<'a>(all: &'a Sizes, label: &str) -> &'a Size {
    let mut found = all.sizes.iter().filter(|s| s.text == label);
    let size = found
        .next()
        .unwrap_or_else(|| panic!("no {label}: {all:#?}"));
    assert!(found.next().is_none(), "{label} appears twice: {all:#?}");
    size
}

/// The first sign `sign` of the text `said` was not clear; `second`: only the second reader saw that text.
pub fn unclear(page: &mut Page, said: &str, sign: char, other: char, second: bool) {
    let text = page.texts.iter_mut().find(|t| t.text == said);
    let text = text.expect("its text");
    let all = text.text.chars().count() as f64;
    let before = text.text.chars().take_while(|c| *c != sign).count() as f64;
    let at = [
        text.at[0] + text.width * (before + 0.5) / all,
        text.at[1] - 0.35 * text.height,
    ];
    text.unclear.push(Doubtful {
        at,
        sign,
        other: Some(other),
        lost: false,
        second,
    });
}
