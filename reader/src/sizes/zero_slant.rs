//! The last piece of a thin line from a number of a zero row, when it is aslant: it begins at the hole or at the edge itself, without a
//! straight piece before it (#533). The place of the number is where that piece ends at the part, not where the line bends.
//! Provenance: original code; plane geometry. The form of such a line is common practice, as the issue describes it.

use super::arrows::{Arrows, far_end};
use super::geometry::{along, around, box_of, cross, dot, grown, minus, to_segment, unit};
use super::ground::{Ground, Round};
use super::zero_lines::{LEAST, MEET, has_arrow, reach};
use crate::shapes::{Point, distance};

/// Points: how far beside a place a line may lead that is meant for it.
const AIM: f64 = 0.5;
/// In heights of the letters: how far before the part such a line may end.
const BEFORE: f64 = 0.8;
/// So much of a round has its middle as a place, in radians: a half, as at the end of a slot.
const HALF: f64 = 3.0;

/// The straight piece of a line between its number and its bend.
pub struct Straight {
    pub from: Point,
    pub bend: Point,
    pub way: Point,
}

impl Straight {
    /// Does this line lie on it, or go on from it in the same way?
    fn has(&self, ends: [Point; 2]) -> bool {
        ends.iter()
            .all(|e| cross(self.way, minus(*e, self.bend)).abs() <= AIM)
    }

    /// Is this place on it?
    fn holds(&self, p: Point) -> bool {
        to_segment(p, self.from, self.bend) <= MEET
    }

    /// Does the line of a number surely step aside here, to this place? An edge of the outline of a view has the next edge at its end, so
    /// where a line of a number touches it, three lines meet. Then the slant can be an edge, and so can all that follows it.
    pub fn steps_to(&self, ground: &Ground, next: Point) -> bool {
        let found = self.goes_on(ground);
        found.is_some_and(|p| distance(p, next) <= MEET)
    }

    /// The one line that goes on from the bend. None when something else is there, or ends at the straight piece, as the edges of the part
    /// do where a line touches them: then the slant can be a side of the part, or a line of a hatch. A line drawn twice is one.
    fn goes_on(&self, ground: &Ground) -> Option<Point> {
        let area = grown(box_of(&[self.from, self.bend]), MEET);
        let is_at = |e: Point, p: Point| distance(e, p) <= MEET;
        let mut next = None;
        for (_, [a, b]) in ground.lines_in(area) {
            // Where this piece comes from another slant, that one ends at its beginning.
            if self.has([a, b]) || is_at(a, self.from) || is_at(b, self.from) {
                continue;
            }
            if is_at(a, self.bend) || is_at(b, self.bend) {
                let far = far_end([a, b], self.bend);
                if next.is_some_and(|n| distance(n, far) > MEET) {
                    return None;
                }
                next = Some(far);
            } else if self.holds(a) || self.holds(b) || to_segment(self.bend, a, b) <= MEET {
                return None;
            }
        }
        let is_touched = |(_, a): (usize, &Round)| {
            let is_through = (distance(a.centre, self.bend) - a.radius).abs() <= MEET;
            is_through || a.ends.into_iter().any(|e| self.holds(e))
        };
        next.filter(|_| !ground.arcs_in(area).into_iter().any(is_touched))
    }
}

/// The middles of the rounds near a place, each with its radius.
fn middles_at(ground: &Ground, p: Point, far: f64) -> Vec<(Point, f64)> {
    let rounds = ground.arcs_in(around(p, far)).into_iter();
    let rounds = rounds.filter(|(_, a)| a.sweep.abs() >= HALF);
    rounds.map(|(_, a)| (a.centre, a.radius)).collect()
}

fn is_middle(rounds: &[(Point, f64)], p: Point) -> bool {
    rounds.iter().any(|(c, _)| distance(*c, p) <= MEET)
}

/// The corner or the middle of a round that the line leads to from its end on, when it stops a little before it or at the rim.
fn aimed(ground: &Ground, arrows: &Arrows, end: Point, way: Point, em: f64) -> Option<Point> {
    let before = BEFORE * em;
    let is_ahead = |p: Point, far: f64| {
        let v = minus(p, end);
        cross(way, v).abs() <= AIM && (MEET..=far).contains(&dot(way, v))
    };
    let rounds = middles_at(ground, end, before);
    if is_middle(&rounds, end) {
        return None;
    }
    let middles = rounds.iter().filter(|(c, r)| is_ahead(*c, r + before));
    let nearest = |a: &Point, b: &Point| distance(*a, end).total_cmp(&distance(*b, end));
    if let Some(middle) = middles.map(|(c, _)| *c).min_by(nearest) {
        return Some(middle);
    }
    let lines_at = |p: Point| {
        let all = arrows.ends.within(around(p, MEET)).into_iter();
        all.map(|l| ground.lines[l].ends).collect::<Vec<_>>()
    };
    let is_corner = |p: Point| {
        let ways: Vec<Point> = lines_at(p)
            .iter()
            .map(|[a, b]| unit(minus(*b, *a)))
            .collect();
        let first = ways.first().copied();
        first.is_some_and(|f| ways.iter().any(|w| cross(f, *w).abs() > 0.05))
    };
    if is_corner(end) {
        return None;
    }
    let ends = arrows.ends.within(around(end, before)).into_iter();
    let ends = ends.flat_map(|l| ground.lines[l].ends);
    ends.filter(|p| is_ahead(*p, before) && is_corner(*p))
        .min_by(nearest)
}

/// Does one more piece of the line go on from the end of a slant that runs this way? One thing alone begins there then. At a corner of the
/// part there are two, its edges. In the middle of a hole a line has arrived. An edge that only runs through does not count.
fn is_knee(ground: &Ground, arrows: &Arrows, end: Point, way: Point) -> bool {
    if is_middle(&middles_at(ground, end, MEET), end) {
        return false;
    }
    let is_at = |e: Point| distance(e, end) <= MEET;
    let lines = arrows.ends.within(around(end, MEET)).into_iter();
    let lines = lines.map(|l| ground.lines[l].ends);
    let arcs = ground.arcs_in(around(end, MEET)).into_iter();
    let pieces = lines.chain(arcs.map(|(_, a)| a.ends));
    let mut ways: Vec<Point> = Vec::new();
    for ends in pieces.filter(|[a, b]| is_at(*a) != is_at(*b)) {
        let on = minus(far_end(ends, end), end);
        // The slant itself, or what goes on from it in the same way.
        let is_own = cross(way, on).abs() <= AIM;
        // Drawn twice is one.
        if !is_own && ways.iter().all(|w| dot(*w, unit(on)) < 0.999) {
            ways.push(unit(on));
        }
    }
    ways.len() == 1
}

/// Where a slant ends.
pub struct Foot {
    pub at: Point,
    /// Another piece goes on from there, so the line only bends once more.
    pub bend: bool,
}

/// The place that a line leads to by a slant that begins at its bend, or the next bend: what follows that one is not looked for.
/// An error when an arrow stands there: then it is no line of a row.
pub fn slant(
    ground: &Ground,
    arrows: &Arrows,
    line: &Straight,
    em: f64,
) -> Result<Option<Foot>, ()> {
    // In the middle of a hole the line has arrived. The slant that begins there is that of a number in the other row.
    if is_middle(&middles_at(ground, line.bend, MEET), line.bend) {
        return Ok(None);
    }
    let Some(first) = line.goes_on(ground) else {
        return Ok(None);
    };
    let (bend, k) = (line.bend, usize::from(line.way[0].abs() > 0.5));
    let way = unit(minus(first, bend));
    let (on, off) = (dot(line.way, way), cross(line.way, way).abs());
    // On a picture a straight line in pieces is a little aslant.
    let least = if ground.pictured { 0.05 } else { 0.0 };
    if distance(first, bend) < LEAST || on < 0.05 || off < least {
        return Ok(None);
    }
    // A program may write it in pieces.
    let Some(far) = reach(ground, bend, way) else {
        return Ok(None);
    };
    let end = along(bend, way, far);
    if has_arrow(arrows, end, way) {
        return Err(());
    }
    if is_knee(ground, arrows, end, way) {
        return Ok(Some(Foot {
            at: end,
            bend: true,
        }));
    }
    let at = aimed(ground, arrows, end, way, em).unwrap_or(end);
    let foot = Foot { at, bend: false };
    Ok(Some(foot).filter(|f| (f.at[k] - bend[k]).abs() > MEET))
}
