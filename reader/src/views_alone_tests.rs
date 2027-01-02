//! What is a view on a picture and what only stands beside it (#360). All shapes are made up here. Original code.

use crate::Page;
use crate::pen::Pen;
use crate::shapes::{Arc, Point};
use crate::sight::Text;
use std::f64::consts::TAU;

const EDGE: f64 = 1.6;
const THIN: f64 = 0.7;

fn pen(width: f64) -> Pen {
    Pen {
        width,
        dash: "none",
        color: None,
    }
}

/// A picture with these edges, one thin line far from them, and arrow heads with their tips and the middles of their bases.
fn picture(edges: &[[Point; 2]], heads: &[[Point; 2]]) -> Page {
    let mut page = Page::new(800.0, 600.0, false);
    page.scanned = true;
    let edges = edges.iter().map(|l| (*l, Some(pen(EDGE))));
    page.lines = edges.collect();
    page.lines
        .push(([[600.0, 500.0], [700.0, 500.0]], Some(pen(THIN))));
    let head = |[tip, base]: &[Point; 2]| {
        let [dx, dy] = [(base[0] - tip[0]) / 4.0, (base[1] - tip[1]) / 4.0];
        vec![
            *tip,
            [base[0] - dy, base[1] + dx],
            [base[0] + dy, base[1] - dx],
        ]
    };
    page.fills = heads.iter().map(head).collect();
    page
}

fn plate([left, top, right, bottom]: [f64; 4]) -> Vec<[Point; 2]> {
    vec![
        [[left, top], [right, top]],
        [[right, top], [right, bottom]],
        [[right, bottom], [left, bottom]],
        [[left, bottom], [left, top]],
    ]
}

const PLATE: [f64; 4] = [100.0, 100.0, 300.0, 200.0];

/// The lines that have the pen of the edges after the look.
fn heavy(page: &mut Page) -> Vec<[Point; 2]> {
    page.views_alone();
    edges(page)
}

fn edges(page: &Page) -> Vec<[Point; 2]> {
    let is_edge = |p: &Option<Pen>| p.as_ref().is_some_and(|p| p.width == EDGE);
    let lines = page.lines.iter().filter(|(_, p)| is_edge(p));
    lines.map(|(l, _)| *l).collect()
}

fn with(more: &[[Point; 2]]) -> Vec<[Point; 2]> {
    let mut all = plate(PLATE);
    all.extend(more);
    all
}

#[test]
fn an_edge_that_runs_on_as_an_extension_line_is_cut_at_the_outline() {
    let mut all = plate(PLATE);
    all[0] = [[85.0, 100.0], [300.0, 100.0]];
    let mut page = picture(&all, &[]);
    assert_eq!(page.views_alone(), 1);
    assert_eq!(page.lines.len(), 6, "nothing is thrown away");
    let kept = edges(&page);
    assert!(kept.contains(&[[100.0, 100.0], [300.0, 100.0]]), "{kept:?}");
    assert_eq!(kept.len(), 4);
}

#[test]
fn an_outline_with_a_gap_stays_whole() {
    let mut all = plate(PLATE);
    all[1] = [[300.0, 100.0], [300.0, 180.0]];
    // A small corner is all that closes in it.
    all.push([[100.0, 192.0], [108.0, 192.0]]);
    all.push([[108.0, 192.0], [108.0, 200.0]]);
    all.extend(plate([400.0, 120.0, 500.0, 220.0]));
    assert_eq!(heavy(&mut picture(&all, &[])).len(), all.len());
}

#[test]
fn a_letter_goes_and_a_hole_and_a_pin_in_line_stay() {
    let letter = plate([400.0, 300.0, 405.0, 307.0]);
    let hole = plate([150.0, 150.0, 156.0, 156.0]);
    let pin = plate([320.0, 100.0, 326.0, 200.0]);
    let more: Vec<_> = [letter.clone(), hole, pin].concat();
    let kept = heavy(&mut picture(&with(&more), &[]));
    assert_eq!(kept.len(), 12);
    assert!(letter.iter().all(|l| !kept.contains(l)));
}

#[test]
fn a_stroke_that_stands_alone_goes_and_a_long_line_stays() {
    let stroke = [[400.0, 300.0], [400.0, 306.0]];
    let long = [[400.0, 400.0], [470.0, 400.0]];
    let kept = heavy(&mut picture(&with(&[stroke, long]), &[]));
    assert!(!kept.contains(&stroke) && kept.contains(&long));
}

#[test]
fn the_shoulder_under_a_text_goes() {
    let shoulder = [[398.0, 303.0], [432.0, 303.0]];
    let mut page = picture(&with(&[shoulder]), &[]);
    page.texts.push(Text {
        text: "R12".into(),
        at: [400.0, 300.0],
        along: [1.0, 0.0],
        width: 30.0,
        height: 9.0,
        unsure: false,
        unclear: Vec::new(),
        parts: Vec::new(),
        by_shape: Vec::new(),
    });
    assert_eq!(heavy(&mut page), plate(PLATE));
}

/// Two extension lines and the line between them close a shape with the plate: the heads say that it is none.
#[test]
fn a_size_that_closes_a_shape_with_the_part_goes() {
    let more = [
        [[100.0, 200.0], [100.0, 234.0]],
        [[300.0, 200.0], [300.0, 234.0]],
        [[100.0, 230.0], [300.0, 230.0]],
    ];
    let heads = [
        [[100.0, 230.0], [105.5, 230.0]],
        [[300.0, 230.0], [294.5, 230.0]],
    ];
    assert_eq!(heavy(&mut picture(&with(&more), &heads)), plate(PLATE));
}

/// Two edges at a small angle leave a dark corner that looks like a head, and so does a small blot.
#[test]
fn an_edge_behind_a_dark_corner_stays() {
    let wedge = [
        [[400.0, 100.0], [480.0, 100.0]],
        [[480.0, 100.0], [400.0, 125.0]],
        [[400.0, 125.0], [400.0, 100.0]],
    ];
    let heads = [
        [[600.0, 300.0], [605.5, 300.0]],
        [[700.0, 300.0], [694.5, 300.0]],
        // The corner, and the blot.
        [[480.0, 100.0], [474.5, 100.8]],
        [[300.0, 100.0], [298.0, 100.0]],
    ];
    let all = with(&wedge);
    assert_eq!(heavy(&mut picture(&all, &heads)), all);
}

#[test]
fn a_round_as_small_as_a_letter_goes_when_it_is_no_hole() {
    let mut page = picture(&plate(PLATE), &[]);
    let round = |centre: Point| Arc {
        centre,
        radius: 3.0,
        from: 0.0,
        sweep: TAU,
        off: 0.0,
        flat: None,
    };
    page.arcs = vec![
        (round([200.0, 150.0]), pen(EDGE)),
        (round([400.0, 350.0]), pen(EDGE)),
    ];
    assert_eq!(page.views_alone(), 1);
    assert_eq!(page.arcs[0].1.width, EDGE);
    assert_eq!(page.arcs[1].1.width, THIN);
}

#[test]
fn a_page_of_a_pdf_is_left_as_it_is() {
    let mut page = picture(&with(&[[[400.0, 300.0], [400.0, 306.0]]]), &[]);
    page.scanned = false;
    assert_eq!(page.views_alone(), 0);
    assert!(page.copy_of_picture().is_none());
}

/// Three views in the pen of the edges, and the long lines of sizes in the thin one that end at them. The arrows alone would ask to
/// take both pens for one.
#[test]
fn two_pens_stay_two_when_the_wide_one_alone_draws_three_views_in_line() {
    let views = [
        PLATE,
        [100.0, 260.0, 300.0, 400.0],
        [360.0, 100.0, 500.0, 200.0],
    ];
    let mut all: Vec<[Point; 2]> = views.into_iter().flat_map(plate).collect();
    let heads = [
        [[100.0, 460.0], [108.0, 460.0]],
        [[300.0, 460.0], [292.0, 460.0]],
    ];
    let before = all.len();
    all.push([[180.0, 330.0], [190.0, 330.0]]);
    let mut page = picture(&all, &heads);
    // A pen that is less than twice as thin.
    let thin = Some(pen(0.9));
    let size: [[Point; 2]; 3] = [
        [[100.0, 400.0], [100.0, 470.0]],
        [[300.0, 400.0], [300.0, 470.0]],
        [[100.0, 460.0], [300.0, 460.0]],
    ];
    page.lines
        .retain(|(_, p)| p.as_ref().is_some_and(|p| p.width == EDGE));
    page.lines.extend(size.map(|l| (l, thin.clone())));
    let left = heavy(&mut page);
    assert!(left.len() >= before);
    assert!(size.iter().all(|l| !left.contains(l)), "{left:?}");
}

/// On a picture in color the part of this look has to say which ink nobody could read.
#[test]
fn the_page_knows_that_its_picture_was_in_color() {
    let mut all = plate(PLATE);
    all[0] = [[85.0, 100.0], [300.0, 100.0]];
    let mut black = picture(&all, &[]);
    let mut page = picture(&all, &[]);
    if let Some(pen) = page.lines[1].1.as_mut() {
        pen.color = Some([200, 0, 0]);
    }
    assert!(black.views_alone() > 0 && !black.alone_in_color);
    assert!(page.views_alone() > 0 && page.alone_in_color);
}
