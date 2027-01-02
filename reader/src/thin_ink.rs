//! Ink that stands in a row of drawn letters and was not read (#492): a point by another pen, a digit that touches another one, a slash
//! that is too long. Whatever it is, the row has a doubt there: without its point 62.5 is 625.
//! What stands in a row and is a line of the drawing for sure gives none: the frame around a size, the edge beside it, an arrow head.
//! A digit that touches a line is one sign with what it touches. So each stroke of a sign is looked at by itself too: those that are as high
//! as the row, on its line and next to it, give a doubt, also a single upright one, which can be a 1.
//! Provenance: original code; plane geometry.

use crate::Text;
use crate::scan::{CAPITAL, Doubtful};
use crate::shape::area_of;
use crate::shapes::{Point, distance};
use crate::thin_forms::is_straight;

/// Heights of a capital: what is not longer can be a point, a comma or a dash.
const SMALL: f64 = 0.35;
/// So far over or under the row a small one can stand, and so far from its ends any of them.
const OVER: f64 = 0.3;
const BESIDE: f64 = 0.5;
/// The same for a sign that is as high as the row and stands on its line, as the 1 of 1 1/2: between two words there is more room.
const WORD: f64 = 1.3;
const EVEN: f64 = 0.15;
/// The same for a small one that can be of a line: it stands in the row.
const IN: f64 = 0.1;
/// A longer level or upright stroke is no 1, and what is larger than this is no sign of the row.
const LONG: f64 = 1.35;
const LARGE: f64 = 2.5;
/// So flat is a level stroke.
const FLAT: f64 = 0.12;
/// So wide is one straight stroke that can be a 1 at most, also in slanted letters. A tick at the end of a line is wider.
const LEAN: f64 = 0.4;

/// A piece of ink that is as small as a letter.
pub(crate) struct Ink {
    /// Each stroke, or the outline of each filled shape.
    lines: Vec<Vec<Point>>,
    /// The middle of its box, and how far its corners are from there.
    at: Point,
    reach: f64,
    is_straight: bool,
    /// It touches a longer line, or nobody looked whether it does.
    is_held: bool,
    /// An arrow head, if it is not as small as a point.
    pub is_arrow: bool,
}

impl Ink {
    pub fn of(lines: &[&[Point]], is_held: bool) -> Self {
        let [x0, y0, x1, y1] = area_of(lines.iter().copied().flatten());
        Self {
            at: [(x0 + x1) / 2.0, (y0 + y1) / 2.0],
            reach: distance([x0, y0], [x1, y1]) / 2.0,
            is_straight: matches!(lines, [one] if is_straight(one)),
            lines: lines.iter().map(|l| l.to_vec()).collect(),
            is_held,
            is_arrow: false,
        }
    }

    /// Where a sign of this row can have been lost in it. With `only_small`, a point of it.
    fn lost(&self, t: &Text, only_small: bool) -> Option<Point> {
        let cap = CAPITAL * t.height;
        let on = |p: &Point| {
            let (x, y) = (p[0] - t.at[0], p[1] - t.at[1]);
            let [a, b] = t.along;
            [(a * x + b * y) / cap, (b * x - a * y) / cap]
        };
        let long = t.width / cap;
        // Most of the ink of a page is far away.
        let [u, v] = on(&self.at);
        let room = LARGE + self.reach / cap;
        if u < -room || u > long + room || v.abs() > room {
            return None;
        }
        let places = self.lines.iter().map(|l| l.iter().map(on).collect());
        let places: Vec<Vec<Point>> = places.collect();
        if self.is_in(&places, long, only_small) {
            return Some(self.at);
        }
        if only_small || self.is_arrow {
            return None;
        }
        let digit = digit_of(&places, long);
        let strokes = || digit.iter().flat_map(|n| &self.lines[*n]);
        let [x0, y0, x1, y1] = area_of(strokes());
        (!digit.is_empty()).then_some([(x0 + x1) / 2.0, (y0 + y1) / 2.0])
    }

    /// Can it be, as it is, a sign of a row that is so long? `places`: its lines along the row and up, in heights of a capital.
    fn is_in(&self, places: &[Vec<Point>], long: f64, only_small: bool) -> bool {
        let [u0, v0, u1, v1] = area_of(places.iter().flatten());
        let (wide, high, middle) = (u1 - u0, v1 - v0, (v0 + v1) / 2.0);
        let is_small = wide.max(high) < SMALL;
        let is_flat = self.is_straight && !is_small && high < FLAT;
        let is_upright = self.is_straight && !is_small && wide < FLAT;
        let is_around = u0 < 0.1 && u1 > long - 0.1 && high > 1.0;
        let is_line = is_around
            || wide.max(high) > LARGE
            || is_upright && high > LONG
            || self.is_held && (is_flat || is_upright)
            || self.is_arrow && !is_small;
        if is_line || only_small && !is_small {
            return false;
        }
        let over = match (is_small, self.is_held) {
            (true, false) => OVER,
            (true, true) => IN,
            (false, _) => 0.0,
        };
        // A dash behind a number goes on as a line.
        let is_digit = v0.abs() < EVEN && (v1 - 1.0).abs() < EVEN;
        let beside = match (self.is_held || is_flat, is_digit) {
            (true, _) => 0.0,
            (false, true) => WORD,
            (false, false) => BESIDE,
        };
        (-over..1.0 + over).contains(&middle) && u0 < long + beside && u1 > -beside
    }
}

/// The strokes of a sign that make a digit of a row that is so long, when they are as high as it, stand on its line and next to it. A level
/// one alone is none, and none is counted for how high the digit is.
fn digit_of(places: &[Vec<Point>], long: f64) -> Vec<usize> {
    let areas = places.iter().map(|l| area_of(l.iter())).enumerate();
    let of_row = areas.filter(|(_, [u0, v0, u1, v1])| {
        let is_high = *v0 > -EVEN && *v1 < 1.0 + EVEN && v1 - v0 > FLAT;
        is_high && *u0 < long + WORD && *u1 > -WORD
    });
    let (all, areas): (Vec<usize>, Vec<[f64; 4]>) = of_row.unzip();
    let corners: Vec<Point> = (areas.iter())
        .flat_map(|[u0, v0, u1, v1]| [[*u0, *v0], [*u1, *v1]])
        .collect();
    let [u0, v0, u1, v1] = area_of(corners.iter());
    let is_even = v0.abs() < EVEN && (v1 - 1.0).abs() < EVEN;
    let is_tick = matches!(all[..], [one] if is_straight(&places[one])) && u1 - u0 > LEAN;
    if is_even && !is_tick { all } else { Vec::new() }
}

/// A doubt for each of these texts at the ink that stands in its row. `only_small`: nobody looked what the strokes of this page are, and only
/// a point is told from a line.
pub(crate) fn doubt(texts: &mut [Text], ink: &[&Ink], only_small: bool) {
    for t in texts {
        let of_row: Vec<Point> = (ink.iter()).filter_map(|i| i.lost(t, only_small)).collect();
        for at in of_row {
            // It can have one already, where it was looked at as a letter.
            let is_there = |d: &Doubtful| d.sign == '.' && distance(d.at, at) < FLAT * t.height;
            if !t.unclear.iter().any(is_there) {
                t.unclear.push(Doubtful {
                    at,
                    sign: '.',
                    other: None,
                    lost: false,
                    second: false,
                });
            }
        }
    }
}
