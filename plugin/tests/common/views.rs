//! Views with many places or lines, and what the report says of their sketches (#359). All made up.
//! Provenance: original code.

use super::sheet::{Drawing, L, P, across, down};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::sketches::{Called, Sketches, go_on, rows};
use serde_json::Value;

pub struct Seen {
    pub rows: Vec<[String; 2]>,
    pub sketches: Vec<Value>,
}

/// All sizes are in Parameters.
pub fn seen(sheet: &Drawing) -> Seen {
    let mut file = sheet.file();
    // A large sheet when the views need one.
    let far = |k: usize| {
        sheet
            .solid
            .iter()
            .map(|l| l[k].max(l[k + 2]))
            .fold(0.0, f64::max)
    };
    for (k, side) in ["width", "height"].into_iter().enumerate() {
        let is = file["drawing"]["page"][side].as_f64().unwrap();
        file["drawing"]["page"][side] = is.max(far(k) + 100.0).into();
    }
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let names = (0..sheet.sizes.len()).map(|i| Some(format!("size_{i}")));
    let called = Called {
        names: names.collect(),
        ..Called::default()
    };
    let all = Sketches::new(&file, false).unwrap();
    let all = all.with_sizes(&file, called);
    let size = |i: usize| format!("{} mm", sheet.sizes[i].value);
    let told = all.told();
    Seen {
        rows: [
            rows(&told, &size, false),
            go_on(&told).into_iter().collect(),
        ]
        .concat(),
        sketches: all.features(5).0,
    }
}

impl Seen {
    pub fn says(&self, what: &str) -> bool {
        self.rows.iter().any(|row| row.concat().contains(what))
    }

    /// How many dimensions of this sketch move it when their number changes.
    pub fn drives(&self, view: usize) -> usize {
        let all = self.sketches[view]["sketch"]["constraints"].as_array();
        let own = |c: &&Value| c["param"].is_string();
        all.unwrap().iter().filter(own).count()
    }

    /// The rows that ask to look at a size.
    pub fn checks(&self) -> Vec<&str> {
        let rows = self.rows.iter().map(|row| row[0].as_str());
        rows.filter(|row| row.starts_with("Check ")).collect()
    }
}

/// A plate of 100 x 60 mm with its upper left corner here, 4 points for a mm, and so many notches of 1 x 2 mm in its upper edge.
pub fn comb([x, y]: P, notches: usize) -> Vec<L> {
    let mut at = vec![[x, y]];
    for i in 0..notches {
        let left = x + 8.0 + 8.0 * i as f64;
        let right = left + 4.0;
        at.extend([[left, y], [left, y + 8.0], [right, y + 8.0], [right, y]]);
    }
    at.extend([[x + 400.0, y], [x + 400.0, y + 240.0], [x, y + 240.0]]);
    let next = at.iter().cycle().skip(1);
    let line = |(a, b): (&P, &P)| [a[0], a[1], b[0], b[1]];
    at.iter().zip(next).map(line).collect()
}

pub fn plate(notches: usize) -> Drawing {
    Drawing {
        solid: comb([100.0, 160.0], notches),
        sizes: vec![
            across(100.0, 100.0, 500.0, 440.0),
            down(60.0, 160.0, 400.0, 60.0),
        ],
        ..Drawing::new()
    }
}

/// A place of the web below.
pub fn knot(i: usize) -> P {
    let slip = (i * i % 7) as f64;
    let (column, row) = ((i % 14) as f64, (i / 14) as f64);
    [120.0 + 27.0 * column + slip, 170.0 + 33.0 * row + slip]
}

/// 98 places in a grid that is a little askew, with so many lines between them.
pub fn web(lines: usize) -> Drawing {
    let all = (1..50).flat_map(|by| (0..98).map(move |i| (i, (i + by) % 98)));
    let line = |(a, b): (usize, usize)| {
        let (a, b) = (knot(a), knot(b));
        [a[0], a[1], b[0], b[1]]
    };
    let end =
        |k: usize, far: fn(f64, f64) -> f64| (1..98).fold(knot(0)[k], |m, i| far(m, knot(i)[k]));
    let [left, top] = [0, 1].map(|k| end(k, f64::min));
    let [right, low] = [0, 1].map(|k| end(k, f64::max));
    Drawing {
        solid: all.take(lines).map(line).collect(),
        sizes: vec![
            across((right - left) / 4.0, left, right, 440.0),
            down((low - top) / 4.0, top, low, 60.0),
        ],
        ..Drawing::new()
    }
}
