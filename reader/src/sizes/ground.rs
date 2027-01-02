//! All that is drawn on a page, in an order of its own and found by its place.
//! Provenance: port of `web/page/read-near.js`, of this repository, with Liang and Barsky's way to cut a line.

use super::geometry::{Area, around, box_of};
use super::near::{Near, Work};
use crate::pen::TakenOut;
use crate::shapes::{Flat, Point, distance};
use crate::{Page, Text};
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Line(usize),
    Arc(usize),
}

/// How a straight line is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Full,
    Dash,
    /// Long and short pieces, as of a centre line.
    Chain,
}

pub struct Line {
    pub ends: [Point; 2],
    pub dash: bool,
    pub ink: Ink,
    /// Points; 0 when nobody knows.
    pub width: f64,
}

#[derive(Clone)]
pub struct Round {
    pub centre: Point,
    pub radius: f64,
    pub from: f64,
    pub sweep: f64,
    pub dash: bool,
    pub ends: [Point; 2],
    pub off: f64,
    pub flat: Option<Box<Flat>>,
}

impl Round {
    pub fn at(&self, angle: f64) -> Point {
        [
            self.centre[0] + self.radius * angle.cos(),
            self.centre[1] + self.radius * angle.sin(),
        ]
    }

    /// Points on it, from end to end, in `n` equal steps.
    pub fn points(&self, n: usize) -> Vec<Point> {
        (0..=n)
            .map(|i| self.at(self.from + self.sweep * i as f64 / n as f64))
            .collect()
    }
}

/// The page as the rules see it.
pub struct Ground {
    pub width: f64,
    pub height: f64,
    pub lines: Vec<Line>,
    pub arcs: Vec<Round>,
    pub fills: Vec<Vec<Point>>,
    /// The ends of dimension lines without arrows, each with a place on its line behind it.
    pub bare: Vec<[Point; 2]>,
    /// What nobody looks into.
    pub opaque: Vec<Area>,
    /// It was read from a picture: a short line is up to two degrees aslant.
    pub pictured: bool,
    pub texts: Vec<Text>,
    /// Of each of these texts its numbers in `Page::texts`: more than one when it stands there twice.
    pub on_page: Vec<Vec<usize>>,
    /// How many texts were left out, because they stand far outside of the page.
    pub far: usize,
    pub near: Near<Shape>,
    pub shapes: Near<usize>,
    /// Small filled shapes of too many corners, and where they are.
    pub blots: Near<usize>,
    blot_boxes: Vec<Area>,
    blot_shapes: Vec<Vec<Point>>,
    /// The work on the shapes of signs (sign_shape.rs).
    pub painted: Cell<usize>,
    /// The corners of what can be a filled arrow, and the middles of its sides: a line can end at its back.
    pub heads: Near<(usize, usize)>,
    corners: Near<(usize, usize)>,
    /// What belongs to a bracket around a number, and is no part of a sign.
    pub aside: HashSet<Shape>,
    pub work: Work,
}

fn order(a: &[f64], b: &[f64]) -> Ordering {
    let different = a.iter().zip(b).find(|(x, y)| x != y);
    different.map_or(a.len().cmp(&b.len()), |(x, y)| x.total_cmp(y))
}

fn on(b: Area, p: Point) -> bool {
    p[0] >= b[0] && p[0] <= b[2] && p[1] >= b[1] && p[1] <= b[3]
}

/// The part of a line inside of a box.
fn clipped([a, b]: [Point; 2], area: Area) -> Option<[Point; 2]> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in [0, 1] {
        let d = b[i] - a[i];
        let inside = a[i] >= area[i] && a[i] <= area[i + 2];
        if !d.is_finite() || (d == 0.0 && !inside) {
            return None;
        }
        if d != 0.0 {
            let (s, t) = ((area[i] - a[i]) / d, (area[i + 2] - a[i]) / d);
            from = from.max(s.min(t));
            to = to.min(s.max(t));
        }
    }
    let at = |s: f64| [0, 1].map(|i| (a[i] + (b[i] - a[i]) * s).clamp(area[i], area[i + 2]));
    (from < to).then(|| [at(from), at(to)])
}

/// Only the first corner is chosen anew.
fn turned(mut fill: Vec<Point>) -> Vec<Point> {
    let first = (0..fill.len()).fold(0, |best, i| {
        if order(&fill[i], &fill[best]).is_lt() {
            i
        } else {
            best
        }
    });
    fill.rotate_left(first);
    fill
}

impl Ground {
    /// The same whatever the order in which a program wrote its lines and texts, and from whichever end a line was drawn. What
    /// lies more than the page's own size outside of it is left out.
    pub fn new(page: &Page) -> Self {
        Self::of(page, &HashSet::new(), &TakenOut::default())
    }

    /// The same without these texts of the page, and with the circles that were taken out of it.
    pub fn without(page: &Page, known: &HashSet<usize>) -> Self {
        Self::of(page, known, &page.taken_out)
    }

    fn of(page: &Page, known: &HashSet<usize>, more: &TakenOut) -> Self {
        let (width, height) = (page.width, page.height);
        let far = width.max(height);
        let area = [-far, -far, width + far, height + far];
        let mut lines: Vec<Line> = page
            .lines
            .iter()
            .chain(&more.lines)
            .filter_map(|(ends, pen)| {
                let whole = on(area, ends[0]) && on(area, ends[1]);
                let [a, b] = if whole { *ends } else { clipped(*ends, area)? };
                let ends = if order(&a, &b).is_le() {
                    [a, b]
                } else {
                    [b, a]
                };
                let ink = match pen.as_ref().map(|p| p.dash) {
                    None | Some("none") => Ink::Full,
                    Some("chain") => Ink::Chain,
                    Some(_) => Ink::Dash,
                };
                let dash = ink != Ink::Full;
                let width = pen.as_ref().map_or(0.0, |p| p.width);
                Some(Line {
                    ends,
                    dash,
                    ink,
                    width,
                })
            })
            .collect();
        lines.sort_by(|k, l| order(&k.ends.concat(), &l.ends.concat()).then(k.dash.cmp(&l.dash)));
        let mut arcs: Vec<Round> = page
            .arcs
            .iter()
            .chain(&more.arcs)
            .filter(|(a, _)| {
                let ([x, y], r) = (a.centre, a.radius);
                r < 100.0 * far
                    && x + r >= area[0]
                    && x - r <= area[2]
                    && y + r >= area[1]
                    && y - r <= area[3]
            })
            .map(|(a, pen)| {
                let mut round = Round {
                    centre: a.centre,
                    radius: a.radius,
                    from: a.from,
                    sweep: a.sweep,
                    dash: pen.dash != "none",
                    ends: [a.centre; 2],
                    off: a.off,
                    flat: a.flat.clone(),
                };
                round.ends = [round.at(a.from), round.at(a.from + a.sweep)];
                round
            })
            .collect();
        let key = |a: &Round| [a.centre[0], a.centre[1], a.radius, a.from, a.sweep];
        arcs.sort_by(|a, b| order(&key(a), &key(b)).then(a.dash.cmp(&b.dash)));
        let mut fills: Vec<Vec<Point>> = page
            .fills
            .iter()
            .filter(|f| f.iter().all(|p| on(area, *p)))
            .map(|f| turned(f.clone()))
            .collect();
        fills.sort_by(|a, b| order(&a.concat(), &b.concat()));
        let mut texts: Vec<(usize, &Text)> = page
            .texts
            .iter()
            .enumerate()
            .filter(|(i, _)| !known.contains(i))
            .filter(|(_, t)| {
                let end = [0, 1].map(|i| t.at[i] + t.along[i] * t.width);
                on(area, t.at) && on(area, end)
            })
            .collect();
        texts.sort_by(|(_, a), (_, b)| {
            order(&[a.at[1], a.at[0]], &[b.at[1], b.at[0]]).then_with(|| a.text.cmp(&b.text))
        });
        let outside = page.texts.len() - known.len() - texts.len();
        let work = Work::default();
        let (texts, on_page) = once(texts, &work);
        let mut ground = Self {
            width,
            height,
            far: outside,
            lines,
            arcs,
            fills,
            bare: (page.bare.iter())
                .flat_map(|[a, b]| [[*a, *b], [*b, *a]])
                .collect(),
            opaque: page.opaque.0.clone(),
            pictured: page.scanned,
            texts,
            on_page,
            near: Near::new(&work),
            shapes: Near::new(&work),
            blots: Near::new(&work),
            blot_boxes: page.blots.clone(),
            blot_shapes: page.blot_shapes.clone(),
            painted: Cell::new(0),
            heads: Near::new(&work),
            corners: Near::new(&work),
            aside: HashSet::new(),
            work,
        };
        ground.index();
        ground
    }

    /// The same without these texts, lines and arcs.
    pub fn leave_out(&mut self, texts: &HashSet<usize>, shapes: &HashSet<Shape>) {
        fn keep<T>(all: &mut Vec<T>, is_out: impl Fn(usize) -> bool) {
            let mut i = 0;
            all.retain(|_| {
                i += 1;
                !is_out(i - 1)
            });
        }
        keep(&mut self.texts, |i| texts.contains(&i));
        keep(&mut self.on_page, |i| texts.contains(&i));
        keep(&mut self.lines, |i| shapes.contains(&Shape::Line(i)));
        keep(&mut self.arcs, |i| shapes.contains(&Shape::Arc(i)));
        self.near = Near::new(&self.work);
        self.index_lines();
    }

    /// The box of a small filled shape.
    pub fn blot(&self, i: usize) -> Area {
        self.blot_boxes[i]
    }

    /// Its corners; none when they are too many.
    pub fn blot_shape(&self, i: usize) -> &[Point] {
        self.blot_shapes.get(i).map_or(&[], Vec::as_slice)
    }

    /// The corners of all of them.
    pub fn blot_shapes(&self) -> &[Vec<Point>] {
        &self.blot_shapes
    }

    fn index(&mut self) {
        for (i, b) in self.blot_boxes.iter().enumerate() {
            self.blots.add(i, *b);
        }
        for (i, f) in self.fills.iter().enumerate() {
            self.shapes.add(i, box_of(f));
            if f.len() > 4 {
                continue;
            }
            for (k, p) in f.iter().enumerate() {
                let q = f[(k + 1) % f.len()];
                self.heads.at((i, 2 * k), *p);
                self.heads
                    .at((i, 2 * k + 1), super::geometry::middle(*p, q));
                if f.len() == 3 {
                    self.corners.at((i, k), *p);
                }
            }
        }
        self.index_lines();
    }

    fn index_lines(&mut self) {
        for (i, l) in self.lines.iter().enumerate() {
            self.near.add(Shape::Line(i), box_of(&l.ends));
        }
        for (i, a) in self.arcs.iter().enumerate() {
            self.near.add(Shape::Arc(i), around(a.centre, a.radius));
        }
    }

    /// The straight lines at a place, with their numbers.
    pub fn lines_in(&self, area: Area) -> Vec<(usize, [Point; 2])> {
        let all = self.near.within(area).into_iter();
        all.filter_map(|s| match s {
            Shape::Line(i) => Some((i, self.lines[i].ends)),
            Shape::Arc(_) => None,
        })
        .collect()
    }

    pub fn arcs_in(&self, area: Area) -> Vec<(usize, &Round)> {
        let all = self.near.within(area).into_iter();
        all.filter_map(|s| match s {
            Shape::Arc(i) => Some((i, &self.arcs[i])),
            Shape::Line(_) => None,
        })
        .collect()
    }

    /// Is this place on the page itself?
    pub fn is_on(&self, p: Point) -> bool {
        on([0.0, 0.0, self.width, self.height], p)
    }

    /// Is it a side of a filled triangle?
    pub fn outlined(&self, line: usize) -> bool {
        let [at, to] = self.lines[line]
            .ends
            .map(|e| self.corners.within(around(e, 0.1)));
        at.iter()
            .any(|(f, p)| to.iter().any(|(g, q)| f == g && p != q))
    }
}

/// The same text twice on one place is a bold letter of some programs. Beside each text its numbers on the page.
fn once(texts: Vec<(usize, &Text)>, work: &Work) -> (Vec<Text>, Vec<Vec<usize>>) {
    let mut out: Vec<Text> = Vec::new();
    let mut numbers: Vec<Vec<usize>> = Vec::new();
    let mut places = Near::new(work);
    for (number, t) in texts {
        let here = places.within(around(t.at, 0.6));
        let twin = here
            .into_iter()
            .find(|i: &usize| out[*i].text == t.text && distance(out[*i].at, t.at) < 0.9);
        if let Some(i) = twin {
            out[i].unsure |= t.unsure;
            out[i].unclear.extend(t.unclear.iter().cloned());
            numbers[i].push(number);
        } else {
            places.at(out.len(), t.at);
            out.push(t.clone());
            numbers.push(vec![number]);
        }
    }
    (out, numbers)
}
