//! Strokes of a hidden line that are in no proven line (#581): a floor of a hole can be one stroke or two, and that is no row. Hidden walls
//! without their floor are another part, so one such stroke is enough, and the sheet stays as it is drawn.
//! Provenance: original code; plane geometry.

use super::kinds::{FITTED, LONG, is_even};
use super::{BESIDE, Joined, Strokes, THINNER, is_along};
use crate::one_pen::{Line, off};
use crate::pen::Pen;
use crate::shapes::distance;

/// A line that is too short for two dashes can be one stroke, so many times as long as a dash at most.
const ALONE: f64 = 1.5;

/// Whether this is one gap away at most.
pub fn is_within(far: f64, gap: f64) -> bool {
    far < gap || is_even(far, gap)
}

fn is_one(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// What the proven hidden lines in one pen look like. Each stroke is compared with this once, for a drawing is hostile input.
struct Hidden {
    width: f64,
    /// The shortest and the longest dash between two others, and the widest gap.
    dash: [f64; 2],
    gap: f64,
}

fn by_pen(rows: &[&Joined]) -> Vec<Hidden> {
    let mut out: Vec<Hidden> = Vec::new();
    for row in rows {
        let (width, inner) = (row.width, row.inner);
        if let Some(pen) = out.iter_mut().find(|h| is_one(h.width, width)) {
            pen.dash = [pen.dash[0].min(inner), pen.dash[1].max(inner)];
            pen.gap = pen.gap.max(row.gap);
        } else {
            out.push(Hidden {
                width,
                dash: [inner; 2],
                gap: row.gap,
            });
        }
    }
    out
}

impl Strokes<'_> {
    /// Whether a stroke that is in no row looks like a dash of a proven hidden line: one of two or more with its rhythm, or a single one
    /// that stands at a hidden line or at the outline.
    pub fn has_left(&self, chains: &[Vec<usize>], rows: &[Joined]) -> bool {
        let hidden: Vec<&Joined> = rows.iter().filter(|row| row.dash == "dash").collect();
        if hidden.is_empty() {
            return false;
        }
        // Short floors side by side are no long and short strokes of one line.
        let is_one = |a: &usize, b: &usize| !self.is_ended(self.gap(&[*a, *b]));
        let lines = chains.iter().flat_map(|chain| chain.chunk_by(is_one));
        let runs: Vec<&[usize]> = lines.flat_map(|line| self.runs(line)).collect();
        let mut pens = by_pen(&hidden).into_iter();
        runs.iter().any(|run| self.goes_on_like(run, &hidden))
            || pens.any(|pen| self.stands_at(&pen, &hidden, &runs))
    }

    fn long(&self, e: usize) -> f64 {
        distance(self.end(e), self.end(e ^ 1))
    }

    fn gap(&self, two: &[usize]) -> Line {
        [self.end(two[0] ^ 1), self.end(two[1])]
    }

    /// The pieces of a chain in which all gaps are alike.
    fn runs<'c>(&self, chain: &'c [usize]) -> Vec<&'c [usize]> {
        let wide = |i: usize| {
            let [a, b] = self.gap(&chain[i..i + 2]);
            distance(a, b)
        };
        let (mut out, mut from) = (Vec::new(), 0);
        for i in 1..chain.len() {
            if i + 1 == chain.len() || !is_even(wide(i), wide(from)) {
                out.push(&chain[from..=i]);
                from = i;
            }
        }
        out
    }

    /// Whether this stroke is in no row, and in the pen of this width.
    fn is_free(&self, e: usize, width: f64) -> bool {
        !self.known[self.which[e / 2]] && self.pen(e).is_some_and(|p| is_one(p.width, width))
    }

    /// Whether these are long and short strokes of a centre line that is not proven: between the ends of a hidden line there are whole
    /// dashes only.
    fn is_of_centre(&self, run: &[usize], dash: f64) -> bool {
        let [_, inner @ .., _] = run else {
            return false;
        };
        let short = inner.iter().map(|e| self.long(*e));
        let short = short.fold(f64::INFINITY, f64::min);
        let is_dash = is_even(short, dash) || short > dash;
        !is_dash && run.iter().any(|e| self.long(*e) > LONG * short)
    }

    /// Whether two strokes of this run follow each other as the dashes of a row do. Both can be fitted when there are no more.
    fn goes_on_like(&self, run: &[usize], hidden: &[&Joined]) -> bool {
        run.windows(2).any(|two| {
            let (gap, all) = (self.gap(two), [self.long(two[0]), self.long(two[1])]);
            let wide = distance(gap[0], gap[1]);
            let is_like = |row: &&Joined| {
                let fits = |long: &f64| is_within(*long, FITTED[1] * row.inner);
                let is_dash = |long: &f64| is_even(*long, row.inner);
                two.iter().all(|e| self.is_free(*e, row.width))
                    && all.iter().all(fits)
                    && (run.len() == 2 || all.iter().any(is_dash))
                    && is_even(wide, row.gap)
            };
            hidden.iter().any(is_like) && self.is_open(gap, self.pen(two[0]))
        })
    }

    /// Whether a single stroke, no longer than a fitted one, ends at most one gap from a hidden line or the outline that it does not lie along.
    fn stands_at(&self, pen: &Hidden, hidden: &[&Joined], runs: &[&[usize]]) -> bool {
        let is_edge = |its: &Option<Pen>| {
            let its = its.as_ref().filter(|p| p.dash == "none");
            its.is_some_and(|p| pen.width < THINNER * p.width)
        };
        let edges = self.page.lines.iter().filter(|(_, its)| is_edge(its));
        let to = edges.map(|(line, _)| *line);
        let to: Vec<Line> = to.chain(hidden.iter().map(|r| r.line)).collect();
        let mut is_centre = vec![false; self.which.len()];
        for run in runs.iter().filter(|r| self.is_of_centre(r, pen.dash[0])) {
            run.iter().for_each(|e| is_centre[e / 2] = true);
        }
        (0..self.which.len()).any(|stroke| {
            let line = [self.end(2 * stroke), self.end(2 * stroke + 1)];
            let is_short = is_within(distance(line[0], line[1]), ALONE * pen.dash[1]);
            let is_at = |other: &Line| {
                line.iter().any(|p| is_within(off(*p, *other), pen.gap))
                    && !is_along(line, *other, BESIDE)
            };
            let is_its = is_short && !is_centre[stroke] && self.is_free(2 * stroke, pen.width);
            is_its && to.iter().any(is_at)
        })
    }
}
