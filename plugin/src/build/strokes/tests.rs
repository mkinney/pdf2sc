//! The tests of strokes.rs: rounds in pieces, and what is none.
//! Provenance: original code.

use super::super::page::Line;
use super::*;

/// Strokes on a circle between two angles in degrees, their places rounded to a grid.
fn strokes(r: f64, from: f64, to: f64, n: u32, grid: f64) -> Vec<Line> {
    let on = |i: u32| {
        let t = (from + (to - from) * f64::from(i) / f64::from(n)).to_radians();
        let p = [300.0 + r * t.cos(), 200.0 + r * t.sin()];
        p.map(|v| {
            if grid > 0.0 {
                (v / grid).round() * grid
            } else {
                v
            }
        })
    };
    let all = (0..n).map(|i| (on(i), on(i + 1)));
    all.filter(|(a, b)| dist(*a, *b) > 0.01).collect()
}

fn put(lines: Vec<Line>, arcs: Vec<Arc>) -> Group {
    let mut group = Group {
        lines,
        arcs,
        ..Group::default()
    };
    whole_rounds(&mut group);
    group
}

#[test]
fn strokes_and_arcs_that_come_back_are_a_circle() {
    for grid in [0.0, 0.1, 0.12] {
        let arc = Arc {
            centre: [300.0, 200.0],
            radius: 3.2,
            from: 0.0,
            sweep: PI,
            id: 0,
            other: None,
        };
        let mut lines = strokes(3.2, 180.0, 360.0, 12, 0.0);
        let got = put(lines.clone(), vec![arc]);
        assert!(got.lines.is_empty() && got.arcs.len() == 1 && got.arcs[0].whole());
        lines = strokes(3.2, 0.0, 360.0, 24, grid);
        lines.reverse();
        let got = put(lines, Vec::new());
        assert!(got.lines.is_empty() && got.arcs[0].whole(), "{grid}");
        assert!((got.arcs[0].radius - 3.2).abs() < 0.05);
        assert!(dist(got.arcs[0].centre, [300.0, 200.0]) < 0.05);
    }
}

/// A file can have a part of a small round as an arc and the rest as three strokes, whose places are on a grid of 0.1.
#[test]
fn few_strokes_and_an_arc_are_a_small_circle() {
    for r in [0.9, 1.3] {
        let arc = Arc {
            centre: [300.0, 200.0],
            radius: r,
            from: 0.0,
            sweep: 1.5 * PI,
            id: 0,
            other: None,
        };
        let got = put(strokes(r, 270.0, 360.0, 3, 0.1), vec![arc]);
        assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r}");
        assert!(got.arcs[0].whole() && (got.arcs[0].radius - r).abs() < 0.08);
    }
}

#[test]
fn a_round_between_two_sides_ends_at_them() {
    // Clockwise and the other way round, with steps as small as the grid.
    for (from, to) in [(180.0, 315.0), (315.0, 180.0)] {
        let mut lines = strokes(4.6, from, to, 90, 0.12);
        let (a, b) = (lines[0].0, lines[lines.len() - 1].1);
        lines.push((a, [a[0], a[1] + 40.0]));
        lines.push((b, [b[0] + 30.0, b[1] + 30.0]));
        let got = put(lines, Vec::new());
        assert_eq!((got.lines.len(), got.arcs.len()), (2, 1));
        let arc = got.arcs[0];
        assert!((arc.sweep.to_degrees() - 135.0).abs() < 3.0, "{arc:?}");
        assert!(dist(arc.at(0.0), if from < to { a } else { b }) < 0.2);
        assert!((arc.radius - 4.6).abs() < 0.1, "{arc:?}");
    }
}

/// Its corners stand out by less than a tenth of a point.
#[test]
fn a_hexagon_that_is_drawn_very_small_is_no_circle() {
    for r in [0.1, 0.3, 0.44] {
        let got = put(strokes(r, 0.0, 360.0, 6, 0.0), Vec::new());
        assert_eq!((got.lines.len(), got.arcs.len()), (6, 0), "{r}");
    }
}

#[test]
fn what_has_corners_stays_as_it_is() {
    let polygon = |r: f64, n: u32| put(strokes(r, 0.0, 360.0, n, 0.0), Vec::new());
    for (r, n) in [(6.0, 6), (9.0, 8), (12.0, 12), (3.0, 10)] {
        let got = polygon(r, n);
        assert_eq!(
            (got.lines.len(), got.arcs.len()),
            (n as usize, 0),
            "{r} {n}"
        );
    }
    // A straight side in many steps, and a slot that is a little longer than wide.
    let side = (0..20).map(|i| ([0.7 * f64::from(i), 0.0], [0.7 * f64::from(i + 1), 0.0]));
    assert_eq!(put(side.collect(), Vec::new()).lines.len(), 20);
    let half = |x: f64, from: f64| Arc {
        centre: [x, 0.0],
        radius: 3.0,
        from,
        sweep: PI,
        id: 0,
        other: None,
    };
    let (a, b) = (half(0.0, PI / 2.0), half(0.6, -PI / 2.0));
    let lines = vec![
        ([0.0, 3.0], [0.3, 3.0]),
        ([0.3, 3.0], [0.6, 3.0]),
        ([0.0, -3.0], [0.3, -3.0]),
        ([0.3, -3.0], [0.6, -3.0]),
    ];
    assert_eq!(put(lines, vec![a, b]).arcs.len(), 2);
}

#[test]
fn a_very_small_round_on_a_grid_is_one_arc() {
    for r in (0..24).map(|i| 0.6 + 0.05 * f64::from(i)) {
        for n in [5, 6, 7] {
            let mut lines = strokes(r, 180.0, 270.0, n, 0.1);
            let (a, b) = (lines[0].0, lines[lines.len() - 1].1);
            lines.push((a, [a[0], a[1] + 40.0]));
            lines.push((b, [b[0] + 40.0, b[1]]));
            let got = put(lines, Vec::new());
            assert_eq!((got.lines.len(), got.arcs.len()), (2, 1), "{r} {n}");
        }
    }
}

#[test]
fn a_circle_with_a_gap_is_not_whole() {
    let got = put(strokes(3.2, 0.0, 330.0, 30, 0.0), Vec::new());
    assert!(got.arcs.len() == 1 && !got.arcs[0].whole());
}

/// Its strokes are longer than the sides of a small part, and leave the round by more than can be overlooked on a small one.
#[test]
fn a_large_circle_of_long_strokes_is_one() {
    for (r, n) in [(42.0, 37), (150.0, 24), (346.0, 249), (390.0, 90)] {
        let got = put(strokes(r, 7.0, 367.0, n, 0.001), Vec::new());
        assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r} {n}");
        assert!(got.arcs[0].whole() && (got.arcs[0].radius - r).abs() < 0.005 * r);
    }
}

/// Each of its strokes is shorter than two ends may be apart.
#[test]
fn a_small_circle_of_very_many_strokes_is_one() {
    for (r, n) in [(0.77, 357), (1.35, 332), (2.5, 360)] {
        let got = put(strokes(r, 0.0, 360.0, n, 0.001), Vec::new());
        assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r} {n}");
        assert!(got.arcs[0].whole() && (got.arcs[0].radius - r).abs() < 0.01);
    }
}

/// The lines of a hatch end where its strokes meet, and a leader at one of these places too.
#[test]
fn a_circle_goes_on_where_other_lines_end_at_it() {
    for (r, n) in [(6.0, 36), (60.0, 72)] {
        let mut lines = strokes(r, 0.0, 360.0, n, 0.001);
        let others: Vec<Line> = [0, 5, 6, 20, 31]
            .map(|i| {
                (
                    lines[i].0,
                    [lines[i].0[0] + 2.0 * r, lines[i].0[1] + 2.0 * r],
                )
            })
            .to_vec();
        lines.extend(&others);
        let got = put(lines, Vec::new());
        assert!(got.arcs.len() == 1 && got.arcs[0].whole(), "{r}");
        assert_eq!(got.lines, others);
    }
}

/// An arc between two angles in degrees, around the same middle as the strokes.
fn arc(r: f64, from: f64, to: f64) -> Arc {
    Arc {
        centre: [300.0, 200.0],
        radius: r,
        from: from.to_radians(),
        sweep: (to - from).to_radians(),
        id: 0,
        other: None,
    }
}

/// A round of arcs with flats of this depth that begin at these angles in radians, or at the end of the one before.
fn with_flats(r: f64, deep: f64, at: &[Option<f64>]) -> Group {
    let flat = 2.0 * (1.0 - deep / r).acos().to_degrees();
    let (mut lines, mut arcs, mut end) = (Vec::new(), Vec::new(), 0.0);
    // Each arc comes in two pieces, so that one flat has enough of them around it too.
    let mut go_to = |from: f64, to: f64| {
        if to > from {
            let half = (from + to) / 2.0;
            arcs.extend([arc(r, from, half), arc(r, half, to)]);
        }
    };
    for from in at {
        let from = from.map_or(end, f64::to_degrees);
        go_to(end, from);
        lines.extend(strokes(r, from, from + flat, 1, 0.0));
        end = from + flat;
    }
    go_to(end, 360.0);
    put(lines, arcs)
}

/// One flat, two that lie opposite, and two side by side: each of them can be seen, or none.
#[test]
fn one_flat_or_two_between_arcs_stay_flats() {
    for r in [12.0, 30.0, 40.0, 120.0, 400.0] {
        for at in [&[Some(0.0)][..], &[Some(0.0), Some(PI)], &[Some(0.0), None]] {
            for deep in [FLAT + 0.005, 0.1, 0.2, 0.27] {
                let got = with_flats(r, deep, at);
                assert_eq!(got.lines.len(), at.len(), "{r} {deep} {at:?}");
                assert!(!got.arcs.iter().any(Arc::whole), "{r} {deep} {at:?}");
            }
            // A longer one is a side in any case.
            let deep = FLAT - 0.005;
            if 8.0 * r * deep < LONG * LONG {
                let got = with_flats(r, deep, at);
                assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r} {at:?}");
                assert!(got.arcs[0].whole(), "{r} {at:?}");
            }
        }
    }
}

/// Each of these strokes leaves the round by more than a flat may.
#[test]
fn a_row_of_steps_between_arcs_is_round() {
    for r in [30.0, 120.0, 400.0] {
        let lines = strokes(r, 0.0, 90.0, 6, 0.001);
        let got = put(lines, vec![arc(r, 90.0, 200.0), arc(r, 200.0, 360.0)]);
        assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r}");
        assert!(got.arcs[0].whole(), "{r}");
    }
}

/// A mirrored sketch has its sides in two equal halves; here are four equal pieces, more than the strokes of the corner.
#[test]
fn a_round_corner_ends_at_sides_in_equal_pieces() {
    for n in [5, 6, 8] {
        let mut lines = strokes(4.0, 0.0, 90.0, n, 0.0);
        let (a, b) = (lines[0].0, lines[lines.len() - 1].1);
        for i in 0..4 {
            let [from, to] = [i, i + 1].map(|k| 30.0 * f64::from(k));
            lines.push(([a[0], a[1] - from], [a[0], a[1] - to]));
            lines.push(([b[0] - from, b[1]], [b[0] - to, b[1]]));
        }
        let got = put(lines, Vec::new());
        assert_eq!((got.lines.len(), got.arcs.len()), (8, 1), "{n}");
    }
}
