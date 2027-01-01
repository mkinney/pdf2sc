//! Edges and the lines of sizes in one pen and one color (#312): those of the sizes get a thinner pen. Original code.

mod common;

use common::drawn::{self, length, two};
use common::{Sheet, with};

/// Two views with a gap below the lines that lead to the sizes.
const VIEWS: &str = "60 200 200 100 re S 340 200 100 100 re S\n";

/// How many lines keep the widest pen, and how many were taken.
fn edges(sheet: &Sheet) -> (usize, usize) {
    let mut page = sheet.read().unwrap();
    let taken = page.thin_by_one_pen();
    assert_eq!(taken, page.one_pen);
    let pens = page.lines.iter().filter_map(|(_, pen)| pen.as_ref());
    let widest = pens.clone().map(|p| p.width).fold(0.0, f64::max);
    (pens.filter(|p| p.width > 0.8 * widest).count(), taken)
}

/// The eight edges of the views stay, and the line that each sheet of these tests has. A dimension line and the two lines that
/// lead to it are taken by the arrows, three for each size.
#[test]
fn lines_with_arrows_and_what_hangs_on_them_are_no_edges() {
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}", two())));
    assert_eq!((kept, taken), (9, 6));
}

/// An edge that an arrow points at stays: the line behind the arrow is taken, and not the one before it.
#[test]
fn an_edge_at_the_point_of_an_arrow_stays() {
    let step = "60 250 m 260 250 l S\n";
    let inside = length("60", 100.0, 280.0, 120.0);
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}{step}{inside}", two())));
    assert_eq!(kept, 10);
    assert!(taken >= 7, "{taken}");
}

/// A sheet whose sizes have a thinner pen already says it by that, and nothing is taken.
#[test]
fn a_sheet_with_two_pens_is_left_alone() {
    let sizes = two();
    let (_, taken) = edges(&with(&format!("0.3 w {sizes}1 w {VIEWS}")));
    assert_eq!(taken, 0);
}

/// Views alone have nothing that tells of a size.
#[test]
fn a_sheet_without_arrows_is_left_alone() {
    assert_eq!(edges(&with(VIEWS)), (9, 0));
}

/// A frame, and the sign in a title block, can have a wider pen than the part. No arrow is near them, so the part's own pen is asked.
#[test]
fn a_wider_sign_far_from_all_arrows_is_not_the_pen_of_the_edges() {
    let count = |sign: &str| {
        let page = with(&format!("{sign}{}{VIEWS}", two())).read().unwrap();
        page.of_sizes().lines.iter().filter(|l| l.1).count()
    };
    assert_eq!(count(""), 6);
    assert_eq!(count("3 w 560 10 20 14 re S 1 w "), 6);
}

/// Strokes in one line, each from its first to its second number, at this height.
fn strokes(y: f64, all: &[[f64; 2]]) -> String {
    let one = |[a, b]: &[f64; 2]| format!("{a} {y} m {b} {y} l S\n");
    all.iter().map(one).collect()
}

/// A program can write each dash as a line of its own (#582): a hidden line from edge to edge, and a middle line that goes out of the
/// part. They are no edges.
#[test]
fn the_strokes_of_dashed_lines_are_no_edges() {
    let hidden = [[60.0, 68.0], [71.0, 77.0], [80.0, 86.0], [89.0, 260.0]];
    let hidden = strokes(230.0, &hidden);
    let middle = strokes(250.0, &[[330.0, 372.0], [378.0, 384.0], [390.0, 448.0]]);
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}{hidden}{middle}", two())));
    assert_eq!((kept, taken), (9, 13));
}

/// The line of a diameter runs through the middle of its hole at a slant, and the short stroke there lies on it too.
#[test]
fn a_slanted_line_through_a_middle_line_takes_no_stroke_from_its_row() {
    let middle = strokes(250.0, &[[330.0, 378.0], [383.0, 388.0], [393.0, 448.0]]);
    let slanted = format!(
        "{}355 246.9 m 416 253.1 l S\n",
        drawn::round(385.5, 250.0, 30.0)
    );
    let heads = "355 246.9 m 362 248.8 l 362 246.4 l f 416 253.1 m 409 251.2 l 409 253.6 l f\n";
    let sheet = with(&format!("{}{VIEWS}{middle}{slanted}{heads}", two()));
    assert_eq!(edges(&sheet), (9, 10));
}

/// The arc of a round corner goes on to the arrow of its radius, which comes from beyond its end (#582): the corner stays an edge, and
/// what goes on is none. An arc without an arrow that ends there stays too.
#[test]
fn an_arc_that_goes_on_to_an_arrow_is_no_edge() {
    let corner = "460 260 m 471.05 260 480 251.05 480 240 c S\n";
    let more = "480 240 m 480 234.7 477.9 229.6 474.14 225.86 c S\n";
    let arrow = "474.14 225.86 m 500 200 l S 474.14 225.86 m 479.9 221.8 l 478.2 220.1 l f\n";
    let arcs = |said: String| {
        let mut page = with(&said).read().unwrap();
        page.thin_by_one_pen();
        let mut widths: Vec<f64> = page.arcs.iter().map(|(_, pen)| pen.width).collect();
        widths.sort_by(f64::total_cmp);
        widths
            .iter()
            .map(|w| w / widths[widths.len() - 1])
            .collect::<Vec<f64>>()
    };
    let sides = "440 260 m 460 260 l S 480 240 m 490 240 l S\n";
    assert_eq!(
        arcs(format!("{}{VIEWS}{sides}{corner}{more}{arrow}", two())),
        [0.5, 1.0]
    );
    let plain = arcs(format!("{}{VIEWS}{sides}{corner}{more}", two()));
    assert!(plain.iter().all(|w| *w == 1.0), "{plain:?}");
}

/// The teeth of a comb lie in one line with gaps between them too, but each ends at the sides of its tooth.
#[test]
fn the_teeth_of_a_comb_stay_edges() {
    let tooth = |i: i32| {
        let x = 80.0 + 20.0 * f64::from(i);
        let (a, b) = (x + 10.0, x + 20.0);
        let low = format!("{x} 250 m {a} 250 l S {a} 250 m {a} 230 l S");
        format!("{low} {a} 230 m {b} 230 l S {b} 230 m {b} 250 l S\n")
    };
    let comb: String = (0..8).map(tooth).collect();
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}{comb}", two())));
    assert_eq!((kept, taken), (9 + 32, 6));
}

/// Two pieces are no row: an edge can go on behind something. And a slanted edge with a chamfer at its end stays.
#[test]
fn two_pieces_and_slanted_edges_stay() {
    let pieces = strokes(230.0, &[[60.0, 150.0], [155.0, 260.0]]);
    let slanted = "60 220 m 250 290 l S 250 290 m 260 280 l S\n";
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}{pieces}{slanted}", two())));
    assert_eq!((kept, taken), (9 + 4, 6));
}

/// Thousands of lines on one straight line end in a moment, and are no dashes.
#[test]
fn a_crowd_of_strokes_is_looked_at_in_a_moment() {
    let stroke = |i: i32| [60.0 + 0.06 * f64::from(i), 61.0 + 0.06 * f64::from(i)];
    let many: Vec<[f64; 2]> = (0..3000).map(stroke).collect();
    let sheet = with(&format!("{}{VIEWS}{}", two(), strokes(230.0, &many)));
    let start = std::time::Instant::now();
    edges(&sheet);
    assert!(start.elapsed().as_secs() < 20);
}
