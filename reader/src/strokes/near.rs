//! The ends of strokes by their place, so that each is compared only with those around it. Provenance: original code.

use super::WIDEST;
use crate::shapes::Point;
use std::collections::BTreeMap;

/// More ends around one place are no dashes: a drawing is hostile input.
const MOST_NEAR: usize = 200;

/// The ends of the strokes by their place. The end 2n is the first one of stroke n, and 2n + 1 its last one.
pub struct Ends(BTreeMap<[i64; 2], Vec<usize>>);

impl Ends {
    /// The places in the order of their numbers.
    pub fn new(all: impl Iterator<Item = Point>) -> Self {
        let mut cells: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (e, p) in all.enumerate() {
            cells.entry(Self::cell(p)).or_default().push(e);
        }
        Self(cells)
    }

    fn cell(p: Point) -> [i64; 2] {
        p.map(|v| (v / WIDEST).floor() as i64)
    }

    /// Those that can be one gap away; none where too many are.
    pub fn around(&self, p: Point) -> Vec<usize> {
        let [x, y] = Self::cell(p);
        let cells = (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| [x, y]));
        let all: Vec<&Vec<usize>> = cells.filter_map(|cell| self.0.get(&cell)).collect();
        if all.iter().map(|ends| ends.len()).sum::<usize>() > MOST_NEAR {
            return Vec::new();
        }
        all.into_iter().flatten().copied().collect()
    }
}
