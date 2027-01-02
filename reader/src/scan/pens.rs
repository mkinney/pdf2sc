//! Which lines were drawn with one pen: how wide it is, and whether it draws dashes. Dashes in one row become one line.
//! Provenance: original code; to part a heap of weights where both halves are most alike is common practice.

use super::fit::{cross, dot, minus};
use super::lines::{ALIKE, Found, Stroke};
use super::rhythm::{DASH, IsFree, Pieces, Row, around};
use super::tidy::{level, off};
use super::walks::Walks;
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
/// Gaps that are all smaller than this part of the shortest piece are holes that are worn into a plain line, when their ends are free.
const HOLE: f64 = 0.1;
/// Heights of a capital: and no such hole is wider than this. A dash has wider gaps (rhythm.rs).
const WORN: f64 = 0.45;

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
fn kind(longs: &[f64]) -> &'static str {
    let most = longs.iter().copied().fold(0.0, f64::max);
    let short = longs.iter().filter(|l| **l < 0.5 * most).count();
    let inner = &longs[1..longs.len() - 1];
    let inner_short = inner.iter().filter(|l| **l < 0.5 * most).count();
    if short > 0 && inner_short > 0 && short < longs.len() {
        "chain"
    } else {
        "dash"
    }
}

/// Three pieces with even and small gaps between them are drawn by a pen with dashes, whatever their ends lie at.
fn even_row(all: &Pieces, i: usize, pens: &Pens) -> Option<Row> {
    let Pieces {
        strokes, free, cap, ..
    } = *all;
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
    let is_open = |p: &[usize]| {
        let [a, b] = [&strokes[p[0]], &strokes[p[1]]];
        [a.towards(b.half()), b.towards(a.half())]
            .into_iter()
            .all(all.is_free)
    };
    let is_worn = high < (HOLE * shortest).min(WORN * cap) && pieces.windows(2).all(is_open);
    Some(Row {
        pieces,
        beyond: Vec::new(),
        dash: if is_worn { "none" } else { kind(&longs) },
    })
}

/// The line that a row of strokes makes. `s`: the one that it was found by.
fn line_of(strokes: &[Stroke], s: &Stroke, row: &Row, pens: &Pens) -> Drawn {
    let pieces = &row.pieces;
    let ends = pieces.iter().flat_map(|k| [strokes[*k].a, strokes[*k].b]);
    let ends: Vec<Point> = ends.chain(row.beyond.iter().copied()).collect();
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
        let mut flat = pieces.clone();
        flat.retain(|k| level(&strokes[*k]) == Some(along));
        let long = sum(&flat, &|s| s.long());
        if long > 0.7 * sum(pieces, &|s| s.long()) || level(s) == Some(along) {
            let mean = sum(&flat, &|s| s.a[1 - along] * s.long()) / long;
            ends.iter_mut().for_each(|p| p[1 - along] = mean);
        }
    }
    Drawn {
        ends,
        width: pens.width(s.weight),
        dash: row.dash,
    }
}

/// All straight lines with their pens. First come the rows with small gaps. Then the rhythm joins more, across gaps between free ends
/// alone, and takes such a row only as a whole: it adds to them and takes none apart.
pub fn drawn(found: &Found, is_free: IsFree, pens: &Pens, cap: f64) -> Vec<Drawn> {
    let strokes = &found.strokes[..];
    // Where a dash touches an edge it can lie a little aslant: the others say where the line runs, so they come first.
    let (mut order, aslant): (Vec<usize>, Vec<usize>) =
        (0..strokes.len()).partition(|i| level(&strokes[*i]).is_some());
    order.extend(aslant);
    let mut free = vec![true; strokes.len()];
    // Each row with the stroke that it was found by, and the number of the row that each stroke is in.
    let mut rows: Vec<(usize, Row)> = Vec::new();
    let mut row_at = vec![0; strokes.len()];
    let (dots, mut walks) = (&found.dots[..], Walks::of(strokes.len()));
    let around = around(strokes, dots, cap);
    for i in order.iter().copied() {
        if !free[i] {
            continue;
        }
        let all = Pieces {
            strokes,
            dots,
            around: &around,
            free: &free,
            row_at: &row_at,
            is_free,
            cap,
        };
        let row = even_row(&all, i, pens).unwrap_or(Row {
            pieces: vec![i],
            beyond: Vec::new(),
            dash: "none",
        });
        for k in &row.pieces {
            (free[*k], row_at[*k]) = (false, rows.len());
        }
        rows.push((i, row));
    }
    free.fill(true);
    for i in order {
        if !free[i] {
            continue;
        }
        let all = Pieces {
            strokes,
            dots,
            around: &around,
            free: &free,
            row_at: &row_at,
            is_free,
            cap,
        };
        let Some(row) = walks.look(&all, i, pens) else {
            continue;
        };
        let at = row_at[i];
        let has_more = !row.beyond.is_empty() || row.pieces.len() > rows[at].1.pieces.len();
        let mut own = row.pieces.clone();
        own.sort_unstable();
        let has = |k: &usize| own.binary_search(k).is_ok();
        let mut parts: Vec<usize> = own.iter().map(|k| row_at[*k]).collect();
        parts.sort_unstable();
        parts.dedup();
        let is_whole = |part: &usize| rows[*part].1.pieces.iter().all(has);
        if !has_more || !parts.iter().all(is_whole) {
            continue;
        }
        // One that is level says best where the line runs.
        let mut found_by = row.pieces.iter().map(|k| rows[row_at[*k]].0);
        let found_by = found_by.find(|k| level(&strokes[*k]).is_some());
        for k in &row.pieces {
            rows[row_at[*k]].1.pieces.clear();
            (free[*k], row_at[*k]) = (false, at);
        }
        rows[at] = (found_by.unwrap_or(i), row);
    }
    rows.retain(|(_, row)| !row.pieces.is_empty());
    let line = |(i, row): &(usize, Row)| {
        let s = &strokes[*i];
        let alone = Drawn {
            ends: [s.a, s.b],
            width: pens.width(s.weight),
            dash: "none",
        };
        if row.pieces.len() > 1 || !row.beyond.is_empty() {
            line_of(strokes, s, row, pens)
        } else {
            alone
        }
    };
    rows.iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::Sums;

    const ONE: Pens = Pens {
        limit: f64::MAX,
        thin: 2.0,
        heavy: 2.0,
    };

    /// Gaps as of a dashed line, wider than those that need no rhythm.
    #[test]
    fn a_wide_gap_is_joined_only_between_free_ends() {
        let mut strokes: Vec<Stroke> = (0..5)
            .map(|k| Stroke {
                a: [60.0 * f64::from(k), 50.0],
                b: [60.0 * f64::from(k) + 32.0, 50.0],
                weight: None,
                sums: Sums::default(),
            })
            .collect();
        let mut all = Found {
            strokes: strokes.clone(),
            bows: Vec::new(),
            dots: Vec::new(),
            left: 0,
            margin: false,
        };
        let count = |is_free: IsFree| drawn(&all, is_free, &ONE, 24.0).len();
        assert_eq!(count(&|_| true), 1);
        assert_eq!(count(&|_| false), 5);
        // One side of the last gap ends at something: the first four are one line.
        assert_eq!(count(&|l| l[1][0] != 240.0), 2);
        // Nobody asks for the ends of the whole line.
        assert_eq!(count(&|l| ![0.0, 272.0].contains(&l[1][0])), 1);
        // A dash that is cut to a dot behind the last one is asked for too.
        strokes.truncate(2);
        (all.strokes, all.dots) = (strokes, vec![[121.0, 50.0]]);
        let count = |is_free: IsFree| drawn(&all, is_free, &ONE, 24.0).len();
        assert_eq!(count(&|_| true), 1);
        assert_eq!(count(&|l| l[1][0] != 92.0), 2);
    }

    /// Where the first and the last dash touch an edge they are a pixel aslant.
    #[test]
    fn a_dashed_line_with_bent_ends_is_one_level_line() {
        let dash = |x: f64, long: f64, bent: f64| Stroke {
            a: [x, 100.0 - bent],
            b: [x + long, 100.0],
            weight: None,
            sums: Sums::default(),
        };
        let strokes = vec![
            dash(0.0, 9.0, 1.2),
            dash(20.0, 7.0, 0.0),
            dash(37.0, 7.0, 0.0),
            dash(55.0, 11.0, 1.2),
        ];
        let all = Found {
            strokes,
            bows: Vec::new(),
            dots: Vec::new(),
            left: 0,
            margin: false,
        };
        let [line] = drawn(&all, &|_| false, &ONE, 24.0)[..] else {
            panic!("more than one line");
        };
        assert_eq!(
            (line.dash, line.ends[0][1], line.ends[1][1]),
            ("dash", 100.0, 100.0)
        );
    }
}
