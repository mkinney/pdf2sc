//! A straight side that a file draws in pieces, some of them very short, as programs do that draw what they see of a round (#78).
//! Such a piece is no small edge of the part. The pieces are one side again where nothing else meets them.
//! Provenance: original code; plane geometry, and a grid of cells as in `meets.rs` and `reader/src/sizes/near.rs` (#328).

use super::page::{Line, P, TOUCH, dist};
use std::collections::HashMap;

/// Points: one piece ends where the next one begins.
const MEET: f64 = 0.05;
/// Points: so far beside a straight line its joints may be, as in `outer_loop`.
const OFF: f64 = 0.1;
/// Cells along one side of a line before it counts as long and is kept apart.
const MANY: i64 = 256;

/// Lines sorted into cells of the sheet so that a place is compared only with those near it (#328).
pub(super) struct NearLines {
    cells: HashMap<(i64, i64), Vec<usize>>,
    large: Vec<usize>,
    wide: f64,
}

struct Merge<'a> {
    a: &'a [usize],
    b: &'a [usize],
}

impl Iterator for Merge<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        match (self.a.first(), self.b.first()) {
            (Some(&x), Some(&y)) if x <= y => {
                self.a = &self.a[1..];
                if x == y {
                    self.b = &self.b[1..];
                }
                Some(x)
            }
            (Some(_), Some(&y)) => {
                self.b = &self.b[1..];
                Some(y)
            }
            (Some(&x), None) => {
                self.a = &self.a[1..];
                Some(x)
            }
            (None, Some(&y)) => {
                self.b = &self.b[1..];
                Some(y)
            }
            (None, None) => None,
        }
    }
}

fn span_90(values: &mut [f64]) -> f64 {
    let lo = values.len() / 20;
    let hi = values.len() - 1 - lo;
    let (_, &mut low, _) = values.select_nth_unstable_by(lo, f64::total_cmp);
    let (_, &mut high, _) = values.select_nth_unstable_by(hi, f64::total_cmp);
    high - low
}

fn cell_width(lines: &[Line], pad: f64, min_len: f64) -> Option<f64> {
    let mut xs = Vec::with_capacity(lines.len() * 2);
    let mut ys = Vec::with_capacity(lines.len() * 2);
    let mut lens = Vec::with_capacity(lines.len());
    for &(a, b) in lines {
        if a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite() {
            let len = dist(a, b);
            if len >= min_len {
                xs.push(a[0]);
                xs.push(b[0]);
                ys.push(a[1]);
                ys.push(b[1]);
                lens.push(len);
            }
        }
    }
    if lens.is_empty() {
        return None;
    }
    let span = span_90(&mut xs).max(span_90(&mut ys));
    let mid = lens.len() / 2;
    let (_, &mut median, _) = lens.select_nth_unstable_by(mid, f64::total_cmp);
    let wide = (span / 128.0).min(median * 4.0).max(2.0 * pad);
    (wide.is_finite() && wide <= 1e150).then_some(wide)
}

impl NearLines {
    /// Indexes all `lines` whose length is at least `min_len`, padded by `pad`.
    pub(super) fn new(lines: &[Line], pad: f64, min_len: f64) -> Self {
        let kept = || {
            lines
                .iter()
                .enumerate()
                .filter(|(_, (a, b))| dist(*a, *b) >= min_len)
                .map(|(i, _)| i)
                .collect()
        };
        let Some(wide) = (lines.len() > 32)
            .then(|| cell_width(lines, pad, min_len))
            .flatten()
        else {
            return Self {
                cells: HashMap::new(),
                large: kept(),
                wide: 1.0,
            };
        };
        let off = pad + 1e-6 * wide.max(1.0);
        let limit = 1e9 * wide;
        let cell = |v: f64| (v / wide).floor() as i64;
        let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        let mut large = Vec::new();
        for (i, &(a, b)) in lines.iter().enumerate() {
            let finite = [a[0], a[1], b[0], b[1]]
                .into_iter()
                .all(|v| v.is_finite() && v.abs() <= limit);
            if !finite {
                if dist(a, b) >= min_len {
                    large.push(i);
                }
                continue;
            }
            if dist(a, b) < min_len {
                continue;
            }
            let (x0, x1) = (cell(a[0].min(b[0]) - off), cell(a[0].max(b[0]) + off));
            let (y0, y1) = (cell(a[1].min(b[1]) - off), cell(a[1].max(b[1]) + off));
            if x1 - x0 >= MANY || y1 - y0 >= MANY {
                large.push(i);
                continue;
            }
            let steep = (b[0] - a[0]).abs() <= 1e-9 * (1.0 + a[0].abs() + b[0].abs());
            for x in x0..=x1 {
                let left = x as f64 * wide;
                let (p, q) = if steep {
                    (a[1], b[1])
                } else {
                    let at = |u: f64| {
                        let share = ((u - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                        a[1] + (b[1] - a[1]) * share
                    };
                    (at(left - off), at(left + wide + off))
                };
                for y in cell(p.min(q) - off)..=cell(p.max(q) + off) {
                    let bucket = cells.entry((x, y)).or_default();
                    if bucket.last() != Some(&i) {
                        bucket.push(i);
                    }
                }
            }
        }
        Self { cells, large, wide }
    }

    /// Numbers of all indexed lines that can lie within `pad` of `p`, in ascending order.
    pub(super) fn at(&self, p: P) -> impl Iterator<Item = usize> + '_ {
        let limit = 1e9 * self.wide + 2.0 * self.wide;
        let in_grid =
            p[0].is_finite() && p[1].is_finite() && p[0].abs() <= limit && p[1].abs() <= limit;
        let bucket = if in_grid {
            let cx = (p[0] / self.wide).floor() as i64;
            let cy = (p[1] / self.wide).floor() as i64;
            self.cells.get(&(cx, cy)).map_or(&[][..], Vec::as_slice)
        } else {
            &[]
        };
        Merge {
            a: bucket,
            b: &self.large,
        }
    }
}

fn beside(p: P, (a, b): &Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

/// Whether the joints go on straight to this place, and not back.
fn goes_on(joints: &[P], to: P) -> bool {
    let [.., before, last] = joints else {
        return false;
    };
    let ahead =
        (last[0] - before[0]) * (to[0] - last[0]) + (last[1] - before[1]) * (to[1] - last[1]);
    ahead > 0.0 && joints.iter().all(|p| beside(*p, &(joints[0], to)) < OFF)
}

/// The lines, with the pieces of a side as one line when one of them is hardly longer than two places that are one.
pub fn whole_sides(lines: &[Line]) -> Vec<Line> {
    let lens: Vec<f64> = lines.iter().map(|l| dist(l.0, l.1)).collect();
    let near = NearLines::new(lines, MEET, MEET);
    let mut taken = vec![false; lines.len()];
    let mut out: Vec<Option<Line>> = lines.iter().copied().map(Some).collect();
    for first in 0..lines.len() {
        if taken[first] || !(MEET..2.0 * TOUCH).contains(&lens[first]) {
            continue;
        }
        taken[first] = true;
        let mut joints = vec![lines[first].0, lines[first].1];
        // From this piece on to the one side, then to the other.
        for _ in 0..2 {
            let mut last = first;
            while let Some(&end) = joints.last() {
                let at =
                    |i: &usize| *i != last && lens[*i] >= MEET && beside(end, &lines[*i]) < MEET;
                let mut there = near.at(end).filter(at);
                let (Some(next), None) = (there.next(), there.next()) else {
                    break;
                };
                let (a, b) = lines[next];
                let to = if dist(a, end) < dist(b, end) { b } else { a };
                let is_end = dist(a, end).min(dist(b, end)) < MEET;
                if taken[next] || !is_end || !goes_on(&joints, to) {
                    break;
                }
                (taken[next], out[next]) = (true, None);
                joints.push(to);
                last = next;
            }
            joints.reverse();
        }
        out[first] = Some((joints[0], joints[joints.len() - 1]));
    }
    out.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_whole_sides(lines: &[Line]) -> Vec<Line> {
        let long = |i: &usize| dist(lines[*i].0, lines[*i].1);
        let mut taken = vec![false; lines.len()];
        let mut out: Vec<Option<Line>> = lines.iter().copied().map(Some).collect();
        for first in 0..lines.len() {
            if taken[first] || !(MEET..2.0 * TOUCH).contains(&long(&first)) {
                continue;
            }
            taken[first] = true;
            let mut joints = vec![lines[first].0, lines[first].1];
            for _ in 0..2 {
                let mut last = first;
                while let Some(&end) = joints.last() {
                    let at =
                        |i: &usize| *i != last && long(i) >= MEET && beside(end, &lines[*i]) < MEET;
                    let mut there = (0..lines.len()).filter(at);
                    let (Some(next), None) = (there.next(), there.next()) else {
                        break;
                    };
                    let (a, b) = lines[next];
                    let to = if dist(a, end) < dist(b, end) { b } else { a };
                    let is_end = dist(a, end).min(dist(b, end)) < MEET;
                    if taken[next] || !is_end || !goes_on(&joints, to) {
                        break;
                    }
                    (taken[next], out[next]) = (true, None);
                    joints.push(to);
                    last = next;
                }
                joints.reverse();
            }
            out[first] = Some((joints[0], joints[joints.len() - 1]));
        }
        out.into_iter().flatten().collect()
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn f(&mut self, lo: f64, hi: f64) -> f64 {
            let u = (self.next() >> 11) as f64 / ((1u64 << 53) as f64);
            lo + (hi - lo) * u
        }
        fn n(&mut self, bound: usize) -> usize {
            (self.next() as usize) % bound
        }
    }

    fn random_picture(rng: &mut Rng, kind: usize) -> Vec<Line> {
        let mut lines = Vec::new();
        let chains = 3 + rng.n(5);
        for _ in 0..chains {
            let mut p = [rng.f(-50.0, 200.0), rng.f(-50.0, 200.0)];
            let ang = rng.f(0.0, std::f64::consts::TAU);
            let pieces = 8 + rng.n(15);
            for _ in 0..pieces {
                let da = if kind == 3 { rng.f(-0.02, 0.02) } else { 0.0 };
                let l = if kind == 1 { 0.45 } else { rng.f(0.04, 1.3) };
                let q = [p[0] + l * (ang + da).cos(), p[1] + l * (ang + da).sin()];
                let line = if rng.n(2) == 0 { (p, q) } else { (q, p) };
                lines.push(line);
                if kind == 2 && rng.n(4) == 0 {
                    // Touching T-junction or duplicate.
                    lines.push((q, [q[0] + rng.f(-5.0, 5.0), q[1] + rng.f(-5.0, 5.0)]));
                }
                p = [q[0] + rng.f(-0.03, 0.03), q[1] + rng.f(-0.03, 0.03)];
            }
        }
        let extra = match kind {
            4 => 15, // zero-length lines
            5 => 6,  // very long lines
            _ => 10,
        };
        for k in 0..extra {
            if kind == 4 || k % 5 == 0 {
                let p = [rng.f(-50.0, 200.0), rng.f(-50.0, 200.0)];
                lines.push((p, p));
            } else if kind == 5 {
                let far = 1e5 * rng.f(0.5, 2.0);
                lines.push((
                    [rng.f(-far, far), rng.f(-far, far)],
                    [rng.f(-far, far), rng.f(-far, far)],
                ));
            } else {
                let a = [rng.f(-50.0, 200.0), rng.f(-50.0, 200.0)];
                let l = if kind == 1 { 0.45 } else { rng.f(0.0, 40.0) };
                let ang = rng.f(0.0, std::f64::consts::TAU);
                lines.push((a, [a[0] + l * ang.cos(), a[1] + l * ang.sin()]));
            }
        }
        lines
    }

    #[test]
    fn cell_whole_sides_matches_old_on_random_pictures() {
        let mut rng = Rng(0x5eed_c0de_1234_5678);
        for case in 0..2500 {
            let lines = random_picture(&mut rng, case % 6);
            let old = old_whole_sides(&lines);
            let new = whole_sides(&lines);
            let bits = |v: &[Line]| -> Vec<[u64; 4]> {
                v.iter()
                    .map(|(a, b)| {
                        [
                            a[0].to_bits(),
                            a[1].to_bits(),
                            b[0].to_bits(),
                            b[1].to_bits(),
                        ]
                    })
                    .collect()
            };
            assert_eq!(bits(&new), bits(&old), "case {case} (n={})", lines.len());
        }
    }
}
