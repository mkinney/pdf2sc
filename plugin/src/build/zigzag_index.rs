//! Spatial indices for `zigzag.rs` (#328): indexes endpoints with `NearLines` (from `in_pieces.rs`) so `build_break`
//! follows only touching pieces instead of scanning all lines for each line, and indexes level lines by their endpoints
//! so `sides` looks only near the break lines.
//! Provenance: original code; plane geometry, reusing `NearLines` from `in_pieces.rs`.

use super::frame::from_line;
use super::in_pieces::NearLines;
use super::page::{Line, P, TOUCH, near};
use super::zigzag::{Break, Flat, SAME, Side, along, ends, is_one, touches};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const CELL_WIDE: f64 = 2.0 * SAME;
const CELL_OFF: f64 = SAME + 1e-6;
const CELL_LIMIT: f64 = 1e9 * CELL_WIDE;

/// Incremental endpoint index for `first` when a connected break grows past 32 pieces.
struct SeenFirst {
    cells: HashMap<(i64, i64), Vec<usize>>,
    large: Vec<usize>,
}

impl SeenFirst {
    fn new(first: &[Flat]) -> Self {
        let mut out = SeenFirst {
            cells: HashMap::new(),
            large: Vec::new(),
        };
        for (i, l) in first.iter().enumerate() {
            out.add(i, l);
        }
        out
    }

    fn add(&mut self, i: usize, l: &Flat) {
        let mut to_large = false;
        for p in ends(l) {
            if !p[0].is_finite()
                || !p[1].is_finite()
                || p[0].abs() > CELL_LIMIT
                || p[1].abs() > CELL_LIMIT
            {
                to_large = true;
                continue;
            }
            let x0 = ((p[0] - CELL_OFF) / CELL_WIDE).floor() as i64;
            let x1 = ((p[0] + CELL_OFF) / CELL_WIDE).floor() as i64;
            let y0 = ((p[1] - CELL_OFF) / CELL_WIDE).floor() as i64;
            let y1 = ((p[1] + CELL_OFF) / CELL_WIDE).floor() as i64;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    let bucket = self.cells.entry((x, y)).or_default();
                    if bucket.last() != Some(&i) {
                        bucket.push(i);
                    }
                }
            }
        }
        if to_large {
            self.large.push(i);
        }
    }

    fn contains(&self, first: &[Flat], l: &Flat) -> bool {
        let p = [l[0], l[1]];
        let limit = CELL_LIMIT + 2.0 * CELL_WIDE;
        let in_grid =
            p[0].is_finite() && p[1].is_finite() && p[0].abs() <= limit && p[1].abs() <= limit;
        if in_grid {
            let cx = (p[0] / CELL_WIDE).floor() as i64;
            let cy = (p[1] / CELL_WIDE).floor() as i64;
            if let Some(bucket) = self.cells.get(&(cx, cy))
                && bucket.iter().any(|&i| is_one(&first[i], l))
            {
                return true;
            }
        }
        self.large.iter().any(|&i| is_one(&first[i], l))
    }
}

fn range(sorted: &[(f64, usize)], lo: f64, hi: f64) -> &[(f64, usize)] {
    let a = sorted.partition_point(|&(v, _)| v < lo);
    let b = sorted.partition_point(|&(v, _)| v <= hi);
    &sorted[a..b]
}

/// Endpoints of level lines sorted by x and by y so `sides` checks only those within `TOUCH` of a break line.
struct Points {
    pts: Vec<P>,
    by_x: Vec<(f64, usize)>,
    by_y: Vec<(f64, usize)>,
}

impl Points {
    fn new(pts: Vec<P>) -> Self {
        let mut by_x: Vec<(f64, usize)> = pts
            .iter()
            .enumerate()
            .filter(|(_, p)| p[0].is_finite() && p[1].is_finite())
            .map(|(i, p)| (p[0], i))
            .collect();
        let mut by_y: Vec<(f64, usize)> = pts
            .iter()
            .enumerate()
            .filter(|(_, p)| p[0].is_finite() && p[1].is_finite())
            .map(|(i, p)| (p[1], i))
            .collect();
        by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
        by_y.sort_by(|a, b| a.0.total_cmp(&b.0));
        Points { pts, by_x, by_y }
    }

    /// Indices `i` with `from_line(pts[i], seg) < TOUCH` for some `seg` in `segs`, in ascending order.
    fn near_segs(&self, segs: &[Flat]) -> Vec<usize> {
        let mut b = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        let mut any = false;
        for l in segs {
            if l.iter().all(|v| v.is_finite()) {
                any = true;
                b[0] = b[0].min(l[0].min(l[2]));
                b[1] = b[1].min(l[1].min(l[3]));
                b[2] = b[2].max(l[0].max(l[2]));
                b[3] = b[3].max(l[1].max(l[3]));
            }
        }
        if !any || self.pts.is_empty() {
            return Vec::new();
        }
        let pad_x = TOUCH + 1e-9 * (1.0 + b[0].abs().max(b[2].abs()));
        let pad_y = TOUCH + 1e-9 * (1.0 + b[1].abs().max(b[3].abs()));
        let (x0, x1) = (b[0] - pad_x, b[2] + pad_x);
        let (y0, y1) = (b[1] - pad_y, b[3] + pad_y);
        let mut cand: Vec<usize> =
            if x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite() {
                let sx = range(&self.by_x, x0, x1);
                let sy = range(&self.by_y, y0, y1);
                if sx.len() <= sy.len() {
                    sx.iter()
                        .map(|&(_, i)| i)
                        .filter(|&i| (y0..=y1).contains(&self.pts[i][1]))
                        .collect()
                } else {
                    sy.iter()
                        .map(|&(_, i)| i)
                        .filter(|&i| (x0..=x1).contains(&self.pts[i][0]))
                        .collect()
                }
            } else {
                (0..self.pts.len()).collect()
            };
        if cand.is_empty() {
            return cand;
        }
        cand.sort_unstable();
        if segs.len() > 32 {
            let lines: Vec<Line> = segs.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect();
            let near = NearLines::new(&lines, TOUCH, 0.0);
            cand.retain(|&i| {
                let p = self.pts[i];
                near.at(p).any(|s| from_line(p, lines[s]) < TOUCH)
            });
        } else {
            cand.retain(|&i| {
                let p = self.pts[i];
                segs.iter()
                    .any(|l| from_line(p, (ends(l)[0], ends(l)[1])) < TOUCH)
            });
        }
        cand
    }
}

/// Level lines along axis `k`, indexed by their low and high endpoints.
struct Level {
    lines: Vec<Flat>,
    hi: Points,
    lo: Points,
}

impl Level {
    fn new(all: &[Flat], k: usize) -> Self {
        let lines: Vec<Flat> = all
            .iter()
            .filter(|l| near(l[1 - k], l[3 - k], SAME) && !near(l[k], l[k + 2], TOUCH))
            .copied()
            .collect();
        let (mut lo, mut hi) = (
            Vec::with_capacity(lines.len()),
            Vec::with_capacity(lines.len()),
        );
        for l in &lines {
            let [p, q] = ends(l);
            let [a, b] = if p[k] < q[k] { [p, q] } else { [q, p] };
            lo.push(a);
            hi.push(b);
        }
        Level {
            lines,
            hi: Points::new(hi),
            lo: Points::new(lo),
        }
    }

    fn sides(&self, one: &Break) -> Vec<Side> {
        let k = one.k;
        let before = self.hi.near_segs(&one.first);
        if before.is_empty() {
            return Vec::new();
        }
        let behind = self.lo.near_segs(&one.second);
        if behind.is_empty() {
            return Vec::new();
        }
        let by_perp = (behind.len() > 32).then(|| {
            let mut v: Vec<(f64, usize)> = behind
                .iter()
                .map(|&bi| (self.lines[bi][1 - k], bi))
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        });
        before
            .into_iter()
            .filter_map(|ai| {
                let a = self.lines[ai];
                let y = a[1 - k];
                let bi = match &by_perp {
                    Some(sorted) => {
                        let pad = SAME + 1e-9 * (1.0 + y.abs());
                        let (lo, hi) = (y - pad, y + pad);
                        if lo.is_finite() && hi.is_finite() {
                            range(sorted, lo, hi)
                                .iter()
                                .map(|&(_, bi)| bi)
                                .filter(|&bi| near(y, self.lines[bi][1 - k], SAME))
                                .min()?
                        } else {
                            *behind
                                .iter()
                                .find(|&&bi| near(y, self.lines[bi][1 - k], SAME))?
                        }
                    }
                    None => *behind
                        .iter()
                        .find(|&&bi| near(y, self.lines[bi][1 - k], SAME))?,
                };
                Some(Side {
                    before: a,
                    behind: self.lines[bi],
                })
            })
            .collect()
    }
}

/// Spatial index over one solid `LineKind` of a sheet, built lazily when `breaks` finds a candidate pair.
pub(super) struct Index<'a> {
    all: &'a [Flat],
    ends_near: NearLines,
    seen: Vec<u32>,
    stamp: u32,
    levels: [Option<Level>; 2],
}

impl<'a> Index<'a> {
    pub(super) fn new(all: &'a [Flat]) -> Self {
        let mut end_lines = Vec::with_capacity(all.len() * 2);
        for l in all {
            let [p, q] = ends(l);
            end_lines.push((p, p));
            end_lines.push((q, q));
        }
        Index {
            all,
            ends_near: NearLines::new(&end_lines, SAME, 0.0),
            seen: vec![0; all.len()],
            stamp: 0,
            levels: [None, None],
        }
    }

    fn has_double(&self, l: &Flat, k: usize, by: f64) -> bool {
        let shifted = along(l, k, by);
        let p = [shifted[0], shifted[1]];
        let mut last = None;
        self.ends_near.at(p).any(|e| {
            let i = e / 2;
            if last == Some(i) {
                return false;
            }
            last = Some(i);
            is_one(&shifted, &self.all[i])
        })
    }

    fn queue_touching(
        &mut self,
        f: &Flat,
        k: usize,
        stamp: u32,
        pending: &mut BinaryHeap<Reverse<usize>>,
    ) {
        for p in ends(f) {
            let mut last = None;
            for e in self.ends_near.at(p) {
                let j = e / 2;
                if last == Some(j) || self.seen[j] == stamp {
                    continue;
                }
                last = Some(j);
                let l = &self.all[j];
                // An edge of the part itself runs along the way, and is no piece of a break line.
                if near(l[1 - k], l[3 - k], SAME) {
                    self.seen[j] = stamp;
                } else if touches(f, l) {
                    self.seen[j] = stamp;
                    pending.push(Reverse(j));
                }
            }
        }
    }

    /// The pieces of the first line that hang together with `start`, each with its double, in `all` order.
    pub(super) fn build_break(&mut self, start: &Flat, k: usize, by: f64) -> Break {
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.seen.fill(0);
            self.stamp = 1;
        }
        let stamp = self.stamp;
        let mut first = vec![*start];
        let mut first_idx: Option<SeenFirst> = None;
        let mut pending: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
        self.queue_touching(start, k, stamp, &mut pending);
        while let Some(Reverse(i)) = pending.pop() {
            let l = &self.all[i];
            let already = match &first_idx {
                Some(idx) => idx.contains(&first, l),
                None => first.iter().any(|f| is_one(f, l)),
            };
            if already || !self.has_double(l, k, by) {
                continue;
            }
            let pos = first.len();
            first.push(*l);
            if let Some(idx) = &mut first_idx {
                idx.add(pos, l);
            } else if first.len() == 32 {
                first_idx = Some(SeenFirst::new(&first));
            }
            self.queue_touching(l, k, stamp, &mut pending);
        }
        let second = first.iter().map(|l| along(l, k, by)).collect();
        Break { k, first, second }
    }

    /// The edges along the way that this break cuts.
    pub(super) fn sides(&mut self, one: &Break) -> Vec<Side> {
        let k = one.k;
        let all = self.all;
        let level = self.levels[k].get_or_insert_with(|| Level::new(all, k));
        level.sides(one)
    }
}
