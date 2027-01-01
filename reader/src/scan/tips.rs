//! Small pictures, painted here, for what stands at the tip of an arrow: a short edge or a small chamfer is a line of the part, also
//! when it is no longer than the head is wide. And where two lines only meet, there is no head. Original code.

use super::looks::{Shape, painted};
use super::sheet::Trace;
use crate::shapes::{Point, distance};
use Shape::Line;

/// These shapes with three 7s, so that the letters have a height, 24.
fn trace(shapes: Vec<(Shape, f64)>) -> Trace {
    let mut all = shapes;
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
    super::traced(&pic, seen, 255, (&pic, 1.0), false, 1.0).unwrap()
}

/// A dimension line from x 300 to its head, whose tip is at [`x`, 100]; each step of the head is so much wider than the one before.
fn arrow(x: f64, long: usize, grows: f64) -> Vec<(Shape, f64)> {
    let head = (0..long).map(|k| k as f64).map(|k| {
        let at = x + k;
        (Line([at, 100.0], [at + 1.0, 100.0]), 1.0 + grows * k)
    });
    let line = (Line([x + long as f64, 100.0], [300.0, 100.0]), 2.0);
    head.chain([line]).collect()
}

/// Is this line of the part still there, to some pixels?
fn has(t: &Trace, [a, b]: [Point; 2]) -> bool {
    let near = |p: Point, q: Point| distance(p, q) < 4.0;
    t.lines.iter().any(|l| {
        let [p, q] = l.ends;
        near(p, a) && near(q, b) || near(p, b) && near(q, a)
    })
}

/// Each of these was taken for the ink of the head, as it is no longer than the head is wide.
#[test]
fn a_short_edge_at_the_tip_of_an_arrow_stays() {
    let level = [[100.0, 90.0], [100.0, 110.0]];
    let chamfer = [[90.0, 90.0], [110.0, 110.0]];
    for (long, grows, edge) in [
        (30, 0.6, level),
        (30, 0.8, level),
        (24, 1.0, level),
        (30, 0.6, chamfer),
    ] {
        let mut all = arrow(100.0, long, grows);
        all.push((Line(edge[0], edge[1]), 3.0));
        let t = trace(all);
        let lines = t.lines.iter().map(|l| l.ends);
        assert_eq!(t.arrows.len(), 1, "{long} {grows} {edge:?}");
        assert!(has(&t, edge), "{long} {grows} {edge:?}: {lines:?}");
    }
}

/// A head of 90 degrees counts where a line crosses at its tip. The corner of two lines, the place where one ends at another, and
/// such a shape whose crossing line is at its back are none.
#[test]
fn a_wide_head_needs_a_line_at_its_tip() {
    let cross = |x: f64| (Line([x, 40.0], [x, 160.0]), 2.0);
    let heads = |all: Vec<(Shape, f64)>| trace(all).arrows.len();
    for long in [8, 10, 12] {
        let with = |x: f64| {
            let mut all = arrow(100.0, long, 2.0);
            all.push(cross(x));
            all
        };
        assert_eq!(heads(with(100.0)), 1, "{long}");
        assert_eq!(heads(with(100.0 + long as f64)), 0, "back, {long}");
        assert_eq!(heads(arrow(100.0, long, 2.0)), 0, "alone, {long}");
    }
    for wide in [2.0, 4.0, 6.0, 8.0] {
        let level = || (Line([100.0, 100.0], [300.0, 100.0]), wide);
        for (from, to) in [(100.0, 180.0), (20.0, 100.0), (40.0, 160.0)] {
            let all = vec![level(), (Line([100.0, from], [100.0, to]), wide)];
            assert_eq!(heads(all), 0, "{wide} {from} {to}");
        }
    }
}
