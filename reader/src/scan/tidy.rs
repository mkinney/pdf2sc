//! Makes a traced drawing exact again, as a program had drawn it: lines that are nearly level become level, what lies nearly in one row
//! comes into one, and lines end where they meet others. Each place moves by a pixel or two at most.
//! Provenance: original code.

use super::arrows::Arrow;
use super::fit::{Circle, cross, dot, minus};
use super::lines::{Bow, Found, MOVED, Sight, Stroke, alike};
use crate::shapes::{Point, distance};

/// How far things may move, in pixels.
pub struct Slack {
    /// Lines and middles this near to one row are in one row.
    pub row: f64,
    /// Ends this near to a line or an arc are on it.
    pub end: f64,
    /// The same for a tip that stands square on a line: its ink can smear over it.
    pub tip: f64,
}

impl Slack {
    pub fn of(cap: f64) -> Self {
        Self {
            row: (0.045 * cap).max(1.0),
            end: 1.5 + 0.1 * cap,
            tip: (0.25 * cap).max(1.5 + 0.1 * cap),
        }
    }
}

/// 0: it runs along x, so its y is one number. 1: the other way.
pub fn level(s: &Stroke) -> Option<usize> {
    (0..2).find(|k| s.a[1 - k] == s.b[1 - k] && s.a[*k] != s.b[*k])
}

/// Values that are nearly the same become one: their mean, by weight.
fn rows(mut all: Vec<(f64, f64)>, near: f64) -> Vec<(f64, f64)> {
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut first = f64::MIN;
    let (mut sum, mut weight) = (0.0, 0.0);
    let mut own: Vec<f64> = Vec::new();
    let mut close = |own: &mut Vec<f64>, sum: f64, weight: f64| {
        out.extend(own.drain(..).map(|v| (v, sum / weight)));
    };
    for (v, w) in all {
        let mean = if weight > 0.0 { sum / weight } else { f64::MIN };
        if v - mean > near || v - first > 2.0 * near {
            close(&mut own, sum, weight);
            (sum, weight, first) = (0.0, 0.0, v);
        }
        own.push(v);
        (sum, weight) = (sum + v * w, weight + w);
    }
    close(&mut own, sum, weight);
    out
}

fn look_up(rows: &[(f64, f64)], v: f64) -> f64 {
    let at = rows.binary_search_by(|r| r.0.total_cmp(&v));
    at.ok().map_or(v, |k| rows[k].1)
}

/// Lines that are nearly level become so, and all lines and middles come into common rows.
pub fn levelled(found: &mut Found, slack: &Slack, sight: &Sight) {
    for s in &mut found.strokes {
        let long = s.long();
        for k in 0..2 {
            let off = (s.a[k] - s.b[k]).abs();
            // Where a dash meets an edge its end is drawn to it.
            let row = slack.row * if long < 20.0 * slack.row { 1.6 } else { 1.3 };
            if off < row.min(0.12 * long).max(0.004 * long) && off < 0.1 * long {
                let mean = sight.row_of(s, k);
                (s.a[k], s.b[k]) = (mean, mean);
                break;
            }
        }
    }
    for k in 0..2 {
        let strokes = found.strokes.iter().filter(|s| level(s) == Some(1 - k));
        let strokes = strokes.map(|s| (s.a[k], s.long()));
        let bows = found.bows.iter().map(|b| {
            let sure = if b.is_whole() { 2.0 } else { 0.3 };
            (b.circle.centre[k], sure * b.circle.radius * b.sweep)
        });
        let rows = rows(strokes.chain(bows).collect(), slack.row);
        for s in &mut found.strokes {
            if level(s) == Some(1 - k) {
                let v = look_up(&rows, s.a[k]);
                (s.a[k], s.b[k]) = (v, v);
            }
        }
        for b in &mut found.bows {
            b.circle.centre[k] = look_up(&rows, b.circle.centre[k]);
        }
    }
    let radii = found.bows.iter();
    let radii = radii.map(|b| (b.circle.radius, b.sweep * b.circle.radius));
    let radii = rows(radii.collect(), 0.8 * slack.row);
    for b in &mut found.bows {
        b.circle.radius = look_up(&radii, b.circle.radius);
    }
}

/// Where two lines cross, when both are drawn on. None: they lie nearly the same way.
pub fn crossing([a, b]: [Point; 2], [c, d]: [Point; 2]) -> Option<Point> {
    let (u, v) = (minus(b, a), minus(d, c));
    let by = cross(u, v);
    if by.abs() < 0.1 * u[0].hypot(u[1]) * v[0].hypot(v[1]) {
        return None;
    }
    let t = cross(minus(c, a), v) / by;
    // A level line stays exactly level.
    Some([0, 1].map(|k| if v[k] == 0.0 { c[k] } else { a[k] + t * u[k] }))
}

/// How far a place is from the line between two others.
pub fn off([a, b]: [Point; 2], p: Point) -> f64 {
    let (way, to) = (minus(b, a), minus(p, a));
    let share = dot(way, to) / dot(way, way).max(1e-9);
    let share = share.clamp(0.0, 1.0);
    distance(p, [0, 1].map(|k| a[k] + share * way[k]))
}

/// The place on a circle where a line meets it, the nearest one to `p`.
pub fn on_circle(c: &Circle, [a, b]: [Point; 2], p: Point) -> Option<Point> {
    let long = distance(a, b).max(1e-9);
    let way = minus(b, a).map(|v| v / long);
    let foot = dot(minus(c.centre, a), way);
    let foot = [0, 1].map(|k| a[k] + foot * way[k]);
    let gap = c.radius.powi(2) - distance(foot, c.centre).powi(2);
    if gap < 0.0 {
        return None;
    }
    let by = gap.sqrt();
    let ends = [-by, by].map(|s| [0, 1].map(|k| foot[k] + s * way[k]));
    ends.into_iter()
        .min_by(|q, r| distance(*q, p).total_cmp(&distance(*r, p)))
}

/// How far a level line was moved from its thinned pixels to the middle of its ink.
fn moved(s: &Stroke) -> f64 {
    let by = |along: usize| (s.a[1 - along] - s.middle()[1 - along]).abs().min(MOVED);
    level(s).map_or(0.0, by)
}

/// The ends of lines go to the lines that they touch. At a corner where a pen began and ended there is a notch, and both lines end short
/// of the place where they cross. The ends are those of the thinned pixels: a level line that moved away from its own may be as much farther.
pub fn cornered(strokes: &mut [Stroke], slack: &Slack) {
    let old = strokes.iter().map(|s| ([s.a, s.b], s.weight, moved(s)));
    let old: Vec<([Point; 2], Option<f64>, f64)> = old.collect();
    for (i, s) in strokes.iter_mut().enumerate() {
        let (mine, weight, _) = old[i];
        for (p, e) in [(mine[0], true), (mine[1], false)] {
            let near = old.iter().enumerate().filter(|(k, _)| *k != i);
            let met = near.filter_map(|(_, (l, its, by))| {
                let q = crossing(mine, *l)?;
                let is_near = |p: Point| distance(p, q) < 1.6 * slack.end + by;
                let notch = || l.iter().any(|p| is_near(*p)) && alike(weight, *its);
                (is_near(p) && (off(*l, p) < slack.end || notch())).then_some(q)
            });
            let Some(q) = met.min_by(|q, r| distance(*q, p).total_cmp(&distance(*r, p))) else {
                continue;
            };
            // Not over its other end.
            if distance(q, mine[usize::from(e)]) < 0.5 * distance(mine[0], mine[1]) {
                continue;
            }
            if e {
                s.a = q;
            } else {
                s.b = q;
            }
        }
    }
}

/// Lines that end at a whole circle end on it.
pub fn to_circles(strokes: &mut [Stroke], bows: &[Bow], slack: &Slack) {
    for s in strokes {
        for e in [true, false] {
            let p = if e { s.a } else { s.b };
            let gap = |b: &Bow| (distance(p, b.circle.centre) - b.circle.radius).abs();
            let near = bows.iter().filter(|b| b.is_whole() && gap(b) < slack.end);
            let Some(b) = near.min_by(|b, c| gap(b).total_cmp(&gap(c))) else {
                continue;
            };
            let met =
                on_circle(&b.circle, [s.a, s.b], p).filter(|q| distance(*q, p) < 8.0 * slack.end);
            let Some(q) = met.filter(|q| distance(*q, p) < slack.end * 2.0) else {
                continue;
            };
            if e {
                s.a = q;
            } else {
                s.b = q;
            }
        }
    }
}

/// The tips go to the lines that they touch, along their own line.
pub fn tipped(arrows: &mut [Arrow], strokes: &[Stroke], slack: &Slack) {
    for a in arrows {
        let back = [0, 1].map(|k| a.tip[k] - a.way[k] * a.long);
        let own = |s: &&Stroke| {
            let way = s.way();
            cross(way, a.way).abs() < 0.06
                && off([s.a, s.b], a.tip) < slack.end
                && off([s.a, s.b], back) < slack.end
        };
        let Some(line) = strokes
            .iter()
            .filter(own)
            .max_by(|s, t| s.long().total_cmp(&t.long()))
        else {
            continue;
        };
        let mine = [line.a, line.b];
        let met = strokes
            .iter()
            .filter(|s| {
                let square = dot(s.way(), a.way).abs() < 0.1;
                off([s.a, s.b], a.tip) < if square { slack.tip } else { slack.end }
            })
            .filter_map(|s| crossing(mine, [s.a, s.b]))
            .filter(|q| distance(*q, a.tip) < slack.tip.max(1.6 * slack.end))
            .min_by(|q, r| distance(*q, a.tip).total_cmp(&distance(*r, a.tip)));
        let way = line.way();
        let same = if dot(way, a.way) < 0.0 { -1.0 } else { 1.0 };
        a.way = way.map(|v| v * same);
        a.tip = met.unwrap_or_else(|| {
            let along = dot(minus(a.tip, line.a), way);
            [0, 1].map(|k| line.a[k] + along * way[k])
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{crossing, on_circle, rows};
    use crate::scan::fit::Circle;

    #[test]
    fn values_that_are_nearly_the_same_become_one() {
        let out = rows(vec![(10.0, 1.0), (30.0, 1.0), (10.6, 3.0)], 1.0);
        assert_eq!(out.len(), 3);
        assert!((out[0].1 - 10.45).abs() < 1e-9 && out[0].1 == out[1].1);
        assert_eq!(out[2], (30.0, 30.0));
    }

    #[test]
    fn a_line_meets_another_and_a_circle_exactly() {
        let level = [[0.0, 5.0], [9.0, 5.0]];
        assert_eq!(crossing([[3.0, 0.0], [3.0, 4.0]], level), Some([3.0, 5.0]));
        let c = Circle {
            centre: [0.0, 5.0],
            radius: 4.0,
        };
        assert_eq!(on_circle(&c, level, [5.0, 5.0]), Some([4.0, 5.0]));
    }
}
