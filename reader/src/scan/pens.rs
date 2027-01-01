//! Which lines were drawn with one pen: how wide it is, and whether it draws dashes. Dashes in one row become one line.
//! Provenance: original code; to part a heap of weights where both halves are most alike is common practice.

use super::fit::{cross, dot, minus};
use super::head::Arrow;
use super::held::Held;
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
    /// The heavy one draws nothing but the outline.
    outline: bool,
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
            outline: false,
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
                    outline: true,
                };
                best = Some((apart, own));
            }
        }
        best.map_or(one, |b| b.1).apart().unwrap_or(one)
    }

    #[cfg(test)]
    pub const fn with(thin: f64, heavy: f64) -> Self {
        Self {
            limit: if heavy > thin {
                (thin + heavy) / 2.0
            } else {
                f64::MAX
            },
            thin,
            heavy,
            outline: heavy > thin,
        }
    }

    /// The thin lines can be those of the frame and the tables alone, and all of the drawing is from the heavy pen. The lines of the sizes
    /// tell: where they are heavy too, a heavy line is not always outline. With no such line, or with some of each, it stays outline.
    pub fn told_by(mut self, arrows: &[Arrow], strokes: &[Stroke]) -> Self {
        let has_arrow = |s: &&Stroke| {
            arrows.iter().any(|a| {
                let ends = [s.a, s.b].map(|p| minus(a.tip, p));
                let [near, far] = ends.map(|v| dot(v, a.way));
                let aside = ends.map(|v| cross(a.way, v).abs());
                near.abs().min(far.abs()) < 0.5 * a.long
                    && near.max(far) > 1.5 * a.long
                    && aside[0].max(aside[1]) < 0.3 * a.wide
            })
        };
        let weights = strokes.iter().filter(has_arrow).filter_map(|s| s.weight);
        let (heavy, thin): (Vec<f64>, Vec<f64>) = weights.partition(|w| *w > self.limit);
        if heavy.len() >= SIZES && heavy.len() > MOSTLY * thin.len() {
            self.outline = false;
        }
        self
    }

    fn apart(self) -> Option<Self> {
        (self.heavy > ALIKE * self.thin).then_some(self)
    }

    /// Is this the heavy one of two pens? It draws the outline, and no dashes.
    pub fn is_outline(&self, width: f64) -> bool {
        self.outline && width >= self.heavy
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

/// So many lines of sizes have to be heavy, and so many times as many as thin ones, before the whole drawing is from one pen.
const SIZES: usize = 2;
const MOSTLY: usize = 4;

/// Heights of a capital: gaps up to here need no rhythm, only to be even.
const GAP: f64 = 0.9;
/// Gaps that are all smaller than this part of the shortest piece are holes that are worn into a plain line.
const HOLE: f64 = 0.1;
/// Heights of a capital: and no such hole is wider than this. A dash has wider gaps (rhythm.rs).
const WORN: f64 = 0.45;

/// Pieces in one row with small gaps between them, in their order. Where another line begins at a gap, the row ends.
fn row_of(all: &Pieces, first: usize, pens: &Pens) -> Vec<usize> {
    let Pieces {
        strokes,
        free,
        held,
        cap,
        ..
    } = *all;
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
        let at = |k: usize, u: f64| {
            let Stroke { a, b, .. } = strokes[k];
            (k, if on(a) == u { a } else { b })
        };
        gap > 0.05 * cap && gap < GAP * cap && held.is_open(at(a, span(a)[1]), at(b, span(b)[0]))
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
fn even_row(all: &Pieces, i: usize, pens: &Pens) -> Option<Row> {
    let Pieces { strokes, cap, .. } = *all;
    if strokes[i].long() >= DASH * cap {
        return None;
    }
    let pieces = row_of(all, i, pens);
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
        _ if high < (HOLE * shortest).min(WORN * cap) => "none",
        _ if pens.is_outline(pens.width(strokes[i].weight)) => return None,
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
fn dashed(all: &Pieces, i: usize, pens: &Pens) -> Option<Row> {
    let strokes = all.strokes;
    let width = pens.width(strokes[i].weight);
    let same = |o: &Stroke| o.weight.is_none() || pens.width(o.weight) == width;
    let long = |row: &Row| row.pieces.iter().map(|k| strokes[*k].long()).sum::<f64>();
    let by_rhythm = || all.row(i, &same);
    let by_rhythm = (!pens.is_outline(width)).then(by_rhythm).flatten();
    let both = [even_row(all, i, pens), by_rhythm];
    let both = both.into_iter().flatten();
    both.max_by(|a, b| long(a).total_cmp(&long(b)))
}

/// All straight lines with their pens. `held`: what their ends lie at.
pub fn drawn(found: &Found, held: &Held, pens: &Pens, cap: f64) -> Vec<Drawn> {
    let strokes = &found.strokes[..];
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
        let all = Pieces {
            strokes,
            dots: &found.dots,
            free: &free,
            held,
            cap,
        };
        let Some(Row {
            pieces: row,
            beyond,
            dash,
        }) = dashed(&all, i, pens)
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

    /// The thin lines of a frame do not make the heavy pen that draws all the rest an outline.
    #[test]
    fn the_lines_of_the_sizes_tell_whether_the_heavy_pen_is_the_outline() {
        let size = |y: f64, weight: f64| Stroke {
            a: [0.0, y],
            b: [200.0, y],
            weight: Some(weight),
            sums: Sums::default(),
        };
        let arrow = |y: f64| Arrow {
            tip: [200.0, y],
            way: [1.0, 0.0],
            long: 20.0,
            wide: 7.0,
            line: 1.0,
            stop: true,
            fit: 1.0,
            s: 0.0,
            weighed: false,
        };
        let told = |weights: &[f64]| {
            let at = |k: usize| 100.0 * k as f64;
            let all = weights.iter().enumerate();
            let strokes: Vec<Stroke> = all.map(|(k, w)| size(at(k), *w)).collect();
            let arrows: Vec<Arrow> = (0..weights.len()).map(|k| arrow(at(k))).collect();
            Pens::with(2.0, 6.0)
                .told_by(&arrows, &strokes)
                .is_outline(6.0)
        };
        assert!(!told(&[6.0, 6.0]), "one pen for the drawing");
        assert!(told(&[2.0, 2.0]), "two pens");
        assert!(told(&[6.0, 2.0, 6.0]), "some of each");
        assert!(told(&[6.0]) && told(&[]), "too few to say");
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
        let pens = Pens::with(2.0, 2.0);
        let all = Found {
            strokes,
            bows: Vec::new(),
            dots: Vec::new(),
            left: 0,
            margin: false,
        };
        let [line] = drawn(&all, &Held::of(&all.strokes, &[], 24.0, None), &pens, 24.0)[..] else {
            panic!("more than one line");
        };
        assert_eq!(
            (line.dash, line.ends[0][1], line.ends[1][1]),
            ("dash", 100.0, 100.0)
        );
    }
}
