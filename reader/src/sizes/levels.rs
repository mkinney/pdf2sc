//! The dimension lines at which a number can stand, seen from the number: level lines with an arrow, over it, under it or beside.
//! Provenance: port of `linesAt`, `split`, `chained`, `whole`, `arrowed` and `crosses` in `web/page/read-limits.js`, of this
//! repository.

use super::bare_ends::is_one;
use super::geometry::{around, box_of, grown};
use super::ground::Ground;
use super::run::Run;
use crate::shapes::{Point, distance};

/// The height of a digit, of the size of its letters.
pub const DIGITS: f64 = 0.72;

/// A line in the axes of the number. `gap`: how far away, in sizes of its letters.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub y: f64,
    pub from: f64,
    pub to: f64,
    pub gap: f64,
}

impl Level {
    pub fn is_same(&self, o: &Self) -> bool {
        (self.y - o.y).abs() < 0.5 && self.from < o.to && o.from < self.to
    }
}

pub fn sorted([a, b]: [Point; 2]) -> [Point; 2] {
    if b[0] < a[0] { [b, a] } else { [a, b] }
}

/// Does the line p-q touch or cross the level line a-b?
pub fn crosses([p, q]: [Point; 2], [a, b]: [Point; 2]) -> bool {
    let (low, high) = if p[1] < q[1] { (p, q) } else { (q, p) };
    if high[1] - low[1] < 0.5 || low[1] > a[1] + 0.8 || high[1] < a[1] - 0.8 {
        return false;
    }
    let part = ((a[1] - low[1]) / (high[1] - low[1])).clamp(0.0, 1.0);
    let x = low[0] + (high[0] - low[0]) * part;
    x > a[0] - 0.8 && x < b[0] + 0.8
}

/// A level line with the pieces that go on from its ends: the part under a number is often drawn for itself.
pub fn whole(ground: &Ground, r: &Run, ends: [Point; 2]) -> [Point; 2] {
    [0, 1].map(|i| {
        let mut end = ends[i];
        for _ in 0..40 {
            let here = around(r.corner(end[0], end[1]), 0.8);
            let next = r.lines(ground, here).into_iter().map(|(_, l)| sorted(l));
            let next = next.into_iter().find(|l| {
                l.iter().all(|p| (p[1] - end[1]).abs() < 0.3)
                    && (l[1 - i][0] - end[0]).abs() < 0.8
                    && l[1][0] - l[0][0] > 0.8
            });
            let Some(next) = next else { break };
            end = next[i];
        }
        end
    })
}

/// Is there an arrow on the level line a-b: the corner of a filled one, or a short slanted line of an open one or a slash? On a sheet
/// without any, is it a dimension line all the same?
fn arrowed(ground: &Ground, r: &Run, [a, b]: [Point; 2]) -> bool {
    let area = grown(box_of(&[r.corner(a[0], a[1]), r.corner(b[0], b[1])]), 0.8);
    let on = |[x, y]: Point| (y - a[1]).abs() < 0.8 && x > a[0] - 0.8 && x < b[0] + 0.8;
    let corner = |(fill, k): (usize, usize)| {
        let f = &ground.fills[fill];
        let (p, q) = (f[k / 2], f[(k / 2 + 1) % f.len()]);
        r.local(if k % 2 == 0 {
            p
        } else {
            super::geometry::middle(p, q)
        })
    };
    let heads = ground.heads.within(area).into_iter();
    heads.map(corner).any(on)
        || r.lines(ground, area).into_iter().any(|(_, [p, q])| {
            distance(p, q) <= 25.0 && (p[0] - q[0]).abs() > 0.5 && crosses([p, q], [a, b])
        })
        || is_one(ground, r, [a[0], b[0]], a[1])
}

/// The nearest first.
pub fn levels_at(ground: &Ground, r: &Run) -> Vec<Level> {
    let em = r.size;
    let (low, high) = (r.y, r.y + DIGITS * em);
    let area = r.area(r.x0 - em, r.x1 + em, low - 1.2 * em, high + 1.2 * em);
    let mut out: Vec<Level> = Vec::new();
    for (_, line) in r.lines(ground, area) {
        let l = sorted(line);
        let y = l[0][1];
        let known = |o: &Level| (o.y - y).abs() < 0.5 && o.from <= l[0][0] && o.to >= l[1][0];
        if (y - l[1][1]).abs() > 0.1 || l[1][0] - l[0][0] < 0.8 || out.iter().any(known) {
            continue;
        }
        let [a, b] = whole(ground, r, l);
        // Over or under its number, or level with it and ending beside it.
        let beside = b[0].min(r.x1) - a[0].max(r.x0) < 0.25 * (r.x1 - r.x0);
        let far = ((low + high) / 2.0 - y).abs() > 0.6 * em;
        if (beside && far) || !arrowed(ground, r, [a, b]) {
            continue;
        }
        out.push(Level {
            y,
            from: a[0],
            to: b[0],
            gap: (low - y).max(y - high).max(0.0) / em,
        });
    }
    out.sort_by(|a, b| a.gap.total_cmp(&b.gap).then(a.from.total_cmp(&b.from)));
    out
}

/// Does a dimension line go between these two numbers?
pub fn split(ground: &Ground, up: &Run, down: &Run) -> bool {
    let between = |l: &Level| l.y > down.y + 0.5 * down.size && l.y < up.y + 0.1 * up.size;
    levels_at(ground, up).iter().any(between)
}

/// In a chain one line goes on through several dimensions. Is there an end of one, an arrow at an upright line, between the
/// middles of these two numbers?
pub fn chained(ground: &Ground, y: f64, a: &Run, b: &Run) -> bool {
    let (m, n) = ((a.x0 + a.x1) / 2.0, (b.x0 + b.x1) / 2.0);
    let (from, to) = (m.min(n), m.max(n));
    let area = box_of(&[b.corner(from, y), b.corner(to, y)]);
    b.lines(ground, area).into_iter().any(|(_, [p, q])| {
        (p[0] - q[0]).abs() < 0.3
            && (p[1] - q[1]).abs() > 2.0
            && p[0] > from
            && p[0] < to
            && arrowed(ground, b, [[p[0], y], [p[0], y]])
    })
}
