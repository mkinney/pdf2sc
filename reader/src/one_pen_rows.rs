//! Dashed lines and middle lines of a sheet with one pen, whose file holds each dash as a line of its own (#582): a row of strokes
//! on one straight line, with a gap between each two, where nothing else is drawn. Each edge of a part ends at another edge, as the
//! teeth of a comb do, so an edge is no such stroke.
//! And the arc that goes on from a round corner to the arrow of its radius: it ends at nothing there.
//! Provenance: original code; plane geometry, and the usual forms of hidden lines and middle lines.

use crate::one_pen::{AT, Line, SAME_WAY, cross, dot, minus, off, way_of};
use crate::one_pen_heads::Head;
use crate::shapes::{Arc, Point, distance};
use crate::size_lines::{Is, Lines, is_on};
use std::f64::consts::TAU;

/// So many strokes at least: two pieces can be an edge with something in front of it.
const STROKES: usize = 3;
/// More lines than this on one straight line are no dashes of a simple part, and nobody looks through them: a drawing is hostile input.
const MOST: usize = 300;

/// A line on a straight line with others: from where to where it goes, its number, and whether nothing comes to its ends.
#[derive(Clone, Copy)]
struct Stroke {
    from: f64,
    to: f64,
    line: usize,
    free: [bool; 2],
}

impl Stroke {
    fn long(&self) -> f64 {
        self.to - self.from
    }

    /// What lies over a shorter line is no stroke of its row.
    fn is_over(&self, other: &Stroke) -> bool {
        let shared = self.to.min(other.to) - self.from.max(other.from);
        other.line != self.line && other.long() < self.long() - AT && shared > AT
    }

    /// Whether `next` follows after a gap, as in a dashed line.
    fn goes_on(&self, next: &Stroke) -> bool {
        let gap = next.from - self.to;
        gap > AT && gap < self.long().max(next.long()) && self.free[1] && next.free[0]
    }
}

/// Whether a line runs along the endless line through another one.
fn is_along(line: Line, other: Line) -> bool {
    let way = way_of(other);
    cross(way_of(line), way).abs() < SAME_WAY
        && line
            .iter()
            .all(|p| cross(minus(*p, other[0]), way).abs() < AT)
}

impl Lines {
    /// Whether no line comes to an end of a stroke, but for those that run along it: an extension line can lie on a middle line.
    fn is_free(&self, stroke: Line, end: Point) -> bool {
        let comes = |i: usize| {
            let line = self.all[i];
            self.is[i] == Is::Edge && off(end, line) < AT && !is_along(line, stroke)
        };
        !(0..self.all.len()).any(comes) && !self.is_at_round(end)
    }

    /// Takes the strokes of each row. They are of no size, so their color says nothing about that of the sizes (line_colors.rs).
    pub(crate) fn rows(&mut self) {
        let long = |line: Line| distance(line[0], line[1]);
        let mut left: Vec<usize> = (0..self.all.len())
            .filter(|i| long(self.all[*i]) > AT)
            .collect();
        // The longest first: it says best which way the line runs.
        left.sort_by(|a, b| long(self.all[*b]).total_cmp(&long(self.all[*a])));
        let free = |line: &Line| line.map(|end| self.is_free(*line, end));
        let free: Vec<[bool; 2]> = self.all.iter().map(free).collect();
        // A stroke that an arrow has taken, where the line of a radius lies on a middle line, is still one of its row. And a short
        // one can lie on more than one line, as where the line of a diameter crosses the middle of its hole: only what is found in a
        // row is done with.
        let mut found = vec![false; self.all.len()];
        for i in &left {
            if found[*i] {
                continue;
            }
            let first = self.all[*i];
            let mine = left.iter().copied();
            let mine = mine.filter(|j| !found[*j] && is_along(self.all[*j], first));
            for j in self.rows_on(mine.collect(), first, &free) {
                found[j] = true;
            }
        }
        for i in (0..found.len()).filter(|i| found[*i]) {
            self.take(i, Is::Doubtful);
        }
    }

    /// The strokes of the rows among lines that all run along `first`. `free`: of each line, whether nothing comes to its ends.
    fn rows_on(&self, mine: Vec<usize>, first: Line, free: &[[bool; 2]]) -> Vec<usize> {
        if mine.len() < STROKES || mine.len() > MOST {
            return Vec::new();
        }
        let way = way_of(first);
        let stroke = |line: usize| {
            let [a, b] = self.all[line].map(|p| dot(minus(p, first[0]), way));
            let [x, y] = free[line];
            Stroke {
                from: a.min(b),
                to: a.max(b),
                line,
                free: if a < b { [x, y] } else { [y, x] },
            }
        };
        let all: Vec<Stroke> = mine.into_iter().map(stroke).collect();
        let is_one = |a: &&Stroke| !all.iter().any(|b| a.is_over(b));
        let mut strokes: Vec<Stroke> = all.iter().filter(is_one).copied().collect();
        strokes.sort_by(|a, b| a.from.total_cmp(&b.from));
        let rows = strokes.chunk_by(Stroke::goes_on);
        let rows = rows.filter(|row| row.len() >= STROKES);
        rows.flatten().map(|stroke| stroke.line).collect()
    }

    /// Takes the arcs that go on from a round corner to the arrow of its radius.
    pub(crate) fn arcs_to_arrows(&mut self, heads: &[Head]) {
        let all = 0..self.rounds.len();
        let found: Vec<usize> = all.filter(|i| self.leads_on(*i, heads)).collect();
        for i in found {
            self.round_is[i] = Is::OfASize;
        }
    }

    /// Whether round `i` goes on from another arc of the same round to the tip of an arrow, and ends at nothing behind it.
    fn leads_on(&self, i: usize, heads: &[Head]) -> bool {
        let arcs = &self.rounds;
        let arc = &arcs[i];
        let ends = |a: &Arc| [a.from, a.from + a.sweep].map(|turn| on_round(a, turn));
        let meets = |a: &Arc, end: Point| ends(a).iter().any(|p| distance(*p, end) < AT);
        let others = || (0..arcs.len()).filter(|j| *j != i).map(|j| &arcs[j]);
        let is_same =
            |a: &&Arc| distance(a.centre, arc.centre) < AT && (a.radius - arc.radius).abs() < AT;
        let goes_on = |end: Point| others().filter(is_same).any(|a| meets(a, end));
        let is_loose = |end: Point| {
            let line = |k: usize| self.is[k] == Is::Edge && off(end, self.all[k]) < AT;
            !others().any(|a| meets(a, end)) && !(0..self.all.len()).any(line)
        };
        let [a, b] = ends(arc);
        arc.sweep < TAU - AT
            && ((goes_on(a) && is_loose(b)) || (goes_on(b) && is_loose(a)))
            && heads.iter().any(|h| is_on(arc, h.tip))
    }
}

fn on_round(arc: &Arc, turn: f64) -> Point {
    let (sin, cos) = turn.sin_cos();
    [
        arc.centre[0] + arc.radius * cos,
        arc.centre[1] + arc.radius * sin,
    ]
}
