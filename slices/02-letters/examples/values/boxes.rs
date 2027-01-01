//! What stands around a text: the box of a basic size, a datum letter or a frame, and the ring around a number.
//! Provenance: original code. That these boxes and rings belong to what is in them is ISO 129-1 and ISO 1101, and #525.

use crate::group::level;
use crate::take::{Mark, corners};
use hayro::hayro_interpret::kurbo::{Affine, Point, Rect};

/// Heights of a capital between a text and its box, and at most so high is the box.
const ROOM: f64 = 1.7;
const HIGHEST: f64 = 3.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Around {
    /// Turned as its text is.
    Box(Rect),
    Ring(Point, f64),
}

impl Around {
    pub fn area(&self) -> Rect {
        match self {
            Around::Box(area) => *area,
            Around::Ring(m, r) => Rect::from_center_size(*m, (2.0 * r, 2.0 * r)),
        }
    }

    /// Is the mark that was found here this box or ring itself?
    pub fn is(&self, mark: Rect, cap: f64) -> bool {
        let (a, near) = (self.area(), 0.1 * cap);
        let sides = [
            a.x0 - mark.x0,
            a.y0 - mark.y0,
            a.x1 - mark.x1,
            a.y1 - mark.y1,
        ];
        sides.iter().all(|d| d.abs() < near)
    }

    /// The next box of the same frame.
    pub fn is_beside(&self, other: &Around, cap: f64) -> bool {
        let (Around::Box(a), Around::Box(b)) = (self, other) else {
            return false;
        };
        let near = |a: f64, b: f64| (a - b).abs() < 0.12 * cap;
        near(a.y0, b.y0) && near(a.y1, b.y1) && (near(a.x1, b.x0) || near(b.x1, a.x0))
    }
}

/// The straight lines and the rings of a page that can stand around a text.
pub struct Lines {
    sides: Vec<[Point; 2]>,
    rings: Vec<(Point, f64)>,
}

fn ring(line: &[Point]) -> Option<(Point, f64)> {
    let first = line.first()?;
    let mut area = Rect::from_points(*first, *first);
    line.iter().for_each(|p| area = area.union_pt(*p));
    let (middle, r) = (area.center(), area.width() / 2.0);
    let round = line.len() > 8
        && line
            .iter()
            .all(|p| (p.distance(middle) / r - 1.0).abs() < 0.04);
    let closed = first.distance(*line.last()?) < 0.05 * r;
    (round && closed).then_some((middle, r))
}

impl Lines {
    pub fn of(marks: &[Mark], long: &[Mark]) -> Self {
        let (mut sides, mut rings) = (Vec::new(), Vec::new());
        for mark in marks.iter().chain(long).filter(|m| !m.filled && !m.em) {
            for line in corners(&mark.on_page(), 0.05) {
                match ring(&line) {
                    Some(r) => rings.push(r),
                    None => sides.extend(
                        line.windows(2)
                            .filter(|w| w[0].distance(w[1]) > 3.0)
                            .map(|w| [w[0], w[1]]),
                    ),
                }
            }
        }
        Self { sides, rings }
    }

    /// `text`: its box, turned so that it is read level.
    pub fn around(&self, text: Rect, cap: f64, turned: f64) -> Option<Around> {
        let to = level(turned);
        for (middle, r) in &self.rings {
            let m = to * *middle;
            let far = Point::new(text.x0, text.y0).distance(text.center());
            if (0.7 * cap..2.6 * cap).contains(r)
                && m.distance(text.center()) < 0.4 * cap
                && *r > 0.9 * far
            {
                return Some(Around::Ring(m, *r));
            }
        }
        // The nearest line on each side that runs along the whole text.
        let mut sides: [Option<f64>; 4] = [None; 4];
        let slack = 0.1 * cap;
        for side in &self.sides {
            let (a, b) = (to * side[0], to * side[1]);
            // The lines of a sign (⟂) are no sides of its box.
            let own = text.inflate(slack / 2.0, slack / 2.0);
            if own.contains(a) && own.contains(b) {
                continue;
            }
            let flat = (a.y - b.y).abs() < 0.02 * cap;
            if !flat && (a.x - b.x).abs() >= 0.02 * cap {
                continue;
            }
            let (from, until, at) = if flat {
                (a.x.min(b.x), a.x.max(b.x), a.y)
            } else {
                (a.y.min(b.y), a.y.max(b.y), a.x)
            };
            let (start, end, low, high) = if flat {
                (text.x0, text.x1, text.y0, text.y1)
            } else {
                (text.y0, text.y1, text.x0, text.x1)
            };
            if from > start + slack || until < end - slack {
                continue;
            }
            let which = if flat { 0 } else { 2 };
            if (low - ROOM * cap..low + slack).contains(&at) {
                let old = sides[which].unwrap_or(f64::MIN);
                sides[which] = Some(old.max(at));
            } else if (high - slack..high + ROOM * cap).contains(&at) {
                let old = sides[which + 1].unwrap_or(f64::MAX);
                sides[which + 1] = Some(old.min(at));
            }
        }
        let [Some(top), Some(foot), Some(left), Some(right)] = sides else {
            return None;
        };
        let found = Rect::new(left, top, right, foot);
        let high = (1.2 * cap..HIGHEST * cap).contains(&found.height());
        (high && self.closes(found, to, cap) && !self.is_table(found, to, cap))
            .then_some(Around::Box(found))
    }

    /// Is there a line that runs along `x` at the height `y`?
    fn upright_at(&self, x: f64, y: f64, to: Affine, near: f64) -> bool {
        self.sides.iter().any(|s| {
            let (a, b) = (to * s[0], to * s[1]);
            let on = (a.x - x).abs() < near && (b.x - x).abs() < near;
            on && a.y.min(b.y) < y && a.y.max(b.y) > y
        })
    }

    /// The lines at the left and the right go on above or below: a cell of a table, and no box of its own.
    fn is_table(&self, area: Rect, to: Affine, cap: f64) -> bool {
        let goes_on = |y: f64| {
            let at = |x: f64| self.upright_at(x, y, to, 0.1 * cap);
            at(area.x0) && at(area.x1)
        };
        goes_on(area.y0 - 0.4 * cap) || goes_on(area.y1 + 0.4 * cap)
    }

    /// The cell of the same frame that stands before this one.
    pub fn cell_before(&self, cell: Rect, cap: f64, turned: f64) -> Option<Rect> {
        let (to, near) = (level(turned), 0.1 * cap);
        let mut left: Option<f64> = None;
        for s in &self.sides {
            let (a, b) = (to * s[0], to * s[1]);
            let (top, foot) = (a.y.min(b.y), a.y.max(b.y));
            let upright = (a.x - b.x).abs() < 0.02 * cap;
            let spans = top < cell.y0 + near && foot > cell.y1 - near;
            let far = (cell.x0 - a.x) / cap;
            if upright && spans && (0.8..3.6).contains(&far) {
                left = Some(left.unwrap_or(f64::MIN).max(a.x));
            }
        }
        let found = Rect::new(left?, cell.y0, cell.x0, cell.y1);
        self.closes(found, to, cap).then_some(found)
    }

    /// Does a line of a frame stand between two signs, from above the row to below it?
    pub fn parts(&self, left: Rect, right: Rect, cap: f64, turned: f64) -> bool {
        let to = level(turned);
        let (top, foot) = (left.y0.min(right.y0), left.y1.max(right.y1));
        self.sides.iter().any(|s| {
            let (a, b) = (to * s[0], to * s[1]);
            let between = |x: f64| x > left.x1 && x < right.x0;
            (a.x - b.x).abs() < 0.02 * cap
                && between(a.x)
                && a.y.min(b.y) < top + 0.05 * cap
                && a.y.max(b.y) > foot - 0.05 * cap
        })
    }

    /// Do lines run along the whole of each side? Else they are lines of the drawing that only pass by.
    fn closes(&self, area: Rect, to: Affine, cap: f64) -> bool {
        let near = 0.1 * cap;
        let (p, q) = (Point::new(area.x0, area.y0), Point::new(area.x1, area.y1));
        let all = [
            [p, Point::new(q.x, p.y)],
            [Point::new(p.x, q.y), q],
            [p, Point::new(p.x, q.y)],
            [Point::new(q.x, p.y), q],
        ];
        all.iter().all(|[a, b]| {
            self.sides.iter().any(|s| {
                let (c, d) = (to * s[0], to * s[1]);
                let (c, d) = if c.x + c.y > d.x + d.y {
                    (d, c)
                } else {
                    (c, d)
                };
                let flat = (a.y - b.y).abs() < 1e-9;
                if flat {
                    let on = (c.y - a.y).abs() < near && (d.y - a.y).abs() < near;
                    on && c.x < a.x + near && d.x > b.x - near
                } else {
                    let on = (c.x - a.x).abs() < near && (d.x - a.x).abs() < near;
                    on && c.y < a.y + near && d.y > b.y - near
                }
            })
        })
    }
}
