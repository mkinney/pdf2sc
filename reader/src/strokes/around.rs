//! What stands around a row of strokes, and says that it is no dashed line: an edge at a gap, a letter in it, an arrow head, a word.
//! Provenance: original code; plane geometry. The first rule is that for pictures (#565).

use super::left::is_within;
use super::{ABOUT, BESIDE, Joined, Strokes, TOUCH, WIDEST, is_along, is_near, middle};
use crate::one_pen::{AT, Line, cross, dot, minus, off, way_of};
use crate::pen::Pen;
use crate::scan::CAPITAL_HIGH;
use crate::shapes::{Arc, Point, distance};
use crate::size_lines::is_on;
use std::f64::consts::TAU;

/// Points beside a gap: what ends there stands in it, such as a letter that is drawn with strokes.
const IN_GAP: f64 = 0.5 * CAPITAL_HIGH;
/// Heights of a text above the line that it stands on: a line between these runs through it.
const IN_TEXT: [f64; 2] = [0.05, 0.7];
/// The sine of the least angle at which a line comes to a row and does not run beside it.
const ASLANT: f64 = 0.1;

fn ends_of(arc: &Arc) -> [Point; 2] {
    [arc.from, arc.from + arc.sweep].map(|turn| {
        let (sin, cos) = turn.sin_cos();
        [
            arc.centre[0] + arc.radius * cos,
            arc.centre[1] + arc.radius * sin,
        ]
    })
}

impl Strokes<'_> {
    /// Was the pen lifted in this gap? Not where anything else begins, ends or runs through at one of its two ends, and not where
    /// something stands in it. What the same pen draws along the row says nothing.
    pub fn is_open(&self, gap: Line, pen: Option<&Pen>) -> bool {
        let (long, way) = (distance(gap[0], gap[1]), way_of(gap));
        let is_in = |p: &Point| {
            let to = minus(*p, gap[0]);
            (AT..long - AT).contains(&dot(to, way)) && cross(way, to).abs() < IN_GAP
        };
        let by_line = |(line, its): &(Line, Option<Pen>)| {
            let is_own = its.as_ref() == pen && is_along(*line, gap, BESIDE);
            !is_own && (gap.iter().any(|p| off(*p, *line) < AT) || line.iter().any(is_in))
        };
        let by_arc = |(arc, _): &(Arc, Pen)| {
            let is_whole = arc.sweep > TAU - 0.02;
            gap.iter().any(|p| is_on(arc, *p)) || !is_whole && ends_of(arc).iter().any(is_in)
        };
        !self.page.arcs.iter().any(by_arc)
            && !self
                .page
                .lines
                .iter()
                .zip(&self.known)
                .any(|(line, known)| !known && by_line(line))
            && !self.has_letters(middle(gap))
    }

    /// Whether lines end at two places of this gap, as the walls of two holes end at their floors: then the strokes on both sides are two
    /// lines, and between them is the part. Such a line aims at the gap and stops at most one gap before it, for its own pattern can run
    /// out there. It counts in any pen, and also when it is known as a stroke of another row. One that goes on behind the gap does not.
    /// At one place alone a line ends at a line that goes on, where that has a gap by chance.
    pub fn is_ended(&self, gap: Line) -> bool {
        let (long, way) = (distance(gap[0], gap[1]), way_of(gap));
        let beside = |p: Point| cross(way, minus(p, gap[0]));
        let place = |(line, pen): &(Line, Option<Pen>)| {
            let [near, far] = if beside(line[0]).abs() < beside(line[1]).abs() {
                *line
            } else {
                [line[1], line[0]]
            };
            let (left, side) = (beside(near), beside(far).signum());
            let across = cross(way, way_of(*line)).abs();
            if across < ASLANT || left * side < -AT || !is_within(left.abs() / across, long) {
                return None;
            }
            // Where it meets the row.
            let ahead = minus(near, far).map(|v| v * left / (beside(far) - left));
            let at = dot(minus([0, 1].map(|k| near[k] + ahead[k]), gap[0]), way);
            let goes_on = |(other, its): &(Line, Option<Pen>)| {
                let is_behind = |p: &Point| beside(*p) * side < -AT && distance(*p, near) < WIDEST;
                its == pen && other.iter().any(is_behind) && is_along(*other, *line, ABOUT)
            };
            let is_here = (-AT..long + AT).contains(&at);
            (is_here && !self.page.lines.iter().any(goes_on)).then_some(at)
        };
        let places = self.page.lines.iter().filter_map(place);
        let ends = places.fold([f64::MAX, f64::MIN], |[low, high], at| {
            [low.min(at), high.max(at)]
        });
        ends[1] - ends[0] > AT
    }

    /// Whether a line lies along this gap, and in it.
    pub fn is_filled(&self, gap: Line) -> bool {
        let (long, way) = (distance(gap[0], gap[1]), way_of(gap));
        let is_in = |line: Line| {
            let [p, q] = line.map(|p| dot(minus(p, gap[0]), way));
            p.max(q).min(long) - p.min(q).max(0.0) > TOUCH && is_along(line, gap, BESIDE)
        };
        self.lines().any(is_in)
    }

    /// Whether a text or a filled letter stands at this place.
    fn has_letters(&self, p: Point) -> bool {
        let in_text = self.page.texts.iter().any(|t| {
            let to = minus(p, t.at);
            // The page has y down, and letters go up.
            let high = cross(to, t.along) / t.height.max(1e-9);
            (0.0..t.width).contains(&dot(to, t.along)) && (IN_TEXT[0]..IN_TEXT[1]).contains(&high)
        });
        let in_shape = |shape: &Vec<Point>| {
            (0..2).all(|k| shape.iter().any(|q| q[k] < p[k]) && shape.iter().any(|q| q[k] > p[k]))
        };
        let in_blot = |b: &[f64; 4]| b[0] < p[0] && p[0] < b[2] && b[1] < p[1] && p[1] < b[3];
        in_text || self.page.blots.iter().any(in_blot) || self.page.fills.iter().any(in_shape)
    }

    /// Whether a centre line goes on behind one of its ends with a stroke that is no longer than its own: then it is a piece, and its
    /// ends say nothing of the round that it belongs to.
    pub fn is_piece(&self, row: &Joined) -> bool {
        let long = |line: Line| distance(line[0], line[1]);
        let own = row.strokes.iter().map(|i| long(self.page.lines[*i].0));
        let longest = own.fold(0.0, f64::max);
        let way = way_of(row.line);
        let goes_on = |e: usize| {
            let line = [self.end(e), self.end(e ^ 1)];
            let is_dash = long(line) <= longest + TOUCH && is_along(line, row.line, BESIDE);
            // How far it stands behind the last end, or before the first one.
            let behind = dot(minus(line[0], row.line[1]), way);
            let before = dot(minus(row.line[0], line[0]), way);
            let is_next = |far: f64, on: f64| (TOUCH..2.0 * row.gap).contains(&far) && on > 0.0;
            let on = dot(minus(line[1], line[0]), way);
            is_dash && (is_next(behind, on) || is_next(before, -on))
        };
        let near = row.line.iter().flat_map(|p| self.ends.around(*p));
        near.into_iter().any(goes_on)
    }

    /// Whether an arrow head lies along the row: these are dimension lines.
    pub fn has_heads(&self, row: Line) -> bool {
        let long = distance(row[0], row[1]);
        self.page.fills.iter().any(|shape| {
            let n = shape.len() as f64;
            let centre = [0, 1].map(|k| shape.iter().map(|p| p[k]).sum::<f64>() / n);
            let to = minus(centre, row[0]);
            cross(way_of(row), to).abs() < AT && (-AT..long + AT).contains(&dot(to, way_of(row)))
        })
    }

    /// Whether another line ends on each of these strokes, between its ends: so stand the letters T of a word.
    pub fn carry(&self, strokes: &[usize], row: Line) -> bool {
        strokes.iter().all(|e| {
            let own = [self.end(*e), self.end(*e ^ 1)];
            let is_inside =
                |p: &Point| off(*p, own) < AT && own.iter().all(|end| distance(*p, *end) > AT);
            let mut others = self.lines().filter(|line| !is_along(*line, row, BESIDE));
            others.any(|line| line.iter().any(is_inside))
        })
    }

    /// Whether this short stroke is one of a cross in the middle of a circle: with a line on each side that is a centre mark.
    pub fn is_cross(&self, short: Line) -> bool {
        let at = middle(short);
        let is_other = |line: Line| {
            let longer = distance(line[0], line[1]) - distance(short[0], short[1]);
            let is_upright = dot(way_of(line), way_of(short)).abs() < 0.01;
            is_upright && longer.abs() < AT && distance(middle(line), at) < AT
        };
        let is_round = |(arc, _): &(Arc, Pen)| arc.sweep > TAU - 0.02 && is_near(arc.centre, at);
        self.page.arcs.iter().any(is_round) && self.lines().any(is_other)
    }
}
