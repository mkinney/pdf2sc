//! Dimension lines and leaders with nothing at their ends, on a page whose lines are exact (#560). Many thin lines lie beside a number,
//! so the places say it all: the number stands at the line, and at each end an extension line goes a little past it, both as far; or
//! the line aims at the middle of a round, ends at it, and leads to a Ø or an R. Each such size has its doubt. Not on a sheet whose
//! dimension lines have arrows, and not where anything at all is drawn at the end: that is another kind of end.
//! Provenance: original code; the form is common practice on drawings. A picture has its own rule (scan/bare.rs).

use super::arrows::{Arrow, Arrows};
use super::budget::aside;
use super::geometry::{along, around, box_of, cross, dot, minus, to_segment, unit};
use super::ground::{Ground, Ink};
use super::leaders::{Circle, circles_at, circles_of, leaders_of};
use super::pairs::pairs_of;
use super::reading::{Reading, Sort};
use super::run::Run;
use super::words::read_drawn;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: a program puts its lines this exactly.
const EXACT: f64 = 0.3;
/// Points: a line that goes on past its extension line goes on so far at least.
const TAIL: f64 = 1.0;
/// Heights of the letters: and so far at most, beside its number.
const MOST_TAIL: f64 = 3.5;
/// How much wider than its extension lines a dimension line can be.
const WIDER: f64 = 1.2;
/// Heights of the letters: a smaller ring at the end of a line can be a kind of end and no hole.
const RING: f64 = 0.25;
/// Looks at things (near.rs): a tenth of what a page may take.
const MOST_WORK: u64 = 6_000_000;
/// Heights of the letters: how far an extension line goes past the dimension line, and how much farther than the other one.
const PAST: [f64; 2] = [0.08, 1.3];
const UNLIKE: f64 = 0.1;

/// A line across the dimension line, in the axes of the number: where, and how far it goes past, below zero downwards.
#[derive(Clone, Copy)]
struct Cut {
    at: f64,
    past: f64,
}

/// A number with a line at it. `line`: from where to where it goes, at the height `v`, in the axes of the number.
struct Row<'a> {
    ground: &'a Ground,
    run: &'a Run,
    line: [f64; 2],
    v: f64,
    width: f64,
    /// The number stands in the gap of the line, or behind its end, and not over it.
    is_level: bool,
}

/// The whole lines along the number in a box of its axes: from, to, how high and how wide.
fn level(ground: &Ground, r: &Run, [u0, u1, v0, v1]: [f64; 4]) -> Vec<[f64; 4]> {
    let all = r.lines(ground, r.area(u0, u1, v0, v1)).into_iter();
    let full = all.filter(|(i, _)| ground.lines[*i].ink == Ink::Full);
    full.map(|(i, [a, b])| (ground.lines[i].width, a, b))
        .filter(|(_, a, b)| (a[0] - b[0]).abs() > TAIL && (a[1] - b[1]).abs() < 0.1)
        .map(|(w, a, b)| [a[0].min(b[0]), a[0].max(b[0]), (a[1] + b[1]) / 2.0, w])
        .filter(|l| l[2] > v0 && l[2] < v1)
        .collect()
}

/// Each line at the number: as it was drawn, the same with the pieces that go on from it, two with the number between them, and one that
/// ends at the number.
fn rows<'a>(ground: &'a Ground, r: &'a Run) -> Vec<Row<'a>> {
    let em = r.size;
    let centre = (r.x0 + r.x1) / 2.0;
    let (left, right) = (r.x0 - 1.5 * em, r.x1 + 1.5 * em);
    let near = level(ground, r, [left, right, r.low - 0.8 * em, r.high]);
    let mut out = Vec::new();
    for &[from, to, v, width] in &near {
        let is_under = v < r.low + 0.1 * em;
        let mut put = |line: [f64; 2], is_level| {
            out.push(Row {
                ground,
                run: r,
                line,
                v,
                width,
                is_level,
            });
        };
        let is_same_pen = |other: f64| (other - width).abs() < 0.1 * width.max(other) + 1e-9;
        let mut whole = [from, to];
        let mut more = level(
            ground,
            r,
            [from - TAIL, to + TAIL, v - EXACT / 2.0, v + EXACT / 2.0],
        );
        more.sort_by(|a, b| a[0].total_cmp(&b[0]));
        for l in more {
            if l[0] < whole[1] + EXACT && l[1] > whole[0] - EXACT && is_same_pen(l[3]) {
                whole = [whole[0].min(l[0]), whole[1].max(l[1])];
            }
        }
        if is_under && from < centre && to > centre {
            put([from, to], false);
        }
        if is_under && whole != [from, to] && whole[0] < centre && whole[1] > centre {
            put(whole, false);
        }
        if (v - (r.low + r.high) / 2.0).abs() > 0.3 * em {
            continue;
        }
        let slip = 0.1 * em;
        let is_before = |to: f64| to > left && to < r.x0 + slip;
        let is_behind = |from: f64| from > r.x1 - slip && from < right;
        let next = (near.iter())
            .filter(|l| is_before(to) && is_same_pen(l[3]))
            .find(|l| (l[2] - v).abs() < EXACT / 2.0 && is_behind(l[0]));
        match next {
            Some(next) => put([from, next[1]], true),
            None if is_before(whole[1]) || is_behind(whole[0]) => put(whole, true),
            None => {}
        }
    }
    out
}

/// The same place in axes that stand upright on the number: it can stand level in the gap of an upright line.
fn across(r: &Run) -> Run {
    let [cos, sin] = r.along;
    let mut out = Run {
        along: [-sin, cos],
        size: r.size,
        ..Run::plain("")
    };
    let [x0, low, x1, high] = box_of(&r.corners(0.0).map(|c| out.local(c)));
    (out.x0, out.x1, out.low, out.high) = (x0, x1, low, high);
    out
}

/// The ends of the line at a number, if it has one.
fn of_number(ground: &Ground, r: &Run) -> Option<[Point; 2]> {
    let along = rows(ground, r).iter().find_map(Row::ends);
    along.or_else(|| {
        let r = across(r);
        let gaps = rows(ground, &r).into_iter().filter(|row| row.is_level);
        gaps.into_iter().find_map(|row| row.ends())
    })
}

impl Row<'_> {
    fn point(&self, at: f64) -> Point {
        self.run.corner(at, self.v)
    }

    /// The extension lines: each goes on from here on one side, and ends soon on the other. An edge is drawn wider than they are.
    fn cuts(&self) -> Vec<Cut> {
        let em = self.run.size;
        let [from, to] = self.line;
        let area = self.run.area(from - EXACT, to + EXACT, self.v, self.v);
        let all = self.run.lines(self.ground, area).into_iter();
        let upright = all.filter(|(i, [a, b])| {
            let line = &self.ground.lines[*i];
            line.ink == Ink::Full && line.width > self.width / WIDER && (a[0] - b[0]).abs() < 0.1
        });
        let mut out: Vec<Cut> = upright
            .filter_map(|(_, [a, b])| {
                let (up, down) = (a[1].max(b[1]) - self.v, self.v - a[1].min(b[1]));
                let past = if up < down { up } else { -down };
                let at = (a[0] + b[0]) / 2.0;
                let is = (PAST[0] * em..PAST[1] * em).contains(&past.abs())
                    && up.max(down) > 1.5 * past.abs()
                    && at > from - EXACT
                    && at < to + EXACT;
                is.then_some(Cut { at, past })
            })
            .collect();
        out.sort_by(|a, b| a.at.total_cmp(&b.at));
        // Two sizes side by side can each draw the one between them.
        out.dedup_by(|b, a| b.at - a.at < EXACT && (b.past - a.past).abs() < EXACT);
        out
    }

    /// The next row of a table, or the edge of a part: a line beside this one over all of the length, where the lines at its ends stop.
    /// Past a dimension line they stop free.
    fn is_closed(&self, a: Cut, b: Cut) -> bool {
        let slip = 0.3 * self.run.size;
        let side = a.past.signum();
        let far = self.v + side * (a.past.abs() + slip);
        let near = self.v + side * a.past.abs() / 2.0;
        let area = [a.at, b.at, near.min(far), near.max(far)];
        level(self.ground, self.run, area)
            .iter()
            .any(|l| l[0] < a.at + slip && l[1] > b.at - slip)
    }

    /// Each two next to each other that go past the line as far, with the line between them. It ends at them or goes well on.
    fn places(&self) -> Vec<[f64; 2]> {
        let cuts = self.cuts();
        let most = UNLIKE * self.run.size;
        let next = |(i, a): (usize, &Cut)| {
            let alike = |b: &&Cut| (b.past - a.past).abs() < most && b.at > a.at + TAIL;
            let b = cuts[i + 1..].iter().find(alike)?;
            let over = [a.at - self.line[0], self.line[1] - b.at];
            let is = over.iter().all(|s| *s < EXACT || *s > TAIL) && !self.is_closed(*a, *b);
            is.then_some([a.at, b.at])
        };
        cuts.iter().enumerate().filter_map(next).collect()
    }

    /// What the number measures: the place around it, or the only one beside it, where the line goes on below the number.
    fn ends(&self) -> Option<[Point; 2]> {
        let em = self.run.size;
        let centre = (self.run.x0 + self.run.x1) / 2.0;
        let places = self.places();
        let is_around = |p: &&[f64; 2]| {
            let half = (p[1] - p[0]) / 2.0;
            (centre - p[0] - half).abs() < 0.3 * half + 0.2 * em
        };
        let mut all: Vec<&[f64; 2]> = places.iter().filter(is_around).collect();
        if all.is_empty() {
            // The line goes on from there to the number.
            let [from, to] = self.line;
            let most = MOST_TAIL * em;
            let far = most + self.run.x1 - self.run.x0;
            let is_beside = |p: &&[f64; 2]| {
                let (before, behind) = (p[0] - from, to - p[1]);
                (centre < p[0] && (TAIL..far).contains(&before) && behind < most)
                    || (centre > p[1] && (TAIL..far).contains(&behind) && before < most)
            };
            all = places.iter().filter(is_beside).collect();
        }
        let [[a, b]] = all[..] else { return None };
        let ends = [self.point(*a), self.point(*b)];
        let is = ends
            .iter()
            .all(|p| is_empty(self.ground, (*p, self.run.along), em, None));
        is.then_some(ends)
    }
}

/// On a sheet with such lines: is this level line at a number one of them? Of a place on it (`from` is `to`): does one end there?
pub fn is_one(ground: &Ground, run: &Run, line: [f64; 2], v: f64) -> bool {
    let row = Row {
        ground,
        run,
        line,
        v,
        width: 0.0,
        is_level: false,
    };
    let is_place = line[0] == line[1];
    let is_end = || is_place && !row.cuts().is_empty();
    !ground.pictured && !ground.bare.is_empty() && (is_end() || !row.places().is_empty())
}

/// Is nothing drawn at this end: no dot, no ring, no head and no slash, also none that no rule knows? `way`: that of its line; `own`:
/// the round that it is at.
fn is_empty(ground: &Ground, (tip, way): (Point, Point), em: f64, own: Option<&Circle>) -> bool {
    let here = around(tip, 0.3);
    let is_small = |f: &usize| {
        let [x0, y0, x1, y1] = box_of(&ground.fills[*f]);
        (x1 - x0).max(y1 - y0) < 1.5 * em
    };
    let is_ring = |(i, a): &(usize, &super::ground::Round)| {
        own.is_none_or(|c| !c.arcs.contains(i))
            && a.radius < 0.5 * em
            && distance(a.centre, tip) < 1.3 * a.radius
    };
    let mut lines = ground.lines_in(around(tip, 0.5)).into_iter();
    ground.blots.within(here).is_empty()
        && !ground.shapes.within(here).iter().any(is_small)
        && !ground.arcs_in(here).iter().any(is_ring)
        && !is_boxed(ground, (tip, way), em)
        && !lines.any(|(_, [a, b])| {
            let on = unit(minus(b, a));
            let slant = cross(way, on).abs().min(dot(way, on).abs());
            distance(a, b) < 3.0 * em && to_segment(tip, a, b) < 0.5 && slant > 0.1
        })
}

/// Does a small box stand around this end, or on the line before it? Two of its sides are short, and lie as far from the end on either side.
fn is_boxed(ground: &Ground, (tip, way): (Point, Point), em: f64) -> bool {
    let lines = ground.lines_in(around(tip, 0.75 * em));
    [way, [-way[1], way[0]]].iter().any(|way| {
        let sides: Vec<f64> = (lines.iter())
            .filter(|(_, [a, b])| distance(*a, *b) < 1.5 * em)
            .filter(|(_, [a, b])| cross(*way, unit(minus(*b, *a))).abs() < 0.02)
            .filter(|(_, [a, b])| dot(*way, minus(*a, tip)) * dot(*way, minus(*b, tip)) < EXACT)
            .map(|(_, [a, _])| cross(*way, minus(*a, tip)))
            .collect();
        let is_far = |s: &&f64| **s > EXACT && **s < 0.75 * em;
        let mut far = sides.iter().filter(is_far);
        far.any(|s| sides.iter().any(|t| (s + t).abs() < EXACT))
    })
}

/// How near the end of a leader is to this text: beside it, or a level piece below it.
fn leads(path: &[Point], r: &Run) -> bool {
    let [.., before, end] = path else {
        return false;
    };
    let [x, y] = r.local(*end);
    let across = (r.x0 - x).max(x - r.x1).max(0.0);
    let gap = across.hypot((r.low - y).max(y - r.high).max(0.0));
    let from = r.local(*before);
    let is_shelf = (y - from[1]).abs() < EXACT
        && x.min(from[0]) < r.x0 + 0.5 * r.size
        && x.max(from[0]) > r.x1 - 0.5 * r.size
        && (-0.3 * r.size..0.8 * r.size).contains(&(r.low - y));
    gap < 1.1 * r.size || is_shelf
}

/// Where the lines touch the rounds that they lead to, each with a place behind it. A line to a radius can begin at the middle.
fn at_rounds(
    ground: &Ground,
    circles: &[Circle],
    arrows: &Arrows,
    rounds: &[(&Run, Sort)],
) -> Vec<[Point; 2]> {
    let mut out = Vec::new();
    for c in circles.iter().filter(|c| !c.dash && c.radius >= 0.8) {
        for (i, [a, b]) in ground.lines_in(around(c.centre, c.radius + 1.0)) {
            let way = unit(minus(b, a));
            if ground.lines[i].ink != Ink::Full || cross(way, minus(c.centre, a)).abs() > EXACT {
                continue;
            }
            for (end, other) in [(a, b), (b, a)] {
                let off = distance(end, c.centre);
                let out_of = unit(minus(other, c.centre));
                let (tip, from, sort) = if (off - c.radius).abs() < EXACT {
                    (end, other, None)
                } else if off < EXACT {
                    let tip = along(c.centre, out_of, c.radius);
                    (tip, c.centre, Some(Sort::Radius))
                } else {
                    continue;
                };
                let arrow = Arrow {
                    tip,
                    way: unit(minus(tip, from)),
                    long: super::ends::LEAST,
                    slash: true,
                };
                let is_read = |(r, its): &(&Run, Sort)| {
                    sort.is_none_or(|s| s == *its)
                        && c.radius > RING * r.size
                        && distance(other, c.centre) > c.radius + 0.3 * r.size
                        && is_empty(ground, (tip, arrow.way), r.size, Some(c))
                        && leaders_of(ground, &arrows.ends, &arrow)
                            .iter()
                            .any(|path| leads(path, r))
                };
                if rounds.iter().any(is_read) {
                    out.push([tip, from]);
                }
            }
        }
    }
    out
}

/// Each end of a line that has nothing at it and is an end all the same, with a place on its line behind it. None on a page that is so
/// full that it takes too much work.
pub fn bare_ends(ground: &Ground, runs: &[Run], arrows: &Arrows) -> Vec<[Point; 2]> {
    let find = || found(ground, runs, arrows);
    let all = aside(|| ground.work.aside(MOST_WORK, find));
    all.flatten().unwrap_or_default()
}

fn found(ground: &Ground, runs: &[Run], arrows: &Arrows) -> Vec<[Point; 2]> {
    let read = |r: &Run| -> Option<Reading> { read_drawn(r, None).into_iter().next() };
    let sizes: Vec<(&Run, Reading)> = (runs.iter().filter(|r| r.has_digit()))
        .filter_map(|r| Some((r, read(r)?)))
        .filter(|(_, said)| said.is_plain())
        .collect();
    let lengths = (sizes.iter())
        .filter(|(_, said)| said.sort != Sort::Radius)
        .filter_map(|(r, _)| of_number(ground, r));
    let mut out: Vec<[Point; 2]> = lengths.flat_map(|[a, b]| [[a, b], [b, a]]).collect();
    let rounds: Vec<(&Run, Sort)> = (sizes.iter())
        .filter(|(_, said)| said.signed && said.is_round())
        .map(|(r, said)| (*r, said.sort))
        .collect();
    let circles = circles_of(ground, &HashSet::new());
    let is_led = |a: &Arrow| !circles_at(ground, a, &circles).is_empty();
    if !rounds.is_empty() && !arrows.all.iter().any(is_led) {
        out.extend(at_rounds(ground, &circles, arrows, &rounds));
    }
    if out.is_empty() || !pairs_of(ground, arrows, runs).pairs.is_empty() {
        return Vec::new();
    }
    out
}
