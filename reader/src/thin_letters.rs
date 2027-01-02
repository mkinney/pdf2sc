//! Letters that are drawn with single strokes (#492): strokes that touch are one sign, and a sign that stands in a row of letters
//! (thin_rows.rs) goes on as the shape that a pen leaves which the net knows. From there on it is read as a letter that is a filled shape.
//! What touches a longer line is of the drawing: a tick, an arrow, a hatching, a centre mark, the sign of a surface.
//! Provenance: original code; plane geometry.

use crate::pen::Pen;
use crate::scan::drawn::is_arrow;
use crate::shape::{LARGEST, Shape, area_of};
use crate::shapes::Point;
use crate::thin::Stroke;
use crate::thin_forms::{TOUCH, is_straight, kind, off, side};
use crate::thin_ink::Ink;
use crate::thin_rows::{As, Form, rows};
use crate::thin_windows::can_be_window;
use std::f64::consts::PI;

/// More work than this is no drawing: a file is hostile input.
const MOST_WORK: usize = 40_000_000;
/// Of the height of a capital: how wide the pen is that the net knows best, and so far a corner of a round may lie beside it.
const PEN: f64 = 0.12;
/// The same for a point.
const DOT: f64 = 0.15;
const FINE: f64 = 0.012;
/// Points: a filled shape and strokes whose boxes differ less are one sign, filled and with an outline.
const SAME: f64 = 0.3;

fn is_near(a: &[f64; 4], b: &[f64; 4]) -> bool {
    (0..2).all(|k| a[k] - TOUCH < b[k + 2] && b[k] - TOUCH < a[k + 2])
}

/// Do these two rows of places touch or cross? `work`: so many pairs of their lines were looked at.
fn do_touch(one: &[Point], other: &[Point], work: &mut usize) -> bool {
    *work += one.len() * other.len();
    one.windows(2).any(|p| {
        let own = area_of(p.iter());
        other.windows(2).any(|q| {
            if !is_near(&own, &area_of(q.iter())) {
                return false;
            }
            let ([a, b], [c, d]) = ([p[0], p[1]], [q[0], q[1]]);
            let do_cross =
                side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0;
            do_cross
                || [off(a, c, d), off(b, c, d), off(c, a, b), off(d, a, b)]
                    .iter()
                    .any(|far| *far < TOUCH)
        })
    })
}

fn first(of: &mut [usize], mut n: usize) -> usize {
    while of[n] != n {
        of[n] = of[of[n]];
        n = of[n];
    }
    n
}

/// Lines that touch: their numbers, and whether one of them touches one of the others of the page.
struct Group {
    of: Vec<usize>,
    is_held: bool,
}

/// The strokes of each sign. None: that is too much work.
fn groups(strokes: &[&[Point]], others: &[Vec<Point>]) -> Option<Vec<Group>> {
    let mut all: Vec<([f64; 4], usize)> = (strokes.iter().enumerate())
        .map(|(i, s)| (area_of(s.iter()), i))
        .collect();
    all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut of: Vec<usize> = (0..strokes.len()).collect();
    let mut work = 0;
    for (at, (a, i)) in all.iter().enumerate() {
        let next = all[at + 1..].iter();
        for (b, k) in next.take_while(|(b, _)| b[0] < a[2] + TOUCH) {
            work += 1;
            let (x, y) = (first(&mut of, *i), first(&mut of, *k));
            if x != y && is_near(a, b) && do_touch(strokes[*i], strokes[*k], &mut work) {
                of[x.max(y)] = x.min(y);
            }
        }
        if work > MOST_WORK {
            return None;
        }
    }
    let mut is_held = vec![false; strokes.len()];
    for other in others {
        let a = area_of(other.iter());
        // No stroke is longer than a letter is high.
        let from = all.partition_point(|(b, _)| b[0] < a[0] - LARGEST - TOUCH);
        let near = all[from..].iter().take_while(|(b, _)| b[0] < a[2] + TOUCH);
        for (b, i) in near {
            work += 1;
            let group = first(&mut of, *i);
            if !is_held[group] && is_near(&a, b) {
                is_held[group] = do_touch(other, strokes[*i], &mut work);
            }
        }
        if work > MOST_WORK {
            return None;
        }
    }
    let mut out = vec![Vec::new(); strokes.len()];
    for i in 0..strokes.len() {
        out[first(&mut of, i)].push(i);
    }
    let out = out.into_iter().zip(is_held);
    let all = out.filter(|(of, _)| !of.is_empty());
    Some(all.map(|(of, is_held)| Group { of, is_held }).collect())
}

/// The places that are enough to draw this line, none of the others farther beside it than `fine`.
fn plain(points: &[Point], fine: f64) -> Vec<Point> {
    let mut keep = vec![false; points.len()];
    let mut open = vec![(0, points.len().saturating_sub(1))];
    while let Some((from, to)) = open.pop() {
        keep[from] = true;
        keep[to] = true;
        let far = |k: usize| off(points[k], points[from], points[to]);
        let most = (from + 1..to).max_by(|a, b| far(*a).total_cmp(&far(*b)));
        if let Some(k) = most.filter(|k| far(*k) > fine) {
            open.extend([(from, k), (k, to)]);
        }
    }
    let kept = points.iter().zip(keep).filter(|(_, is)| *is);
    kept.map(|(p, _)| *p).collect()
}

/// What a round pen leaves on this line: an outline for each piece of it.
fn drawn(points: &[Point], cap: f64, pen: f64) -> impl Iterator<Item = Vec<Point>> + use<> {
    let half = pen * cap / 2.0;
    let pieces = plain(points, FINE * cap);
    (1..pieces.len()).map(move |n| {
        let (a, b) = (pieces[n - 1], pieces[n]);
        let way = (b[1] - a[1]).atan2(b[0] - a[0]);
        let at = |p: Point, turn: f64| {
            let (sin, cos) = (way + turn * PI).sin_cos();
            [p[0] + half * cos, p[1] + half * sin]
        };
        // Its ends are as round as the form of a sign is looked at (sign_shape.rs).
        let [far, near] = [
            [0.5, 0.25, 0.0, -0.25, -0.5],
            [-0.5, -0.75, -1.0, 0.75, 0.5],
        ];
        let far = far.map(|turn| at(b, turn));
        far.into_iter()
            .chain(near.map(|turn| at(a, turn)))
            .collect()
    })
}

/// A piece of ink as small as a letter: strokes that touch, or filled shapes that do.
struct Sign<'a> {
    lines: Vec<&'a [Point]>,
    strokes: Vec<&'a Stroke>,
    specks: Vec<&'a Shape>,
    is_held: bool,
}

impl<'a> Sign<'a> {
    fn area(&self) -> [f64; 4] {
        area_of(self.lines.iter().copied().flatten())
    }

    /// One letter is drawn by one pen. Of a filled shape there is none.
    fn pen(&self) -> Option<Option<&'a Pen>> {
        let mut all = self.strokes.iter().map(|s| &s.pen);
        let first = all.next();
        all.all(|p| Some(p) == first).then_some(first)
    }
}

impl Sign<'_> {
    fn ink(&self) -> Ink {
        let is_arrow = self.strokes.is_empty() && self.specks.iter().all(|s| is_arrow(s));
        let mut ink = Ink::of(&self.lines, self.is_held);
        ink.is_arrow = is_arrow;
        ink
    }
}

/// The largest outline of a shape: the others are holes in it.
fn outer(shape: &Shape) -> &[Point] {
    let large = |ring: &&Vec<Point>| {
        let [x0, y0, x1, y1] = area_of(ring.iter());
        (x1 - x0) * (y1 - y0)
    };
    let all = shape.rings.iter();
    all.max_by(|a, b| large(a).total_cmp(&large(b)))
        .map_or(&[], |ring| ring)
}

/// The ink of these strokes and filled shapes, sign by sign. None: that is too much work.
fn signs<'a>(
    strokes: &'a [Stroke],
    specks: &'a [Shape],
    others: &[Vec<Point>],
) -> Option<Vec<Sign<'a>>> {
    let lines: Vec<&[Point]> = strokes.iter().map(|s| &s.points[..]).collect();
    let of_strokes = |group: Group| Sign {
        lines: group.of.iter().map(|i| lines[*i]).collect(),
        strokes: group.of.iter().map(|i| &strokes[*i]).collect(),
        specks: Vec::new(),
        is_held: group.is_held,
    };
    let all = groups(&lines, others)?;
    let mut out: Vec<Sign> = all.into_iter().map(of_strokes).collect();
    let areas = out.iter().enumerate().map(|(n, s)| (s.area(), n));
    let mut by_left: Vec<([f64; 4], usize)> = areas.collect();
    by_left.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut filled = Vec::new();
    for speck in specks {
        let own = speck.area();
        let from = by_left.partition_point(|(a, _)| a[0] < own[0] - SAME);
        let mut near = (by_left[from..].iter()).take_while(|(a, _)| a[0] < own[0] + SAME);
        let is_same = |a: &[f64; 4]| (0..4).all(|k| (a[k] - own[k]).abs() < SAME);
        // A dot that a pen left where it did not move is no outline.
        let has_outline = |n: usize| out[n].lines.iter().any(|l| l.len() > 2);
        match near.find(|(a, n)| is_same(a) && has_outline(*n)) {
            Some((_, n)) => out[*n].specks.push(speck),
            None => filled.push(speck),
        }
    }
    let lines: Vec<&[Point]> = filled.iter().map(|s| outer(s)).collect();
    let of_specks = |group: Group| Sign {
        lines: group.of.iter().map(|i| lines[*i]).collect(),
        strokes: Vec::new(),
        specks: group.of.iter().map(|i| filled[*i]).collect(),
        is_held: group.is_held,
    };
    out.extend(groups(&lines, others)?.into_iter().map(of_specks));
    Some(out)
}

/// What can be letters, and all the ink that they were looked for in.
pub(crate) struct Letters {
    pub shapes: Vec<Shape>,
    /// The number of each of them among the ink.
    pub of: Vec<usize>,
    pub ink: Vec<Ink>,
}

/// The letters among these strokes as shapes, and the points of their rows, which can be filled shapes (`specks`). `others`: the other
/// lines of the page. None: that is too much work.
pub(crate) fn letters(
    strokes: &[Stroke],
    specks: &[Shape],
    others: &[Vec<Point>],
) -> Option<Letters> {
    let all = signs(strokes, specks, others)?;
    let can_be = |sign: &Sign| {
        let [x0, y0, x1, y1] = sign.area();
        !sign.is_held && (x1 - x0).max(y1 - y0) <= LARGEST && sign.pen().is_some()
    };
    let free: Vec<usize> = (0..all.len()).filter(|n| can_be(&all[*n])).collect();
    let forms: Vec<Form> = (free.iter().map(|n| &all[*n]))
        .map(|sign| Form {
            lines: sign.lines.clone(),
            pen: sign.pen().flatten(),
            kind: kind(&sign.lines),
        })
        .collect();
    // A dimension line can be as short as a letter is high.
    let straight = strokes.iter().filter(|s| is_straight(&s.points));
    let straight = straight.filter_map(|s| Some(vec![*s.points.first()?, *s.points.last()?]));
    let lines: Vec<Vec<Point>> = others.iter().cloned().chain(straight).collect();
    let mut out = Letters {
        shapes: Vec::new(),
        of: Vec::new(),
        ink: all.iter().map(Sign::ink).collect(),
    };
    for one in rows(&forms, &lines) {
        let sign = &all[free[one.form]];
        let rings = match one.drawn {
            // Of a point the pen leaves one place.
            As::Point(p) => drawn(&[p, p], one.cap, DOT).collect(),
            As::Slash(ends) => drawn(&ends, one.cap, PEN).collect(),
            As::Itself => {
                let all = sign.lines.iter();
                all.flat_map(|l| drawn(l, one.cap, PEN)).collect()
            }
        };
        let lines = sign.strokes.iter().flat_map(|s| s.lines.iter().cloned());
        let arcs = sign.strokes.iter().flat_map(|s| s.arcs.iter().copied());
        let mut shape = Shape::of_strokes(rings, one.turned, lines.collect(), arcs.collect());
        shape.is_pointed = one.is_pointed;
        shape.is_point = matches!(one.drawn, As::Point(_));
        shape.is_window = shape.is_point || can_be_window(&sign.lines);
        sign.specks.iter().for_each(|s| shape.take(s));
        out.shapes.push(shape);
        out.of.push(free[one.form]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(points: &[Point]) -> Stroke {
        Stroke {
            points: points.to_vec(),
            pen: Pen {
                width: 0.5,
                dash: "none",
                color: None,
            },
            lines: Vec::new(),
            arcs: Vec::new(),
        }
    }

    /// A 4 and a 7 whose foot is at 20.
    fn digits(x: f64) -> Vec<Stroke> {
        vec![
            stroke(&[[x + 4.0, 20.0], [x + 4.0, 11.0], [x, 17.0], [x + 6.0, 17.0]]),
            stroke(&[[x + 8.0, 11.0], [x + 13.0, 11.0], [x + 10.0, 20.0]]),
        ]
    }

    fn found(all: &[Stroke]) -> usize {
        letters(all, &[], &[]).unwrap().shapes.len()
    }

    #[test]
    fn two_digits_in_a_row_are_letters() {
        assert_eq!(found(&digits(0.0)), 2);
    }

    #[test]
    fn a_sign_in_two_strokes_is_one_and_what_touches_a_longer_line_is_none() {
        let mut all = digits(0.0);
        all.push(stroke(&[[10.0, 15.0], [13.0, 15.0]]));
        let lines: Vec<&[Point]> = all.iter().map(|s| &s.points[..]).collect();
        assert_eq!(groups(&lines, &[]).unwrap().len(), 2);
        let line = vec![[-50.0, 20.0], [5.0, 20.0]];
        let free = groups(&lines, &[line]).unwrap().into_iter();
        let free: Vec<Vec<usize>> = free.filter(|g| !g.is_held).map(|g| g.of).collect();
        assert_eq!(free, [[1, 2]]);
    }

    #[test]
    fn signs_by_two_pens_are_none() {
        let mut all = digits(0.0);
        all[1].pen.width = 1.0;
        assert_eq!(found(&all), 0);
    }

    #[test]
    fn a_line_with_many_places_needs_few() {
        let round: Vec<Point> = (0..=64)
            .map(|n| f64::from(n) * PI / 32.0)
            .map(|a| [5.0 * a.cos(), 5.0 * a.sin()])
            .collect();
        assert!((8..24).contains(&plain(&round, 0.1).len()));
        assert_eq!(plain(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 0.1).len(), 2);
    }
}
