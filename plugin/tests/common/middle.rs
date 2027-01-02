//! Two holes about the middle line of a plate, and one more length for reference that says where the left one is (#383).
//! Provenance: original code.

use super::sheet::{Drawing, Said, across, box_of, down, round};
use std::f64::consts::TAU;

const AT: [f64; 3] = [0.3, 2.4, 4.5];
/// Points: where the plate begins on the page.
const FROM: f64 = 100.0;
/// How far the holes are from its upper edge, as a share of how wide it is.
pub const DOWN: f64 = 0.15;

/// From where to where a length for reference runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// From the left end of the plate to the left hole.
    End,
    /// From the left hole to the middle line.
    Line,
    /// From one hole to the other.
    Between,
}

pub const WAYS: [Way; 3] = [Way::End, Way::Line, Way::Between];

/// A plate of 100 x 60 mm, or of 4 x 2.4 inches.
#[derive(Clone, Copy, Debug)]
pub struct Paper {
    pub inch: bool,
    /// Points of the page for a mm of the part.
    pub scale: f64,
}

const fn paper(inch: bool, scale: f64) -> Paper {
    Paper { inch, scale }
}

pub const PAPERS: [Paper; 4] = [
    paper(false, 0.6),
    paper(false, 1.0),
    paper(true, 0.6),
    paper(true, 1.0),
];

/// Without the noise of a sum.
fn tidy(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

impl Paper {
    /// In the unit of the sheet, as all of these.
    pub fn wide(&self) -> f64 {
        if self.inch { 4.0 } else { 100.0 }
    }

    pub fn factor(&self) -> f64 {
        if self.inch { 25.4 } else { 1.0 }
    }

    /// The hole at the right is so far from the line.
    pub fn half(&self) -> f64 {
        self.wide() / 4.0
    }

    /// So little that the drawing looks even: 0.18 points, and `one` hole on the line 0.09.
    pub fn little(&self, one: bool) -> f64 {
        let mm = if one { 0.09 } else { 0.18 } / self.scale;
        let (value, digits) = if self.inch {
            (mm / 25.4, 1000.0)
        } else {
            (mm, 100.0)
        };
        (value * digits + 1e-6).floor() / digits
    }

    fn x(&self, value: f64) -> f64 {
        FROM + value * self.factor() * self.scale
    }

    /// With holes so far from the left end, whose height and diameter it says.
    pub fn plate(&self, holes: &[f64]) -> Drawing {
        let (wide, high) = (self.wide(), 0.6 * self.wide());
        let (deep, r) = (DOWN * wide, wide / 20.0);
        let on_page = r * self.factor() * self.scale;
        let mut d = Drawing::new();
        d.solid
            .extend(box_of(FROM, FROM, self.x(wide), self.x(high)));
        let middle = self.x(wide / 2.0);
        d.chain
            .push([middle, FROM - 20.0, middle, self.x(high) + 20.0]);
        let centres: Vec<[f64; 2]> = holes.iter().map(|x| [self.x(*x), self.x(deep)]).collect();
        let whole = |c: &[f64; 2]| [c[0], c[1], on_page, 0.0, TAU];
        d.arcs.extend(centres.iter().map(whole));
        let hole = round("diameter", 2.0 * r, centres[0], on_page, AT);
        d.sizes.extend([
            across(wide, FROM, self.x(wide), self.x(high) + 40.0),
            down(high, FROM, self.x(high), FROM - 40.0),
            down(deep, FROM, self.x(deep), FROM - 20.0),
            hole.times(holes.len() as u32),
        ]);
        d
    }

    /// The hole at the right with its size from the line, and the left one without any, drawn farther from the line by `off`.
    pub fn pair(&self, off: f64) -> Drawing {
        let (middle, by) = (self.wide() / 2.0, self.half());
        let mut d = self.plate(&[tidy(middle - by - off), middle + by]);
        let its = across(by, self.x(middle), self.x(middle + by), FROM - 30.0);
        d.sizes.push(its);
        d
    }

    /// Holes with a size from the line each. They are drawn so far from it, to the left where that is less than 0, and the number is
    /// larger by `more`. Their sizes are the last ones of the file.
    pub fn beside_line(&self, holes: &[f64], more: f64) -> Drawing {
        let middle = self.wide() / 2.0;
        let places: Vec<f64> = holes.iter().map(|far| tidy(middle + far)).collect();
        let mut d = self.plate(&places);
        for (n, at) in places.iter().enumerate() {
            let [a, b] = [at.min(middle), at.max(middle)];
            let y = FROM - 30.0 - 12.0 * n as f64;
            d.sizes
                .push(across(tidy(b - a + more), self.x(a), self.x(b), y));
        }
        d
    }

    /// A length for reference about that left hole, with a number that is larger than it is drawn by `more`.
    pub fn reference(&self, way: Way, off: f64, more: f64) -> Said {
        let (middle, by) = (self.wide() / 2.0, self.half());
        let left = middle - by - off;
        let [a, b] = match way {
            Way::End => [0.0, left],
            Way::Line => [left, middle],
            Way::Between => [left, middle + by],
        };
        across(tidy(b - a + more), self.x(a), self.x(b), FROM - 50.0).words("REF")
    }

    /// One hole on the line, drawn beside it by `off`.
    pub fn one(&self, off: f64) -> Drawing {
        self.plate(&[tidy(self.wide() / 2.0 + off)])
    }

    pub fn one_reference(&self, off: f64) -> Said {
        let at = tidy(self.wide() / 2.0 + off);
        across(at, FROM, self.x(at), FROM - 50.0).words("REF")
    }
}
