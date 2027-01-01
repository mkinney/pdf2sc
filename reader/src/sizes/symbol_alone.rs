//! Can two circles and a cone be views of a part, or are they the symbol for the projection (#201)?
//! Provenance: original code; plane geometry.

use super::symbol::{Limits, MOST, dot, is_narrow_arc};
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};

/// Points: lines that are nearer touch.
const TOUCH: f64 = 0.5;
/// Points: an extension line of a size begins no farther away, also beside a small symbol.
const BEGINS: f64 = 12.0;

/// One pair of circles and one cone beside it.
pub struct Shape {
    pub centre: Point,
    /// Of the small and of the large circle.
    pub radii: [f64; 2],
    /// Unit vector along the way from the circles to the cone, rotated by the sheet's skew.
    pub along: Point,
    /// Unit vector across the cone, perpendicular to `along`.
    pub across: Point,
    /// The narrow and the wide end of the cone, each from its lower to its higher corner.
    pub ends: [[Point; 2]; 2],
    pub limits: Limits,
}

/// Does the line have a point in this box?
fn meets([p, q]: [Point; 2], [low, high]: [Point; 2]) -> bool {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for k in 0..2 {
        let way = q[k] - p[k];
        if way.abs() < 1e-9 {
            if !(low[k]..=high[k]).contains(&p[k]) {
                return false;
            }
            continue;
        }
        let [a, b] = [(low[k] - p[k]) / way, (high[k] - p[k]) / way];
        from = from.max(a.min(b));
        to = to.min(a.max(b));
    }
    from <= to
}

impl Shape {
    fn axes(&self) -> [Point; 2] {
        [self.along, self.across]
    }

    fn local(&self, p: Point) -> [f64; 2] {
        let d = [p[0] - self.centre[0], p[1] - self.centre[1]];
        [dot(d, self.along), dot(d, self.across)]
    }

    pub fn says(&self) -> &'static str {
        let away = |end: [Point; 2]| {
            let mid = [0, 1].map(|k| (end[0][k] + end[1][k]) / 2.0);
            self.local(mid)[0].abs()
        };
        let [narrow, wide] = self.ends.map(away);
        if narrow < wide { "third" } else { "first" }
    }

    /// The box around both halves and all between them, wider by `more` on each side.
    fn around(&self, more: f64) -> [Point; 2] {
        let mut low = self.centre.map(|n| n - self.radii[1]);
        let mut high = self.centre.map(|n| n + self.radii[1]);
        for p in self.ends.iter().flatten() {
            for k in 0..2 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
        [low.map(|n| n - more), high.map(|n| n + more)]
    }

    /// The middle of the box around both halves.
    pub fn middle(&self) -> Point {
        let [low, high] = self.around(0.0);
        [0, 1].map(|k| (low[k] + high[k]) / 2.0)
    }

    /// The box of the symbol, and each of its centre lines as a sign of its own, so that what stands beside them does not go with
    /// them. A line that goes on beyond the symbol for more than its larger circle is wide is none: nobody knows what it is.
    pub fn signs(&self, page: &Page) -> Vec<[Point; 4]> {
        let [low, high] = self.around(TOUCH);
        let far = self.around(2.0 * self.radii[1]);
        let is_near = |line: [Point; 2]| line.iter().all(|p| meets([*p; 2], far));
        let is_own = |line: &[Point; 2]| {
            let own = self.is_centre(*line) || self.is_mark(*line);
            own && is_near(*line) && meets(*line, [low, high])
        };
        let mut out = vec![[low, [high[0], low[1]], high, [low[0], high[1]]]];
        let lines = page.lines.iter().map(|(line, _)| *line).filter(is_own);
        out.extend(lines.map(|[p, q]| [p, q, q, p]));
        out
    }

    /// One of the four edges of the cone, or a piece of it.
    fn is_edge(&self, line: [Point; 2]) -> bool {
        let [[a, b], [c, d]] = self.ends;
        let pos = self.limits.pos;
        let on = |p: &Point, [from, to]: [Point; 2]| {
            let way = distance(from, to);
            let off = (to[0] - from[0]) * (p[1] - from[1]) - (to[1] - from[1]) * (p[0] - from[0]);
            off.abs() < pos * way && distance(from, *p).max(distance(*p, to)) < way + pos
        };
        [[a, b], [c, d], [a, c], [b, d]]
            .into_iter()
            .any(|edge| line.iter().all(|p| on(p, edge)))
    }

    /// A centre line: along the way through both halves, or across through the circles.
    fn is_centre(&self, line: [Point; 2]) -> bool {
        let slip = self.limits.pos + 0.05 * self.radii[1];
        (0..2).any(|k| line.iter().all(|p| self.local(*p)[k].abs() < slip))
    }

    /// A short stroke with its middle on a centre line, as in a small cross. No wall and no outline is like that.
    fn is_mark(&self, [p, q]: [Point; 2]) -> bool {
        let middle = [0, 1].map(|k| (p[k] + q[k]) / 2.0);
        distance(p, q) < self.radii[0] && self.is_centre([middle; 2])
    }

    /// A piece of one of the circles that is drawn as a short line.
    fn is_chord(&self, [p, q]: [Point; 2]) -> bool {
        let len = distance(p, q);
        if !self.limits.traced {
            let on = |r: f64| {
                let is = |n: Point| (distance(n, self.centre) - r).abs() < self.limits.slip(r);
                is(p) && is(q)
            };
            return len < self.radii[0] / 2.0 && self.radii.into_iter().any(on);
        }
        let mid = [0, 1].map(|k| (p[k] + q[k]) / 2.0);
        let dm = distance(mid, self.centre);
        self.radii.into_iter().any(|r| {
            let tol = self.limits.pos + 0.05 * r;
            let is = |n: Point| (distance(n, self.centre) - r).abs() < tol;
            len < 1.55 * r && dm > 0.55 * r && is(p) && is(q)
        })
    }

    /// An extension line of a size begins beside an edge or a circle, in line with it.
    fn is_extension(&self, line: [Point; 2]) -> bool {
        let reach = self.around(self.radii[1].max(BEGINS));
        let begins = |p: &Point| meets([*p; 2], reach);
        let long = distance(line[0], line[1]);
        let flat = 0.1 + self.limits.turn * long;
        let in_line = |k: usize| {
            let round = self.radii.iter().flat_map(|r| [-r, *r]);
            let corners = self.ends.iter().flatten().map(|p| self.local(*p)[k]);
            let mut all = round.chain(corners);
            let [a, b] = line.map(|p| self.local(p)[k]);
            let mid = (a + b) / 2.0;
            (a - b).abs() < flat && all.any(|at| (mid - at).abs() < self.limits.pos)
        };
        line.iter().any(begins) && (0..2).any(in_line)
    }

    /// An edge of another view of the same thing: as wide as one of the circles, and in line with it.
    fn is_in_line(&self, line: [Point; 2]) -> bool {
        let long = distance(line[0], line[1]);
        let flat = self.limits.pos + self.limits.turn * long;
        (0..2).any(|k| {
            let [a, b] = line.map(|p| self.local(p)[k]);
            let [u, v] = line.map(|p| self.local(p)[1 - k]);
            let as_wide = |r: &f64| ((a - b).abs() - 2.0 * r).abs() < self.limits.pos;
            ((a + b) / 2.0).abs() < self.limits.pos
                && (u - v).abs() < flat
                && self.radii.iter().any(as_wide)
        })
    }

    fn is_free_line(&self, line: [Point; 2]) -> bool {
        let long = distance(line[0], line[1]);
        let flat = 0.1 + self.limits.turn * long;
        let level = (0..2).any(|k| (self.local(line[0])[k] - self.local(line[1])[k]).abs() < flat);
        let near = |more: f64| meets(line, self.around(more));
        !(near(TOUCH)
            || (near(self.radii[1]) && !level)
            || self.is_extension(line)
            || self.is_in_line(line))
    }

    /// A small open arc bridging one of the four corners of the cone (rounded by thinning on a picture).
    fn is_corner_arc(&self, arc: &Arc) -> bool {
        if !self.limits.traced || arc.sweep > 3.5 || arc.radius > 0.6 * self.radii[1] {
            return false;
        }
        let [p, m, q] = [arc.from, arc.from + arc.sweep / 2.0, arc.from + arc.sweep].map(|ang| {
            [
                arc.centre[0] + arc.radius * ang.cos(),
                arc.centre[1] + arc.radius * ang.sin(),
            ]
        });
        let [[a, b], [c, d]] = self.ends;
        let corners = [a, b, c, d];
        corners.into_iter().any(|corner| {
            distance(p, corner) < self.limits.corner
                && distance(q, corner) < self.limits.corner
                && distance(m, corner) < self.limits.corner
        })
    }

    /// A quadrant loop inside the small circle formed where both perpendicular centre lines cross it on a picture:
    /// inscribed circle of radius `(sqrt(2) - 1) * r` tangent to both axes and to the small circle.
    fn is_quadrant_arc(&self, arc: &Arc, has_axes: bool) -> bool {
        if !self.limits.traced || !has_axes || arc.radius >= 0.55 * self.radii[0] {
            return false;
        }
        let [u, v] = self.local(arc.centre);
        let pos = self.limits.pos;
        (u.abs() - arc.radius).abs() < pos
            && (v.abs() - arc.radius).abs() < pos
            && (distance(arc.centre, self.centre) + arc.radius - self.radii[0]).abs() < pos
    }

    fn is_own(&self, arc: &Arc, has_axes: bool) -> bool {
        let concentric = distance(arc.centre, self.centre) < self.limits.slip(self.radii[1])
            && (self.radii.iter()).any(|r| (arc.radius - r).abs() < self.limits.slip(*r));
        if concentric || !self.limits.traced {
            return concentric;
        }
        let [along, across] = self.axes();
        is_narrow_arc(arc, self.ends[0], self.centre, (along, across), self.limits)
            || self.is_corner_arc(arc)
            || self.is_quadrant_arc(arc, has_axes)
    }

    fn is_free_arc(&self, arc: &Arc) -> bool {
        let [low, high] = self.around(self.radii[1] + arc.radius);
        let away = (0..2).any(|k| !(low[k]..=high[k]).contains(&arc.centre[k]));
        let in_line = (0..2).any(|k| self.local(arc.centre)[k].abs() < self.limits.pos);
        away && !(arc.sweep > MOST && in_line)
    }

    /// A text between the halves, or a size close by.
    fn is_free_text(&self, text: &Text) -> bool {
        let [x, y] = text.along;
        let up = [y * text.height / 2.0, -x * text.height / 2.0];
        let from = [text.at[0] + up[0], text.at[1] + up[1]];
        let row = [from, [from[0] + x * text.width, from[1] + y * text.width]];
        let said = &text.text;
        let digit = said.contains(|c: char| c.is_ascii_digit());
        let word = said.contains(|c: char| c.is_alphabetic() && c != 'R');
        let size = said.contains(['Ø', 'ø', '⌀', '°', '±']) || (digit && !word);
        let more = if size { self.radii[1] } else { TOUCH };
        !meets(row, self.around(more + text.height / 2.0))
    }

    /// A small crossing or corner blob on the symbol's own ink that a blurred picture took for a dot (12-gon in scan/sheet.rs).
    fn is_own_dot(&self, fill: &[Point]) -> bool {
        if !self.limits.traced || fill.len() < 8 {
            return false;
        }
        let n = fill.len() as f64;
        let mid = [0, 1].map(|k| fill.iter().map(|p| p[k]).sum::<f64>() / n);
        let radius = fill.iter().map(|p| distance(*p, mid)).fold(0.0, f64::max);
        if radius > (2.0 * self.limits.pos).min(0.6 * self.radii[0]) {
            return false;
        }
        let on_circle = self
            .radii
            .into_iter()
            .any(|r| (distance(mid, self.centre) - r).abs() < self.limits.pos);
        self.is_centre([mid; 2]) || self.is_edge([mid; 2]) || on_circle
    }

    /// Is it no view of a part for sure? Nothing but its centre lines touches it or stands between its halves: the walls of a
    /// hole and its face go on from the cone, and the outline of its view stands between. No size belongs to it, and no other
    /// view is in line with it. What stands close by is at most the box and the words of a title block.
    pub fn alone(&self, page: &Page) -> bool {
        let is_own =
            |l| self.is_edge(l) || self.is_chord(l) || self.is_centre(l) || self.is_mark(l);
        let is_line = |l: [Point; 2]| is_own(l) || self.is_free_line(l);
        let touch = self.around(TOUCH);
        let has_axes = page.lines.iter().any(|(l, _)| {
            meets(*l, touch) && self.is_centre(*l) && distance(l[0], l[1]) > self.radii[0]
        });
        let fills_ok = page.fills.iter().all(|fill| {
            let touches = fill.iter().any(|p| meets([*p; 2], touch));
            !touches
                || self.is_own_dot(fill)
                || (fill.len() != 3 && fill.iter().all(|p| self.is_centre([*p; 2])))
        });
        page.lines.iter().all(|(line, _)| is_line(*line))
            && (page.arcs.iter())
                .all(|(arc, _)| self.is_own(arc, has_axes) || self.is_free_arc(arc))
            && page.texts.iter().all(|t| self.is_free_text(t))
            && fills_ok
    }
}
