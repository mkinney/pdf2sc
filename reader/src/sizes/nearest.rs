//! Looks once more at each number that got the free end of a bent line, when all numbers have their places: is that end really the
//! nearest of all that could own it (#419)? No place changes here, only the mark is given.
//! Provenance: original code; plane geometry.

use super::assign::{Done, Key, is_misfit, key};
use super::bends::bends_of;
use super::geometry::{along, to_segment};
use super::ground::Ground;
use super::join::{Drawn, Item};
use super::stand::{away, gap_to};
use crate::shapes::Point;
use std::collections::HashSet;

/// In heights of the text: a line that is up to so much farther away is as near. Two ends of lines are as near with the same slack.
const SLACK: f64 = 0.5;

const GAP: &str = "the one with a gap for its number";

/// What has no number, and could own one that stands at the end of a bent line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Other {
    /// A straight dimension line, with what goes on past its arrows.
    Straight(usize),
    /// One whose gap has no text at all.
    Gap(usize),
    /// Where the bent line of this place ends, or has a corner.
    Bent(usize),
    Leader(usize),
}

impl Other {
    /// For the person. `scale`: how long a point of the page is, when that is known.
    pub fn name(self, drawn: &Drawn, scale: Option<f64>) -> String {
        let (what, long) = match self {
            Self::Straight(p) if drawn.pairs[p].gap.is_some() => (GAP, drawn.pairs[p].long),
            Self::Straight(p) => ("the straight one beside it", drawn.pairs[p].long),
            Self::Gap(o) => (GAP, drawn.open[o].long),
            Self::Bent(p) => ("the one that bends and ends beside it", drawn.pairs[p].long),
            Self::Leader(l) => {
                let circle = &drawn.circles[drawn.leaders[l].circle];
                ("the one that leads to a circle", 2.0 * circle.radius)
            }
        };
        let way = if matches!(self, Self::Leader(_)) {
            "across"
        } else {
            "long"
        };
        let long = scale.map(|s| format!(", about {:.2} {way}", long * s));
        format!("{what}{}", long.unwrap_or_default())
    }
}

/// All that has no number, each in straight pieces; the end of a bent line is a piece without a length. What only looks like a place
/// (none.rs) is left out here.
fn without_number(done: &Done, drawn: &Drawn, ground: &Ground) -> Vec<(Other, [Point; 2])> {
    let taken: HashSet<Key> = done.values().map(|g| key(drawn, &g.place)).collect();
    let mut out = Vec::new();
    for (i, d) in drawn.pairs.iter().enumerate() {
        if taken.contains(&Key::Pair(i)) {
            continue;
        }
        let ends = [d.from, d.to].map(|s| along(d.p, d.way, s));
        out.push((Other::Straight(i), ends));
        let bends = bends_of(ground, &drawn.arrows, d).into_iter();
        out.extend(bends.map(|b| (Other::Bent(i), [b.at; 2])));
    }
    // An arrow of a place that has its number, and one of another place, can look like a line with a gap.
    let with_number = done.values().filter_map(|g| g.place.pair);
    let with_number: HashSet<usize> = with_number.flat_map(|p| drawn.pairs[p].of).collect();
    let open = drawn.open.iter().enumerate();
    for (i, o) in open.filter(|(_, o)| !o.of.iter().any(|a| with_number.contains(a))) {
        out.push((Other::Gap(i), [o.p, along(o.p, o.way, o.long)]));
    }
    for (i, l) in drawn.leaders.iter().enumerate() {
        if !taken.contains(&Key::Arrow(l.arrow)) {
            let pieces = l.path.windows(2).map(|w| [w[0], w[1]]);
            out.extend(pieces.map(|p| (Other::Leader(i), p)));
        }
    }
    out
}

/// Marks each number whose bent line does not end clearly nearer to it than all that has no number.
pub fn nearest(
    done: &mut Done,
    items: &[Item],
    drawn: &Drawn,
    ground: &Ground,
    per_point: Option<f64>,
) {
    if !done.values().any(|g| g.stand.bent) {
        return;
    }
    let others = without_number(done, drawn, ground);
    for (item, got) in done.iter_mut().filter(|(_, g)| g.stand.bent) {
        let (r, value) = (&items[*item].run, items[*item].main.value);
        let Some(own) = got.place.pair.map(|p| &drawn.pairs[p]) else {
            continue;
        };
        let ends = bends_of(ground, &drawn.arrows, own).into_iter();
        let ends = ends.filter(|b| b.free).map(|b| gap_to(r, b.at));
        let most = ends.fold(f64::INFINITY, f64::min) + SLACK * r.size;
        // What only looks like a place holds a number that fits it, and no other one.
        let fits = |p: usize| {
            let known = value.zip(per_point);
            known.is_some_and(|(v, s)| !is_misfit(v, drawn.pairs[p].long, s))
        };
        let real = |o: &Other| match o {
            Other::Straight(p) | Other::Bent(p) => !drawn.pairs[*p].none || fits(*p),
            Other::Gap(_) | Other::Leader(_) => true,
        };
        let (at, half) = (r.middle(), (r.x1 - r.x0).hypot(r.high - r.low) / 2.0);
        let near = others
            .iter()
            .filter(|(o, [a, b])| real(o) && to_segment(at, *a, *b) < most + half)
            .map(|(o, piece)| (*o, away(r, *piece)))
            .filter(|(_, far)| *far < most)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        got.near = near.map(|n| n.0);
    }
}
