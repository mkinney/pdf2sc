//! Which lines were drawn with one pen: how wide it is, and whether it draws dashes. Dashes in one row become one line.
//! Provenance: original code; to part a heap of weights where both halves are most alike is common practice.

use super::fit::{cross, dot, minus};
use super::lines::{ALIKE, Found, Stroke};
use super::rhythm::{DASH, Pieces, Row};
use super::tidy::{level, off};
use crate::shapes::{Point, distance};

/// The weights of thin and of heavy lines, and where one ends and the other begins.
#[derive(Clone, Copy, Debug)]
pub struct Pens {
    limit: f64,
    thin: f64,
    heavy: f64,
}

/// A line with its pen.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub ends: [Point; 2],
    pub width: f64,
    pub dash: &'static str,
}

impl Pens {
    pub fn of(found: &Found) -> Self {
        let strokes = found.strokes.iter().map(|s| (s.weight, s.long()));
        let bows = found.bows.iter();
        let bows = bows.map(|b| (b.weight, b.sweep * b.circle.radius));
        let mut all: Vec<(f64, f64)> = strokes
            .chain(bows)
            .filter_map(|(w, long)| Some((w?.max(0.05).ln(), long)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sum = |list: &[(f64, f64)]| {
            let long: f64 = list.iter().map(|a| a.1).sum();
            let mean = list.iter().map(|a| a.0 * a.1).sum::<f64>() / long.max(1e-9);
            (long, mean)
        };
        let (long, mean) = sum(&all);
        let one = Self {
            limit: f64::MAX,
            thin: mean.exp(),
            heavy: mean.exp(),
        };
        let mut best: Option<(f64, Self)> = None;
        for k in 1..all.len() {
            let (a, b) = (sum(&all[..k]), sum(&all[k..]));
            let apart = a.0 * b.0 * (b.1 - a.1).powi(2);
            if a.0.min(b.0) > 0.04 * long && best.is_none_or(|b| apart > b.0) {
                let own = Self {
                    limit: ((a.1 + b.1) / 2.0).exp(),
                    thin: a.1.exp(),
                    heavy: b.1.exp(),
                };
                best = Some((apart, own));
            }
        }
        best.map_or(one, |b| b.1).apart().unwrap_or(one)
    }

    fn apart(self) -> Option<Self> {
        (self.heavy > ALIKE * self.thin).then_some(self)
    }

    /// The width of its pen. `None` as weight: it was too short to say, and is taken as thin.
    pub fn width(&self, weight: Option<f64>) -> f64 {
        if weight.unwrap_or(0.0) > self.limit {
            self.heavy
        } else {
            self.thin
        }
    }
}

/// Heights of a capital: gaps up to here need no rhythm, only to be even.
const GAP: f64 = 0.9;
/// Gaps that are all smaller than this part of the shortest piece are holes that are worn into a plain line.
const HOLE: f64 = 0.1;

/// Pieces in one row with small gaps between them, in their order.
fn row_of(strokes: &[Stroke], first: usize, free: &[bool], pens: &Pens, cap: f64) -> Vec<usize> {
    let s = &strokes[first];
    let (way, width) = (s.way(), pens.width(s.weight));
    let on = |p: Point| dot(minus(p, s.a), way);
    let span = |i: usize| {
        let (p, q) = (on(strokes[i].a), on(strokes[i].b));
        [p.min(q), p.max(q)]
    };
    let same = |i: &usize| {
        let o = &strokes[*i];
        free[*i]
            && o.long() < DASH * cap
            && (o.weight.is_none() || pens.width(o.weight) == width)
            && [o.a, o.b]
                .iter()
                .all(|p| cross(way, minus(*p, s.a)).abs() < 0.06 * cap)
    };
    let mut all: Vec<usize> = (0..strokes.len()).filter(same).collect();
    all.sort_by(|a, b| span(*a)[0].total_cmp(&span(*b)[0]));
    let Some(at) = all.iter().position(|i| *i == first) else {
        return Vec::new();
    };
    let fits = |a: usize, b: usize| {
        let gap = span(b)[0] - span(a)[1];
        gap > 0.05 * cap && gap < GAP * cap
    };
    let (mut from, mut to) = (at, at);
    while from > 0 && fits(all[from - 1], all[from]) {
        from -= 1;
    }
    while to + 1 < all.len() && fits(all[to], all[to + 1]) {
        to += 1;
    }
    all[from..=to].to_vec()
}

/// Long and short pieces in turn are a middle line.
fn is_chain(longs: &[f64]) -> bool {
    let most = longs.iter().copied().fold(0.0, f64::max);
    let short = longs.iter().filter(|l| **l < 0.5 * most).count();
    let inner = &longs[1..longs.len() - 1];
    let inner_short = inner.iter().filter(|l| **l < 0.5 * most).count();
    short > 0 && inner_short > 0 && short < longs.len()
}

/// Three pieces with even and small gaps between them are drawn by a pen with dashes.
fn even_row(strokes: &[Stroke], i: usize, free: &[bool], pens: &Pens, cap: f64) -> Option<Row> {
    if strokes[i].long() >= DASH * cap {
        return None;
    }
    let pieces = row_of(strokes, i, free, pens, cap);
    let gaps = pieces.windows(2).map(|p| {
        let [a, b] = [&strokes[p[0]], &strokes[p[1]]];
        let ends = [off([b.a, b.b], a.a), off([b.a, b.b], a.b)];
        ends[0].min(ends[1])
    });
    let (low, high) = gaps.fold((f64::MAX, 0.0_f64), |(l, h), g| (l.min(g), h.max(g)));
    if pieces.len() < 3 || high > 2.5 * low + 0.1 * cap {
        return None;
    }
    let longs: Vec<f64> = pieces.iter().map(|k| strokes[*k].long()).collect();
    let shortest = longs.iter().copied().fold(f64::MAX, f64::min);
    let dash = match is_chain(&longs) {
        _ if high < HOLE * shortest => "none",
        true => "chain",
        false => "dash",
    };
    Some(Row {
        pieces,
        beyond: Vec::new(),
        dash,
    })
}

/// The dashed line that a stroke belongs to: by its rhythm, or by its small gaps, whichever is longer.
fn dashed(
    strokes: &[Stroke],
    dots: &[Point],
    i: usize,
    free: &[bool],
    pens: &Pens,
    cap: f64,
) -> Option<Row> {
    let width = pens.width(strokes[i].weight);
    let same = |o: &Stroke| o.weight.is_none() || pens.width(o.weight) == width;
    let all = Pieces {
        strokes,
        dots,
        free,
        cap,
    };
    let long = |row: &Row| row.pieces.iter().map(|k| strokes[*k].long()).sum::<f64>();
    let both = [even_row(strokes, i, free, pens, cap), all.row(i, &same)];
    let both = both.into_iter().flatten();
    both.max_by(|a, b| long(a).total_cmp(&long(b)))
}

/// All straight lines with their pens.
pub fn drawn(strokes: &[Stroke], dots: &[Point], pens: &Pens, cap: f64) -> Vec<Drawn> {
    let mut free = vec![true; strokes.len()];
    let mut out = Vec::new();
    // Where a dash touches an edge it can lie a little aslant: the others say where the line runs, so they come first.
    let (first, aslant): (Vec<usize>, Vec<usize>) =
        (0..strokes.len()).partition(|i| level(&strokes[*i]).is_some());
    for i in first.into_iter().chain(aslant) {
        if !free[i] {
            continue;
        }
        let s = &strokes[i];
        let Some(Row {
            pieces: row,
            beyond,
            dash,
        }) = dashed(strokes, dots, i, &free, pens, cap)
        else {
            free[i] = false;
            out.push(Drawn {
                ends: [s.a, s.b],
                width: pens.width(s.weight),
                dash: "none",
            });
            continue;
        };
        let ends = row.iter().flat_map(|k| [strokes[*k].a, strokes[*k].b]);
        let ends: Vec<Point> = ends.chain(beyond).collect();
        let far = |p: &Point| ends.iter().map(|q| distance(*p, *q)).fold(0.0, f64::max);
        let a = ends.iter().max_by(|p, q| far(p).total_cmp(&far(q)));
        let a = *a.unwrap_or(&s.a);
        let b = ends
            .iter()
            .max_by(|p, q| distance(**p, a).total_cmp(&distance(**q, a)));
        let mut ends = [a, *b.unwrap_or(&s.b)];
        // Where most of the dashes are level, or the one that the others were found by, the line is: a short one can lie a pixel beside the others or aslant.
        let sum = |all: &[usize], v: &dyn Fn(&Stroke) -> f64| -> f64 {
            all.iter().map(|k| v(&strokes[*k])).sum()
        };
        for along in 0..2 {
            let mut flat = row.clone();
            flat.retain(|k| level(&strokes[*k]) == Some(along));
            let long = sum(&flat, &|s| s.long());
            if long > 0.7 * sum(&row, &|s| s.long()) || level(s) == Some(along) {
                let mean = sum(&flat, &|s| s.a[1 - along] * s.long()) / long;
                ends.iter_mut().for_each(|p| p[1 - along] = mean);
            }
        }
        out.push(Drawn {
            ends,
            width: pens.width(s.weight),
            dash,
        });
        for k in row {
            free[k] = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::Sums;

    /// Where the first and the last dash touch an edge they are a pixel aslant.
    #[test]
    fn a_dashed_line_with_bent_ends_is_one_level_line() {
        let dash = |x: f64, long: f64, bent: f64| Stroke {
            a: [x, 100.0 - bent],
            b: [x + long, 100.0],
            weight: None,
            sums: Sums::default(),
        };
        let all = [
            dash(0.0, 9.0, 1.2),
            dash(20.0, 7.0, 0.0),
            dash(37.0, 7.0, 0.0),
            dash(55.0, 11.0, 1.2),
        ];
        let pens = Pens {
            limit: f64::MAX,
            thin: 2.0,
            heavy: 2.0,
        };
        let [line] = drawn(&all, &[], &pens, 24.0)[..] else {
            panic!("more than one line");
        };
        assert_eq!(
            (line.dash, line.ends[0][1], line.ends[1][1]),
            ("dash", 100.0, 100.0)
        );
    }
}
