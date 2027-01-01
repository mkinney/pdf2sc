//! The faces between level and upright lines, as the cells of a table: where each is, and which one is beside which (#358).
//! Provenance: original code; moved out of title_block.rs. Plane geometry.

use super::page::{Bounds, P, TOUCH};
use std::collections::BTreeSet;

/// With more places than this between its lines nothing is known, and the shape stays a question.
const MOST: usize = 40_000;

/// What lies between lines and has none in it.
pub struct Face {
    pub bounds: Bounds,
    /// As [column, row].
    pub places: Vec<[usize; 2]>,
}

/// A step from one field to the next one: along the paper's x or y, over which line, and to which field.
pub type Step = (usize, usize, [usize; 2]);

/// The lines as a grid: the places of all upright and of all level ones, and between which of its fields a line runs.
pub struct Grid {
    pub at: [Vec<f64>; 2],
    /// The way across the line, its number there, and the field along it.
    walls: BTreeSet<[usize; 3]>,
}

impl Grid {
    /// None when a line is slanted or round, or when there are too many.
    pub fn new(pieces: &[Bounds]) -> Option<Self> {
        let straight = |b: &Bounds| (0..2).any(|k| b[k + 2] - b[k] < TOUCH);
        if pieces.is_empty() || !pieces.iter().all(straight) {
            return None;
        }
        let at = [0, 1].map(|k| {
            let mut all: Vec<f64> = pieces.iter().flat_map(|b| [b[k], b[k + 2]]).collect();
            all.sort_by(f64::total_cmp);
            all.dedup_by(|b, a| *b - *a < TOUCH);
            // A field more on each side: all of them together are what is outside.
            let ends = [all[0] - 9.0, all[all.len() - 1] + 9.0];
            [&ends[..1], &all, &ends[1..]].concat()
        });
        if at[0].len() * at[1].len() > MOST {
            return None;
        }
        // The first of some that are nearly one stands for all of them.
        let place = |k: usize, v: f64| at[k].iter().rposition(|a| *a <= v);
        let mut walls = BTreeSet::new();
        for b in pieces {
            // The coordinate that is the same along it.
            let k = usize::from(b[2] - b[0] >= b[3] - b[1]);
            let line = place(k, b[k])?;
            let (from, to) = (place(1 - k, b[1 - k])?, place(1 - k, b[3 - k])?);
            walls.extend((from..to).map(|i| [k, line, i]));
        }
        Some(Grid { at, walls })
    }

    pub fn field(&self, p: [usize; 2]) -> Bounds {
        let [x, y] = [0, 1].map(|k| [self.at[k][p[k]], self.at[k][p[k] + 1]]);
        [x[0], y[0], x[1], y[1]]
    }

    pub fn around(&self, p: [usize; 2]) -> Vec<Step> {
        let mut out = Vec::new();
        for k in 0..2 {
            let mut to = p;
            if p[k] > 0 {
                to[k] = p[k] - 1;
                out.push((k, p[k], to));
            }
            if p[k] + 2 < self.at[k].len() {
                to[k] = p[k] + 1;
                out.push((k, p[k] + 1, to));
            }
        }
        out
    }

    fn is_wall(&self, (k, line, p): &Step) -> bool {
        self.walls.contains(&[*k, *line, p[1 - k]])
    }

    /// All faces, the one outside first, and the number of the face of each field.
    pub fn faces(&self) -> (Vec<Face>, Vec<Vec<usize>>) {
        let [wide, high] = [0, 1].map(|k| self.at[k].len() - 1);
        let mut of = vec![vec![usize::MAX; high]; wide];
        let mut out = Vec::new();
        for first in (0..wide).flat_map(|x| (0..high).map(move |y| [x, y])) {
            if of[first[0]][first[1]] != usize::MAX {
                continue;
            }
            let (mut places, mut next) = (Vec::new(), vec![first]);
            of[first[0]][first[1]] = out.len();
            let mut bounds = self.field(first);
            while let Some(p) = next.pop() {
                let b = self.field(p);
                for k in 0..2 {
                    bounds[k] = bounds[k].min(b[k]);
                    bounds[k + 2] = bounds[k + 2].max(b[k + 2]);
                }
                places.push(p);
                for step in self.around(p) {
                    let [x, y] = step.2;
                    if !self.is_wall(&step) && of[x][y] == usize::MAX {
                        of[x][y] = out.len();
                        next.push([x, y]);
                    }
                }
            }
            out.push(Face { bounds, places });
        }
        (out, of)
    }
}

pub fn overlap(a: &Bounds, b: &Bounds) -> bool {
    (0..2).all(|k| a[k] < b[k + 2] && b[k] < a[k + 2])
}

pub fn holds(b: &Bounds, p: &P) -> bool {
    (0..2).all(|k| b[k] <= p[k] && p[k] <= b[k + 2])
}
