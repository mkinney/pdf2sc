//! The arrow heads of a sheet that is drawn with one pen (#312), from its lines and filled shapes alone: a filled one with three
//! corners, an open one of two short lines that meet at the tip, and a slash across the place where two lines cross. Each counts
//! only with its line: one that runs into its back, or two that cross under the slash. No size is looked at.
//! Provenance: original code; plane geometry, and the usual forms of an arrow head: long, narrow, and with its line behind it.

use crate::one_pen::{AT, Line, SAME_WAY, cross, dot, minus, off, way_of};
use crate::shapes::{Arc, Point, distance};
use crate::size_lines::has_round_shaft;

/// Points: a head is so long. Those of a large sheet that was printed small are longer than the usual 3 mm.
const LONG: [f64; 2] = [2.0, 24.0];
/// Its base is so wide, as a share of its length. The point of a drill, of 118 degrees, is much wider.
const WIDE: [f64; 2] = [0.05, 0.75];
/// Its two sides are equally long, but for this share.
const EVEN: f64 = 0.2;
/// Points: a slash is so long.
const SLASH: [f64; 2] = [3.0, 16.0];
/// The sine of the angle between a slash and each line under it: about 25 to 65 degrees.
const ASLANT: [f64; 2] = [0.42, 0.91];
/// More heads than this are a pattern.
const MOST: usize = 3000;

pub(crate) struct Head {
    pub tip: Point,
    /// From the tip into the head. Of a slash: along it.
    pub way: Point,
    pub long: f64,
    pub slash: bool,
    /// It is a filled shape: then a short piece of line behind it is enough.
    pub filled: bool,
    /// Its own lines among those of the pen.
    pub own: Vec<usize>,
    /// A slash in a pen of its own: which of the `ticks`.
    pub tick: Option<usize>,
}

impl Head {
    /// How far from the tip its line has to go on at least.
    pub fn behind(&self) -> f64 {
        if self.filled {
            self.long + 0.3
        } else {
            1.5 * self.long
        }
    }
}

fn middle(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// A head with its tip here and the two other corners there, when it has the form of one.
fn of_corners(tip: Point, p: Point, q: Point, own: Vec<usize>) -> Option<Head> {
    let (a, b, wide) = (distance(tip, p), distance(tip, q), distance(p, q));
    let foot = middle(p, q);
    let long = distance(tip, foot);
    let is = (LONG[0]..=LONG[1]).contains(&long)
        && (a - b).abs() < EVEN * a.max(b)
        && (WIDE[0] * long..=WIDE[1] * long).contains(&wide);
    is.then(|| Head {
        tip,
        way: way_of([tip, foot]),
        long,
        slash: false,
        filled: own.is_empty(),
        own,
        tick: None,
    })
}

/// Whether a line runs into the back of the head or through all of it, and on behind it.
fn has_shaft(head: &Head, lines: &[Line]) -> bool {
    lines.iter().enumerate().any(|(i, line)| {
        let s = line.map(|p| dot(minus(p, head.tip), head.way));
        let beside = line.map(|p| cross(minus(p, head.tip), head.way).abs());
        !head.own.contains(&i)
            && cross(way_of(*line), head.way).abs() < SAME_WAY
            && beside[0].max(beside[1]) < AT
            && s[0].min(s[1]) < head.long + 1.0
            && s[0].max(s[1]) > head.behind()
    })
}

/// The corners of a filled shape, each once.
fn corners(shape: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in shape {
        if !out.iter().any(|q| distance(*p, *q) < 0.05) {
            out.push(*p);
        }
    }
    out
}

fn filled(fills: &[Vec<Point>]) -> impl Iterator<Item = Head> {
    fills.iter().filter_map(|shape| {
        if shape.len() > 6 {
            return None;
        }
        let &[a, b, c] = corners(shape).as_slice() else {
            return None;
        };
        // The base is its shortest side.
        let turns = [(a, b, c), (b, c, a), (c, a, b)];
        let shortest = |t: &&(Point, Point, Point)| distance(t.1, t.2);
        let (tip, p, q) = *turns
            .iter()
            .min_by(|x, y| shortest(x).total_cmp(&shortest(y)))?;
        of_corners(tip, p, q, Vec::new())
    })
}

/// Two short lines that meet at one end.
fn open(lines: &[Line]) -> Vec<Head> {
    let short = |l: &Line| (LONG[0]..=1.1 * LONG[1]).contains(&distance(l[0], l[1]));
    // Each end of each short line, by its place from left to right.
    let mut ends: Vec<(Point, Point, usize)> = Vec::new();
    for (i, l) in lines.iter().enumerate().filter(|(_, l)| short(l)) {
        ends.push((l[0], l[1], i));
        ends.push((l[1], l[0], i));
    }
    ends.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut out = Vec::new();
    for (n, (tip, p, i)) in ends.iter().enumerate() {
        let near = ends[n + 1..]
            .iter()
            .take_while(|e| e.0[0] - tip[0] < AT / 2.0);
        for (other, q, j) in near {
            if i == j || distance(*tip, *other) > AT / 2.0 || out.len() >= MOST {
                continue;
            }
            // The line across its base, when it has one.
            let across = |l: &Line| {
                (distance(l[0], *p) < AT && distance(l[1], *q) < AT)
                    || (distance(l[0], *q) < AT && distance(l[1], *p) < AT)
            };
            let base = lines.iter().position(across);
            let own = [Some(*i), Some(*j), base].into_iter().flatten().collect();
            out.extend(of_corners(*tip, *p, *q, own));
        }
    }
    out
}

/// A short line aslant across the place where two longer lines cross, or where a line meets a round. `ticks`: the short lines of
/// other pens: many sheets draw the slash with a pen of its own, and too many of its length are a pattern, not slashes. `rounds`: the
/// middle and the radius of each round on the page.
fn slashes(lines: &[Line], ticks: &[Line], rounds: &[(Point, f64)]) -> Vec<Head> {
    let mut out = Vec::new();
    let is_long = |l: &&Line| (SLASH[0]..=SLASH[1]).contains(&distance(l[0], l[1]));
    let few = ticks.iter().filter(is_long).count() <= MOST;
    let ticks = if few { ticks } else { &[] };
    let own = lines.iter().enumerate().map(|(i, l)| (Some(i), None, l));
    let other = ticks.iter().enumerate().map(|(t, l)| (None, Some(t), l));
    for (i, tick, slash) in own.chain(other) {
        let long = distance(slash[0], slash[1]);
        if !is_long(&slash) || out.len() >= MOST {
            continue;
        }
        let (at, way) = (middle(slash[0], slash[1]), way_of(*slash));
        let under: Vec<Point> = lines
            .iter()
            .enumerate()
            .filter(|(j, l)| {
                let aslant = cross(way_of(**l), way).abs();
                Some(*j) != i
                    && distance(l[0], l[1]) > 1.5 * long
                    && off(at, **l) < AT
                    && (ASLANT[0]..=ASLANT[1]).contains(&aslant)
            })
            .map(|(_, l)| way_of(*l))
            .collect();
        let cross_each_other = under
            .iter()
            .any(|a| under.iter().any(|b| cross(*a, *b).abs() > 0.5));
        let at_round = |(c, r): &(Point, f64)| (distance(*c, at) - r).abs() < AT;
        if cross_each_other || (!under.is_empty() && rounds.iter().any(at_round)) {
            out.push(Head {
                tip: at,
                way,
                long: long / 2.0,
                slash: true,
                filled: false,
                own: i.into_iter().collect(),
                tick,
            });
        }
    }
    out
}

/// The arrow heads among the lines of one pen and the filled shapes of the page.
pub(crate) fn heads(
    lines: &[Line],
    ticks: &[Line],
    arcs: &[&Arc],
    fills: &[Vec<Point>],
) -> Vec<Head> {
    let pointed = filled(fills).chain(open(lines));
    let is = |h: &Head| has_shaft(h, lines) || arcs.iter().any(|arc| has_round_shaft(h, arc));
    let mut out: Vec<Head> = pointed.filter(is).collect();
    let rounds: Vec<(Point, f64)> = arcs.iter().map(|a| (a.centre, a.radius)).collect();
    out.extend(slashes(lines, ticks, &rounds));
    out.truncate(MOST);
    out
}

/// Does this line end at both of its ends where another one ends that goes elsewhere? So does a side of an outline. A dimension line
/// ends on its extension lines, and they go on a little.
fn is_side(line: &Line, lines: &[Line]) -> bool {
    line.iter().all(|end| {
        lines.iter().any(|other| {
            let meets = other.iter().any(|e| distance(*e, *end) < AT);
            meets && cross(way_of(*line), way_of(*other)).abs() > SAME_WAY
        })
    })
}

/// Without the corners of an outline that look like a filled head on a picture: the ink of two edges runs together there. Such a head lies
/// along a side of the outline with its tip at the corner, and is the only one on it.
pub(crate) fn without_corners(heads: Vec<Head>, lines: &[Line]) -> Vec<Head> {
    let is_on = |h: &Head, line: &Line| {
        !h.slash && off(h.tip, *line) < AT && cross(way_of(*line), h.way).abs() < SAME_WAY
    };
    let is_corner = |h: &Head| {
        h.filled
            && lines.iter().any(|line| {
                is_on(h, line)
                    && line.iter().any(|end| distance(*end, h.tip) < AT)
                    && heads.iter().filter(|o| is_on(o, line)).count() == 1
                    && is_side(line, lines)
            })
    };
    let keep: Vec<bool> = heads.iter().map(|h| !is_corner(h)).collect();
    let all = heads.into_iter().zip(keep);
    all.filter(|(_, keep)| *keep).map(|(h, _)| h).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_corner_of_an_outline_is_no_head() {
        let (a, b, c, d) = ([0.0, 0.0], [130.0, 0.0], [130.0, 100.0], [0.0, 100.0]);
        let outline = [[a, b], [b, c], [c, d], [d, a]];
        let dark = vec![b, [121.0, 1.5], [121.0, -1.5]];
        let left = |lines: &[Line], fills: &[Vec<Point>]| {
            let all = heads(lines, &[], &[], fills);
            assert_eq!(all.len(), fills.len());
            without_corners(all, lines).len()
        };
        assert_eq!(left(&outline, std::slice::from_ref(&dark)), 0);
        // With a head at each end it is a dimension line, also between extension lines that end at it.
        let other = vec![a, [9.0, 1.5], [9.0, -1.5]];
        assert_eq!(left(&outline, &[dark.clone(), other]), 2);
        // Extension lines go on behind the dimension line.
        let size = [[a, b], [[130.0, -5.0], c], [[0.0, -5.0], d]];
        assert_eq!(left(&size, &[dark]), 1);
    }

    /// An open head at (100, 50) with its line to the right, so long, and an edge that it points at.
    fn arrow(behind: f64) -> Vec<Line> {
        let (tip, p, q) = ([100.0, 50.0], [107.0, 48.8], [107.0, 51.2]);
        vec![
            [tip, p],
            [tip, q],
            [tip, [100.0 + behind, 50.0]],
            [[100.0, 20.0], [100.0, 90.0]],
        ]
    }

    #[test]
    fn two_short_lines_with_a_line_behind_them_are_a_head() {
        let all = heads(&arrow(40.0), &[], &[], &[]);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].tip, [100.0, 50.0]);
        assert!(all[0].way[0] > 0.99 && !all[0].slash);
    }

    #[test]
    fn a_small_point_without_a_line_behind_it_is_no_head() {
        assert!(heads(&arrow(5.0), &[], &[], &[]).is_empty());
    }

    #[test]
    fn a_filled_shape_with_three_corners_and_its_line_is_a_head() {
        let fill = vec![[100.0, 50.0], [108.0, 48.6], [108.0, 51.4], [100.0, 50.0]];
        let lines = vec![[[108.0, 50.0], [160.0, 50.0]]];
        let all = heads(&lines, &[], &[], std::slice::from_ref(&fill));
        assert_eq!(all.len(), 1);
        assert!((all[0].long - 8.0).abs() < 1e-9);
        // The point of a drill is much wider.
        let drill = vec![[100.0, 50.0], [103.0, 45.0], [103.0, 55.0]];
        assert!(heads(&lines, &[], &[], &[drill]).is_empty());
    }

    #[test]
    fn a_slash_counts_where_two_lines_cross_under_it() {
        let cross = vec![
            [[96.0, 54.0], [104.0, 46.0]],
            [[60.0, 50.0], [100.0, 50.0]],
            [[100.0, 20.0], [100.0, 56.0]],
        ];
        let all = heads(&cross, &[], &[], &[]);
        assert_eq!(all.len(), 1);
        assert!(all[0].slash);
        // The slanted end of a part has no second line under its middle.
        assert!(heads(&cross[..2], &[], &[], &[]).is_empty());
        // The slash can have a pen of its own, and a leader ends with one at its round.
        let all = heads(&cross[1..], &cross[..1], &[], &[]);
        assert!(all.len() == 1 && all[0].own.is_empty());
        let pattern = vec![cross[0]; MOST + 1];
        assert!(heads(&cross[1..], &pattern, &[], &[]).is_empty());
        let round = Arc {
            centre: [120.0, 50.0],
            radius: 20.0,
            from: 0.0,
            sweep: std::f64::consts::TAU,
            off: 0.0,
            flat: None,
        };
        assert_eq!(heads(&cross[1..2], &cross[..1], &[&round], &[]).len(), 1);
    }
}
