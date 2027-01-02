//! What lies around a place, without a look at all the rest: the sheet is laid out in squares, and each knows what begins or ends in it.
//! Provenance: original code; such a grid is common practice.

use super::lines::Stroke;
use crate::shapes::Point;
use std::collections::HashMap;

type Squares = HashMap<[i64; 2], Vec<usize>>;

pub struct Around {
    side: f64,
    strokes: Squares,
    dots: Squares,
}

fn square(p: Point, side: f64) -> [i64; 2] {
    p.map(|v| (v / side).floor() as i64)
}

/// The numbers of what lies in the squares between these corners, each once and in order.
fn within(all: &Squares, [low, high]: [[i64; 2]; 2]) -> Vec<usize> {
    let across = |y| (low[0]..=high[0]).map(move |x| [x, y]);
    let squares = (low[1]..=high[1]).flat_map(across);
    let mut found: Vec<usize> = squares
        .filter_map(|s| all.get(&s))
        .flatten()
        .copied()
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

impl Around {
    /// `side`: of a square, about as far as one looks.
    pub fn of(strokes: &[Stroke], dots: &[Point], side: f64) -> Self {
        let side = side.max(1.0);
        let mut out = Self {
            side,
            strokes: HashMap::new(),
            dots: HashMap::new(),
        };
        for (k, s) in strokes.iter().enumerate() {
            for p in [s.a, s.b] {
                out.strokes.entry(square(p, side)).or_default().push(k);
            }
        }
        for (k, p) in dots.iter().enumerate() {
            out.dots.entry(square(*p, side)).or_default().push(k);
        }
        out
    }

    fn corners(&self, a: Point, b: Point, far: f64) -> [[i64; 2]; 2] {
        let low = [0, 1].map(|i| a[i].min(b[i]) - far);
        let high = [0, 1].map(|i| a[i].max(b[i]) + far);
        [low, high].map(|p| square(p, self.side))
    }

    /// The strokes with an end that is no farther than this from the line between two places, and some more.
    pub fn strokes(&self, a: Point, b: Point, far: f64) -> Vec<usize> {
        within(&self.strokes, self.corners(a, b, far))
    }

    /// The same for the dots.
    pub fn dots(&self, a: Point, b: Point, far: f64) -> Vec<usize> {
        within(&self.dots, self.corners(a, b, far))
    }
}
