//! The curves at which a hole ends in a slanted face or in another hole (#373). A drawing may show such a curve as it is, draw it
//! in a simple way, or leave it out. So a line of the sheet may lie on one or stand for it, and none has to be there. A straight
//! edge is never one of them: that one has to be on the sheet as before.
//! Provenance: original code; plane geometry.

use super::look::{Built, NEAR, pair};
use super::page::{Arc, Line, P, bounds, dist};
use super::sheet::Lines;
use serde_json::Value;

/// One curve in one view, from one side of its round to the other one, in points of the page.
pub struct Bend {
    pub seen: bool,
    pub points: Vec<P>,
}

impl Bend {
    pub(super) fn new(seen: bool, path: &Value, place: impl Fn(P) -> P) -> Option<Self> {
        let mut points = Vec::new();
        for step in path.as_array()? {
            if points.is_empty() {
                points.push(place(pair(step.get("a")?)?));
            }
            points.push(place(pair(step.get("b")?)?));
        }
        (points.len() > 1).then_some(Bend { seen, points })
    }

    fn ends(&self) -> Line {
        (self.points[0], self.points[self.points.len() - 1])
    }

    /// Whether this arc stands for it: from end to end, and no farther out than the curve is.
    fn is_drawn_as(&self, c: &Arc) -> bool {
        let ([p, q], (a, b)) = (c.ends(), self.ends());
        let same = dist(p, a).max(dist(q, b)) < NEAR || dist(p, b).max(dist(q, a)) < NEAR;
        let [x0, y0, x1, y1] = bounds(&self.points);
        let inside =
            |p: P| x0 - NEAR < p[0] && p[0] < x1 + NEAR && y0 - NEAR < p[1] && p[1] < y1 + NEAR;
        same && c.pieces().iter().all(|l| inside(l.0))
    }
}

/// What the sheet may have for the curves of this view: each as it is, the straight way between its ends, and those arcs of
/// `lines` that stand for one. Where a curve is hidden, a full line for it is wrong.
pub fn curves(part: &Built, lines: &Lines, seen: bool) -> Lines {
    let mine: Vec<&Bend> = part.bends.iter().filter(|b| b.seen || !seen).collect();
    let mut out = Lines::default();
    for bend in &mine {
        // Two places in one spot of the page are no line.
        let ways = bend.points.windows(2).map(|p| (p[0], p[1]));
        let ways = ways.chain([bend.ends()]);
        out.lines.extend(ways.filter(|l| dist(l.0, l.1) > 1e-6));
    }
    let simple = |c: &&Arc| mine.iter().any(|b| b.is_drawn_as(c));
    out.arcs.extend(lines.arcs.iter().filter(simple).copied());
    out
}
