//! A picture of a sheet once more, with the views alone in the pen of the edges (#360). The width of a line says little on a picture: the
//! shoulder of a leader, a digit that nobody could read or an extension line can come out as wide as an edge. Then a view is wider
//! than it is and lines up with none, or letters are taken for small views. Here the closed shapes say where a view is, and a line gets
//! the pen of the sizes only when something shows that it is none of the part: it is the shoulder under a text, it is what an edge runs on
//! beyond the outline, or it is as small as a letter, stands alone and lines up with nothing. That a line closes no shape is no proof:
//! a picture has gaps in its edges. Nothing is thrown away.
//! Provenance: original code; plane geometry.

use crate::Page;
use crate::closed_views::{views_and_letters, within};
use crate::net_of_lines::{Bounds, Curve, NOTHING, Piece, net, wider};
use crate::one_pen::{cross, dot, minus, off, way_of};
use crate::pen::Pen;
use crate::scan::CAPITAL_HIGH;
use crate::shapes::{LETTER, Point, distance, line_up, sides};
use crate::sight::Text;

/// Two pens are sure to be two when one is so many times as wide as the other: that is how drawings are made. On a picture with less
/// between them the lines of one pen came out a little wider here and thinner there.
const TWO_PENS: f64 = 2.0;
/// Heights of a capital: a shoulder lies so far below its text at most, and goes so far beyond it.
const BELOW: f64 = 1.0;
const BEYOND: f64 = 2.5;
/// One pair of shapes in line can be chance, and three views are two pairs.
const PAIRS: usize = 2;
/// Fewer arrow heads can be anything.
const HEADS: usize = 2;
/// Heads of one sheet are of one size. Against the one in the middle: what is smaller or longer is a dark corner between two edges.
const ALIKE: [f64; 2] = [0.8, 1.7];
/// Points, and the sine of an angle: so exactly the line behind a head lies along it on a picture.
const ALONG: f64 = 1.2;
const AS_WAY: f64 = 0.1;
/// Heights of a capital: an extension line ends so near behind the arrow that meets it, and what an edge runs on by without an arrow is
/// not longer than the second one.
const BEHIND: f64 = 1.2;
const STUB: f64 = 3.0;
/// The cosine of the angle between an extension line and the arrow that meets it.
const SQUARE: f64 = 0.1;
/// More lines of the edges than this are no drawing of a simple part, and nobody looks through them.
const MOST: usize = 1200;

fn is_whole(pen: &Pen, width: f64) -> bool {
    pen.dash == "none" && pen.width == width
}

/// The line under a text, or a piece of it.
fn is_shoulder(text: &Text, a: Point, b: Point) -> bool {
    let [u, v] = text.along;
    let at = |p: Point| {
        let d = [p[0] - text.at[0], p[1] - text.at[1]];
        [d[0] * u + d[1] * v, d[1] * u - d[0] * v]
    };
    let (a, b) = (at(a), at(b));
    let is_below = |p: Point| (-0.2..BELOW).contains(&(p[1] / CAPITAL_HIGH));
    let (from, to) = (a[0].min(b[0]), a[0].max(b[0]));
    let beyond = BEYOND * CAPITAL_HIGH;
    let both = to.min(text.width) - from.max(0.0);
    (a[1] - b[1]).abs() < 0.1 * CAPITAL_HIGH
        && is_below(a)
        && is_below(b)
        && from > -beyond
        && to < text.width + beyond
        && both > 0.5 * (to - from).min(text.width)
}

/// Whether a line runs along a head and on behind it.
fn is_shaft([tip, base]: &[Point; 2], line: [Point; 2]) -> bool {
    let long = distance(*tip, *base).max(1e-9);
    let way = way_of([*tip, *base]);
    let [a, b] = line.map(|p| minus(p, *tip));
    let beside = |p: Point| cross(p, way).abs() < ALONG;
    let (from, to) = (dot(a, way).min(dot(b, way)), dot(a, way).max(dot(b, way)));
    cross(way_of(line), way).abs() < AS_WAY
        && beside(a)
        && beside(b)
        && from > -ALONG
        && from < long + ALONG
        && to > 1.3 * long
}

/// Which lines and arcs of a page may be edges, and as curves: first the lines. `shafts`: the lines behind an arrow head.
struct Edges {
    shafts: Vec<usize>,
    lines: Vec<usize>,
    arcs: Vec<usize>,
    curves: Vec<Curve>,
}

impl Page {
    /// The same page once more, for a second way through it. None when it is a page of a PDF, which can be read again.
    pub fn copy_of_picture(&self) -> Option<Page> {
        self.scanned.then(|| self.clone())
    }

    /// Gives all but the views the pen of the sizes, on a page that was a picture. How many lines and arcs that were: none when the
    /// picture shows nothing of that kind.
    pub fn views_alone(&mut self) -> usize {
        if !self.scanned || self.lines.len() + self.arcs.len() > 4 * MOST {
            return 0;
        }
        let whole = |p: &&Pen| p.dash == "none";
        let pens = self.lines.iter().filter_map(|(_, p)| p.as_ref());
        let widths = pens.chain(self.arcs.iter().map(|(_, p)| p)).filter(whole);
        let (low, high) = widths.fold((f64::MAX, 0.0_f64), |(l, h), p| {
            (l.min(p.width), h.max(p.width))
        });
        if high <= 0.0 {
            return 0;
        }
        let heads = self.heads();
        if low < high && high < TWO_PENS * low && heads.len() >= HEADS {
            // The pens are two after all when the wide one alone draws three views in line, and both draw no more.
            let before = self.lines_up(&heads, high);
            let pens = (self.lines.clone(), self.arcs.clone());
            self.as_one_pen(low, high);
            if before >= PAIRS && self.lines_up(&heads, high) <= before {
                (self.lines, self.arcs) = pens;
            }
        }
        let thin = if low < high { low } else { high / TWO_PENS };
        let taken = self.outside_of_views(&heads, high, thin);
        let mut pens = self.lines.iter().filter_map(|(_, p)| p.as_ref());
        let has = |p: &Pen| p.color.is_some();
        self.alone_in_color = taken > 0 && (pens.any(has) || self.arcs.iter().any(|(_, p)| has(p)));
        taken
    }

    /// Takes two pens for one: then the arrows and the outlines say what is of a size.
    fn as_one_pen(&mut self, low: f64, high: f64) {
        let pens = self.lines.iter_mut().filter_map(|(_, p)| p.as_mut());
        for pen in pens.chain(self.arcs.iter_mut().map(|(_, p)| p)) {
            if is_whole(pen, low) {
                pen.width = high;
            }
        }
    }

    /// The tip of each arrow head, and the middle of its base.
    fn heads(&self) -> Vec<[Point; 2]> {
        let head = |f: &Vec<Point>| match f.as_slice() {
            // The reader of pictures begins with the tip (scan/arrows.rs).
            &[tip, p, q] => Some([tip, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]]),
            _ => None,
        };
        let mut all: Vec<[Point; 2]> = self.fills.iter().filter_map(head).collect();
        let mut long: Vec<f64> = all.iter().map(|[a, b]| distance(*a, *b)).collect();
        long.sort_by(f64::total_cmp);
        if let Some(usual) = long.get(long.len() / 2) {
            all.retain(|[a, b]| (ALIKE[0]..ALIKE[1]).contains(&(distance(*a, *b) / usual)));
        }
        all
    }

    /// Two lines that meet at a small angle fill the corner between them with ink, and that looks like a head. Then a second one runs
    /// along it from its tip to its base, or an edge goes through its base.
    fn is_corner(&self, [tip, base]: &[Point; 2], shaft: usize, width: f64) -> bool {
        let long = distance(*tip, *base);
        let way = way_of([*tip, *base]);
        let near = |c: &Curve, pen: &Pen| {
            let [tip, base] = [*tip, *base].map(|p| c.nearest(p).1 / long);
            tip < 0.4 && base < 0.4 || is_whole(pen, width) && base < 0.3
        };
        let mut lines = self.lines.iter().enumerate().filter(|(i, _)| *i != shaft);
        lines.any(|(_, (l, pen))| {
            let is_slanted = cross(way_of(*l), way).abs() > AS_WAY;
            is_slanted && pen.as_ref().is_some_and(|p| near(&Curve::Line(*l), p))
        }) || self
            .arcs
            .iter()
            .any(|(c, pen)| near(&Curve::Arc(c.clone()), pen))
    }

    /// How many pairs of views stand in line when this pen draws the edges.
    fn lines_up(&self, heads: &[[Point; 2]], width: f64) -> usize {
        let Edges { curves, .. } = self.maybe_edges(heads, width);
        if curves.len() > MOST {
            return 0;
        }
        let pieces = net(&curves, 0.6 + 0.5 * width);
        let (views, _) = views_and_letters(&pieces, &curves);
        let large = |b: &&Bounds| sides(b)[0] > LETTER * CAPITAL_HIGH;
        let views: Vec<&Bounds> = views.iter().filter(large).collect();
        let after = |(i, a): (usize, &&Bounds)| {
            let rest = views[i + 1..].iter();
            rest.filter(|b| line_up(a, b)).count()
        };
        views.iter().enumerate().map(after).sum()
    }

    /// The lines and arcs of this pen, without the lines behind an arrow head.
    fn maybe_edges(&self, heads: &[[Point; 2]], width: f64) -> Edges {
        let lines = (0..self.lines.len()).filter(|i| {
            let pen = self.lines[*i].1.as_ref();
            pen.is_some_and(|p| is_whole(p, width))
        });
        // The line behind a head is of a size, wherever it is, and with two extension lines it would close a shape.
        let is_of_size = |i: &usize| {
            let is_behind = |h: &&[Point; 2]| is_shaft(h, self.lines[*i].0);
            heads
                .iter()
                .filter(is_behind)
                .any(|h| !self.is_corner(h, *i, width))
        };
        let (shafts, lines): (Vec<usize>, Vec<usize>) = lines.partition(is_of_size);
        let arcs = (0..self.arcs.len()).filter(|i| is_whole(&self.arcs[*i].1, width));
        let arcs: Vec<usize> = arcs.collect();
        let straight = lines.iter().map(|i| Curve::Line(self.lines[*i].0));
        let round = arcs.iter().map(|i| Curve::Arc(self.arcs[*i].0.clone()));
        let curves = straight.chain(round).collect();
        Edges {
            shafts,
            lines,
            arcs,
            curves,
        }
    }

    fn outside_of_views(&mut self, heads: &[[Point; 2]], width: f64, thin: f64) -> usize {
        let Edges {
            shafts,
            lines,
            arcs,
            curves,
        } = self.maybe_edges(heads, width);
        if curves.len() > MOST {
            return 0;
        }
        let join = 0.6 + 0.5 * width;
        let pieces = net(&curves, join);
        let (views, letters) = views_and_letters(&pieces, &curves);
        if views.is_empty() {
            return 0;
        }
        for i in &shafts {
            if let Some(pen) = self.lines[*i].1.as_mut() {
                pen.width = thin;
            }
        }
        let alone = |n: usize| !pieces.iter().any(|p| p.heap == n && p.closes);
        let boxed = |n: usize| {
            let its = pieces.iter().filter(|p| p.heap == n);
            its.map(|p| p.bounds).fold(NOTHING, wider)
        };
        let is_outside = |b: &Bounds| !views.iter().any(|v| within(b, v, join));
        // A stroke of a letter that stands alone, or a row of them.
        let is_stroke = |p: &Piece| {
            let b = boxed(p.heap);
            let [short, long] = sides(&b);
            let small = short <= LETTER * CAPITAL_HIGH && long <= LETTER * CAPITAL_HIGH;
            small && alone(p.heap) && is_outside(&b)
        };
        let is_under = |p: &Piece| {
            let Curve::Line(_) = &curves[p.of] else {
                return false;
            };
            let ends = [curves[p.of].at(p.from), curves[p.of].at(p.to)];
            self.texts.iter().any(|t| is_shoulder(t, ends[0], ends[1]))
        };
        // What lies between one end of a line and the first place where something meets it, when it closes nothing and stands
        // outside: from there to that end.
        let loose_end = |p: &Piece, last: bool| {
            let is_line = matches!(curves[p.of], Curve::Line(_));
            let is_end = if last { p.to == 1.0 } else { p.from == 0.0 };
            let is_loose = is_line && is_end && !p.closes && is_outside(&p.bounds);
            is_loose.then_some(if last { [p.from, 1.0] } else { [p.to, 0.0] })
        };
        let runs_on = |p: &Piece| {
            let mut others = pieces.iter().filter(|o| o.of == p.of);
            let is_short =
                |[a, b]: [f64; 2]| (b - a).abs() * curves[p.of].long() < STUB * CAPITAL_HIGH;
            let ends = [false, true].map(|last| loose_end(p, last).is_some_and(is_short));
            ends.contains(&true) && others.any(|o| o.closes)
        };
        // An extension line: a head meets it squarely, and it ends shortly behind that.
        let is_pointed_at = |p: &Piece| {
            [false, true].iter().any(|last| {
                loose_end(p, *last).is_some_and(|run| {
                    let run = run.map(|t| curves[p.of].at(t));
                    heads.iter().any(|[tip, base]| {
                        dot(way_of(run), way_of([*tip, *base])).abs() < SQUARE
                            && off(*tip, run) < join
                            && distance(*tip, run[1]) < BEHIND * CAPITAL_HIGH
                    })
                })
            })
        };
        let goes = |p: &Piece| {
            letters.contains(&p.heap)
                || !p.closes && (is_under(p) || runs_on(p) || is_pointed_at(p) || is_stroke(p))
        };
        let mut taken = shafts.len();
        for (n, i) in lines.iter().enumerate() {
            let its: Vec<(&Piece, bool)> = pieces
                .iter()
                .filter(|p| p.of == n)
                .map(|p| (p, goes(p)))
                .collect();
            if !its.iter().any(|(_, goes)| *goes) {
                continue;
            }
            taken += 1;
            // The pieces of one line that stay are one line again.
            let mut runs: Vec<(f64, f64, bool)> = Vec::new();
            for (p, goes) in its {
                match runs.last_mut() {
                    Some(run) if run.2 == goes => run.1 = p.to,
                    _ => runs.push((p.from, p.to, goes)),
                }
            }
            let pen = self.lines[*i].1.clone();
            let mut new = runs.into_iter().map(|(from, to, goes)| {
                let mut pen = pen.clone();
                if let Some(pen) = pen.as_mut().filter(|_| goes) {
                    pen.width = thin;
                }
                ([curves[n].at(from), curves[n].at(to)], pen)
            });
            if let Some(first) = new.next() {
                let rest: Vec<_> = new.collect();
                self.lines[*i] = first;
                self.lines.extend(rest);
            }
        }
        for (n, i) in arcs.iter().enumerate() {
            let mut its = pieces.iter().filter(|p| p.of == lines.len() + n);
            if its.all(goes) {
                self.arcs[*i].1.width = thin;
                taken += 1;
            }
        }
        taken
    }
}
