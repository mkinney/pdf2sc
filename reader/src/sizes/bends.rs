//! Where the line of a length ends that goes on over its arrow and bends, once or more, on the way to its number (#419).
//! Provenance: original code; plane geometry. That a number without room stands at the end of such a line is common practice.

use super::arrows::{Arrows, far_end};
use super::geometry::{along, around, cross, dot, minus, unit};
use super::ground::Ground;
use super::pairs::Pair;
use crate::shapes::{Point, distance};

/// So many pieces a line has after its first bend, at most: a slanted one, a level one, and one to spare.
const MOST: usize = 3;
/// Where more lines than this begin at one point, none of them is followed: a bent line has one or two there.
const CROWD: usize = 4;
/// Points: two lines that end so near to each other meet there.
const MEET: f64 = 0.6;

/// An end of a bent line, seen from its arrows.
#[derive(Clone, Copy, Debug)]
pub struct Bend {
    pub at: Point,
    /// The line ends here, and no other line ends here and no arrow has its tip here. Only the ends of other lines are looked at: one that
    /// runs past here, or a curve, is not seen. Where this is false, the line has a corner here, meets the end of another one, or is dashed.
    pub free: bool,
}

/// The ends of the bent pieces at both ends of the line of `d`. The line itself, which runs back to its other end, is none; one that
/// goes on almost straight is.
pub fn bends_of(ground: &Ground, arrows: &Arrows, d: &Pair) -> Vec<Bend> {
    let ends = [(d.from, d.shut[0], -1.0), (d.to, d.shut[1], 1.0)];
    let mut out = Vec::new();
    for (s, _, side) in ends.into_iter().filter(|(_, shut, _)| !shut) {
        let start = along(d.p, d.way, s);
        let here = arrows.ends.within(around(start, MEET));
        let is_crowd = here.len() > CROWD;
        for first in here {
            let corner = far_end(ground.lines[first].ends, start);
            let on = minus(corner, start);
            let goes_on = cross(d.way, on).abs() > 0.6 || dot(d.way, on) * side > 0.0;
            if distance(corner, start) <= 2.0 || !goes_on {
                continue;
            }
            out.push(Bend {
                at: corner,
                free: false,
            });
            if !is_crowd {
                out.push(followed(ground, arrows, first, [start, corner]));
            }
        }
    }
    out
}

/// Goes from the first bent piece on, as long as exactly one line begins where the last one ends.
fn followed(ground: &Ground, arrows: &Arrows, first: usize, piece: [Point; 2]) -> Bend {
    let (mut gone, [mut before, mut at]) = (vec![first], piece);
    loop {
        let here = arrows.ends.within(around(at, MEET)).into_iter();
        let next: Vec<usize> = here.filter(|l| !gone.contains(l)).collect();
        let whole = gone.iter().all(|l| !ground.lines[*l].dash);
        let ends_here = next.is_empty() && arrows.tips.within(around(at, MEET)).is_empty();
        let stop = Bend {
            at,
            free: ends_here && whole,
        };
        let [one] = next[..] else { return stop };
        let to = far_end(ground.lines[one].ends, at);
        let turns_back = dot(unit(minus(at, before)), unit(minus(to, at))) < -0.8;
        if gone.len() == MOST || turns_back || distance(to, at) <= 1.0 {
            return stop;
        }
        gone.push(one);
        (before, at) = (at, to);
    }
}
