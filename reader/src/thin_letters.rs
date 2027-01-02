//! Letters that are drawn with single strokes (#492): strokes that touch are one sign, and a sign that stands in a row of letters
//! (thin_rows.rs) goes on as the shape that a pen leaves which the net knows. From there on it is read as a letter that is a filled shape.
//! What touches a longer line is of the drawing: a tick, an arrow, a hatching, a centre mark, the sign of a surface.
//! Provenance: original code; plane geometry.

use crate::shape::{LARGEST, Shape, area_of};
use crate::shapes::{Point, distance};
use crate::thin::Stroke;
use crate::thin_rows::{Form, Kind, rows};
use std::f64::consts::PI;

/// Points: strokes that are nearer touch. The places of a file are rounded.
const TOUCH: f64 = 0.15;
/// More work than this is no drawing: a file is hostile input.
const MOST_WORK: usize = 40_000_000;
/// Of the height of a capital: how wide the pen is that the net knows best, and so far a corner of a round may lie beside it.
const PEN: f64 = 0.12;
/// The same for a point.
const DOT: f64 = 0.15;
const FINE: f64 = 0.012;
/// Of its length: a stroke that bends less is a straight one.
const STRAIGHT: f64 = 0.05;

/// How far a place is from a line.
fn off(p: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x * x + y * y;
    let t = if long > 0.0 {
        (((p[0] - a[0]) * x + (p[1] - a[1]) * y) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    distance(p, [a[0] + t * x, a[1] + t * y])
}

fn side(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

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

/// The strokes of each sign, by their number. Without those that touch one of the `others`. None: that is too much work.
fn groups(strokes: &[Stroke], others: &[Vec<Point>]) -> Option<Vec<Vec<usize>>> {
    let mut all: Vec<([f64; 4], usize)> = (strokes.iter().enumerate())
        .map(|(i, s)| (area_of(s.points.iter()), i))
        .collect();
    all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut of: Vec<usize> = (0..strokes.len()).collect();
    let mut work = 0;
    for (at, (a, i)) in all.iter().enumerate() {
        let next = all[at + 1..].iter();
        for (b, k) in next.take_while(|(b, _)| b[0] < a[2] + TOUCH) {
            work += 1;
            let (x, y) = (first(&mut of, *i), first(&mut of, *k));
            if x != y
                && is_near(a, b)
                && do_touch(&strokes[*i].points, &strokes[*k].points, &mut work)
            {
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
                is_held[group] = do_touch(other, &strokes[*i].points, &mut work);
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
    let free = out.filter(|(group, is_held)| !is_held && !group.is_empty());
    Some(free.map(|(group, _)| group).collect())
}

/// Is this one straight line?
fn is_straight(points: &[Point]) -> bool {
    let Some((a, b)) = points.first().zip(points.last()) else {
        return true;
    };
    let long = distance(*a, *b);
    points.iter().all(|p| off(*p, *a, *b) <= STRAIGHT * long)
}

/// Is this one closed line without a dent: a round, or a box?
fn is_ring(points: &[Point]) -> bool {
    let ends = points.first().zip(points.last());
    if !ends.is_some_and(|(a, b)| distance(*a, *b) < TOUCH) {
        return false;
    }
    let turns = points.windows(3).map(|w| side(w[0], w[1], w[2]));
    let (left, right) = turns.fold((0.0_f64, 0.0_f64), |(l, r), t| (l.max(t), r.max(-t)));
    left.min(right) < 0.02 * left.max(right)
}

fn kind(group: &[usize], strokes: &[Stroke]) -> Kind {
    match group {
        [one] if is_straight(&strokes[*one].points) => Kind::Plain,
        [one] if is_ring(&strokes[*one].points) => Kind::Ring,
        _ => Kind::Letter,
    }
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

/// The letters among these strokes as shapes. `others`: the other lines of the page.
pub(crate) fn letters(strokes: &[Stroke], others: &[Vec<Point>]) -> Vec<Shape> {
    let Some(mut groups) = groups(strokes, others) else {
        return Vec::new();
    };
    let is_small = |group: &Vec<usize>| {
        let [x0, y0, x1, y1] = area_of(group.iter().flat_map(|i| &strokes[*i].points));
        // One letter is drawn by one pen.
        let is_one = group
            .iter()
            .all(|i| strokes[*i].pen == strokes[group[0]].pen);
        is_one && (x1 - x0).max(y1 - y0) <= LARGEST
    };
    groups.retain(is_small);
    let forms: Vec<Form> = (groups.iter())
        .map(|group| Form {
            lines: group.iter().map(|i| &strokes[*i].points[..]).collect(),
            pen: &strokes[group[0]].pen,
            kind: kind(group, strokes),
        })
        .collect();
    // A dimension line can be as short as a letter is high.
    let straight = strokes.iter().filter(|s| is_straight(&s.points));
    let straight = straight.filter_map(|s| Some(vec![*s.points.first()?, *s.points.last()?]));
    let lines: Vec<Vec<Point>> = others.iter().cloned().chain(straight).collect();
    let found = rows(&forms, &lines);
    (found.into_iter())
        .map(|one| {
            let own = groups[one.form].iter().map(|i| &strokes[*i]);
            let rings = own.clone().flat_map(|s| {
                // Of a point the pen leaves one place.
                match one.point {
                    Some(p) => drawn(&[p, p], one.cap, DOT),
                    None => drawn(&s.points, one.cap, PEN),
                }
            });
            let lines = own.clone().flat_map(|s| s.lines.iter().cloned());
            let arcs = own.clone().flat_map(|s| s.arcs.iter().copied());
            Shape::of_strokes(rings.collect(), one.turned, lines.collect(), arcs.collect())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pen::Pen;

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

    #[test]
    fn two_digits_in_a_row_are_letters() {
        assert_eq!(letters(&digits(0.0), &[]).len(), 2);
    }

    #[test]
    fn a_sign_in_two_strokes_is_one_and_what_touches_a_longer_line_is_none() {
        let mut all = digits(0.0);
        all.push(stroke(&[[10.0, 15.0], [13.0, 15.0]]));
        assert_eq!(groups(&all, &[]).unwrap().len(), 2);
        let line = vec![[-50.0, 20.0], [5.0, 20.0]];
        assert_eq!(groups(&all, &[line]).unwrap(), [[1, 2]]);
    }

    #[test]
    fn signs_by_two_pens_are_none() {
        let mut all = digits(0.0);
        all[1].pen.width = 1.0;
        assert!(letters(&all, &[]).is_empty());
    }

    #[test]
    fn a_line_with_many_places_needs_few() {
        let round: Vec<Point> = (0..=64)
            .map(|n| f64::from(n) * PI / 32.0)
            .map(|a| [5.0 * a.cos(), 5.0 * a.sin()])
            .collect();
        assert!(is_ring(&round));
        assert!((8..24).contains(&plain(&round, 0.1).len()));
        assert_eq!(plain(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 0.1).len(), 2);
    }
}
