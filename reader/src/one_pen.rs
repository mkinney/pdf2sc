//! A sheet that is drawn with one pen (#312): the lines of its sizes are as wide as its edges, and no color tells them apart. What
//! belongs to a size is found from the lines themselves (size_lines.rs), and no size is read for it; and so are the strokes of dashed
//! lines and middle lines (one_pen_rows.rs). These lines get a thinner pen here, as other sheets draw them, so that every rule about
//! widths holds.
//! Provenance: original code; plane geometry, and the usual forms of a dimension: arrow heads that are filled, open or a slash,
//! extension lines that go a little beyond the dimension line, and a leader with a shoulder.

use crate::Page;
use crate::line_colors::Told;
use crate::one_pen_heads::{Head, heads, without_corners};
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use crate::size_lines::{Is, Lines};

/// Points: two places are one.
pub(crate) const AT: f64 = 0.6;
/// The sine of the angle between two lines that run the same way.
pub(crate) const SAME_WAY: f64 = 0.06;
/// More lines of the one pen than this are no drawing of a simple part, and nobody looks through them.
const MOST: usize = 4000;
/// So many arrow heads at least: fewer can be anything.
const HEADS: usize = 2;
/// A frame has so many lines at most, each along more than half of the page.
const FRAME: usize = 8;
/// Points, an inch: the arrows of a drawing stand no farther from its edges. A frame, a title block and the sign in it can have a wider
/// pen, far from all arrows. So many pens are asked at most.
const REACH: f64 = 72.0;
const PENS: usize = 4;
/// How a thin line is to an edge (as by_color.rs).
const THIN: f64 = 0.5;
/// Two widths are one pen when they differ by no more than this share: a file rounds them, and no eye tells them apart.
const ONE_PEN: f64 = 0.03;
/// Points: on a picture a capital is 6.5 high, and a pen that draws nothing longer than this drew letters that nobody could read.
pub(crate) const LETTER: f64 = 12.0;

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

/// The lines of the widest pen, and what each is taken for.
pub(crate) struct OnePen {
    pub width: f64,
    pub lines: Lines,
    /// Their numbers on the page.
    pub which: Vec<usize>,
    pub which_arcs: Vec<usize>,
    /// The ends of edges that run on as lines of sizes, cut off from `lines` (runs_on.rs).
    pub cut: Vec<(usize, Line)>,
    /// The slashes in another pen.
    pub slashes: Vec<usize>,
}

impl Page {
    /// Is this line along more than half of the page, as those of a frame are?
    fn is_long(&self, [a, b]: &Line) -> bool {
        (a[0] - b[0]).abs() > 0.5 * self.width || (a[1] - b[1]).abs() > 0.5 * self.height
    }

    /// The widths of the whole lines, the widest first, but for a frame: a few long lines. And but for the strokes of letters on a
    /// picture.
    fn widths(&self) -> impl Iterator<Item = f64> {
        let whole = |pen: &Option<Pen>| pen.as_ref().filter(|p| p.dash == "none").map(|p| p.width);
        let mut widths: Vec<f64> = self.lines.iter().filter_map(|(_, p)| whole(p)).collect();
        widths.sort_by(f64::total_cmp);
        widths.dedup();
        widths.into_iter().rev().filter(move |width| {
            let its = self.lines.iter();
            let its = its.filter(|(_, p)| whole(p).is_some_and(|w| is_one(w, *width)));
            let its: Vec<Line> = its.map(|(line, _)| *line).collect();
            let is_letters = self.scanned && its.iter().all(|[a, b]| distance(*a, *b) < LETTER);
            !(its.len() <= FRAME && its.iter().all(|l| self.is_long(l))) && !is_letters
        })
    }

    /// The width of the edges: the widest pen near whose lines most arrow heads of the page are.
    pub(crate) fn width_of_edges(&self) -> Option<f64> {
        let lines = self.lines.iter();
        let whole = lines.filter(|(_, p)| p.as_ref().is_some_and(|p| p.dash == "none"));
        let all: Vec<Line> = whole.clone().map(|(line, _)| *line).collect();
        if all.len() > MOST || self.arcs.len() > MOST {
            return self.widths().next();
        }
        let arcs: Vec<&Arc> = self.arcs.iter().map(|(arc, _)| arc).collect();
        let heads = heads(&all, &[], &arcs, &self.fills);
        let is_at_heads = |width: &f64| {
            let its = |pen: &Pen| pen.dash == "none" && is_one(pen.width, *width);
            let lines = whole.clone().filter(|(l, _)| !self.is_long(l));
            let lines: Vec<_> = lines.filter(|(_, p)| p.as_ref().is_some_and(its)).collect();
            let rounds: Vec<_> = self.arcs.iter().filter(|(_, p)| its(p)).collect();
            let near = |h: &&Head| {
                let at_line = |(l, _): &&(Line, _)| off(h.tip, *l) < REACH;
                let at_round = |c: &Arc| distance(c.centre, h.tip) < c.radius + REACH;
                lines.iter().any(at_line) || rounds.iter().any(|(c, _)| at_round(c))
            };
            2 * heads.iter().filter(near).count() >= heads.len()
        };
        self.widths().take(PENS).find(is_at_heads)
    }

    /// Which lines of the pen of the edges belong to a size, by their form (size_lines.rs). `least`: so many arrow heads have to be
    /// there. `for_sketch`: is an edge that runs on as an extension line cut there (runs_on.rs), and are dashes in a row in doubt (in_rows.rs)? None: there is no such pen, too many lines have it, or too few heads are on the page.
    pub(crate) fn one_pen_lines(&self, least: usize, for_sketch: bool) -> Option<OnePen> {
        let width = self.width_of_edges()?;
        let whole = |pen: &Pen| pen.dash == "none";
        let its = |pen: &Pen| whole(pen) && is_one(pen.width, width);
        let pen_of = |i: usize| self.lines[i].1.as_ref();
        let (which, others): (Vec<usize>, Vec<usize>) = (0..self.lines.len())
            .filter(|i| pen_of(*i).is_some_and(whole))
            .partition(|i| pen_of(*i).is_some_and(its));
        let which_arcs: Vec<usize> = (0..self.arcs.len())
            .filter(|i| its(&self.arcs[*i].1))
            .collect();
        if which.len() > MOST || which_arcs.len() > MOST {
            return None;
        }
        let of = |which: &[usize]| {
            which
                .iter()
                .map(|i| self.lines[*i].0)
                .collect::<Vec<Line>>()
        };
        let arcs = which_arcs.iter().map(|i| self.arcs[*i].0.clone());
        let mut lines = Lines {
            all: of(&which),
            is: vec![Is::Edge; which.len()],
            rounds: arcs.collect(),
            round_is: vec![Is::Edge; which_arcs.len()],
        };
        // A slash often has a pen of its own. A leader ends with it at any round: an edge, or the middle line of a bolt circle.
        let all_arcs: Vec<&Arc> = self.arcs.iter().map(|(arc, _)| arc).collect();
        let mut heads = heads(&lines.all, &of(&others), &all_arcs, &self.fills);
        if self.scanned {
            heads = without_corners(heads, &lines.all);
        }
        if heads.len() < least {
            return None;
        }
        let mut pointed = lines.through_slashes(&heads);
        let slashed = pointed.len();
        heads.iter().for_each(|head| lines.shafts(head));
        lines.round_shafts(&heads);
        lines.between(&heads);
        // For the sketches, in_rows.rs puts dashes in doubt.
        if !for_sketch {
            lines.rows();
        }
        lines.at_texts(&self.texts);
        let cut = if for_sketch {
            lines.cut_at_corners(&heads)
        } else {
            Vec::new()
        };
        for (i, line) in lines.all.iter().enumerate() {
            let at_tip = |h: &Head| !h.slash && off(h.tip, *line) < AT;
            if lines.is[i] == Is::Edge && heads.iter().any(at_tip) {
                pointed.push(i);
            }
        }
        let of_lines = which.iter().map(|i| pen_of(*i).and_then(|p| p.color));
        let of_arcs = which_arcs.iter().map(|i| self.arcs[*i].1.color);
        let is_picture = self.scanned;
        let (sure, closed) = lines.known(if is_picture { LETTER } else { 0.0 });
        let colors = (of_lines.collect(), of_arcs.collect());
        let colors = Told::new(colors, &sure, &closed, is_picture);
        lines.loose_ends(pointed, slashed, colors.as_ref());
        if !for_sketch {
            lines.arcs_to_arrows(&heads);
        }
        if let Some(colors) = &colors {
            lines.by_color(colors);
        }
        if for_sketch {
            let dashed = self
                .lines
                .iter()
                .filter(|(_, p)| p.as_ref().is_some_and(|p| p.dash != "none"));
            lines.in_rows(&dashed.map(|(line, _)| *line).collect::<Vec<Line>>());
        }
        let slashes = heads.iter().filter_map(|h| h.tick.map(|t| others[t]));
        Some(OnePen {
            width,
            cut,
            slashes: slashes.collect(),
            lines,
            which,
            which_arcs,
        })
    }

    /// Gives the lines of the sizes a thinner pen when they are drawn with the pen of the edges, and the dashed lines too. How many
    /// lines that were: none when the sheet tells them apart by itself, or when it shows too few arrow heads to go by.
    pub fn thin_by_one_pen(&mut self) -> usize {
        let Some(pen) = self.one_pen_lines(HEADS, false) else {
            return 0;
        };
        let (width, is) = (pen.width, &pen.lines.is);
        let taken = |is: &[Is], which: &[usize]| -> Vec<usize> {
            let all = is.iter().zip(which).filter(|(is, _)| **is != Is::Edge);
            all.map(|(_, i)| *i).collect()
        };
        let mut of_sizes = taken(is, &pen.which);
        of_sizes.extend(pen.slashes);
        // Without an edge left there is nothing to tell them from.
        if of_sizes.is_empty() || is.iter().all(|is| *is != Is::Edge) {
            return 0;
        }
        let arcs = taken(&pen.lines.round_is, &pen.which_arcs);
        // What is left of the pen has one width, so that the edges are one kind of line for all who come after. A frame keeps its own.
        let (wide, high) = (self.width, self.height);
        let long =
            |[a, b]: &Line| (a[0] - b[0]).abs() > 0.5 * wide || (a[1] - b[1]).abs() > 0.5 * high;
        let lines = self.lines.iter_mut();
        let lines = lines.filter_map(|(line, pen)| pen.as_mut().filter(|_| !long(line)));
        for pen in lines.chain(self.arcs.iter_mut().map(|(_, pen)| pen)) {
            if is_one(pen.width, width) {
                let is_whole = pen.dash == "none";
                pen.width = if is_whole { width } else { THIN * width };
            }
        }
        for i in &of_sizes {
            if let Some(pen) = self.lines[*i].1.as_mut() {
                pen.width = THIN * width;
            }
        }
        for i in &arcs {
            self.arcs[*i].1.width = THIN * width;
        }
        self.one_pen = of_sizes.len() + arcs.len();
        self.one_pen
    }
}
