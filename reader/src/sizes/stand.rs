//! How well a number stands at a line, so that a bent line and a straight one can be compared by how far away they really are (#419).
//! Provenance: original code; plane geometry.

use super::bends::Bend;
use super::geometry::{along, box_of, holds, minus};
use super::pairs::Pair;
use super::run::Run;
use crate::shapes::Point;

/// In heights of the text, of which a digit has about 0.72: so far before a number its bent line can end when its end is
/// free. Sheets have up to 1.5 heights of a digit (#419).
const FAR: f64 = 1.3;

/// `score`: 0 is best. Each way to stand at a straight line has its own scores, and most are worse than that of a bent line which ends
/// just as far away. So a number that got a bent line asks the straight ones for `rival`: as well it would stand there if a bent line ended
/// so near.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub score: f64,
    pub rival: f64,
    /// At the free end of a bent line.
    pub bent: bool,
}

impl Stand {
    /// Where no bent line is compared by its distance.
    pub fn plain(score: f64) -> Self {
        Self {
            score,
            rival: score,
            bent: false,
        }
    }

    pub fn straight(score: f64, r: &Run, d: &Pair) -> Self {
        let ends = [d.from, d.to].map(|s| along(d.p, d.way, s));
        let rival = score.min(beside_end(away(r, ends) / r.size));
        Self {
            rival,
            ..Self::plain(score)
        }
    }

    pub fn worse(self, by: f64) -> Self {
        Self {
            score: self.score + by,
            rival: self.rival + by,
            ..self
        }
    }

    /// Of two ways to stand at one line the better one, and the nearer distance.
    pub fn best(self, other: Self) -> Self {
        let first = if other.score < self.score {
            other
        } else {
            self
        };
        Self {
            rival: self.rival.min(other.rival),
            ..first
        }
    }

    /// How well the same number stands at `other`, to be compared with its score here.
    pub fn against(&self, other: &Self) -> f64 {
        if self.bent && !other.bent {
            other.rival
        } else {
            other.score
        }
    }
}

/// How well a number stands so far from the end of a line, in heights of the text. The same for a straight line and a bent one, so that two
/// that are as near are a question.
pub fn beside_end(near: f64) -> f64 {
    0.15 + near / 2.0
}

/// How well a run stands at the end of a line that goes on to it with a bend. A corner, from which the line may go on to another number,
/// says less than an end, however near it is.
pub fn at_bend(r: &Run, bends: &[Bend]) -> Option<Stand> {
    let area = box_of(&r.corners(0.9 * r.size));
    let stands = bends.iter().filter_map(|b| {
        let near = gap_to(r, b.at) / r.size;
        if b.free {
            (near < FAR).then(|| Stand {
                bent: true,
                ..Stand::plain(beside_end(near))
            })
        } else {
            holds(area, b.at, 0.0).then(|| Stand::plain(0.7))
        }
    });
    // The end that is free can also be the first corner, and score better as that one when the number stands off it at its own corner.
    let is_end = |b: &Bend| b.free && gap_to(r, b.at) < FAR * r.size;
    stands.reduce(Stand::best).map(|s| Stand {
        bent: bends.iter().any(is_end),
        ..s
    })
}

/// How far a point is from the letters of a run.
pub fn gap_to(r: &Run, p: Point) -> f64 {
    let [x, y] = r.local(p);
    let across = (r.x0 - x).max(x - r.x1).max(0.0);
    across.hypot((r.low - y).max(y - r.high).max(0.0))
}

/// How far the letters are from the nearest point of a straight piece of line. Along it the distance to a box falls and then grows, so
/// each step can leave out a third of it.
pub fn away(r: &Run, [a, b]: [Point; 2]) -> f64 {
    let way = minus(b, a);
    let gap = |s: f64| gap_to(r, along(a, way, s));
    let (mut from, mut to) = (0.0, 1.0);
    for _ in 0..40 {
        let third = (to - from) / 3.0;
        if gap(from + third) <= gap(to - third) {
            to -= third;
        } else {
            from += third;
        }
    }
    gap((from + to) / 2.0)
}
