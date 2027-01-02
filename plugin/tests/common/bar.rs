//! A bar with two equal holes in whole mm, whose numbers need not be what its lines show (#641).
//! Provenance: original code.

use super::sheet::{Drawing, across, box_of, down, round};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// The places of two of the seven sizes in the lists below, and in the file.
pub const LONG: usize = 0;
pub const HOLE: usize = 6;

/// Its length, how deep and how high it is, the first hole from the left, the second one from the first, both from the near edge, and
/// how wide they are.
pub const EXACT: [f64; 7] = [200.0, 25.0, 12.0, 20.0, 120.0, 10.0, 10.0];

#[derive(Clone)]
pub struct Bar {
    /// mm: as it is drawn.
    pub drawn: [f64; 7],
    /// The numbers that stand there.
    pub says: [f64; 7],
    /// The length stands at the view from the front too, as the last size.
    pub twice: bool,
    /// So many mm of the part are one mm of the paper.
    pub per: f64,
    /// Whether the title block says so.
    pub stated: bool,
}

impl Bar {
    /// At 1:2, each line as long as its number.
    pub fn exact() -> Self {
        Bar {
            drawn: EXACT,
            says: EXACT,
            twice: false,
            per: 2.0,
            stated: false,
        }
    }

    pub fn file(&self) -> Value {
        let points = 72.0 / 25.4 / self.per;
        let [long, deep, high, first, apart, edge, hole] = self.drawn.map(|mm| mm * points);
        let (x, above, front) = (100.0, 150.0, 260.0);
        let (right, near, under) = (x + long, above + deep, front + high);
        let mut d = Drawing::new();
        d.solid.extend(box_of(x, above, right, near));
        d.solid.extend(box_of(x, front, right, under));
        let (y, r) = (near - edge, hole / 2.0);
        let (one, two) = (x + first, x + first + apart);
        for middle in [one, two] {
            d.arcs.push([middle, y, r, 0.0, TAU]);
            for wall in [middle - r, middle + r] {
                d.dashed.push([wall, front, wall, under]);
            }
        }
        let says = self.says;
        let round = round("diameter", says[6], [two, y], r, [0.3, 2.4, 4.5]);
        d.sizes.extend([
            across(says[0], x, right, 100.0),
            down(says[1], above, near, 60.0),
            down(says[2], front, under, 60.0),
            across(says[3], x, one, 130.0),
            across(says[4], one, two, 130.0),
            down(says[5], y, near, 80.0),
            round.words("THRU").times(2),
        ]);
        if self.twice {
            d.sizes.push(across(says[0], x, right, under + 40.0));
        }
        let mut file = d.file();
        if self.stated {
            file["drawing"]["title_block"]["scale"] = json!(format!("1:{}", self.per));
        }
        file
    }
}

/// At 1:2 by its title block, each number rounded to a whole mm, and the length says this.
pub fn rounded(long: f64) -> Bar {
    let drawn = [199.94, 24.51, 11.96, 20.23, 119.72, 9.59, 10.16];
    let mut says = drawn.map(f64::round);
    says[LONG] = long;
    Bar {
        drawn,
        says,
        stated: true,
        ..Bar::exact()
    }
}
