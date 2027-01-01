//! A sheet that is drawn with one pen (#312): the lines of its sizes are as wide as its edges, and no color tells them apart. What
//! belongs to a size is found from the lines themselves, and no size is read for it: a line that runs into the back of an arrow
//! head, a line that a head points at and that ends at nothing, as an extension line does shortly before its edge, and what hangs
//! on such a line with a loose end; and the strokes of dashed lines and middle lines (one_pen_rows.rs). An edge closes an outline,
//! so neither of its ends is loose. These lines get a thinner pen here, as other sheets draw them, so that every rule about widths
//! holds.
//! Provenance: original code; plane geometry, and the usual forms of a dimension: arrow heads that are filled, open or a slash,
//! extension lines that go a little beyond the dimension line, and a leader with a shoulder.

use crate::Page;
use crate::one_pen_heads::{Head, heads};
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use std::f64::consts::TAU;

/// Points: two places are one.
pub(crate) const AT: f64 = 0.6;
/// The sine of the angle between two lines that run the same way.
pub(crate) const SAME_WAY: f64 = 0.06;
/// More lines of the one pen than this are no drawing of a simple part, and nobody looks through them.
const MOST: usize = 4000;
/// So often a line that went can make the next one loose: a chain of lines that hang on each other is short, and a drawing is
/// hostile input.
const PASSES: usize = 32;
/// So many arrow heads at least: fewer can be anything.
const HEADS: usize = 2;
/// A frame has so many lines at most, each along more than half of the page.
const FRAME: usize = 8;
/// How a thin line is to an edge (as by_color.rs).
const THIN: f64 = 0.5;
/// Two widths are one pen when they differ by no more than this share: a file rounds them, and no eye tells them apart.
const ONE_PEN: f64 = 0.03;

pub(crate) type Line = [Point; 2];

fn is_one(width: f64, pen: f64) -> bool {
    (width - pen).abs() <= ONE_PEN * pen
}

pub(crate) fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub(crate) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(crate) fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(crate) fn way_of([a, b]: Line) -> Point {
    let long = distance(a, b).max(1e-9);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

/// How far a place is from a line between its ends.
pub(crate) fn off(p: Point, [a, b]: Line) -> f64 {
    let long = distance(a, b);
    if long < 1e-9 {
        return distance(p, a);
    }
    let along = dot(minus(p, a), way_of([a, b])).clamp(0.0, long);
    let u = way_of([a, b]);
    distance(p, [a[0] + along * u[0], a[1] + along * u[1]])
}

/// Whether a place is on an arc, or as good as at its end.
pub(crate) fn is_on(arc: &Arc, p: Point) -> bool {
    let [x, y] = minus(p, arc.centre);
    if (x.hypot(y) - arc.radius).abs() >= AT {
        return false;
    }
    let turn = (y.atan2(x) - arc.from).rem_euclid(TAU);
    let slack = AT / arc.radius.max(AT);
    turn < arc.sweep + slack || turn > TAU - slack
}

/// What the lines of the one pen are taken for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Is {
    Edge,
    /// A dimension line, an extension line, a leader or a piece of an arrow head.
    OfASize,
}

/// The lines of one pen, and what is known of each.
pub(crate) struct Lines {
    pub all: Vec<Line>,
    pub is: Vec<Is>,
    /// The rounds of the same pen: an edge can end at one.
    pub rounds: Vec<Arc>,
}

impl Lines {
    /// Whether an end of line `i` is loose: no other line that is still an edge comes to it, and no round.
    fn is_loose(&self, i: usize, end: Point) -> bool {
        // A line that is drawn twice does not hold itself.
        let same = |l: &Line| {
            let [a, b] = self.all[i];
            (distance(l[0], a) < AT && distance(l[1], b) < AT)
                || (distance(l[0], b) < AT && distance(l[1], a) < AT)
        };
        let others = (0..self.all.len()).filter(|j| *j != i && self.is[*j] == Is::Edge);
        let mut others = others.map(|j| self.all[j]).filter(|l| !same(l));
        !others.any(|l| off(end, l) < AT) && !self.is_at_round(end)
    }

    /// Only where the round is drawn: the other half of the end of a slot is none.
    pub(crate) fn is_at_round(&self, end: Point) -> bool {
        self.rounds.iter().any(|arc| is_on(arc, end))
    }

    pub(crate) fn take(&mut self, i: usize) -> bool {
        let new = self.is[i] == Is::Edge;
        self.is[i] = Is::OfASize;
        new
    }

    /// The lines that run into the back of a head or through it, and the pieces of the head itself.
    fn shafts(&mut self, head: &Head) {
        for i in 0..self.all.len() {
            let line = self.all[i];
            if head.own.contains(&i) {
                self.take(i);
                continue;
            }
            let straight = cross(way_of(line), head.way).abs() < SAME_WAY;
            let on = cross(minus(line[0], head.tip), head.way).abs() < AT
                && cross(minus(line[1], head.tip), head.way).abs() < AT;
            if !straight || !on {
                continue;
            }
            let s = line.map(|p| dot(minus(p, head.tip), head.way));
            let (from, to) = (s[0].min(s[1]), s[0].max(s[1]));
            if from < head.long + 1.0 && to > head.behind().min(1.2 * head.long) {
                self.take(i);
            }
        }
    }

    /// The line between two heads that point at each other from outside: it starts at the tip of each and runs to the other one.
    fn between(&mut self, all: &[Head]) {
        for i in 0..self.all.len() {
            let [a, b] = self.all[i];
            let ends_at = |p: Point, q: Point| {
                all.iter().any(|h| {
                    distance(h.tip, p) < AT
                        && !h.slash
                        && dot(way_of([p, q]), h.way) < -1.0 + SAME_WAY
                })
            };
            if ends_at(a, b) && ends_at(b, a) {
                self.take(i);
            }
        }
    }

    /// At a slash, the dimension line and the extension line cross, and nothing says which is which. A line through two slashes is
    /// a dimension line. The others wait for a loose end, as the lines that a head points at.
    fn through_slashes(&mut self, all: &[Head]) -> Vec<usize> {
        let mut pointed = Vec::new();
        for i in 0..self.all.len() {
            let line = self.all[i];
            let on = |h: &&Head| h.slash && !h.own.contains(&i) && off(h.tip, line) < AT;
            match all.iter().filter(on).count() {
                0 => {}
                1 => pointed.push(i),
                _ => {
                    self.take(i);
                }
            }
        }
        pointed
    }

    /// What a head points at, and what hangs on a line of a size, is of a size too when one of its ends is loose. Again and again:
    /// a line that went leaves the end of the next one loose.
    fn loose_ends(&mut self, mut pointed: Vec<usize>) {
        for _ in 0..PASSES {
            // What ends at a line of a size hangs on it: the shoulder of a leader, an extension line without a piece beyond.
            let before = pointed.len();
            for i in 0..self.all.len() {
                if self.is[i] != Is::Edge || pointed.contains(&i) {
                    continue;
                }
                let hangs = self.all[i].iter().any(|end| {
                    let mut of_sizes = (0..self.all.len()).filter(|j| self.is[*j] == Is::OfASize);
                    of_sizes.any(|j| off(*end, self.all[j]) < AT)
                });
                if hangs {
                    pointed.push(i);
                }
            }
            let mut changed = pointed.len() > before;
            for &i in &pointed {
                let line = self.all[i];
                if self.is[i] == Is::Edge && line.iter().any(|end| self.is_loose(i, *end)) {
                    changed |= self.take(i);
                }
            }
            if !changed {
                break;
            }
        }
    }
}

impl Page {
    /// The width of the widest whole lines, but for a frame: a few lines, each along more than half of the page.
    fn widest(&self) -> Option<f64> {
        let whole = |pen: &Option<Pen>| pen.as_ref().filter(|p| p.dash == "none").map(|p| p.width);
        let mut widths: Vec<f64> = self.lines.iter().filter_map(|(_, p)| whole(p)).collect();
        widths.sort_by(f64::total_cmp);
        widths.dedup();
        widths.into_iter().rev().find(|width| {
            let its = self.lines.iter();
            let its = its.filter(|(_, p)| whole(p).is_some_and(|w| is_one(w, *width)));
            let its: Vec<Line> = its.map(|(line, _)| *line).collect();
            let long = |[a, b]: &Line| {
                (a[0] - b[0]).abs() > 0.5 * self.width || (a[1] - b[1]).abs() > 0.5 * self.height
            };
            !(its.len() <= FRAME && its.iter().all(long))
        })
    }

    /// Gives the lines of the sizes a thinner pen when they are drawn with the pen of the edges, and the dashed lines too. How many
    /// lines that were: none when the sheet tells them apart by itself, or when it shows too few arrow heads to go by.
    pub fn thin_by_one_pen(&mut self) -> usize {
        let Some(width) = self.widest() else {
            return 0;
        };
        let is_its = |pen: &Option<Pen>| {
            pen.as_ref()
                .is_some_and(|p| p.dash == "none" && is_one(p.width, width))
        };
        let which: Vec<usize> = (0..self.lines.len())
            .filter(|i| is_its(&self.lines[*i].1))
            .collect();
        if which.len() > MOST {
            return 0;
        }
        let whole = |(_, pen): &&(Arc, Pen)| pen.dash == "none" && is_one(pen.width, width);
        let rounds = self.arcs.iter().filter(whole);
        let mut lines = Lines {
            all: which.iter().map(|i| self.lines[*i].0).collect(),
            is: vec![Is::Edge; which.len()],
            rounds: rounds.map(|(arc, _)| arc.clone()).collect(),
        };
        // A slash often has a pen of its own.
        let other = |(_, pen): &&(Line, Option<Pen>)| {
            pen.as_ref().is_some_and(|p| p.dash == "none") && !is_its(pen)
        };
        let ticks: Vec<usize> = (0..self.lines.len())
            .filter(|i| other(&&self.lines[*i]))
            .collect();
        let tick_lines: Vec<Line> = ticks.iter().map(|i| self.lines[*i].0).collect();
        // A leader ends with its slash at any round: an edge, or the middle line of a bolt circle.
        let rounds: Vec<(Point, f64)> = self
            .arcs
            .iter()
            .map(|(a, _)| (a.centre, a.radius))
            .collect();
        let heads = heads(&lines.all, &tick_lines, &rounds, &self.fills);
        if heads.len() < HEADS {
            return 0;
        }
        let mut pointed = lines.through_slashes(&heads);
        for head in &heads {
            lines.shafts(head);
        }
        lines.between(&heads);
        lines.rows();
        for (i, line) in lines.all.iter().enumerate() {
            let at_tip = |h: &Head| !h.slash && off(h.tip, *line) < AT;
            if lines.is[i] == Is::Edge && heads.iter().any(at_tip) {
                pointed.push(i);
            }
        }
        // The shoulder of a leader goes on from the end of its line.
        let joined = |i: &usize| {
            let meets = |j: &usize| {
                let (a, b) = (lines.all[*i], lines.all[*j]);
                a.iter().any(|p| b.iter().any(|q| distance(*p, *q) < AT))
            };
            !pointed.contains(i) && pointed.iter().any(meets)
        };
        let next: Vec<usize> = (0..lines.all.len()).filter(joined).collect();
        pointed.extend(next);
        lines.loose_ends(pointed);
        let of_pen: Vec<usize> = (0..self.arcs.len())
            .filter(|i| whole(&&self.arcs[*i]))
            .collect();
        let few = of_pen.len() <= MOST;
        let arcs_of_sizes: Vec<usize> = (0..of_pen.len())
            .filter(|_| few)
            .filter(|i| lines.leads_on(*i, &heads))
            .map(|i| of_pen[i])
            .collect();
        let of_sizes = (0..which.len()).filter(|i| lines.is[*i] == Is::OfASize);
        let slashes = heads.iter().filter_map(|h| h.tick.map(|t| ticks[t]));
        let of_sizes: Vec<usize> = of_sizes.map(|i| which[i]).chain(slashes).collect();
        // Without an edge left there is nothing to tell them from.
        if of_sizes.is_empty() || lines.is.iter().all(|is| *is == Is::OfASize) {
            return 0;
        }
        // What is left of the pen has one width, so that the edges are one kind of line for all who come after. A frame keeps its own.
        let (wide, high) = (self.width, self.height);
        let long =
            |[a, b]: &Line| (a[0] - b[0]).abs() > 0.5 * wide || (a[1] - b[1]).abs() > 0.5 * high;
        let lines = self.lines.iter_mut();
        let lines = lines.filter_map(|(line, pen)| pen.as_mut().filter(|_| !long(line)));
        for pen in lines.chain(self.arcs.iter_mut().map(|(_, pen)| pen)) {
            if is_one(pen.width, width) {
                pen.width = if pen.dash == "none" {
                    width
                } else {
                    THIN * width
                };
            }
        }
        for i in &of_sizes {
            if let Some(pen) = self.lines[*i].1.as_mut() {
                pen.width = THIN * width;
            }
        }
        for i in &arcs_of_sizes {
            self.arcs[*i].1.width = THIN * width;
        }
        self.one_pen = of_sizes.len() + arcs_of_sizes.len();
        self.one_pen
    }
}
