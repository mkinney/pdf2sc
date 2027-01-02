//! Which of the flat rings of a page are no circles, as its lines say (#598): a letter that is drawn as strokes, a ring on a face that
//! another view shows aslant, and one that another view shows as high as it is drawn here. Each of them stays the strokes that it is.
//! Provenance: original code; plane geometry. A circle on a face that leans by an angle is seen flatter by the cosine of that angle.

use super::{Flat, axis_of};
use crate::Page;
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use crate::thin::Moved;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// More such rings than this on one page are a pattern or hostile, and nobody looks through them.
const MOST: usize = 200;
/// Points: a larger ring is no letter (as `small` in shapes.rs).
const LETTER: f64 = 30.0;
/// Times its height: so near another letter stands beside it.
const BESIDE: f64 = 1.2;
/// Points: two ends are one place.
const AT: f64 = 0.5;
/// Points: a line of another view that is in line with the ring is so near to it.
const IN_LINE: f64 = 0.1;
/// The cosine of the angle of a face may be so far from what the ring is flatter, and so many points more across all of the ring.
const LEANS: f64 = 0.003;
const LEANS_BY: f64 = 0.2;
/// How wide the line of an edge is at least, to that of the ring.
const EDGE: f64 = 0.8;

/// Left, top, right and bottom.
type Area = [f64; 4];

fn around(points: &[Point]) -> Area {
    points
        .iter()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ]
        })
}

fn both(a: Area, b: Area) -> Area {
    around(&[[a[0], a[1]], [a[2], a[3]], [b[0], b[1]], [b[2], b[3]]])
}

fn lies_in(a: Area, b: Area) -> bool {
    a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
}

/// The box of an arc, and its two ends.
fn of_arc(a: &Arc) -> (Area, [Point; 2]) {
    let on = |t: f64| {
        let (sin, cos) = t.sin_cos();
        [a.centre[0] + a.radius * cos, a.centre[1] + a.radius * sin]
    };
    let places: Vec<Point> = (0..=16)
        .map(|i| on(a.from + a.sweep * f64::from(i) / 16.0))
        .collect();
    (around(&places), [places[0], places[16]])
}

/// The boxes of the outlines on the page: whole lines and arcs that go on from end to end.
fn outlines(page: &Page) -> Vec<Area> {
    let whole = |p: &Pen| p.dash == "none";
    let lines = page
        .lines
        .iter()
        .filter(|(_, p)| p.as_ref().is_some_and(whole));
    let arcs = page
        .arcs
        .iter()
        .filter(|(a, p)| whole(p) && a.flat.is_none());
    let all: Vec<(Area, [Point; 2])> = lines
        .map(|(l, _)| (around(l), *l))
        .chain(arcs.map(|(a, _)| of_arc(a)))
        .collect();
    let mut up: Vec<usize> = (0..all.len()).collect();
    fn top(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let cell = |p: Point| p.map(|n| (n / AT).floor() as i64);
    let mut ends: HashMap<[i64; 2], Vec<(usize, Point)>> = HashMap::new();
    for (i, (_, both)) in all.iter().enumerate() {
        for p in both {
            let [x, y] = cell(*p);
            for near in (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| [x, y])) {
                // One of each cell is enough: the others there hang on it already.
                let its = ends.get(&near).into_iter().flatten();
                let its = its.filter(|(_, q)| distance(*p, *q) <= AT).map(|(j, _)| *j);
                for j in its.collect::<Vec<_>>() {
                    let (a, b) = (top(&mut up, i), top(&mut up, j));
                    up[a] = b;
                }
            }
            let here = ends.entry([x, y]).or_default();
            if here.len() < 4 {
                here.push((i, *p));
            }
        }
    }
    let mut boxes: HashMap<usize, Area> = HashMap::new();
    for (i, (area, _)) in all.iter().enumerate() {
        let its = boxes.entry(top(&mut up, i)).or_insert(*area);
        *its = both(*its, *area);
    }
    boxes.into_values().collect()
}

/// A ring on the page, with what is asked of its lines.
struct Ring<'a> {
    flat: &'a Flat,
    pen: &'a Pen,
    centre: Point,
    area: Area,
}

impl Ring<'_> {
    /// Is it an O or a 0 in a word that is drawn as strokes, or the round of the sign Ø?
    fn is_letter(&self, page: &Page) -> bool {
        if self.flat.long > LETTER {
            return false;
        }
        // A word is drawn with one pen.
        let same =
            |p: &Pen| p.dash == "none" && (p.width - self.pen.width).abs() <= 0.1 * self.pen.width;
        let lines = page.lines.iter();
        let lines = lines.filter(|(_, p)| p.as_ref().is_some_and(same));
        let arcs = page.arcs.iter();
        let arcs = arcs.filter(|(a, p)| a.sweep < 6.2 && same(p));
        let strokes: Vec<(Area, [Point; 2])> = lines
            .map(|(l, _)| (around(l), *l))
            .chain(arcs.map(|(a, _)| of_arc(a)))
            .collect();
        let (b, long) = (self.area, self.flat.long);
        let slip = 0.15 * long;
        // The stroke of Ø goes aslant through the middle and a little over both sides.
        let is_slash = |l: &[Point; 2]| {
            let [dx, dy] = [0, 1].map(|k| l[1][k] - l[0][k]);
            let all = dx.hypot(dy);
            let aside = (dx * (self.centre[1] - l[0][1]) - dy * (self.centre[0] - l[0][0])).abs();
            dx.abs().min(dy.abs()) > 0.3 * long
                && (long..2.0 * long).contains(&all)
                && aside < 0.1 * long * all
                && l.iter()
                    .all(|p| (0.4 * long..long).contains(&distance(*p, self.centre)))
        };
        // Another O is a ring too. Both are narrower along the word than they are high, and most flat holes side by side are not.
        let high = axis_of(self.flat);
        let rings = page.arcs.iter().filter(|(a, p)| {
            let its = a.flat.as_deref().and_then(axis_of);
            its.is_some() && its == high && same(p)
        });
        let rings: Vec<Area> = rings.map(|(a, _)| of_arc(a).0).collect();
        // What stands beside it, whole, and as high as it is. A word can run up too.
        let is_beside = |k: usize, sign: f64| {
            let from = if sign > 0.0 {
                b[k + 2]
            } else {
                b[k] - BESIDE * long
            };
            let mut window = [0.0; 4];
            (window[k], window[k + 2]) = (from, from + BESIDE * long);
            (window[1 - k], window[3 - k]) = (b[1 - k] - slip, b[3 - k] + slip);
            let others = rings.iter().filter(|_| high == Some(1 - k));
            let its = strokes.iter().map(|s| &s.0).chain(others);
            let all = its.filter(|a| lies_in(**a, window)).copied().reduce(both);
            all.is_some_and(|a| a[3 - k] - a[1 - k] > 0.85 * (b[3 - k] - b[1 - k]))
        };
        // A hole of a pattern has a middle line in its direction too, and then another line or the round of the pattern crosses that.
        (strokes.iter().any(|s| is_slash(&s.1)) && self.crossings(page) < 2)
            || [0, 1]
                .iter()
                .any(|k| [1.0, -1.0].iter().any(|s| is_beside(*k, *s)))
    }

    /// How many lines and rounds go through its middle.
    fn crossings(&self, page: &Page) -> usize {
        let near = 0.1 * self.flat.long;
        let [x, y] = self.centre;
        let lines = page.lines.iter().filter(|(l, _)| {
            let [dx, dy] = [0, 1].map(|k| l[1][k] - l[0][k]);
            let all = (dx * dx + dy * dy).max(1e-9);
            let along = (((x - l[0][0]) * dx + (y - l[0][1]) * dy) / all).clamp(0.0, 1.0);
            distance(self.centre, [l[0][0] + along * dx, l[0][1] + along * dy]) < near
        });
        let arcs = page.arcs.iter().filter(|(a, _)| {
            let way = (y - a.centre[1]).atan2(x - a.centre[0]) - a.from;
            (distance(a.centre, self.centre) - a.radius).abs() < near
                && way.rem_euclid(TAU) <= a.sweep
        });
        lines.count() + arcs.count()
    }

    /// Does another view say so? It stands beside this one along the longer way of the ring, so it shows the shorter one.
    fn is_seen_otherwise(&self, page: &Page, outlines: &[Area]) -> bool {
        let Some(along) = axis_of(self.flat) else {
            return false;
        };
        let across = 1 - along;
        let wide = |b: &Area| (b[2] - b[0]) * (b[3] - b[1]);
        // The smallest outline around the ring is its own view.
        let own = outlines.iter().filter(|b| lies_in(self.area, **b));
        let own = own.copied().min_by(|a, b| wide(a).total_cmp(&wide(b)));
        let own = own.unwrap_or(self.area);
        let Flat { long, short, .. } = *self.flat;
        let [low, high] = [-0.5, 0.5].map(|by| self.centre[across] + by * short);
        let is_outside = |l: &[Point; 2]| {
            let b = around(l);
            b[along] > own[along + 2] || b[along + 2] < own[along]
        };
        let others = || page.lines.iter().filter(|(l, _)| is_outside(l));
        let is_level_at = |l: &[Point; 2], at: f64| {
            l.iter().all(|p| (p[across] - at).abs() < IN_LINE) && distance(l[0], l[1]) > AT
        };
        // A true circle has its two lines there as far apart as it is long, and the difference has to show.
        let as_high = (long - short) / 2.0 > 2.0 * IN_LINE
            && [low, high]
                .iter()
                .all(|at| others().any(|(l, _)| is_level_at(l, *at)));
        as_high
            || others().any(|(l, pen)| {
                let is_edge = pen
                    .as_ref()
                    .is_some_and(|p| p.dash == "none" && p.width >= EDGE * self.pen.width);
                let (from, to) = (
                    l[0][across].min(l[1][across]),
                    l[0][across].max(l[1][across]),
                );
                let leans = (to - from) / distance(l[0], l[1]).max(1e-9) - short / long;
                is_edge
                    && from <= low + AT
                    && to >= high - AT
                    && leans.abs() < LEANS + LEANS_BY / long
            })
    }
}

impl Page {
    /// Gives a flat ring its strokes back where the page says that it is no circle.
    pub(crate) fn keep_ovals(&mut self) {
        let flat = |a: &Arc| a.flat.is_some();
        let many = self.arcs.iter().filter(|(a, _)| flat(a)).count();
        if many == 0 {
            return;
        }
        let outlines = if many > MOST {
            Vec::new()
        } else {
            outlines(self)
        };
        let is_none = |(a, pen): &(Arc, Pen)| {
            a.flat.as_ref().is_some_and(|flat| {
                let ring = Ring {
                    flat,
                    pen,
                    centre: a.centre,
                    area: around(&flat.ring),
                };
                many > MOST || ring.is_letter(self) || ring.is_seen_otherwise(self, &outlines)
            })
        };
        let none: Vec<bool> = self.arcs.iter().map(is_none).collect();
        self.as_strokes(&none);
    }

    /// Of these arcs each one that is a flat ring becomes its strokes again.
    pub(crate) fn as_strokes(&mut self, which: &[bool]) {
        let arcs = std::mem::take(&mut self.arcs);
        let mut moved = Vec::new();
        for (i, (arc, pen)) in arcs.into_iter().enumerate() {
            match &arc.flat {
                Some(flat) if which.get(i) == Some(&true) => {
                    let steps = flat.ring.windows(2).map(|w| [w[0], w[1]]);
                    let steps = steps.filter(|[a, b]| distance(*a, *b) > 0.01);
                    let before = self.lines.len();
                    self.lines.extend(steps.map(|l| (l, Some(pen.clone()))));
                    moved.push(Moved::Lines(before..self.lines.len()));
                }
                _ => {
                    moved.push(Moved::Arc(self.arcs.len()));
                    self.arcs.push((arc, pen));
                }
            }
        }
        self.thin.moved(&moved);
    }
}
