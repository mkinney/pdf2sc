//! Holes that end in the part, side by side, each dash a line of its own (#581): their floors lie on one line, and between two of them is
//! the part. No hidden line goes on from floor to floor. And what looks like that, and is one line. Original code.

mod common;

use common::drawn::round;
use common::strokes::{GAP, MM, fitted, path, running, thin};

/// The faces of a block 20 mm thick, and where it begins.
const LOW: f64 = 150.0;
const HIGH: f64 = LOW + 20.0 * MM;
const LEFT: f64 = 120.0;

type Draw = fn([[f64; 2]; 2], f64) -> String;

/// A hole or a slot seen from the side: from where to where, and how deep, in mm.
#[derive(Clone, Copy, Debug)]
struct Floor {
    from: f64,
    to: f64,
    deep: f64,
}

impl Floor {
    fn ends(&self) -> [f64; 2] {
        [self.from, self.to].map(|x| LEFT + x * MM)
    }

    fn level(&self) -> f64 {
        HIGH - self.deep * MM
    }
}

/// So many alike, so wide and so far apart from middle to middle.
fn row(many: u32, wide: f64, step: f64, deep: f64) -> Vec<Floor> {
    let one = |i| f64::from(i) * step + 2.0;
    let one = |i| Floor {
        from: one(i),
        to: one(i) + wide,
        deep,
    };
    (0..many).map(one).collect()
}

/// Their hidden lines. Each pattern begins at a place of its own, and `seed` moves them all.
fn drawn(floors: &[Floor], draw: Draw, seed: u32) -> String {
    let mut out = String::new();
    let mut at = f64::from(seed) * 1.3;
    for floor in floors {
        let ([a, b], low) = (floor.ends(), floor.level());
        for line in [
            [[a, HIGH], [a, low]],
            [[b, HIGH], [b, low]],
            [[a, low], [b, low]],
        ] {
            at = (at + 2.7) % 10.2;
            out += &draw(line, at);
        }
    }
    out
}

/// Nothing is put together, or each wall and each floor by itself. How often all of them were.
fn each_by_itself(floors: &[Floor], draw: Draw, seed: u32) -> usize {
    let lines = drawn(floors, draw, seed);
    let size = path(&[[100.0, 340.0], [300.0, 340.0]]);
    let high = HIGH - LOW;
    let mut whole = 0;
    for pen in ["0.72", "0.5"] {
        let sheet = format!("1.02 w 100 {LOW} 300 {high} re S 0.72 w {size} {pen} w {lines}");
        let (_, rows) = thin(&sheet);
        for (_, [x, y, u, v]) in rows.iter().filter(|(_, l)| (l[1] - l[3]).abs() < 0.1) {
            // The page has y down and is 400 high.
            let is_it = |floor: &Floor| {
                let [a, b] = floor.ends();
                let is_level = (400.0 - floor.level() - y).abs() < 0.1;
                is_level && (x.min(*u) - a).abs() < 0.1 && (x.max(*u) - b).abs() < 0.1
            };
            let about = format!("{floors:?}, pen {pen}, seed {seed}");
            assert!(floors.iter().any(is_it), "{about}: {x} {y} {u} {v}");
        }
        assert!(
            rows.is_empty() || rows.len() == 3 * floors.len(),
            "{floors:?}, pen {pen}, seed {seed}: {} lines",
            rows.len()
        );
        whole += usize::from(!rows.is_empty());
    }
    whole
}

/// Each way to draw these: fitted to the ends, and with a pattern that begins anywhere.
fn in_each_way(floors: &[Floor]) -> usize {
    let anywhere = (0..8).map(|seed| each_by_itself(floors, running, seed));
    each_by_itself(floors, fitted, 0) + anywhere.sum::<usize>()
}

/// Floors of one stroke, of two and of more; and apart by 3, 4 and 6.2 mm or so that one gap of the pattern is between them.
#[test]
fn floors_side_by_side_are_no_hidden_line() {
    let mut whole = 0;
    for many in [2, 3, 4] {
        for wide in [2.0, 3.0, 5.0, 6.0, 8.0, 12.0] {
            for step in [3.0, 4.0, 6.2, wide + GAP / MM] {
                if step < wide + 0.5 {
                    continue;
                }
                for deep in [12.0, 16.0, 19.0] {
                    whole += in_each_way(&row(many, wide, step, deep));
                }
            }
        }
    }
    // The wide ones are hidden lines like their walls.
    assert!(whole > 20, "{whole}");
}

/// Two rows of holes in one view: the floors of one lie between or under those of the other.
#[test]
fn two_rows_of_floors_in_one_view_are_no_hidden_line() {
    for wide in [2.0, 3.0, 5.0] {
        let step = wide + GAP / MM;
        for deep in [8.0, 12.0] {
            let mut floors = row(3, wide, step, 16.0);
            floors.extend(row(3, wide, step, deep).iter().map(|f| Floor {
                from: f.from + step / 2.0,
                to: f.to + step / 2.0,
                ..*f
            }));
            in_each_way(&floors);
        }
    }
}

#[test]
fn the_floor_of_a_slot_beside_a_hole_is_no_hidden_line_with_its_floor() {
    for [slot, wide] in [[12.0, 2.0], [12.0, 5.0], [6.0, 6.0], [4.0, 2.0]] {
        for between in [0.8, GAP / MM, 2.0] {
            let of = |from: f64, wide: f64| Floor {
                from,
                to: from + wide,
                deep: 16.0,
            };
            in_each_way(&[of(2.0, slot), of(2.0 + slot + between, wide)]);
        }
    }
}

/// A wall ends at a hidden line, and there this line has one of its gaps: it goes on all the same. From below and from above.
#[test]
fn a_hidden_line_goes_on_where_one_wall_ends_at_its_gap() {
    let long = running([[100.0, 200.0], [172.0, 200.0]], 0.0);
    // Its second gap is from 117.0 to 120.4.
    let low = running([[118.7, 160.0], [118.7, 200.0]], 0.0);
    let high = running([[118.7, 200.0], [118.7, 240.0]], 0.0);
    for wall in [low, high] {
        let (_, rows) = thin(&(long.clone() + &wall));
        let is_long = |(_, l): &&(&str, [f64; 4])| (l[1] - l[3]).abs() < 0.1;
        let level: Vec<_> = rows.iter().filter(is_long).collect();
        let [(_, [a, _, b, _])] = level[..] else {
            panic!("{rows:?}");
        };
        assert!((a - b).abs() > 65.0, "{rows:?}");
    }
}

/// The marks of two holes side by side, one gap apart: the lines between their crosses are as even as dashes.
#[test]
fn two_centre_marks_are_no_hidden_line() {
    let (far, gap) = (17.34, 2.5);
    let mark = |x: f64| {
        let parts = [[-far, -2.0 * gap], [-gap, gap], [2.0 * gap, far]];
        let level = parts.map(|[a, b]| path(&[[x + a, 200.0], [x + b, 200.0]]));
        let upright = parts.map(|[a, b]| path(&[[x, 200.0 + a], [x, 200.0 + b]]));
        level.concat() + &upright.concat()
    };
    let holes = round(200.0, 200.0, 11.34) + &round(236.85, 200.0, 11.34);
    let (_, rows) = thin(&format!(
        "1.02 w {holes} 0.72 w {}{}",
        mark(200.0),
        mark(236.85)
    ));
    assert!(rows.iter().all(|(dash, _)| *dash == "chain"), "{rows:?}");
}
