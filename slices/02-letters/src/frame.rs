//! A row as it is read: `u` runs along it and `v` down from its letters' heads to their feet, whichever way the row lies on
//! the page. And the small picture of one sign, with the numbers that say where the sign stands in its row.
//! Provenance: original code. That the numbers beside the picture are the height, the width and the two distances to the
//! lines of the row follows `reader/src/scan/net.rs` of pull request #275 of this repository.

use crate::net::{EXTRA, INPUT, SIDE};
use crate::paint::{Grid, Map};
use pdf2sc_sheet::Point;

/// The way in which a row is read, as a step of length 1 on the page, y down. Level text is `[1, 0]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub dir: Point,
}

pub const LEVEL: Frame = Frame { dir: [1.0, 0.0] };
/// On its side, read from the right of the sheet: from below to above.
pub const UPRIGHT: Frame = Frame { dir: [0.0, -1.0] };

/// A box in a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub u0: f64,
    pub u1: f64,
    pub v0: f64,
    pub v1: f64,
}

/// The two lines of a row: the heads of its capitals and their feet. `placed`: the row says so; if not, only the height of a
/// capital is known, from the one who asks or from the rows nearby.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    pub top: f64,
    pub base: f64,
    pub placed: bool,
}

impl Frame {
    /// From the page into the frame.
    pub fn map(&self) -> Map {
        let [dx, dy] = self.dir;
        Map([dx, -dy, dy, dx, 0.0, 0.0])
    }

    pub fn of(&self, p: Point) -> Point {
        self.map().of(p)
    }

    /// The box on the page of a box in this frame.
    pub fn on_page(&self, s: &Span) -> Span {
        let [dx, dy] = self.dir;
        let corners = [[s.u0, s.v0], [s.u1, s.v0], [s.u0, s.v1], [s.u1, s.v1]];
        let on = corners.map(|[u, v]| [u * dx - v * dy, u * dy + v * dx]);
        on.iter().fold(Span::NOTHING, |all, p| all.with(*p, 0.0))
    }

    /// Turned by so many degrees, against the clock as the page is seen.
    pub fn turned(&self) -> f64 {
        (-self.dir[1]).atan2(self.dir[0]).to_degrees()
    }

    /// The same row read from its other end.
    pub fn on_its_head(&self) -> Frame {
        Frame {
            dir: [-self.dir[0], -self.dir[1]],
        }
    }

    /// This frame, turned on by an angle as `turned` counts it.
    pub fn turn(&self, degrees: f64) -> Frame {
        let (sin, cos) = (-degrees.to_radians()).sin_cos();
        let [dx, dy] = self.dir;
        Frame {
            dir: [dx * cos - dy * sin, dx * sin + dy * cos],
        }
    }
}

impl Span {
    pub const NOTHING: Span = Span {
        u0: f64::MAX,
        u1: f64::MIN,
        v0: f64::MAX,
        v1: f64::MIN,
    };

    pub fn wide(&self) -> f64 {
        self.u1 - self.u0
    }

    pub fn high(&self) -> f64 {
        self.v1 - self.v0
    }

    pub fn and(&self, o: &Span) -> Span {
        Span {
            u0: self.u0.min(o.u0),
            u1: self.u1.max(o.u1),
            v0: self.v0.min(o.v0),
            v1: self.v1.max(o.v1),
        }
    }

    /// With a place of the frame, and the ink `reach` around it.
    pub fn with(&self, p: Point, reach: f64) -> Span {
        self.and(&Span {
            u0: p[0] - reach,
            u1: p[0] + reach,
            v0: p[1] - reach,
            v1: p[1] + reach,
        })
    }

    pub fn is_something(&self) -> bool {
        self.u1 >= self.u0 && self.v1 >= self.v0
    }

    /// The same box with so much room on each side.
    pub fn wider(&self, by: f64) -> Span {
        Span {
            u0: self.u0 - by,
            u1: self.u1 + by,
            v0: self.v0 - by,
            v1: self.v1 + by,
        }
    }

    /// How much of both lies beside each other along the row (below 0: the gap between them), and the same down the row.
    pub fn shared(&self, o: &Span) -> [f64; 2] {
        [
            self.u1.min(o.u1) - self.u0.max(o.u0),
            self.v1.min(o.v1) - self.v0.max(o.v0),
        ]
    }
}

impl Lines {
    pub fn cap(&self) -> f64 {
        (self.base - self.top).max(1e-6)
    }
}

/// So much of the picture is left free around a sign.
const EDGE: f64 = 2.0;
/// A sign that is smaller than this part of a capital stays small in its picture: a point is not blown up to a blot.
const LEAST: f64 = 0.4;

/// From the frame into the picture of one sign: its box lies in the middle, as large as the picture allows.
pub fn window(span: &Span, lines: &Lines) -> Map {
    let side = span.wide().max(span.high()).max(LEAST * lines.cap());
    let k = (SIDE as f64 - 2.0 * EDGE) / side;
    let (mu, mv) = ((span.u0 + span.u1) / 2.0, (span.v0 + span.v1) / 2.0);
    Map([
        k,
        0.0,
        0.0,
        k,
        SIDE as f64 / 2.0 - k * mu,
        SIDE as f64 / 2.0 - k * mv,
    ])
}

/// The numbers beside the picture.
pub fn beside(span: &Span, lines: &Lines) -> [f32; EXTRA] {
    let cap = lines.cap();
    let part = |n: f64| (n / cap).clamp(-2.0, 3.0) as f32;
    let (high, wide) = (part(span.high()), part(span.wide()));
    if lines.placed {
        [
            high,
            wide,
            part(span.v0 - lines.top),
            part(span.v1 - lines.base),
            1.0,
        ]
    } else {
        [high, wide, 0.0, 0.0, 0.0]
    }
}

/// What the readers get for one sign.
pub fn input(picture: &Grid, beside: [f32; EXTRA]) -> [f32; INPUT] {
    let mut out = [0.0; INPUT];
    let places = SIDE * SIDE;
    if picture.v.len() == places {
        out[..places].copy_from_slice(&picture.v);
    }
    out[places..].copy_from_slice(&beside);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_on_its_side_is_read_from_below() {
        let [u, v] = UPRIGHT.of([10.0, 50.0]);
        let [next, _] = UPRIGHT.of([10.0, 40.0]);
        assert!(next > u, "higher on the page is later in the row");
        let [_, right] = UPRIGHT.of([12.0, 50.0]);
        assert!(
            right > v,
            "the feet of the letters point to the right of the page"
        );
        assert_eq!(UPRIGHT.turned().round(), 90.0);
        assert_eq!(LEVEL.turned(), 0.0);
        let back = UPRIGHT.turn(-90.0);
        assert!((back.dir[0] - 1.0).abs() < 1e-9 && back.dir[1].abs() < 1e-9);
    }

    #[test]
    fn a_point_stays_small_and_knows_its_place() {
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        };
        let point = Span {
            u0: 3.0,
            u1: 4.0,
            v0: 9.0,
            v1: 10.0,
        };
        let map = window(&point, &lines);
        assert_eq!(map.scale(), 5.0, "0.4 of a capital fill the 20 places");
        assert_eq!(map.of([3.5, 9.5]), [12.0, 12.0]);
        assert_eq!(beside(&point, &lines), [0.1, 0.1, 0.9, 0.0, 1.0]);
        let alone = Lines {
            placed: false,
            ..lines
        };
        assert_eq!(beside(&point, &alone), [0.1, 0.1, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn boxes_beside_and_over_each_other() {
        let a = Span {
            u0: 0.0,
            u1: 4.0,
            v0: 0.0,
            v1: 10.0,
        };
        let b = Span {
            u0: 5.0,
            u1: 8.0,
            v0: 2.0,
            v1: 10.0,
        };
        assert_eq!(a.shared(&b), [-1.0, 8.0]);
        assert_eq!(a.and(&b).wide(), 8.0);
        assert!(!Span::NOTHING.is_something());
        assert!(Span::NOTHING.with([1.0, 1.0], 0.5).is_something());
    }
}
