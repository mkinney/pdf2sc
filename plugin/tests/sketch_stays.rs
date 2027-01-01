//! A view that stays as it is drawn, whole or in part, is named, and nothing is promised for it (#359). The sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use common::views::{Seen, comb, plate, seen, web};
use std::f64::consts::TAU;
use std::time::{Duration, Instant};

#[test]
fn a_view_with_too_many_places_says_that_no_size_moves_it() {
    let few = seen(&plate(10));
    assert_eq!(few.drives(0), 2);
    assert!(few.says("the outline follows"), "{:?}", few.rows);
    let many = seen(&plate(40));
    assert_eq!(many.drives(0), 0);
    assert!(many.says("View 1 stays as it is drawn"), "{:?}", many.rows);
    // Nothing follows here, no other size says these, and the places have sizes.
    for wrong in ["the outline follows", "the others say", "no size: "] {
        assert!(!many.says(wrong), "{wrong}: {:?}", many.rows);
    }
    assert!(many.says("100 mm, 60 mm"), "{:?}", many.rows);
}

/// A front view with all sizes, and the view from the right with only its own width, or with nothing.
fn two_views(width: bool) -> Drawing {
    let front = box_of(100.0, 100.0, 420.0, 260.0);
    let right = box_of(500.0, 100.0, 580.0, 260.0);
    let mut out = Drawing {
        solid: [front, right].concat(),
        sizes: vec![
            across(80.0, 100.0, 420.0, 80.0),
            down(40.0, 100.0, 260.0, 60.0),
        ],
        ..Drawing::new()
    };
    if width {
        out.sizes.push(across(20.0, 500.0, 580.0, 80.0));
    }
    out
}

#[test]
fn a_view_without_a_dimension_is_named_beside_one_that_moves() {
    let bare = seen(&two_views(false));
    assert_eq!([bare.drives(0), bare.drives(1)], [2, 0]);
    assert!(bare.says("View 2 has no dimension"), "{:?}", bare.rows);
    // Two of them stand in one row.
    let mut three = two_views(false);
    three.solid.extend(box_of(100.0, 340.0, 420.0, 420.0));
    let three = seen(&three);
    assert!(three.says("2 views have no dimension"), "{:?}", three.rows);
    // With a size it has its own row about the places that stay.
    let both = seen(&two_views(true));
    assert!(!both.says("no dimension"), "{:?}", both.rows);
    assert!(both.says("of view 2 "), "{:?}", both.rows);
}

/// Beside a view that no size moves, nothing is said of another one that does move.
#[test]
fn a_view_without_a_dimension_beside_one_that_stays_promises_nothing() {
    let mut sheet = plate(40);
    sheet.solid.extend(box_of(600.0, 700.0, 680.0, 860.0));
    let seen = seen(&sheet);
    assert!(seen.says("View 2 has no dimension"), "{:?}", seen.rows);
    for wrong in ["moves another view", "outline moves", "outline follows"] {
        assert!(!seen.says(wrong), "{wrong}: {:?}", seen.rows);
    }
}

fn is_soon(name: &str, sheet: &Drawing, views: usize) -> Seen {
    let start = Instant::now();
    let seen = seen(sheet);
    let took = start.elapsed();
    println!("{name}: {took:?}");
    assert_eq!(seen.sketches.len(), views, "{name}");
    assert!(took < Duration::from_secs(20), "{name}: {took:?}");
    seen
}

/// A drawing is hostile input: a view with few places, and thousands of lines or rounds between them.
#[test]
fn a_dense_view_ends_soon_and_says_that_it_stays() {
    let web = is_soon("web", &web(3900), 1);
    assert!(web.says("View 1 stays as it is drawn"), "{:?}", web.rows);
    // 20 corners and 32 middles are not too many places. Only the work is too much.
    let mut rounds = plate(4);
    for i in 0..3000 {
        let at = [
            150.0 + 40.0 * (i % 8) as f64,
            230.0 + 40.0 * (i / 8 % 4) as f64,
        ];
        let r = 2.0 + 0.004 * i as f64;
        rounds.arcs.push([at[0], at[1], r, 0.0, TAU]);
    }
    let rounds = is_soon("rounds", &rounds, 1);
    let stays = rounds.says("View 1 stays as it is drawn");
    assert!(stays, "{:?}", rounds.rows);
}

/// All of them together take more work than one sheet may. The simple view beside them still follows its sizes.
#[test]
fn many_full_views_end_soon_too() {
    let mut sheet = two_views(false);
    for i in 0..24 {
        let at = [
            100.0 + 500.0 * f64::from(i % 5),
            700.0 + 400.0 * f64::from(i / 5),
        ];
        sheet.solid.extend(comb(at, 23));
        sheet
            .sizes
            .push(across(100.0, at[0], at[0] + 400.0, at[1] - 20.0));
    }
    let seen = is_soon("combs", &sheet, 26);
    assert!(seen.says("the outline follows"), "{:?}", seen.rows);
}

/// A plain outline is no dense view, up to the 100 places that a view may have.
#[test]
fn a_plain_outline_of_up_to_100_places_follows_its_sizes() {
    for notches in 21..=24 {
        let seen = is_soon(&format!("{notches} notches"), &plate(notches), 1);
        assert_eq!(seen.drives(0), 2, "{notches}: {:?}", seen.rows);
    }
}

/// The same with a half round of 1 mm for each notch, which has three places.
#[test]
fn an_outline_with_many_rounds_follows_its_sizes_too() {
    for rounds in [16, 32] {
        let mut sheet = plate(0);
        let edge = sheet.solid.remove(0);
        let mut from = edge[0];
        for i in 0..rounds {
            let left = 108.0 + 8.0 * f64::from(i);
            sheet.solid.push([from, edge[1], left, edge[1]]);
            let half = std::f64::consts::PI;
            sheet.arcs.push([left + 2.0, edge[1], 2.0, 0.0, half]);
            from = left + 4.0;
        }
        sheet.solid.push([from, edge[1], edge[2], edge[3]]);
        let seen = is_soon(&format!("{rounds} rounds"), &sheet, 1);
        assert_eq!(seen.drives(0), 2, "{rounds}: {:?}", seen.rows);
    }
}

/// `others`: how many plates without any size stand beside it, and how many notches each of them has.
fn among_others(notches: usize, others: usize, each: usize) -> Drawing {
    let mut out = plate(notches);
    for i in 0..others {
        let [column, row] = [i % 4, i / 4].map(|k| k as f64);
        let at = [100.0 + 500.0 * column, 600.0 + 400.0 * row];
        out.solid.extend(comb(at, each));
    }
    out
}

#[test]
fn views_without_a_size_take_no_work_from_one_that_has_sizes() {
    for [notches, others, each] in [[16, 8, 15], [14, 16, 13], [24, 40, 20]] {
        let name = format!("{notches} notches beside {others} of {each}");
        let seen = is_soon(&name, &among_others(notches, others, each), others + 1);
        assert_eq!(seen.drives(0), 2, "{name}: {:?}", seen.rows);
    }
}

/// Nor do those whose only size does not fit them.
#[test]
fn views_whose_size_does_not_fit_take_no_work_either() {
    let mut sheet = among_others(24, 16, 23);
    for i in 0..16 {
        let [x, y] = [100.0 + 500.0 * f64::from(i % 4), 580.0];
        let y = y + 400.0 * f64::from(i / 4);
        sheet.sizes.push(across(77.0, x, x + 400.0, y));
    }
    // Enough right ones for the scale of the sheet.
    for i in 0..20 {
        let left = 108.0 + 8.0 * f64::from(i);
        sheet.sizes.push(across(1.0, left, left + 4.0, 130.0));
    }
    let seen = is_soon("sizes that do not fit", &sheet, 17);
    assert!(seen.drives(0) > 2, "{:?}", seen.rows);
}
