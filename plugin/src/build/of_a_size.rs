//! Whether a line or an arc is drawn for a size (#109): its dimension line, an extension line, a leader, the round line of an angle.
//! So a line of a size is no edge of a view, also where the width of the line does not say it.
//! Provenance: original code; plane geometry. Moved out of over.rs.

use super::Given;
use super::page::{Arc, Line, P, circle, dist, near};
use crate::file::Kind;

/// How far a place is from a line, and from the nearer one of its ends.
pub(super) fn from_line(p: P, (a, b): Line) -> (f64, f64) {
    let long = dist(a, b).max(1e-9);
    let [u, v] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let along = ((p[0] - a[0]) * u + (p[1] - a[1]) * v).clamp(0.0, long);
    let foot = [a[0] + along * u, a[1] + along * v];
    (dist(p, foot), dist(p, a).min(dist(p, b)))
}

/// Points: how long an arrow is, and how far an extension line goes on behind the dimension line.
pub(super) const ARROW: f64 = 10.0;

/// Whether a line is drawn for this size: its dimension line, whole or in pieces, one of its extension lines, or its
/// leader. That it only lies in line with a mark says nothing.
pub fn drawn_for(s: &Given, line: Line) -> bool {
    runs_along(s, line) || s.points.iter().any(|p| ends_at(*p, line))
}

/// The dimension line of a diameter that is measured from side to side, and the extension line at its other end: the first of its
/// marks is the tip of one arrow, and the other arrow stands across the round.
pub fn across_round(s: &Given, line: Line) -> bool {
    let round = circle(&s.points).filter(|_| s.kind == Kind::Diameter);
    round.is_some_and(|(at, _)| {
        let one = s.points[0];
        let other = [2.0 * at[0] - one[0], 2.0 * at[1] - one[1]];
        is_between(one, other, line) || ends_at(other, line)
    })
}

/// A side of an angle, or the dimension line of a length.
pub(super) fn runs_along(s: &Given, line: Line) -> bool {
    match (s.kind, s.points.as_slice()) {
        (Kind::Angle, &[corner, p, q]) => {
            // Its two sides run from the corner to behind its round line.
            let on = |e: P| {
                let far = |p: P| [2.0 * p[0] - corner[0], 2.0 * p[1] - corner[1]];
                let [one, other] = [p, q].map(|p| from_line(e, (corner, far(p))).0);
                one.min(other) < 1.0
            };
            on(line.0) && on(line.1)
        }
        (Kind::Length, &[p, q]) => is_between(p, q, line),
        _ => false,
    }
}

/// Between two marks; or behind one of them, with an arrow that points inward.
pub(super) fn is_between(p: P, q: P, line: Line) -> bool {
    let k = usize::from(near(p[1], q[1], 0.3));
    let off = [line.0, line.1].map(|e| from_line(e, (p, q)).0);
    if (0..2).all(|k| !near(p[k], q[k], 0.3)) {
        return off[0].max(off[1]) < 1.0;
    }
    let level = near(line.0[k], p[k], 1.0) && near(line.1[k], p[k], 1.0);
    level && (off[0].max(off[1]) < 1.0 || off[0].min(off[1]) < ARROW)
}

pub(super) fn ends_at(mark: P, line: Line) -> bool {
    let (off, end) = from_line(mark, line);
    off < 1.0 && end < ARROW
}

/// Whether an arc goes on along the round that this size stands at, to its arrow; or is the round line of an angle.
pub fn goes_on(s: &Given, c: &Arc) -> bool {
    if let (Kind::Angle, &[corner, p, _]) = (s.kind, s.points.as_slice()) {
        return dist(corner, c.centre) < 1.0 && near(dist(corner, p), c.radius, 1.0);
    }
    s.kind == Kind::Radius
        && !c.whole()
        && circle(&s.points)
            .is_some_and(|(at, r)| dist(at, c.centre) < 1.0 && near(r, c.radius, 1.0))
}
