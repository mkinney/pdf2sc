//! Which dimension line or circle stands next to which number, by their places alone.
//! Provenance: port of `atPair`, `atLeader`, `above`, `apart` and `candidates` in `web/page/read-join.js`, of this repository.

use super::angles::{self, Fan, Turn};
use super::arrows::{Arrows, far_end};
use super::doubt::Doubt;
use super::geometry::{along, around, box_of, cross, dot, holds, minus};
use super::ground::Ground;
use super::leaders::Circle;
use super::note_count::{Callout, callouts};
use super::pairs::{Open, Pair};
use super::reading::{Reading, Sort};
use super::run::{Run, over};
use super::synonyms::is_spacing;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// A text with what it says. `id`: which of the runs of the page it is.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: usize,
    pub run: Run,
    pub main: Reading,
    /// What else its text says: the depth of a hole.
    pub more: Vec<Reading>,
    /// Around its own text, when it covers a second one.
    pub own: Option<[Point; 4]>,
    /// The texts of its number in the other unit, when that one only says the same: nothing in the size was taken from them.
    pub twin: Vec<usize>,
}

impl Item {
    pub fn of(id: usize, run: Run, mut reads: Vec<Reading>) -> Option<Self> {
        let more = reads.split_off(reads.len().min(1));
        let main = reads.pop()?;
        Some(Self {
            id,
            run,
            main,
            more,
            own: None,
            twin: Vec::new(),
        })
    }

    /// For a hole with its depth, both: it is not known which of them a text beside it means.
    pub fn heed(&mut self, doubt: &Doubt) {
        for read in std::iter::once(&mut self.main).chain(&mut self.more) {
            read.doubt(doubt.clone());
        }
    }
}

pub struct Leader {
    pub arrow: usize,
    pub path: Vec<Point>,
    pub circle: usize,
}

/// The places of a page at which a size can stand.
pub struct Drawn {
    pub arrows: Arrows,
    pub pairs: Vec<Pair>,
    pub open: Vec<Open>,
    pub leaders: Vec<Leader>,
    pub circles: Vec<Circle>,
    pub fans: Vec<Fan>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub pair: Option<usize>,
    pub circle: Option<usize>,
    pub leader: Option<usize>,
    pub turn: Option<Turn>,
}

impl Drawn {
    pub fn is_from_zero(&self, place: &Place) -> bool {
        place.pair.is_some_and(|p| self.pairs[p].row)
    }

    /// How long a size of this sort is at a place, in points.
    pub fn length_of(&self, sort: Sort, place: &Place) -> f64 {
        match (place.circle, place.pair) {
            (Some(c), _) if sort == Sort::Radius => self.circles[c].radius,
            (Some(c), _) => 2.0 * self.circles[c].radius,
            (None, Some(p)) => self.pairs[p].long,
            (None, None) => 0.0,
        }
    }
}

/// `score`: how well a number stands at a place; 0 is best.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub item: usize,
    pub place: Place,
    pub score: f64,
}

/// How well a run stands at a dimension line, if it does.
fn at_pair(r: &Run, d: &Pair, ground: &Ground, arrows: &Arrows) -> Option<f64> {
    let em = r.size;
    let on = r.corners(0.0).map(|c| {
        let c = minus(c, d.p);
        [dot(c, d.way), cross(d.way, c)]
    });
    let [t0, h0, t1, h1] = box_of(&on);
    let away = if h0 <= 0.0 && h1 >= 0.0 {
        0.0
    } else {
        h0.abs().min(h1.abs())
    };
    let centre = ((h0 + h1) / 2.0).abs();
    if let Some(gap) = d.gap {
        let at = dot(minus(gap, d.p), d.way);
        if t0 - 0.5 * em < at && t1 + 0.5 * em > at && away == 0.0 {
            return Some((centre / em).min(1.0));
        }
    }
    let gap = d.gap.is_some();
    if t0 > -0.6 * em && t1 < d.long + 0.6 * em && away < 1.1 * em {
        let first = if d.inside { 0.2 } else { 0.1 };
        return Some(first + away / em + if gap { 2.0 } else { 0.0 });
    }
    if d.inside && t0 < d.long && t1 > 0.0 && away < 0.9 * em && !gap {
        return Some(0.6 + away / em);
    }
    if d.inside && !gap && d.from > -1.0 && d.to < d.long + 1.0 {
        let ends = (t0 - d.long).abs().min(t1.abs()) < 1.3 * em;
        return (ends && centre < 0.9 * em).then_some(0.8);
    }
    // Where the next arrow of a chain stops the line, no number stands at its end.
    let [before, after] = d.shut;
    let behind = if after {
        f64::INFINITY
    } else {
        (t0 - d.to).abs()
    };
    let beside = behind.min(if before {
        f64::INFINITY
    } else {
        (d.from - t1).abs()
    });
    if beside < 1.3 * em && centre < 0.9 * em {
        return Some(0.15 + beside / em / 2.0);
    }
    let over = (t0 > d.long - 0.5 * em && t1 < d.to + 0.8 * em)
        || (t1 < 0.5 * em && t0 > d.from - 0.8 * em);
    if away < 1.1 * em && over {
        return Some(0.4 + away / em);
    }
    bent(r, d, ground, arrows).then_some(0.7).or_else(|| {
        // A slanted line that goes on over its arrow and ends at the number, or under it.
        let ends = [(d.from, before, -d.from), (d.to, after, d.to - d.long)];
        ends.into_iter().find_map(|(s, shut, over)| {
            let near = gap_to(r, along(d.p, d.way, s)) / em;
            (!shut && over > 2.0 && near < 0.6).then_some(0.5 + near)
        })
    })
}

/// Does the line go on to the number with a bend? The line itself, which runs back to its other end, is none; one that goes
/// on almost straight is.
fn bent(r: &Run, d: &Pair, ground: &Ground, arrows: &Arrows) -> bool {
    let area = box_of(&r.corners(0.9 * r.size));
    let ends = [(d.from, d.shut[0], -1.0), (d.to, d.shut[1], 1.0)];
    ends.into_iter().any(|(s, shut, out)| {
        let end = along(d.p, d.way, s);
        !shut
            && arrows.ends.within(around(end, 0.6)).into_iter().any(|l| {
                let far = far_end(ground.lines[l].ends, end);
                let on = minus(far, end);
                distance(far, end) > 2.0
                    && (cross(d.way, on).abs() > 0.6 || dot(d.way, on) * out > 0.0)
                    && holds(area, far, 0.0)
            })
    })
}

/// How far a point is from the letters of a run.
fn gap_to(r: &Run, p: Point) -> f64 {
    let [x, y] = r.local(p);
    let across = (r.x0 - x).max(x - r.x1).max(0.0);
    across.hypot((r.low - y).max(y - r.high).max(0.0))
}

/// The same for a line with an arrow that leads to the number: how far its end, or its last piece, is away.
fn at_leader(r: &Run, path: &[Point]) -> Option<f64> {
    let [.., before, end] = path else {
        return None;
    };
    let em = r.size;
    let near = gap_to(r, *end) / em;
    if near < 1.1 {
        return Some(0.3 + near);
    }
    let (end, before) = (r.local(*end), r.local(*before));
    let flat = (end[1] - before[1]).abs() < 0.3
        && end[0].min(before[0]) < r.x0 + 0.5 * em
        && end[0].max(before[0]) > r.x1 - 0.5 * em;
    let under = r.low - end[1];
    (flat && under > -0.3 * em && under < 0.8 * em).then(|| 0.4 + under.abs() / em)
}

/// Lines of text right below each other are one callout: 3X Ø.089 over 4-40 UNC. Gives each run the run above it.
pub fn above(runs: &[&Run]) -> Vec<Option<usize>> {
    let mut up = vec![None; runs.len()];
    let mut order: Vec<usize> = (0..runs.len()).collect();
    order.sort_by(|a, b| runs[*b].y.total_cmp(&runs[*a].y));
    for (i, at) in order.iter().enumerate() {
        let low = runs[*at];
        // The nearest one above, with nearly the same letters, that covers at least half of the shorter line.
        let before = order[..i].iter().rev().copied();
        up[*at] = before
            .take_while(|k| runs[*k].y - low.y < 4.0 * low.size)
            .find(|k| {
                let r = runs[*k];
                let space = r.low - low.high;
                r.same_way(low)
                    && (r.size - low.size).abs() < 0.15 * low.size
                    && space <= 0.7 * low.size
                    && space >= -0.5 * low.size
                    && r.y - low.y >= 0.5 * low.size
                    && over(r, low) >= 0.5 * (r.x1 - r.x0).min(low.x1 - low.x0)
            });
    }
    up
}

/// The leaders that end at an end of this row, by their arrows.
pub fn leaders_at(r: &Run, leaders: &[Leader]) -> HashSet<usize> {
    let at = |l: &&Leader| {
        let [x, y] = r.local(l.path[l.path.len() - 1]);
        y > r.low - 0.1 * r.size
            && y < r.high + 0.1 * r.size
            && (x - r.x0).abs().min((x - r.x1).abs()) < 1.1 * r.size
    };
    leaders.iter().filter(at).map(|l| l.arrow).collect()
}

/// Holes named one below the other, each by a leader of its own, are no callout: the leader of a row ends at an end of this
/// row and of no other one (#48).
fn part(up: &mut [Option<usize>], items: &[Item], leaders: &[Leader]) {
    for low in 0..items.len() {
        let Some(high) = up[low].filter(|h| *h < items.len()) else {
            continue;
        };
        let both = [&items[low], &items[high]];
        if both.iter().any(|i| !i.main.signed || !i.main.is_round()) {
            continue;
        }
        let [a, b] = both.map(|i| leaders_at(&i.run, leaders));
        if !a.is_empty() && !b.is_empty() && a.is_disjoint(&b) {
            up[low] = None;
        }
    }
}

/// For each text the first one of its callout.
fn tops_of(up: &[Option<usize>]) -> Vec<usize> {
    let top = |i: usize| (0..8).fold(i, |i, _| up[i].unwrap_or(i));
    (0..up.len()).map(top).collect()
}

pub struct Candidates {
    pub list: Vec<Candidate>,
    /// Of each item the first one of the callout that it stands in.
    pub head: Vec<usize>,
    /// See `note_count::callouts`.
    pub callouts: Vec<Callout>,
}

/// All places where a size could be measured, the best first. `more`: other texts that can stand in a callout; `None`: each
/// text is taken by itself.
pub fn candidates(
    items: &[Item],
    more: Option<&[&Run]>,
    drawn: &Drawn,
    ground: &Ground,
) -> Candidates {
    let mut runs: Vec<&Run> = items.iter().map(|i| &i.run).collect();
    let mut up = vec![None; runs.len()];
    if let Some(more) = more {
        runs.extend(more);
        up = above(&runs);
    }
    // Also those that `part` takes apart: such a row asks whether the count above it is its own (#534).
    let callouts = callouts(items, &tops_of(&up), &drawn.leaders);
    part(&mut up, items, &drawn.leaders);
    let tops = tops_of(&up);
    let mut rows = vec![Vec::new(); runs.len()];
    let mut sized = vec![Vec::new(); runs.len()];
    for (i, t) in tops.iter().enumerate() {
        rows[*t].push(runs[i]);
        if items.get(i).is_some_and(|item| item.main.is_size()) {
            sized[*t].push(i);
        }
    }
    let head = |i: usize| {
        let all = sized[tops[i]].iter().copied();
        let first = all.reduce(|a, b| if runs[b].y > runs[a].y { b } else { a });
        first.unwrap_or(i)
    };
    let head: Vec<usize> = (0..items.len()).map(head).collect();
    let mut list = Vec::new();
    for (i, item) in items.iter().enumerate().filter(|(_, i)| i.main.is_size()) {
        let r = &item.run;
        let late = if item.main.loose && item.main.value.is_none() {
            0.8
        } else {
            0.0
        };
        let mut add = |place, score: Option<f64>| {
            list.extend(score.map(|s| Candidate {
                item: i,
                place,
                score: s + late,
            }));
        };
        let nowhere = Place {
            pair: None,
            circle: None,
            leader: None,
            turn: None,
        };
        if item.main.sort == Sort::Angle {
            let turns = angles::places(i, r, item.main.value, &drawn.fans, &drawn.arrows);
            for (turn, score) in turns {
                let turn = Some(turn);
                add(Place { turn, ..nowhere }, Some(score));
            }
            continue;
        }
        let block = &rows[tops[i]];
        // When its limits hang to one side of it (`row`), the number by itself says more than all of it.
        let mut parts = vec![(r.clone(), 0.0)];
        if let Some([low, high]) = r.row {
            parts[0].1 = 0.2;
            let own = r.clone();
            parts.push((Run { low, high, ..own }, 0.0));
        }
        let mut whole = r.clone();
        for b in block {
            (whole.x0, whole.x1) = (whole.x0.min(b.x0), whole.x1.max(b.x1));
            (whole.low, whole.high) = (whole.low.min(b.low), whole.high.max(b.high));
        }
        // The only size of a callout can stand at its line with all its words: .250 TYP over HOLE SPACING.
        if block.len() > 1 && sized[tops[i]].len() == 1 {
            parts.push((whole.clone(), 0.2));
        }
        let pairs = drawn.pairs.iter().enumerate();
        for (k, d) in pairs.filter(|_| item.main.sort != Sort::Radius) {
            let all = parts.iter();
            let scores =
                all.filter_map(|(r, more)| Some(more + at_pair(r, d, ground, &drawn.arrows)?));
            let place = Place {
                pair: Some(k),
                circle: d.circle,
                ..nowhere
            };
            add(place, scores.min_by(f64::total_cmp));
        }
        let apart = item.main.loose && item.main.words.iter().any(|w| is_spacing(w));
        if head[i] != i || (apart && !item.main.signed) {
            continue;
        }
        // The line of a radius begins at the middle of its arc, and that end is no leader of its own.
        let is_end = |l: &Leader| {
            let c = &drawn.circles[l.circle];
            item.main.sort == Sort::Radius && distance(l.path[0], c.centre) < c.radius / 2.0
        };
        let leaders = drawn.leaders.iter().enumerate();
        for (k, l) in leaders.filter(|(_, l)| !is_end(l)) {
            // A leader ends beside its first row, also where the longest one keeps it away from that (#475).
            let all = block.iter().filter_map(|b| at_leader(b, &l.path));
            let scores = all.chain(at_leader(&whole, &l.path).map(|s| s + 0.2));
            let place = Place {
                circle: Some(l.circle),
                leader: Some(k),
                ..nowhere
            };
            let more = if item.main.signed { 0.0 } else { 1.0 };
            add(place, scores.min_by(f64::total_cmp).map(|s| s + more));
        }
    }
    list.sort_by(|a, b| a.score.total_cmp(&b.score));
    Candidates {
        list,
        head,
        callouts,
    }
}
