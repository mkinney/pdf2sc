//! An edge that is drawn, but so small on the paper that it falls into the place beside it, is a question (#78). Before, the
//! part came out fuller than it is drawn, without a word. All sheets are made up.
//! A side that is still smaller is built straight and named: fine_sides.rs has its own tests.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, across, box_of, down, round};
use common::{asked, built};

const RULE: &str = "an edge that is drawn too small to be built";
const ONE_PLACE: &str = "two places that are drawn too close to tell apart";
/// The left upper corner of the front view.
const X: f64 = 200.0;
const Y: f64 = 350.0;

fn loop_of(at: P, k: f64, corners: &[P]) -> Vec<L> {
    let spot = |p: &P| [at[0] + p[0] * k, at[1] + p[1] * k];
    let all: Vec<P> = corners.iter().map(spot).collect();
    common::lines_of(&all)
}

/// A bar of 100 mm, 3 points for a mm, with this end: from the front to the back, and from above. Its largest places are `wide`.
fn bar(wide: f64, end: &[P], edges: &[f64]) -> Drawing {
    let (k, w) = (3.0, 3.0 * wide);
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 300.0, Y + w));
    d.solid.extend(box_of(X, Y - 60.0 - w, X + 300.0, Y - 60.0));
    let seen = edges
        .iter()
        .map(|u| [X, Y - 60.0 - u * k, X + 300.0, Y - 60.0 - u * k]);
    d.solid.extend(seen);
    d.solid.extend(loop_of([X + 360.0, Y], k, end));
    d.sizes.extend([
        across(100.0, X, X + 300.0, Y + w + 40.0),
        down(wide, Y, Y + w, X - 30.0),
        down(wide, Y - 60.0 - w, Y - 60.0, X - 30.0),
    ]);
    d
}

/// A plate of 60 x 40 x 10 mm, 3 points for a mm, from three views; this is its front view. `across_it`: where the views from
/// above and from the right have an edge, in mm.
fn plate(front: &[P], from_above: &[f64], from_right: &[f64]) -> Drawing {
    let mut d = Drawing::new();
    let (right, low, side) = (X + 180.0, Y + 120.0, X + 240.0);
    d.solid.extend(loop_of([X, Y], 3.0, front));
    d.solid.extend(box_of(X, Y - 90.0, right, Y - 60.0));
    d.solid.extend(box_of(side, Y, side + 30.0, low));
    let above = from_above.iter().map(|x| X + 3.0 * x);
    d.solid.extend(above.map(|x| [x, Y - 90.0, x, Y - 60.0]));
    let beside = from_right.iter().map(|y| Y + 3.0 * y);
    d.solid.extend(beside.map(|y| [side, y, side + 30.0, y]));
    d.sizes.extend([
        across(60.0, X, right, low + 50.0),
        down(40.0, Y, low, X - 50.0),
        across(10.0, side, side + 30.0, low + 50.0),
    ]);
    d
}

/// Two posts on a base; the right one ends so far below the left one.
fn posts(lower: f64) -> Drawing {
    let front = [
        [0.0, 0.0],
        [15.0, 0.0],
        [15.0, 20.0],
        [45.0, 20.0],
        [45.0, lower],
        [60.0, lower],
        [60.0, 40.0],
        [0.0, 40.0],
    ];
    let edges: &[f64] = if lower > 0.0 { &[lower, 20.0] } else { &[20.0] };
    let mut d = plate(&front, &[15.0, 45.0], edges);
    d.sizes.extend([
        across(15.0, X, X + 45.0, Y + 130.0),
        across(45.0, X, X + 135.0, Y + 140.0),
        down(20.0, Y, Y + 60.0, X - 10.0),
    ]);
    d
}

/// A shaft of 40 x 60 mm, 0.6 points for a mm, with this outline of its upper half: from the left, and out from the middle.
fn shaft(half: &[P]) -> Drawing {
    let (k, m) = (0.6, 300.0);
    let mut d = Drawing::new();
    let mut whole = vec![[0.0, 0.0]];
    whole.extend(half);
    whole.push([60.0, 0.0]);
    for ends in whole.windows(2) {
        for sign in [-k, k] {
            let [a, b] = [ends[0], ends[1]].map(|p| [X + p[0] * k, m + p[1] * sign]);
            d.solid.push([a[0], a[1], b[0], b[1]]);
        }
    }
    d.sizes.push(across(60.0, X, X + 36.0, m + 40.0));
    let at = [0.3, 2.4, 4.5];
    d.sizes
        .push(round("diameter", 40.0, [X + 6.0, m], 12.0, at));
    d
}

#[test]
fn a_tiny_end_view_keeps_its_slanted_sides_or_is_a_question() {
    // A trapezoid of 0.4 mm: each slanted side goes 0.3 points to the side. It was built as a square, a third too full.
    let end = [[0.1, 0.0], [0.3, 0.0], [0.4, 0.4], [0.0, 0.4]];
    asked(&bar(0.4, &end, &[0.1, 0.3]).file(), ONE_PLACE);
    // A corner of 0.1 mm that is cut off is an edge of 0.4 points.
    let end = [[0.1, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.1]];
    let mut cut = bar(1.0, &end, &[0.1]);
    cut.solid.push([X, Y + 0.3, X + 300.0, Y + 0.3]);
    asked(&cut.file(), RULE);
    // With corners where the sizes are, the same small bar is built as it is drawn.
    let end = [[0.0, 0.0], [0.4, 0.4], [0.0, 0.4]];
    let words = "cut to the outlines of the other views";
    built(&bar(0.4, &end, &[]).file(), words);
}

#[test]
fn two_edges_that_are_nearly_level_are_two_places() {
    built(&posts(0.0).file(), "a stepped block of");
    // 0.3 points lower: both posts were built equally high.
    asked(&posts(0.1).file(), ONE_PLACE);
    // What a file rounds is one place.
    built(&posts(0.02).file(), "a stepped block of");
}

#[test]
fn a_window_with_a_slightly_slanted_side_is_a_question() {
    let front = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]];
    let window = |lower: f64| {
        let mut d = plate(&front, &[], &[]);
        let corners = [
            [15.0, 10.0],
            [45.0, 10.0 + lower],
            [45.0, 20.0],
            [15.0, 20.0],
        ];
        d.solid.extend(loop_of([X, Y], 3.0, &corners));
        let walls = [15.0, 45.0].map(|x| X + 3.0 * x);
        d.dashed.extend(walls.map(|x| [x, Y - 90.0, x, Y - 60.0]));
        let floors = [10.0, 20.0].map(|y| Y + 3.0 * y);
        d.dashed
            .extend(floors.map(|y| [X + 240.0, y, X + 270.0, y]));
        d.sizes.extend([
            across(15.0, X, X + 45.0, Y + 130.0),
            across(45.0, X, X + 135.0, Y + 140.0),
            down(10.0, Y, Y + 30.0, X - 10.0),
            down(20.0, Y, Y + 60.0, X - 20.0),
        ]);
        d.file()
    };
    built(&window(0.0), "window 1 in the front view, through");
    asked(&window(0.1), ONE_PLACE);
}

#[test]
fn a_turned_part_keeps_a_slight_taper_and_a_small_chamfer_or_asks() {
    built(&shaft(&[[0.0, 20.0], [60.0, 20.0]]).file(), "a turned part");
    // 0.5 points narrower at one end, which is 1.7 mm on the part: a full cylinder was built.
    asked(&shaft(&[[0.0, 20.0], [60.0, 19.2]]).file(), RULE);
    let chamfer = [[0.0, 20.0], [59.2, 20.0], [60.0, 19.2]];
    asked(&shaft(&chamfer).file(), RULE);
}

/// This line in pieces that are so long, in points, and one more to its end.
fn in_pieces([x0, y0, x1, y1]: L, long: &[f64]) -> Vec<L> {
    let whole = (x1 - x0).hypot(y1 - y0);
    let mut at = vec![0.0];
    for by in long {
        at.push(at[at.len() - 1] + by);
    }
    at.push(whole);
    let spot = |t: f64| [x0 + (x1 - x0) * t / whole, y0 + (y1 - y0) * t / whole];
    let pieces = at.windows(2).map(|w| [spot(w[0]), spot(w[1])]);
    pieces.map(|[a, b]| [a[0], a[1], b[0], b[1]]).collect()
}

#[test]
fn a_straight_side_in_short_pieces_is_one_side() {
    let cut = |mut d: Drawing, which: fn(&L) -> bool| {
        let (cut, mut solid): (Vec<L>, Vec<L>) = d.solid.into_iter().partition(which);
        let long = [0.1, 0.3, 0.4, 0.7, 0.8, 1.0, 3.0, 0.3];
        solid.extend(cut.into_iter().flat_map(|l| in_pieces(l, &long)));
        d.solid = solid;
        d.file()
    };
    built(&cut(posts(0.0), |_| true), "a stepped block of");
    // The end faces of a round, as a program draws them that goes around it in small steps.
    let half = [[0.0, 20.0], [60.0, 20.0]];
    built(&cut(shaft(&half), |l| l[0] == l[2]), "a turned part");
    // A small edge stays one, also when a longer line goes on from it on the inside of the view.
    asked(&cut(posts(0.1), |_| true), ONE_PLACE);
    let front = [
        [0.0, 0.0],
        [30.0, 0.0],
        [30.0, 0.1],
        [60.0, 0.1],
        [60.0, 40.0],
        [0.0, 40.0],
    ];
    let mut step = plate(&front, &[30.0], &[0.1]);
    step.solid.push([X + 90.0, Y + 0.3, X + 90.0, Y + 120.0]);
    step.sizes.push(across(30.0, X, X + 90.0, Y + 140.0));
    asked(&step.file(), RULE);
    asked(&cut(step, |l| l[3] - l[1] > 1.0), RULE);
}

const WHOLE: f64 = std::f64::consts::TAU;
const AT: [f64; 3] = [0.3, 2.4, 4.5];

#[test]
fn the_middles_of_two_holes_that_are_nearly_level_are_two_places() {
    let front = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]];
    // Two holes of 6 mm. The right one lies so far below the left one, and only the left one has its height as a size.
    let holes = |lower: f64| {
        let mut d = plate(&front, &[], &[]);
        for [x, y] in [[15.0, 20.0], [45.0, 20.0 + lower]] {
            let c = [X + 3.0 * x, Y + 3.0 * y];
            d.arcs.push([c[0], c[1], 9.0, 0.0, WHOLE]);
            for off in [-9.0, 9.0] {
                let (x, y) = (c[0] + off, c[1] + off);
                d.dashed.push([x, Y - 90.0, x, Y - 60.0]);
                d.dashed.push([X + 240.0, y, X + 270.0, y]);
            }
        }
        let left = round("diameter", 6.0, [X + 45.0, Y + 60.0], 9.0, AT);
        d.sizes.extend([
            left.words("THRU").times(2),
            across(15.0, X, X + 45.0, Y + 130.0),
            across(45.0, X, X + 135.0, Y + 140.0),
            down(20.0, Y, Y + 60.0, X - 10.0),
        ]);
        d.file()
    };
    built(&holes(0.0), "hole 1 (2 times)");
    // The middle of a round is less exact than the end of a line: 0.22 points are level.
    built(&holes(0.073), "hole 1 (2 times)");
    // 0.3 points lower: both got the height of the left one.
    asked(&holes(0.1), ONE_PLACE);
}

#[test]
fn a_hole_that_is_nearly_level_with_a_step_has_a_place_of_its_own() {
    // In the left post a hole of 6 mm, so many mm below the step beside it, whose height is the only one with a size.
    let step = |lower: f64| {
        let mut d = posts(0.0);
        let c = [X + 22.5, Y + 60.0 + 3.0 * lower];
        d.arcs.push([c[0], c[1], 9.0, 0.0, WHOLE]);
        for off in [-9.0, 9.0] {
            let (x, y) = (c[0] + off, c[1] + off);
            d.dashed.push([x, Y - 90.0, x, Y - 60.0]);
            d.dashed.push([X + 240.0, y, X + 270.0, y]);
        }
        let hole = round("diameter", 6.0, c, 9.0, AT).words("THRU");
        d.sizes.extend([hole, across(7.5, X, c[0], Y + 135.0)]);
        d.file()
    };
    built(&step(0.0), "hole 1");
    asked(&step(0.1), ONE_PLACE);
}

/// A bush of 40 x 30 mm, 3 points for a mm, whose bore of 20 mm only dashed lines show, and its view from the left. `wall`: the
/// upper half of the bore, in points from the left and out from the middle. `edges`: where it has an edge from wall to wall.
fn bush(wall: &[P], edges: &[f64]) -> Drawing {
    let m = 300.0;
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, m - 60.0, X + 90.0, m + 60.0));
    for ends in wall.windows(2) {
        for sign in [-1.0, 1.0] {
            let [a, b] = [ends[0], ends[1]].map(|p| [X + p[0], m + p[1] * sign]);
            d.dashed.push([a[0], a[1], b[0], b[1]]);
        }
    }
    let edges = edges.iter().map(|x| [X + x, m - 30.0, X + x, m + 30.0]);
    d.dashed.extend(edges);
    d.sizes.push(across(30.0, X, X + 90.0, m + 90.0));
    for (wide, r) in [(40.0, 60.0), (20.0, 30.0)] {
        d.arcs.push([80.0, m, r, 0.0, WHOLE]);
        d.sizes.push(round("diameter", wide, [80.0, m], r, AT));
    }
    d
}

#[test]
fn a_small_hidden_edge_of_a_turned_part_is_a_question() {
    let bore = "a bore from end to end";
    built(&bush(&[[0.0, 30.0], [90.0, 30.0]], &[]).file(), bore);
    // The last dash of a wall can end in a gap, a little before the end of the part.
    built(&bush(&[[0.0, 30.0], [89.7, 30.0]], &[]).file(), bore);
    // Nor has the edge at its end to be drawn where the end of the part is.
    built(&bush(&[[0.3, 30.0], [90.0, 30.0]], &[0.3]).file(), bore);
    // A chamfer of 0.1 mm at the mouth, with its edge and without it: the bore came out straight.
    let mouth = [[0.0, 30.3], [0.3, 30.0], [90.0, 30.0]];
    asked(&bush(&mouth, &[0.3]).file(), RULE);
    asked(&bush(&mouth, &[]).file(), RULE);
    let steep = [[0.0, 34.0], [0.3, 30.0], [90.0, 30.0]];
    asked(&bush(&steep, &[]).file(), RULE);
    // The same with a round.
    let mut rounded = bush(&[[0.3, 30.0], [90.0, 30.0]], &[0.3]);
    let quarter = WHOLE / 4.0;
    rounded.dashed_arcs = vec![
        [X + 0.3, 300.0 - 30.3, 0.3, quarter, quarter],
        [X + 0.3, 300.0 + 30.3, 0.3, 2.0 * quarter, quarter],
    ];
    asked(&rounded.file(), RULE);
}

#[test]
fn a_small_step_in_a_hidden_bore_or_on_a_shaft_is_a_question() {
    // 0.1 mm on the radius. The edge goes from wall to wall, so no short piece shows the step.
    let step = [[0.0, 30.3], [45.0, 30.3], [45.0, 30.0], [90.0, 30.0]];
    let mut hidden = bush(&step, &[45.0]);
    hidden.dashed.retain(|l| (l[3] - l[1]).abs() != 0.3);
    hidden.sizes.push(across(15.0, X, X + 45.0, 385.0));
    asked(&hidden.file(), RULE);
    let seen = |thin: f64| {
        let mut d = shaft(&[[0.0, 20.0], [30.0, 20.0], [30.0, thin], [60.0, thin]]);
        d.solid.retain(|l| l[0] != l[2] || l[0] != X + 18.0);
        d.solid.push([X + 18.0, 288.0, X + 18.0, 312.0]);
        d.sizes.push(across(30.0, X, X + 18.0, 330.0));
        d.file()
    };
    asked(&seen(19.7), RULE);
    // A larger one is built with a mark, as before.
    built(&seen(19.5), "is drawn 39 mm wide, and its number counts");
}
