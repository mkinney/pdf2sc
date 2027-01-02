//! The hidden lines of a hole that ends in the part, each dash a line of its own (#581): its floor can be one stroke or two. Then either
//! the walls and the floor are put together, or nothing is, and no wall is made longer through the floor. Original code.

mod common;

use common::strokes::{MM, fitted, path, running, thin};

/// The faces of a block 20 mm thick, and the middle of its hole.
const LOW: f64 = 150.0;
const HIGH: f64 = LOW + 20.0 * MM;
const MIDDLE: f64 = 200.0;
/// A hole so wide and so deep from above, in mm, with a flat floor. `starts`: how far before its walls and its floor the pattern began.
fn hole(
    draw: fn([[f64; 2]; 2], f64) -> String,
    [wide, deep]: [f64; 2],
    starts: [f64; 3],
) -> String {
    let (half, floor) = (wide * MM / 2.0, HIGH - deep * MM);
    let wall = |way: f64| [[MIDDLE + way * half, HIGH], [MIDDLE + way * half, floor]];
    let level = [[MIDDLE - half, floor], [MIDDLE + half, floor]];
    draw(wall(-1.0), starts[0]) + &draw(wall(1.0), starts[1]) + &draw(level, starts[2])
}

/// The block, and its hole in the pen of the sizes or in a pen of its own.
fn sheet(hole: &str, pen: &str) -> String {
    let high = HIGH - LOW;
    let size = path(&[[100.0, 340.0], [300.0, 340.0]]);
    format!("1.02 w 100 {LOW} 200 {high} re S 0.72 w {size} {pen} w {hole}")
}

/// Nothing is put together, or both walls and the floor, and the walls end at it.
fn has_its_floor(hole: &str, deep: f64, about: &str) -> bool {
    let mut whole = false;
    for pen in ["0.72", "0.5"] {
        let (_, rows) = thin(&sheet(hole, pen));
        whole = !rows.is_empty();
        if !whole {
            continue;
        }
        assert_eq!(rows.len(), 3, "{about}, pen {pen}: {rows:?}");
        // The page has y down and is 400 high.
        let floor = 400.0 - (HIGH - deep * MM);
        for (_, [x, y, u, v]) in rows.iter().filter(|(_, l)| (l[0] - l[2]).abs() < 0.1) {
            let low = y.max(*v);
            assert!(
                (low - floor).abs() < 0.1,
                "{about}, pen {pen}: {x} {u} {low}, floor {floor}"
            );
        }
    }
    whole
}

/// Floors of one stroke (2 and 3 mm), of two fitted ones (4 and 5), and of more; 19 mm deep the far face is less than one gap away.
#[test]
fn no_wall_without_its_floor() {
    let mut whole = 0;
    for deep in [16.0, 19.0] {
        for wide in [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 12.0] {
            let hole = hole(fitted, [wide, deep], [0.0; 3]);
            whole += usize::from(has_its_floor(
                &hole,
                deep,
                &format!("{wide} wide, {deep} deep"),
            ));
        }
    }
    // The wide floors are hidden lines like the walls, and all three are seen.
    assert!(whole >= 2, "{whole}");
}

/// The same when the pattern begins anywhere, in a dash or in a gap.
#[test]
fn no_wall_without_its_floor_wherever_the_pattern_begins() {
    let starts: Vec<f64> = (0..17).map(|i| 0.6 * f64::from(i)).collect();
    for deep in [16.0, 19.0] {
        for wide in [3.0, 5.0, 6.0, 7.0, 12.0] {
            for a in starts.iter().step_by(4) {
                for b in starts.iter().step_by(3) {
                    for c in &starts {
                        let hole = hole(running, [wide, deep], [*a, *b, *c]);
                        let about = format!("{wide} wide, {deep} deep, from {a} {b} {c}");
                        has_its_floor(&hole, deep, &about);
                    }
                }
            }
        }
    }
}

/// An end whose pattern runs out in a gap, and the edge behind it. Anything else in this gap, in any pen and of any length: then nobody
/// knows where the line ends, and it is not put together. Level and upright.
#[test]
fn an_end_is_free_only_when_nothing_stands_at_it() {
    let row = running([[103.0, 200.0], [151.8, 200.0]], 0.0);
    let edge = path(&[[100.0, 160.0], [100.0, 240.0]]);
    let joined = |more: &str| {
        let all = format!("1.02 w {edge} 0.72 w {row} {more}");
        let turned = format!("q 0 1 -1 0 420 20 cm {all} Q\n");
        [all, turned].map(|content| thin(&content).1.len())
    };
    assert_eq!(joined(""), [1, 1]);
    for pen in ["0.3", "0.72", "1.02"] {
        for (low, high) in [(199.0, 201.0), (200.0, 230.0), (203.0, 204.0)] {
            let other = format!("{pen} w {}", path(&[[101.5, low], [101.5, high]]));
            assert_eq!(joined(&other), [0, 0], "{other}");
        }
    }
    let far = path(&[[101.5, 208.0], [101.5, 230.0]]);
    assert_eq!(joined(&format!("0.3 w {far}")), [1, 1]);
}

/// Nearly as many strokes as a page may have: many hidden lines, each in a rhythm of its own, and many short strokes away from them all.
#[test]
fn a_page_full_of_hidden_lines_and_short_strokes_ends() {
    let mut all = String::new();
    for i in 0..1000 {
        let (x, y) = (f64::from(i % 20) * 19.0 + 25.0, f64::from(i / 20) * 3.0);
        let dash = 3.0 + 0.001 * f64::from(i);
        for k in 0..3 {
            let from = x + f64::from(k) * (dash + 1.5);
            all += &path(&[[from, 125.0 + y], [from + dash, 125.0 + y]]);
        }
        for k in 0..4 {
            let from = 450.0 + f64::from(i % 20) * 7.0 + 1.7 * f64::from(k);
            all += &path(&[[from, 20.0 + 7.0 * y], [from + 1.0, 21.0 + 7.0 * y]]);
        }
    }
    let begin = std::time::Instant::now();
    thin(&all);
    assert!(begin.elapsed().as_secs() < 20, "{:?}", begin.elapsed());
}

/// An end that is half a point short of the edge stands on it for the eye, but not for a builder that asks for a wall from face to face.
#[test]
fn an_end_just_before_the_edge_goes_on_to_it() {
    let edge = path(&[[100.0, 160.0], [100.0, 240.0]]);
    for short in [0.1, 0.3, 0.59, 0.7, 3.0] {
        let row = running([[100.0 + short, 200.0], [150.0, 200.0]], 0.0);
        let (_, rows) = thin(&format!("1.02 w {edge} 0.72 w {row}"));
        let [(_, [a, _, b, _])] = rows[..] else {
            panic!("{short}: {rows:?}");
        };
        assert!((a.min(b) - 100.0).abs() < 0.01, "{short}: {rows:?}");
    }
}
