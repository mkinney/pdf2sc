//! Whether a dimension line or a size of the drawing can be about something that is missing, and so speaks against what would be
//! taken for it (#201).
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::Given;
use super::page::{Arc, P, View, circle, dist, near};
use super::true_scale::mm_per_point;
use super::unplaced::EQUAL;
use crate::file::Kind;
use crate::unusable::Unusable;

/// Points: two places that are one.
pub const SAME: f64 = 0.5;
/// Points: how far a mark or the end of a line may be from the round that it is about, as in unplaced.rs.
const MARKED: f64 = 1.0;
/// By what share a round can be drawn larger or smaller than a number without a line says, when that is its size. Wide: where rounds
/// of two sizes are drawn alike, the sheet does not show it, and only the number does.
const LIKE: f64 = 0.25;
/// Heights of its letters: how far a number without a line may be from the round that it stands at.
const BESIDE: f64 = 2.0;

/// What a size that is not known has to be about, to speak against what is taken.
pub enum About {
    /// Where the hole in the middle of the view is.
    Middle,
    /// A length along one axis of the part, in each view that shows this axis.
    Along(Vec<Run>),
    /// How large the rounds with this radius on the paper are.
    Rounds(f64),
}

/// How an axis of the part runs in a view.
pub struct Run {
    /// Along the paper's x or y.
    pub k: usize,
    /// The two ends of the view.
    pub ends: P,
    /// Where the length ends.
    pub at: f64,
}

/// The middles of the rounds of this view that are as large.
fn rounds(v: &View, radius: f64) -> impl Iterator<Item = P> {
    let like = move |a: &&Arc| near(a.radius, radius, EQUAL);
    v.arcs.iter().filter(like).map(|a| a.centre)
}

/// Whether the drawing gives with this dimension line what is missing: where the hole is, when it ends at the middle of the view; how
/// large a round is, when it goes from one side of it to the other; or a length.
pub fn is_about(l: &[P; 2], about: &About, v: &View) -> bool {
    let level = |k: usize| near(l[0][1 - k], l[1][1 - k], SAME);
    let ends_at = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, 2.0 * SAME));
    match about {
        About::Middle => (0..2).any(|k| level(k) && ends_at(k, middle(v)[k])),
        // Any place can follow from the number of a line that runs this way at a view, not only its ends.
        About::Along(all) => all.iter().any(|&Run { k, ends, at }| {
            let there = |p: &P| ends[0] - 2.0 * SAME < p[k] && p[k] < ends[1] + 2.0 * SAME;
            let runs = level(k) && !near(l[0][k], l[1][k], SAME);
            runs && (l.iter().all(there) || ends_at(k, at))
        }),
        &About::Rounds(radius) => rounds(v, radius).any(|c| {
            let side = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, MARKED));
            let beside = |k: usize| level(k) && side(k, c[k] - radius) && side(k, c[k] + radius);
            let through = [0, 1].map(|k| (l[0][k] + l[1][k]) / 2.0);
            let across = near(dist(l[0], l[1]), 2.0 * radius, MARKED) && dist(through, c) < MARKED;
            across || (0..2).any(beside)
        }),
    }
}

/// The same for a size that was seen. One without a line can stand for any place or round of its kind. A number without a sign can
/// be the size of a round too, but not of each one (`can_be_round`). An angle says neither. `by`: how many mm a point of this view is.
pub fn can_be_about(u: &Unusable, about: &About, v: &View, by: Option<f64>) -> bool {
    match (u.points.as_slice(), about) {
        _ if u.kind == Kind::Angle => false,
        ([], About::Middle | About::Along(..)) => u.kind == Kind::Length,
        ([], About::Rounds(radius)) => u.kind != Kind::Length || can_be_round(u, *radius, v, by),
        (&[p, q], _) => is_about(&[p, q], about, v),
        (points, About::Rounds(radius)) => at_round(circle(points), v, *radius),
        _ => false,
    }
}

/// Whether a size without a line has a number that is larger than the whole view: then it is neither a place nor a round in it.
pub fn too_large(u: &Unusable, v: &View, sizes: &[&Given]) -> bool {
    let whole = || mm_per_point(v, sizes).map(|by| by * dist([v.x0, v.y0], [v.x1, v.y1]));
    u.points.is_empty()
        && u.value
            .is_some_and(|mm| whole().is_some_and(|all| mm > all))
}

/// Whether a number without a sign and without a line can be the size of one of the rounds with this radius (#537): it is about as
/// large as they are drawn, or it stands at one of them. Also when nobody knows its value, its place or the scale.
fn can_be_round(u: &Unusable, radius: f64, v: &View, by: Option<f64>) -> bool {
    let (Some(mm), Some(by), Some(text)) = (u.value, by, &u.corners) else {
        return true;
    };
    let high = dist(text[0], text[3]);
    let fits = |drawn: f64| near(mm, drawn * by, LIKE * drawn * by);
    let stands_at = |c: P| from_box(c, text) - radius < BESIDE * high;
    high < SAME || fits(radius) || fits(2.0 * radius) || rounds(v, radius).any(stands_at)
}

/// How far a place is from a box, whichever way that is turned. In it: 0.
fn from_box(p: P, [a, b, _, d]: &[P; 4]) -> f64 {
    let beyond = |to: &P| {
        let long = dist(*a, *to).max(SAME);
        let along = ((p[0] - a[0]) * (to[0] - a[0]) + (p[1] - a[1]) * (to[1] - a[1])) / long;
        (-along).max(along - long).max(0.0)
    };
    beyond(b).hypot(beyond(d))
}

/// Whether the circle through the marks of a size is one of the rounds with this radius.
pub fn at_round(marked: Option<(P, f64)>, v: &View, radius: f64) -> bool {
    let is = |(c, r)| near(r, radius, MARKED) && rounds(v, radius).any(|o| dist(o, c) < MARKED);
    marked.is_some_and(is)
}

/// The two ends of the view along the paper's k.
pub fn ends(v: &View, k: usize) -> P {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

pub fn middle(v: &View) -> P {
    [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0]
}
