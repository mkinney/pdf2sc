//! A sheet that draws all of its lines in one width, and tells them apart by color (#188): the lines of its sizes have one that
//! the edges do not have. They get a thinner pen here, as other sheets draw them, so that every rule about widths holds.
//! Provenance: original code.

use crate::Page;
use crate::one_pen::LETTER;
use crate::pen::{Color, Pen};
use crate::shapes::{Arc, Point, distance};
use crate::sizes::{Kind, Sizes};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// So many sizes say which color their lines have, and at most a quarter as many another one.
const ENOUGH: usize = 3;
const OTHERS: usize = 4;
/// The edges have another color: so many marks of the sizes are in line with edges in it, and at most a quarter as many with
/// edges in the color of the sizes.
const EDGES: usize = 3;
/// Points: how far a mark is from the line that it stands at, and how far an extension line goes on behind it.
const AT: f64 = 0.3;
const GOES_ON: f64 = 10.0;
/// More lines at the marks than this are no drawing of a simple part, and nobody looks through them.
const MOST: usize = 2000;
/// Points: how far a dimension line lies beside the marks of its size, and how far it goes on behind them.
const BESIDE: f64 = 0.6;
const BEHIND: f64 = 30.0;
/// Shorter ones are pieces of arrows and signs.
const SHORT: f64 = 3.0;

/// Of 255, in red, green and blue: a line as pale as this is one to write on, or a grid.
const PALE: u8 = 200;

/// How a thin line is to an edge.
const THIN: f64 = 0.5;

fn lies_on([p, q]: [Point; 2], a: Point, b: Point) -> bool {
    let long = distance(a, b);
    if long < SHORT || distance(p, q) < SHORT {
        return false;
    }
    let u = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    [p, q].iter().all(|c| {
        let d = [c[0] - a[0], c[1] - a[1]];
        let (along, beside) = (d[0] * u[0] + d[1] * u[1], d[0] * u[1] - d[1] * u[0]);
        beside.abs() < BESIDE && (-BEHIND..=long + BEHIND).contains(&along)
    })
}

fn is_pale(color: Color) -> bool {
    color.iter().all(|n| *n >= PALE)
}

/// One end of a length, and the direction in which the length goes.
struct Mark {
    at: Point,
    way: Point,
}

fn marks(sizes: &Sizes) -> Vec<Mark> {
    let lengths = sizes.sizes.iter().filter(|s| s.kind == Kind::Length);
    let both = lengths.filter_map(|s| {
        let &[a, b] = s.points.as_slice() else {
            return None;
        };
        let long = distance(a, b);
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        (long >= SHORT).then(|| [a, b].map(|at| Mark { at, way }))
    });
    both.flatten().collect()
}

impl Mark {
    /// Is it in line with this line, across its length? So are the edge that it is for and its extension line.
    fn is_in_line(&self, [p, q]: [Point; 2]) -> bool {
        let along =
            |e: Point| (e[0] - self.at[0]) * self.way[0] + (e[1] - self.at[1]) * self.way[1];
        distance(p, q) >= SHORT && along(p).abs() < AT && along(q).abs() < AT
    }

    /// Does this line lead to it, and end there or a little behind it?
    fn is_led_to(&self, line: [Point; 2]) -> bool {
        let [p, q] = line.map(|e| distance(e, self.at));
        self.is_in_line(line) && p.min(q) < GOES_ON && p + q < distance(line[0], line[1]) + 2.0
    }
}

impl Page {
    /// The width of all whole lines, when they have one. On a picture the strokes of letters that nobody could read are not asked. A
    /// small whole round is: it can be a hole.
    fn one_width(&self) -> Option<f64> {
        let asked = |long: f64| !self.scanned || long >= LETTER;
        let lines = self.lines.iter();
        let lines = lines.filter(|([a, b], _)| asked(distance(*a, *b)));
        let arcs = self.arcs.iter();
        let is_whole = |arc: &Arc| arc.sweep > TAU - 0.02;
        let arcs = arcs.filter(|(arc, _)| is_whole(arc) || asked(arc.sweep * arc.radius));
        let pens = lines.filter_map(|(_, pen)| pen.as_ref());
        let pens = pens.chain(arcs.map(|(_, pen)| pen));
        let mut whole = pens.filter(|p| p.dash == "none");
        let first = whole.next().map(|p| p.width)?;
        whole.all(|p| p.width == first).then_some(first)
    }

    /// The color of the lines at which the sizes stand, when nearly all of them have the same one.
    fn color_of_sizes(&self, sizes: &Sizes) -> Option<Color> {
        let mut votes: BTreeMap<Color, usize> = BTreeMap::new();
        for size in sizes.sizes.iter().filter(|s| s.kind == Kind::Length) {
            let [a, b] = size.points[..] else { continue };
            let its = self.lines.iter().filter_map(|(line, pen)| {
                let pen = pen.as_ref().filter(|p| p.dash == "none")?;
                lies_on(*line, a, b).then_some(pen.color?)
            });
            for color in its.collect::<BTreeSet<Color>>() {
                *votes.entry(color).or_default() += 1;
            }
        }
        let (color, most) = votes.iter().max_by_key(|v| v.1)?;
        let others: usize = votes.iter().filter(|v| v.0 != color).map(|v| v.1).sum();
        (*most >= ENOUGH && others * OTHERS <= *most).then_some(*color)
    }

    /// Does each end of this line meet another one of its color that goes elsewhere? So do edges. The end of a middle line, or of an
    /// extension line at the view, meets none.
    fn is_joined(&self, line: [Point; 2], color: Color) -> bool {
        let [a, b] = line;
        let long = distance(a, b);
        let off =
            |e: Point| ((b[0] - a[0]) * (e[1] - a[1]) - (b[1] - a[1]) * (e[0] - a[0])).abs() / long;
        let is_its = |pen: &Pen| pen.dash == "none" && pen.color == Some(color);
        line.iter().all(|end| {
            let mut lines = self.lines.iter();
            let mut arcs = self.arcs.iter();
            lines.any(|([p, q], pen)| {
                let on = distance(*p, *end) + distance(*q, *end) < distance(*p, *q) + AT;
                on && pen.as_ref().is_some_and(is_its) && off(*p).max(off(*q)) > BESIDE
            }) || arcs.any(|(arc, pen)| {
                (distance(arc.centre, *end) - arc.radius).abs() < BESIDE && is_its(pen)
            })
        })
    }

    /// Do the sizes lead to edges in other colors, and hardly ever to one in this color? A frame, a logo or the middle lines can
    /// have a color of their own on a sheet that draws the part and its sizes in one.
    fn has_edges_beside(&self, color: Color, sizes: &Sizes) -> bool {
        let marks = marks(sizes);
        let at_marks = self.lines.iter().filter_map(|(line, pen)| {
            let pen = pen.as_ref().filter(|p| p.dash == "none")?;
            let its = pen.color.filter(|c| !is_pale(*c))?;
            let is_there = marks.iter().any(|m| m.is_in_line(*line));
            is_there.then_some((*line, its))
        });
        let mut edges: Vec<([Point; 2], Color)> = at_marks.take(MOST + 1).collect();
        if edges.len() > MOST {
            return false;
        }
        edges.retain(|(line, its)| {
            !marks.iter().any(|m| m.is_led_to(*line)) && self.is_joined(*line, *its)
        });
        let many = |own: bool| {
            let is_at = |m: &&Mark| {
                let mut edges = edges.iter().filter(|e| (e.1 == color) == own);
                edges.any(|e| m.is_in_line(e.0))
            };
            marks.iter().filter(is_at).count()
        };
        let others = many(false);
        others >= EDGES && many(true) * OTHERS <= others
    }

    /// For the second look at a picture whose colors gave no part: a hue that was seen wrong can take a whole edge away. None: there are
    /// no colors. Reading it once more would take as long again.
    pub fn colorless(&self) -> Option<Self> {
        let has = |pen: &Pen| pen.color.is_some();
        let mut lines = self.lines.iter().filter_map(|(_, pen)| pen.as_ref());
        if !self.scanned || !lines.any(has) && !self.arcs.iter().any(|(_, pen)| has(pen)) {
            return None;
        }
        let mut page = self.clone();
        let lines = page.lines.iter_mut().filter_map(|(_, pen)| pen.as_mut());
        let pens = lines.chain(page.arcs.iter_mut().map(|(_, pen)| pen));
        pens.for_each(|pen| pen.color = None);
        page.without_colors = true;
        Some(page)
    }

    /// Makes the lines of the sizes thinner than the edges when only the color tells them apart, and the dashed lines too. A stroke that
    /// was not asked for its width gets the thin pen as well: the edges are the widest whole lines for all who come after.
    pub fn thin_by_color(&mut self, sizes: &Sizes) {
        let Some(width) = self.one_width() else {
            return;
        };
        let Some(color) = self.color_of_sizes(sizes) else {
            return;
        };
        if !self.has_edges_beside(color, sizes) {
            return;
        }
        self.by_color = true;
        let lines = self.lines.iter_mut().filter_map(|(_, pen)| pen.as_mut());
        for pen in lines.chain(self.arcs.iter_mut().map(|(_, pen)| pen)) {
            if pen.dash == "none" && pen.width != width {
                pen.width = THIN * width;
            } else if pen.dash != "none"
                || pen.color == Some(color)
                || pen.color.is_some_and(is_pale)
            {
                pen.width *= THIN;
            }
        }
    }
}
