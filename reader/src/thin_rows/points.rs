//! The signs of a row that programs draw in many ways (#492): a point as a short stroke, as a dot by any pen or as a filled one, and a slash
//! that is longer than a digit.
//! Provenance: original code; plane geometry.

use super::{Area, As, GAP, Ground, OFF, Row, gap};
use crate::shape::area_of;
use crate::shapes::Point;
use crate::thin_forms::Kind;

/// A point is not longer, and ends where the letters stand.
const POINT: f64 = 0.25;
/// So far a slash goes over and under the row at most, and so wide it is.
const SLASH: f64 = 0.5;
/// So high is one that the net does not know any more.
const LONG: f64 = 1.3;
const SLASH_WIDE: [f64; 2] = [0.2, 1.0];

impl Ground<'_> {
    /// The part of a slash in the row, when it is longer than a digit: it stands between two that are as high as the row.
    pub(super) fn slash(&self, one: usize, row: &Row) -> Option<[Point; 2]> {
        let (own, h) = (self.areas[one], row.cap());
        let [line] = self.forms[one].lines[..] else {
            return None;
        };
        let (mut a, mut b) = (*line.first()?, *line.last()?);
        let on = |p: Point| {
            let (sin, cos) = self.way.sin_cos();
            [cos * p[0] + sin * p[1], cos * p[1] - sin * p[0]]
        };
        if on(a)[1] > on(b)[1] {
            (a, b) = (b, a);
        }
        let (head, foot) = (on(a), on(b));
        let slip = 1.5 * OFF * h;
        let is_over = |far: f64| (-slip..SLASH * h).contains(&far);
        let wide = head[0] - foot[0];
        let is_long = is_over(row.head - head[1]) && is_over(foot[1] - row.foot);
        if !is_long || !(SLASH_WIDE[0] * h..SLASH_WIDE[1] * h).contains(&wide) {
            return None;
        }
        let middle = |a: &Area| (a[0] + a[2]) / 2.0;
        let has_digit = |way: f64| {
            self.near(&own, GAP * h).iter().any(|k| {
                let (b, form) = (&self.areas[*k], &self.forms[*k]);
                let is_sign = form.kind != Kind::Plain || b[2] - b[0] < OFF * h;
                let is_high = (b[1] - row.head).abs().max((b[3] - row.foot).abs()) < slip;
                let is_there = way * (middle(b) - middle(&own)) > 0.0 && gap(&own, b) < GAP * h;
                *k != one && form.pen == self.forms[one].pen && is_sign && is_high && is_there
            })
        };
        let at = |v: f64| {
            let t = ((v - head[1]) / (foot[1] - head[1])).clamp(0.0, 1.0);
            [0, 1].map(|n| a[n] + t * (b[n] - a[n]))
        };
        (has_digit(-1.0) && has_digit(1.0)).then(|| [at(row.head), at(row.foot)])
    }

    /// Is it so small that it can be a point?
    fn is_tiny(&self, one: usize, row: &Row) -> bool {
        let [u0, v0, u1, v1] = self.areas[one];
        (u1 - u0).max(v1 - v0) < POINT * row.cap()
    }

    /// Does a small sign stand on the line of the row? A comma hangs under it.
    fn is_on_line(&self, one: usize, row: &Row) -> bool {
        let ([u0, v0, u1, v1], slip) = (self.areas[one], OFF * row.cap());
        if self.forms[one].pen == self.forms[row.letters[0]].pen {
            return (v1 - row.foot).abs() < slip;
        }
        let is_even = v1 - v0 < 1.3 * (u1 - u0) + 0.1 * slip;
        let is_round = is_even && ((v0 + v1) / 2.0 - row.foot).abs() < slip;
        is_round || v1 - row.foot < 0.4 * slip && row.foot - v1 < slip
    }

    /// Is this a point, or the upper one of a colon? `all`: those that the lower one can be.
    pub(super) fn is_point(&self, one: usize, row: &Row, all: &[usize]) -> bool {
        let middle = |i: usize| (self.areas[i][0] + self.areas[i][2]) / 2.0;
        let is_under = |i: &usize| {
            let off = (middle(*i) - middle(one)).abs();
            self.is_tiny(*i, row) && self.is_on_line(*i, row) && off < OFF * row.cap()
        };
        self.is_tiny(one, row) && (self.is_on_line(one, row) || all.iter().any(is_under))
    }

    /// How the net is shown this sign of the row. A point can be a short stroke, a dot by any pen or a filled one.
    pub(super) fn drawn(&self, one: usize, row: &Row) -> As {
        let form = &self.forms[one];
        let is_own = form.pen == self.forms[row.letters[0]].pen;
        if is_own && form.kind != Kind::Plain || !self.is_point(one, row, &row.more) {
            // One that goes out of the row by little is known as it is.
            let [_, v0, _, v1] = self.areas[one];
            let is_long = form.kind == Kind::Plain && v1 - v0 > LONG * row.cap();
            let slash = is_long.then(|| self.slash(one, row)).flatten();
            return slash.map_or(As::Itself, As::Slash);
        }
        let all = || form.lines.iter().copied().flatten();
        let down = |p: &Point| self.way.cos() * p[1] - self.way.sin() * p[0];
        let lowest = all().max_by(|a, b| down(a).total_cmp(&down(b)));
        match lowest {
            Some(p) if is_own => As::Point(*p),
            _ => {
                let [x0, y0, x1, y1] = area_of(all());
                As::Point([(x0 + x1) / 2.0, (y0 + y1) / 2.0])
            }
        }
    }
}
