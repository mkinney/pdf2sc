//! The small filled shapes of a page, each with all its outlines, and what each of them left on the page: a letter that is drawn is one
//! (#492), and a path that is a whole word has several (shape_parts.rs). Lines and arrow heads are small filled paths too, and who reads the letters tells them apart.
//! Provenance: original code.

use crate::Page;
use crate::clip;
use crate::pen::Pen;
use crate::shape_parts::parts;
use crate::shapes::{Point, Run};
use crate::sight::Sight;
use hayro_interpret::{DrawMode, DrawProps, FillRule};
use std::collections::HashSet;
use std::ops::Range;

/// Points: no letter of a size is larger, as in shapes.rs.
pub(crate) const LARGEST: f64 = 30.0;
/// What is smaller is no ink.
const DUST: f64 = 0.05;
/// With more paths that have them, or with more corners in all, the page is a picture that is made of shapes, and none is kept.
const MOST: usize = 8000;
const MOST_POINTS: usize = 500_000;

/// One of them.
#[derive(Clone)]
pub(crate) struct Shape {
    pub rings: Vec<Vec<Point>>,
    /// The rule that says what is inside of its outlines.
    pub is_even_odd: bool,
    /// Radians: how the units that it was drawn in are turned on the page. A program that puts each letter by a matrix turns them so.
    pub turned: f64,
    /// The number of its path among those of the page that have shapes.
    pub path: usize,
    /// The numbers of its outlines in the path.
    runs: Vec<usize>,
    /// What each of them left on the page: lines, fills, blots and arcs.
    left: Vec<[Range<usize>; 4]>,
    /// It is a sign of single strokes, and its outlines are those of a pen (thin_letters.rs).
    pub is_thin: bool,
    /// Its strokes meet in a point at its foot.
    pub is_pointed: bool,
    /// It can only be a point.
    pub is_point: bool,
    /// Its strokes leave no end open, as the edges of a window do, or it is a dash or a centre mark (thin_windows.rs).
    pub is_window: bool,
}

/// So many lines, fills, blots and arcs were on the page.
pub(crate) type Mark = [usize; 4];

impl Shape {
    /// Left, top, right, bottom.
    pub fn area(&self) -> [f64; 4] {
        area_of(self.rings.iter().flatten())
    }

    #[cfg(test)]
    pub fn new(path: usize, rings: Vec<Vec<Point>>) -> Self {
        Self {
            rings,
            is_even_odd: false,
            turned: 0.0,
            path,
            runs: Vec::new(),
            left: Vec::new(),
            is_thin: false,
            is_pointed: false,
            is_point: false,
            is_window: false,
        }
    }

    /// A sign of single strokes, with the lines and the arcs that they left on the page.
    pub fn of_strokes(
        rings: Vec<Vec<Point>>,
        turned: f64,
        lines: Vec<Range<usize>>,
        arcs: Vec<usize>,
    ) -> Self {
        let lines = lines.into_iter().map(|l| [l, 0..0, 0..0, 0..0]);
        let arcs = arcs.into_iter().map(|a| [0..0, 0..0, 0..0, a..a + 1]);
        Self {
            rings,
            is_even_odd: false,
            turned,
            path: 0,
            runs: Vec::new(),
            left: lines.chain(arcs).collect(),
            is_thin: true,
            is_pointed: false,
            is_point: false,
            is_window: false,
        }
    }

    /// Which outlines of which path it is.
    pub fn outlines(&self) -> impl Iterator<Item = (usize, usize)> {
        self.runs.iter().map(|run| (self.path, *run))
    }

    /// What this shape left on the page goes with that sign: it is the same one, or is read as its point.
    pub fn take(&mut self, other: &Self) {
        self.left.extend(other.left.iter().cloned());
    }

    /// These parts of one path as one shape. None: it is too large for a letter.
    pub fn joined(parts: Vec<Self>) -> Option<Self> {
        let all = parts.into_iter().reduce(|mut one, other| {
            one.rings.extend(other.rings);
            one.runs.extend(other.runs);
            one.left.extend(other.left);
            one
        })?;
        let [x0, y0, x1, y1] = all.area();
        ((x1 - x0).max(y1 - y0) <= LARGEST).then_some(all)
    }
}

pub(crate) fn area_of<'a>(points: impl Iterator<Item = &'a Point>) -> [f64; 4] {
    let none = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    points.fold(none, |a, p| {
        [
            a[0].min(p[0]),
            a[1].min(p[1]),
            a[2].max(p[0]),
            a[3].max(p[1]),
        ]
    })
}

#[derive(Clone, Default)]
pub(crate) struct Shapes {
    pub all: Vec<Shape>,
    points: usize,
    paths: usize,
    /// There were too many.
    pub full: bool,
}

impl Page {
    /// Small filled ink that is none of these shapes of its path: it is cut at an edge, or not seen for sure.
    pub(crate) fn loosen(&mut self, runs: &[Run], kept: &[Shape], sight: Sight) {
        let clip = self.clip();
        if sight == Sight::Hidden || clip.is_zero_area() {
            return;
        }
        let kept: HashSet<usize> = kept.iter().flat_map(|s| s.runs.iter().copied()).collect();
        for (n, run) in runs.iter().enumerate() {
            let [x0, y0, x1, y1] = area_of(run.points.iter());
            let is_ink = (x1 - x0).max(y1 - y0) >= DUST;
            if is_ink && !kept.contains(&n) && clip::touches(run, clip) {
                self.thin.loosen(&run.points);
            }
        }
    }

    /// Dots that a pen leaves where it does not move, each with whether the path draws there for sure. Of a square
    /// end nobody knows here whether a person sees it: that gives a doubt only.
    pub(crate) fn dots(&mut self, all: &[(Point, bool)], pen: &Pen, is_round: bool, sight: Sight) {
        let clip = self.clip();
        for (at, is_drawn) in all.iter().filter(|(p, _)| clip.contains((p[0], p[1]))) {
            match sight {
                Sight::Seen if *is_drawn && is_round => self.thin.dot(*at, pen),
                Sight::Seen | Sight::Unsure => self.thin.loosen(&[*at, *at]),
                Sight::Hidden => {}
            }
        }
    }

    /// The shapes of a path, before it is drawn: without those that are too large for a letter, cover nothing, or are not seen for sure.
    pub(crate) fn shapes_of(
        &self,
        runs: &[Run],
        props: &DrawProps<'_>,
        mode: &DrawMode,
    ) -> Vec<Shape> {
        let (DrawMode::Fill(rule) | DrawMode::FillAndStroke(rule, _)) = mode else {
            return Vec::new();
        };
        if self.shapes.full || runs.is_empty() || self.sight(props) != Sight::Seen {
            return Vec::new();
        }
        let clip = self.clip();
        let [a, b, ..] = props.transform.as_coeffs();
        let shape = |numbers: Vec<usize>| {
            let [x0, y0, x1, y1] = area_of(numbers.iter().flat_map(|n| &runs[*n].points));
            let is_in = x0 >= clip.x0 && y0 >= clip.y0 && x1 <= clip.x1 && y1 <= clip.y1;
            let long = (x1 - x0).max(y1 - y0);
            // What is as small as a dot of dust, such as the blank of some programs, is no ink.
            (is_in && (DUST..=LARGEST).contains(&long)).then(|| Shape {
                rings: numbers.iter().map(|n| runs[*n].points.clone()).collect(),
                is_even_odd: matches!(rule, FillRule::EvenOdd),
                turned: b.atan2(a),
                path: self.shapes.paths,
                runs: numbers,
                left: Vec::new(),
                is_thin: false,
                is_pointed: false,
                is_point: false,
                is_window: false,
            })
        };
        let all = parts(runs).unwrap_or_default();
        all.into_iter().filter_map(shape).collect()
    }

    /// How much is on the page before the next outline of a path. `is_outlined`: a pen goes around it too, and its line begins behind
    /// what was drawn before.
    pub(crate) fn mark(&mut self, is_outlined: bool) -> Mark {
        if is_outlined {
            self.flush();
        }
        [
            self.lines.len(),
            self.fills.len(),
            self.blots.len(),
            self.arcs.len(),
        ]
    }

    /// Keeps the shapes of a path, now that it is drawn. `marks`: before each outline of it, and behind the last.
    pub(crate) fn keep(&mut self, shapes: Vec<Shape>, marks: &[Mark]) {
        self.shapes.paths += 1;
        for mut shape in shapes {
            let left = |n: &usize| [0, 1, 2, 3].map(|k| marks[*n][k]..marks[n + 1][k]);
            shape.left = shape.runs.iter().map(left).collect();
            self.shapes.points += shape.rings.iter().map(Vec::len).sum::<usize>();
            self.shapes.all.push(shape);
        }
        if self.shapes.paths > MOST || self.shapes.points > MOST_POINTS {
            self.shapes.all = Vec::new();
            self.shapes.full = true;
        }
    }

    /// Takes the ink of these shapes off the page: it was read. `areas`: the boxes of the rows that it stood in.
    pub(crate) fn without(&mut self, read: &[&Shape], areas: &[[f64; 4]]) {
        let gone = |k: usize| -> HashSet<usize> {
            let left = read.iter().flat_map(|s| &s.left);
            left.flat_map(|l| l[k].clone()).collect()
        };
        kept(&mut self.lines, &gone(0));
        kept(&mut self.fills, &gone(1));
        kept(&mut self.arcs, &gone(3));
        let blots = gone(2);
        kept(&mut self.blots, &blots);
        kept(&mut self.blot_shapes, &blots);
        // Boxes that go on in each other are one by now (opaque.rs).
        let is_read = |b: &[f64; 4]| {
            let slip = 0.1;
            areas
                .iter()
                .any(|a| (0..2).all(|k| b[k] >= a[k] - slip && b[k + 2] <= a[k + 2] + slip))
        };
        self.opaque.0.retain(|b| !is_read(b));
    }
}

/// Without the things at these places.
fn kept<T>(all: &mut Vec<T>, gone: &HashSet<usize>) {
    if gone.is_empty() {
        return;
    }
    let mut at = 0;
    all.retain(|_| {
        at += 1;
        !gone.contains(&(at - 1))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(paths: usize, parts: usize) -> usize {
        let mut page = Page::new(100.0, 100.0, false);
        for path in 0..paths {
            let ring = || vec![[1.0, 1.0], [2.0, 1.0], [2.0, 2.0]];
            let shapes = (0..parts).map(|_| Shape::new(path, vec![ring()]));
            page.keep(shapes.collect(), &[]);
        }
        page.shapes.all.len()
    }

    #[test]
    fn letters_in_many_pieces_do_not_fill_the_page_sooner() {
        assert_eq!(kept(5000, 4), 20_000);
        assert_eq!(kept(MOST + 1, 1), 0);
        assert_eq!(kept(5000, 40), 0);
    }
}
