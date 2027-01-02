//! Dashed lines and centre lines by their rhythm (#565): long pieces of one length, with gaps of one width between them, that repeat
//! along one line. The dots of a centre line stand in the gaps. They are too short to be lines, so they come here beside the lines.
//! Provenance: original code.

use super::around::Around;
use super::fit::{cross, dot, minus};
use super::lines::Stroke;
use crate::shapes::{Point, distance};

/// Heights of a capital: a dash is no longer than this, and no shorter than that.
pub const DASH: f64 = 7.0;
pub const LEAST: f64 = 0.4;
/// The gap between two dashes, from and to, when no dot stands in it, and the widest one with dots. A hole that is worn into a line is
/// smaller: it is no gap.
const GAP: [f64; 2] = [0.28, 1.4];
const DOTTED: f64 = 2.2;
/// So many times as long as a dash the gap is at most, without dots and with them. Traced, a dash is shorter than it was drawn, and a
/// gap as wide as the dash is wider.
const OF_DASH: [f64; 2] = [1.5, 2.2];
/// And this part of a dash at least: small holes that are worn into a plain line leave long pieces.
const LEAST_OF_DASH: f64 = 0.25;
/// So far a gap or a dash may be from the usual one: heights of a capital, and a part of its own length.
const UNEVEN: [f64; 2] = [0.2, 0.15];
/// So far beside the line a dash may lie: heights of a capital, and at least so many pixels.
const BESIDE: [f64; 2] = [0.08, 1.2];
/// A piece that is shorter than this part of a dash is a dot.
pub const SHORT: f64 = 0.4;

/// The pieces of one dashed line.
pub struct Row {
    /// The strokes in it, in their order along the line.
    pub pieces: Vec<usize>,
    /// The line goes on to these places: a dot behind its last dash, or the piece that is left of a dash which is cut there.
    pub beyond: Vec<Point>,
    /// "chain" when dots stand in its gaps, as in a centre line.
    pub dash: &'static str,
}

/// Is the second end of this line free (free.rs)?
pub type IsFree<'a> = &'a dyn Fn([Point; 2]) -> bool;

/// What a dashed line can be made of. `free`: which strokes are in no other line yet.
pub struct Pieces<'a> {
    pub strokes: &'a [Stroke],
    pub dots: &'a [Point],
    /// The same strokes and dots by their places (`around`).
    pub around: &'a Around,
    pub free: &'a [bool],
    /// The row with small gaps that each stroke is in (pens.rs).
    pub row_at: &'a [usize],
    pub is_free: IsFree<'a>,
    pub cap: f64,
}

/// A dash: its number, and its ends, the first one nearer to the start of the line.
#[derive(Clone, Copy)]
pub struct Dash {
    pub k: usize,
    pub ends: [Point; 2],
}

/// Something short between two dashes: how far from the first one, where, and its number when it is a stroke.
type Short = (f64, Point, Option<usize>);

impl Dash {
    pub fn long(&self) -> f64 {
        distance(self.ends[0], self.ends[1])
    }
}

pub fn median(all: impl Iterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = all.collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// Is a short piece of the same pen? A dot is too short to say.
fn own_short<'a>(
    strokes: &'a [Stroke],
    same: &'a dyn Fn(&Stroke) -> bool,
) -> impl Fn(&Short) -> bool + 'a {
    move |short| short.2.is_none_or(|k| same(&strokes[k]))
}

#[cfg(test)]
thread_local! {
    /// How many strokes and dots were looked at on the way along rows and into their gaps.
    pub static STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn count_steps(n: usize) {
    STEPS.set(STEPS.get() + n);
}

/// The strokes and dots by their places, in squares as wide as the widest gap.
pub fn around(strokes: &[Stroke], dots: &[Point], cap: f64) -> Around {
    Around::of(strokes, dots, DOTTED * cap)
}

impl Pieces<'_> {
    /// Can a dash be so long?
    pub fn can_be(&self, long: f64) -> bool {
        long >= LEAST * self.cap && long <= DASH * self.cap
    }

    pub fn is_even(&self, a: f64, usual: f64) -> bool {
        (a - usual).abs() < UNEVEN[0] * self.cap + UNEVEN[1] * usual
    }

    fn beside(&self) -> f64 {
        (BESIDE[0] * self.cap).max(BESIDE[1])
    }

    /// The next dash beyond the end of a row. The line runs from the far end of the row through its near one: with each dash its way
    /// is better known. With it comes the length of the longest piece before it that is too short for a dash, or 0.
    pub fn next(&self, from: Point, end: Point, long: f64) -> (Option<Dash>, f64) {
        let around = DOTTED * self.cap + 2.0 * self.beside();
        let around = self.around.strokes(end, end, around);
        #[cfg(test)]
        count_steps(around.len());
        let whole = distance(from, end).max(1e-9);
        let way = minus(end, from).map(|v| v / whole);
        let one = |k: usize| {
            let s = &self.strokes[k];
            if !self.free[k] || s.long() > DASH * self.cap {
                return None;
            }
            let [p, q] = [s.a, s.b].map(|p| dot(minus(p, end), way));
            let ends = if p < q { [s.a, s.b] } else { [s.b, s.a] };
            let gap = p.min(q);
            // What is not known of its way counts more the farther it is.
            let near = |p: &Point| {
                let to = minus(*p, end);
                let far = (dot(to, way) / whole).clamp(0.0, 2.0);
                cross(way, to).abs() < (1.0 + 0.5 * far) * self.beside()
            };
            let is_near = gap > GAP[0] * self.cap && gap < DOTTED * self.cap;
            (is_near && ends.iter().all(near)).then_some((gap, Dash { k, ends }))
        };
        let all: Vec<(f64, Dash)> = around.into_iter().filter_map(one).collect();
        let is_short = |d: &Dash| self.strokes[d.k].long() < SHORT * long;
        let dashes = all.iter().filter(|a| !is_short(&a.1));
        let next = dashes.min_by(|a, b| a.0.total_cmp(&b.0));
        let before = |a: &&(f64, Dash)| is_short(&a.1) && next.is_none_or(|n| a.0 <= n.0);
        let passed = all.iter().filter(before);
        let passed = passed.map(|a| self.strokes[a.1.k].long());
        (next.map(|n| n.1), passed.fold(0.0, f64::max))
    }

    /// The dots between two places, the nearest one to the first place first.
    fn dots_between(&self, a: Point, b: Point, long: f64) -> Vec<Short> {
        let beside = 1.5 * self.beside();
        let [strokes, dots] = [
            self.around.strokes(a, b, beside),
            self.around.dots(a, b, beside),
        ];
        #[cfg(test)]
        count_steps(strokes.len() + dots.len());
        let far = distance(a, b).max(1e-9);
        let way = minus(b, a).map(|v| v / far);
        let on = |p: Point| {
            let to = minus(p, a);
            let along = dot(to, way);
            let is_on = cross(way, to).abs() < beside;
            (is_on && along > 0.0 && along < far).then_some(along)
        };
        let short = strokes.into_iter().filter_map(|k| {
            let s = &self.strokes[k];
            let (p, q) = (on(s.a)?, on(s.b)?);
            let middle = [0, 1].map(|i| (s.a[i] + s.b[i]) / 2.0);
            (self.free[k] && s.long() < SHORT * long).then_some(((p + q) / 2.0, middle, Some(k)))
        });
        let dots = dots.into_iter().map(|k| self.dots[k]);
        let dots = dots.filter_map(|p| Some((on(p)?, p, None)));
        let mut all: Vec<Short> = short.chain(dots).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    }

    /// The dashed line that these dashes are, which `even` gave. None: nothing repeats there. `same`: is a stroke of the same pen? Most
    /// of them are: one that lies on an edge or on hatching looks heavier than it is.
    pub fn row(&self, mut row: &[Dash], same: &dyn Fn(&Stroke) -> bool) -> Option<Row> {
        // What goes on from an end in another pen is an edge.
        let own = |d: &Dash| same(&self.strokes[d.k]);
        while let [inner @ .., last] = row
            && !own(last)
        {
            row = inner;
        }
        while let [first, inner @ ..] = row
            && !own(first)
        {
            row = inner;
        }
        if 2 * row.iter().filter(|d| own(d)).count() <= row.len() {
            return None;
        }
        self.with_dots(row, &own_short(self.strokes, same))
    }

    /// The dashes around this one that are as long as each other, with even gaps. The first and the last one can be cut.
    pub fn even<'r>(&self, row: &'r [Dash], at: usize) -> Option<&'r [Dash]> {
        if row.len() < 2 {
            return None;
        }
        let gap = |k: usize| distance(row[k].ends[1], row[k + 1].ends[0]);
        let usual = median((0..row.len() - 1).map(gap));
        let long = median(row.iter().map(Dash::long));
        let is_whole = |k: usize| self.is_even(row[k].long(), long);
        let may_end = |k: usize| row[k].long() < long || is_whole(k);
        if !may_end(at) {
            return None;
        }
        let (mut from, mut to) = (at, at);
        // A pen was lifted only between free ends, or where a row with small gaps goes on.
        let is_gap = |k: usize| {
            let [a, b] = [&row[k], &row[k + 1]];
            let is_one = self.row_at[a.k] == self.row_at[b.k];
            is_one || (self.is_free)(a.ends) && (self.is_free)([b.ends[1], b.ends[0]])
        };
        while from > 0
            && is_gap(from - 1)
            && self.is_even(gap(from - 1), usual)
            && may_end(from - 1)
            && (from == to || is_whole(from))
        {
            from -= 1;
        }
        while to + 1 < row.len()
            && is_gap(to)
            && self.is_even(gap(to), usual)
            && may_end(to + 1)
            && (to == from || is_whole(to))
        {
            to += 1;
        }
        Some(&row[from..=to])
    }

    /// The dots in the gaps of a row, and what follows at its ends. A wide gap needs dots: without, two lines only lie in one row.
    fn with_dots(&self, row: &[Dash], own: &dyn Fn(&Short) -> bool) -> Option<Row> {
        let long = median(row.iter().map(Dash::long));
        let gaps = || row.windows(2).map(|p| [p[0].ends[1], p[1].ends[0]]);
        let usual = median(gaps().map(|[a, b]| distance(a, b)));
        let dots = gaps().map(|[a, b]| self.dots_between(a, b, long));
        let dots: Vec<Vec<Short>> = dots.collect();
        // One dot, or two as in a phantom line. More is something else, such as letters.
        let dotted = dots.iter().filter(|d| !d.is_empty()).count();
        let chain = 2 * dotted > dots.len();
        let widest = if chain { f64::MAX } else { GAP[1] * self.cap };
        if dots.iter().any(|d| d.len() > 2)
            || usual > widest
            || usual > OF_DASH[usize::from(chain)] * long
            || usual < LEAST_OF_DASH * long
        {
            return None;
        }
        let mut pieces = Vec::new();
        for (k, d) in row.iter().enumerate() {
            pieces.push(d.k);
            pieces.extend(dots.get(k).into_iter().flatten().filter_map(|d| d.2));
        }
        let first = median(dots.iter().filter_map(|d| Some(d.first()?.0)));
        let ends = [row[0].ends[0], row[row.len() - 1].ends[1]];
        let (mut beyond, mut cut) = (Vec::new(), 0);
        let last = [[row[0].ends[1], ends[0]], row[row.len() - 1].ends];
        for ([a, b], dash) in [[ends[0], ends[1]], [ends[1], ends[0]]]
            .into_iter()
            .zip(last)
        {
            let whole = distance(a, b).max(1e-9);
            let room = usual + UNEVEN[0] * self.cap + SHORT * long;
            let end = [0, 1].map(|k| a[k] + (a[k] - b[k]) / whole * room);
            for (along, p, k) in self.dots_between(a, end, long) {
                // As far from the last dash as the other dots are from theirs, or where the next dash has to begin.
                let is_dot = chain && (along - first).abs() < UNEVEN[0] * self.cap;
                let is_cut = along > usual - UNEVEN[0] * self.cap;
                if (is_dot || is_cut) && own(&(along, p, k)) && (self.is_free)(dash) {
                    cut += usize::from(is_cut);
                    beyond.push(p);
                    pieces.extend(k);
                }
            }
        }
        // Two gaps of one width are the least that repeats.
        (row.len() + cut.min(1) >= 3).then_some(Row {
            pieces,
            beyond,
            dash: if chain { "chain" } else { "dash" },
        })
    }
}
