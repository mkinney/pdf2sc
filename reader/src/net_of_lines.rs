//! The lines of one pen as a net: cut where they meet, and which pieces go around something. A piece that hangs on the others by one
//! end only, or on nothing, closes no shape (#360).
//! Provenance: original code; plane geometry, and the core of a graph: ends that lead nowhere are taken away until none is left.

use crate::shapes::{Arc, Point, distance};
use std::f64::consts::TAU;

/// [left, top, right, bottom]
pub(crate) type Bounds = [f64; 4];
pub(crate) const NOTHING: Bounds = [
    f64::INFINITY,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
];

pub(crate) fn wider(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// A line or an arc.
#[derive(Clone, Debug)]
pub(crate) enum Curve {
    Line([Point; 2]),
    Arc(Arc),
}

/// A piece of a curve between two places where something meets it.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    /// Of which curve, by its number, and from where to where on it, from 0 to 1.
    pub of: usize,
    pub from: f64,
    pub to: f64,
    /// It is a part of a closed shape.
    pub closes: bool,
    /// Which pieces it is joined with: those with the same number.
    pub heap: usize,
    pub bounds: Bounds,
    nodes: [usize; 2],
}

impl Curve {
    pub fn at(&self, t: f64) -> Point {
        match self {
            Curve::Line([a, b]) => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])],
            Curve::Arc(c) => {
                let angle = c.from + t * c.sweep;
                [
                    c.centre[0] + c.radius * angle.cos(),
                    c.centre[1] + c.radius * angle.sin(),
                ]
            }
        }
    }

    pub fn long(&self) -> f64 {
        match self {
            Curve::Line([a, b]) => distance(*a, *b),
            Curve::Arc(c) => c.radius * c.sweep,
        }
    }

    fn is_whole(&self) -> bool {
        matches!(self, Curve::Arc(c) if c.sweep > TAU - 0.02)
    }

    /// The box of the piece between two places.
    fn bounds(&self, from: f64, to: f64) -> Bounds {
        let steps = if matches!(self, Curve::Line(_)) {
            1
        } else {
            24
        };
        let at = |i: usize| self.at(from + (to - from) * i as f64 / steps as f64);
        let one = |p: Point| [p[0], p[1], p[0], p[1]];
        (0..=steps).map(|i| one(at(i))).fold(NOTHING, wider)
    }

    /// Where on it the place nearest to `p` is, and how far off that is.
    pub fn nearest(&self, p: Point) -> (f64, f64) {
        let t = match self {
            Curve::Line([a, b]) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                let long = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / long).clamp(0.0, 1.0)
            }
            Curve::Arc(c) => {
                let turn = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]) - c.from;
                let turn = turn.rem_euclid(TAU);
                if turn <= c.sweep {
                    turn / c.sweep
                } else if turn - c.sweep < TAU - turn {
                    1.0
                } else {
                    0.0
                }
            }
        };
        (t, distance(self.at(t), p))
    }

    /// Where two curves cross.
    fn crossings(&self, other: &Curve) -> Vec<Point> {
        match (self, other) {
            (Curve::Line([a, b]), Curve::Line([c, d])) => {
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
                let cross = u[0] * v[1] - u[1] * v[0];
                if cross.abs() < 1e-9 {
                    return Vec::new();
                }
                let w = [c[0] - a[0], c[1] - a[1]];
                let t = (w[0] * v[1] - w[1] * v[0]) / cross;
                let s = (w[0] * u[1] - w[1] * u[0]) / cross;
                let on = |n: f64| (0.0..=1.0).contains(&n);
                if on(t) && on(s) {
                    vec![self.at(t)]
                } else {
                    Vec::new()
                }
            }
            (Curve::Line([a, b]), Curve::Arc(c)) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                let f = [a[0] - c.centre[0], a[1] - c.centre[1]];
                let long = d[0] * d[0] + d[1] * d[1];
                let half = f[0] * d[0] + f[1] * d[1];
                let rest = half * half - long * (f[0] * f[0] + f[1] * f[1] - c.radius * c.radius);
                if long < 1e-12 || rest < 0.0 {
                    return Vec::new();
                }
                let ts = [-1.0, 1.0].map(|s| (-half + s * rest.sqrt()) / long);
                let on = |t: &f64| (0.0..=1.0).contains(t) && other.nearest(self.at(*t)).1 < 1e-6;
                ts.iter().filter(|t| on(t)).map(|t| self.at(*t)).collect()
            }
            (Curve::Arc(_), Curve::Line(_)) => other.crossings(self),
            // Two rounds that only touch have an end there, or stand in the box of the larger one.
            (Curve::Arc(_), Curve::Arc(_)) => Vec::new(),
        }
    }
}

/// Cuts all curves where they meet and says which pieces close a shape. `join`: so near two places are one, as wide as the ink is.
pub(crate) fn net(curves: &[Curve], join: f64) -> Vec<Piece> {
    let mut nodes: Vec<Point> = Vec::new();
    let mut node = |p: Point| {
        nodes
            .iter()
            .position(|q| distance(*q, p) < join)
            .unwrap_or_else(|| {
                nodes.push(p);
                nodes.len() - 1
            })
    };
    let mut out: Vec<Piece> = Vec::new();
    for (i, curve) in curves.iter().enumerate() {
        let mut cuts = if curve.is_whole() {
            Vec::new()
        } else {
            vec![0.0, 1.0]
        };
        let others = curves.iter().enumerate().filter(|(k, _)| *k != i);
        for (_, other) in others {
            let ends = [other.at(0.0), other.at(1.0)];
            let ends = ends.into_iter().filter(|_| !other.is_whole());
            for p in ends.chain(curve.crossings(other)) {
                let (t, off) = curve.nearest(p);
                if off < join {
                    cuts.push(t);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        let long = curve.long().max(1e-9);
        let mut kept: Vec<f64> = Vec::new();
        for t in cuts {
            match kept.last() {
                Some(last) if (t - last) * long < join => {
                    // The end of a curve is its end, whatever meets it shortly before.
                    if t == 1.0 && kept.len() > 1 {
                        kept.pop();
                        kept.push(1.0);
                    }
                }
                _ => kept.push(t),
            }
        }
        let mut add = |from: f64, to: f64, whole: bool| {
            let a = node(curve.at(from));
            let b = if whole { a } else { node(curve.at(to)) };
            out.push(Piece {
                of: i,
                from,
                to,
                closes: true,
                heap: 0,
                bounds: curve.bounds(from, to),
                nodes: [a, b],
            });
        };
        if curve.is_whole() {
            // What meets a circle is joined with it, and no cut opens it.
            add(0.0, 1.0, true);
        } else if kept.len() < 2 {
            add(0.0, 1.0, false);
        } else {
            for pair in kept.windows(2) {
                add(pair[0], pair[1], false);
            }
        }
    }
    let mut same: Vec<usize> = (0..nodes.len()).collect();
    join_whole_rounds(curves, &out, &nodes, join, &mut same);
    let round = |i: usize| curves[i].is_whole();
    core(&mut out, &round, &same);
    heaps(&mut out, nodes.len(), &same);
    out
}

/// A place on a whole circle is a place of that circle, wherever it is.
fn join_whole_rounds(
    curves: &[Curve],
    all: &[Piece],
    nodes: &[Point],
    join: f64,
    same: &mut [usize],
) {
    for piece in all.iter().filter(|p| curves[p.of].is_whole()) {
        for (n, p) in nodes.iter().enumerate() {
            if curves[piece.of].nearest(*p).1 < join {
                same[n] = piece.nodes[0];
            }
        }
    }
}

/// Takes away what ends at nothing until each end that is left meets another piece.
fn core(all: &mut [Piece], round: &dyn Fn(usize) -> bool, same: &[usize]) {
    loop {
        let mut meets = vec![0_usize; same.len()];
        for p in all.iter().filter(|p| p.closes) {
            for n in p.nodes {
                meets[same[n]] += 1;
            }
        }
        let mut changed = false;
        for p in all.iter_mut().filter(|p| p.closes) {
            let is_loose = p.nodes.iter().any(|n| meets[same[*n]] < 2);
            // A short piece between two places that are one is no shape.
            let is_dot = !round(p.of) && p.nodes[0] == p.nodes[1];
            if !round(p.of) && (is_loose || is_dot) {
                p.closes = false;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

/// Gives the pieces that hang together one number.
fn heaps(all: &mut [Piece], nodes: usize, same: &[usize]) {
    let mut of: Vec<usize> = (0..nodes).collect();
    fn top(of: &mut [usize], mut n: usize) -> usize {
        while of[n] != n {
            of[n] = of[of[n]];
            n = of[n];
        }
        n
    }
    for (n, other) in same.iter().enumerate() {
        let (a, b) = (top(&mut of, n), top(&mut of, *other));
        of[a] = b;
    }
    for p in all.iter() {
        let (a, b) = (top(&mut of, p.nodes[0]), top(&mut of, p.nodes[1]));
        of[a] = b;
    }
    for p in all.iter_mut() {
        p.heap = top(&mut of, p.nodes[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: Point, b: Point) -> Curve {
        Curve::Line([a, b])
    }

    fn square() -> Vec<Curve> {
        vec![
            line([0.0, 0.0], [100.0, 0.0]),
            line([100.0, 0.0], [100.0, 50.0]),
            line([100.0, 50.0], [0.0, 50.0]),
            line([0.0, 50.0], [0.0, 0.0]),
        ]
    }

    #[test]
    fn a_stub_beyond_an_edge_closes_nothing_and_the_rest_of_its_line_does() {
        let mut all = square();
        // One line from the left of the square to its right side, as an edge and its extension line in one stroke.
        all.push(line([-30.0, 20.0], [100.0, 20.0]));
        let pieces = net(&all, 1.0);
        let its: Vec<&Piece> = pieces.iter().filter(|p| p.of == 4).collect();
        assert_eq!(its.len(), 2);
        assert!(!its[0].closes && its[1].closes, "{its:?}");
        assert!(pieces.iter().all(|p| p.heap == pieces[0].heap));
    }

    #[test]
    fn a_chain_that_leads_nowhere_goes_whole_and_a_circle_stays() {
        let mut all = square();
        all.push(line([100.0, 0.0], [130.0, -20.0]));
        all.push(line([130.0, -20.0], [160.0, -20.0]));
        all.push(Curve::Arc(Arc {
            centre: [300.0, 25.0],
            radius: 10.0,
            from: 0.0,
            sweep: TAU,
            off: 0.0,
            flat: None,
        }));
        let pieces = net(&all, 1.0);
        let closes = |of: usize| pieces.iter().filter(|p| p.of == of).all(|p| p.closes);
        assert!(!closes(4) && !closes(5) && closes(6));
        assert_ne!(pieces[0].heap, pieces[pieces.len() - 1].heap);
    }

    #[test]
    fn a_line_that_ends_on_a_circle_hangs_on_it() {
        let round = Curve::Arc(Arc {
            centre: [0.0, 0.0],
            radius: 20.0,
            from: 0.0,
            sweep: TAU,
            off: 0.0,
            flat: None,
        });
        let pieces = net(&[round, line([0.0, 20.0], [0.0, 60.0])], 1.0);
        assert_eq!(pieces[0].heap, pieces[1].heap);
        assert!(pieces[0].closes && !pieces[1].closes);
    }
}
