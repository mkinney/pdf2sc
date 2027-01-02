//! Whether the lines of one picture lie on those of another one, over their whole length (look.rs).
//! Provenance: original code; plane geometry. The rules of tools/roundtrip/looks.py.

use super::look::{NEAR, steps};
use super::page::{Arc, Line, P, dist};
use super::sheet::Lines;
use std::f64::consts::TAU;

/// How far a point is from a straight line with two ends.
fn beside(p: P, (a, b): &Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = way[0] * way[0] + way[1] * way[1];
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn on_arc(p: P, c: &Arc) -> bool {
    let slack = NEAR / c.radius;
    let angle = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]);
    c.whole() || (angle - c.from + slack).rem_euclid(TAU) < c.sweep + 2.0 * slack
}

impl Lines {
    pub fn has(&self, p: P) -> bool {
        self.lines.iter().any(|l| beside(p, l) < NEAR)
            || self
                .arcs
                .iter()
                .any(|c| (dist(p, c.centre) - c.radius).abs() < NEAR && on_arc(p, c))
    }

    /// Whether all places on these lines, but none near an end, are on one of the others.
    pub fn all_on(&self, others: &[&Lines]) -> bool {
        let on = |p: P| others.iter().any(|o| o.has(p));
        let straight = |(a, b): &Line| {
            let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            steps(dist(*a, *b)).into_iter().all(|t| on(at(t)))
        };
        let round = |c: &Arc| {
            let all = steps(c.radius * c.sweep).into_iter();
            all.map(|t| c.at(c.sweep * t)).all(on)
        };
        self.lines.iter().all(straight) && self.arcs.iter().all(round)
    }
}
