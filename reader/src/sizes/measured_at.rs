//! Is a shape that looks like a sign of the sheet measured, or does an arrow point at it (#358)? Then it can be a small view with a word
//! in it. An extension line begins beside the shape, in line with a side or a corner of it, and the arrows are far away.
//! Provenance: original code; the forms of a size are those of common drawing practice. Plane geometry.

use super::geometry::{box_of, dot, grown, holds, minus, to_segment, unit};
use super::ground::Ground;
use super::sheet_signs::Sign;
use super::{Kind, Size};
use crate::shapes::{Point, distance};

/// Points: what is nearer to the edge of a shape stands at it.
const AT: f64 = 1.0;
/// Points: two lines that are one.
const SAME: f64 = 0.5;
/// Points: an extension line begins no farther away from what it measures.
const BEGINS: f64 = 12.0;
/// Points: a shorter line is a stroke.
const STROKE: f64 = 3.0;

/// What says that something is measured: the ends of the lengths, the points of all sizes, and the arrows with a place before each tip.
pub struct Marks<'a> {
    lengths: Vec<[Point; 2]>,
    points: Vec<Point>,
    arrows: &'a [[Point; 2]],
}

/// A shape as it is seen along one way: where it begins and ends across the way, and how far it goes along it.
struct Seen {
    way: Point,
    across: Point,
    wide: [f64; 2],
    end: f64,
}

impl Seen {
    fn new(s: &Sign, way: Point) -> Self {
        let across = [-way[1], way[0]];
        let least = |to: Point| s.iter().map(|p| dot(*p, to)).fold(f64::INFINITY, f64::min);
        let most = |to: Point| {
            let its = s.iter().map(|p| dot(*p, to));
            its.fold(f64::NEG_INFINITY, f64::max)
        };
        Seen {
            way,
            across,
            wide: [least(across), most(across)],
            end: most(way),
        }
    }

    fn off(&self, p: Point) -> f64 {
        dot(p, self.across)
    }

    fn beyond(&self, p: Point) -> f64 {
        dot(p, self.way) - self.end
    }
}

fn is_at(p: Point, s: &Sign) -> bool {
    let near = |i: usize| to_segment(p, s[i], s[(i + 1) % 4]) < AT;
    holds(box_of(s), p, AT) && (0..4).any(near)
}

impl<'a> Marks<'a> {
    pub fn new(sizes: &[Size], arrows: &'a [[Point; 2]]) -> Self {
        let ends = |s: &Size| match (s.kind, &s.points[..]) {
            (Kind::Length, &[p, q]) => Some([p, q]),
            _ => None,
        };
        Marks {
            lengths: sizes.iter().filter_map(ends).collect(),
            points: sizes.iter().flat_map(|s| s.points.clone()).collect(),
            arrows,
        }
    }

    /// Whether a point of a size stands at the edge of this shape or of this line.
    pub fn touch(&self, s: &Sign) -> bool {
        self.points.iter().any(|p| is_at(*p, s))
    }

    /// Whether a length has its two ends in line with the two sides of the shape, however far away it stands.
    fn is_as_wide(&self, s: &Sign) -> bool {
        self.lengths.iter().any(|[p, q]| {
            let along = unit(minus(*q, *p));
            let seen = Seen::new(s, [-along[1], along[0]]);
            let mut ends = [seen.off(*p), seen.off(*q)];
            ends.sort_by(f64::total_cmp);
            (0..2).all(|i| (ends[i] - seen.wide[i]).abs() < SAME)
        })
    }

    /// Whether the line of a length, or an arrow, stands across this line at a place of it.
    fn ends_on(&self, [a, b]: [Point; 2]) -> bool {
        let way = unit(minus(b, a));
        let is_across = |p: Point, q: Point| dot(unit(minus(q, p)), way).abs() < 0.5;
        let on = |p: Point| to_segment(p, a, b) < AT;
        let length = |[p, q]: &[Point; 2]| is_across(*p, *q) && (on(*p) || on(*q));
        let arrow = |[tip, before]: &[Point; 2]| is_across(*tip, *before) && on(*tip);
        self.lengths.iter().any(length) || self.arrows.iter().any(arrow)
    }

    /// Whether extension lines lead away from the shape: one that a size or an arrow ends on, or one from each side of it.
    fn is_extended(&self, ground: &Ground, s: &Sign) -> bool {
        let middle = [0, 1].map(|k| s.iter().map(|p| p[k]).sum::<f64>() / 4.0);
        let mut sides: Vec<(Point, usize)> = Vec::new();
        for (_, [a, b]) in ground.lines_in(grown(box_of(s), BEGINS)) {
            if distance(a, b) < STROKE {
                continue;
            }
            // Away from the shape. It can also run along its side first.
            let [near, far] = if distance(a, middle) < distance(b, middle) {
                [a, b]
            } else {
                [b, a]
            };
            let seen = Seen::new(s, unit(minus(far, near)));
            let off = seen.off(near);
            let centre = (seen.wide[0] + seen.wide[1]) / 2.0;
            let corners = s.iter().map(|p| seen.off(*p));
            let in_line = corners.chain([centre]).any(|v| (off - v).abs() < SAME);
            if !in_line || seen.beyond(near) > BEGINS || seen.beyond(far) < STROKE {
                continue;
            }
            if self.ends_on([near, far]) {
                return true;
            }
            let side = (0..2).find(|i| (off - seen.wide[*i]).abs() < SAME);
            let Some(side) = side else { continue };
            let other = |(way, at): &(Point, usize)| dot(*way, seen.way) > 0.999 && *at != side;
            if sides.iter().any(other) {
                return true;
            }
            sides.push((seen.way, side));
        }
        false
    }

    /// Whether the sheet says how large this shape is or where it stands, or shows something at it.
    pub fn measure(&self, ground: &Ground, s: &Sign) -> bool {
        self.touch(s)
            || self.arrows.iter().any(|[tip, _]| is_at(*tip, s))
            || self.is_as_wide(s)
            || self.is_extended(ground, s)
    }
}
