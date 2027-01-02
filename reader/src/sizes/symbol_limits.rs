//! How far the lines of a symbol for the projection may be off: for an answer, and for a doubt (#360, #636).
//! Provenance: original code; the limits came from `symbol_pic.rs`.

use crate::Page;
use crate::shapes::Point;

/// A share: symbols are often drawn by hand, with a cone that is so much wider or narrower than its circles. For an answer, and
/// for a doubt.
const WIDE: [f64; 2] = [0.13, 0.25];
/// The cone is so many times as long as each of its sides comes in. For a chamfer of 45 degrees this is 1, for a countersink
/// of 60 degrees 1.73, and for a wider one less: a doubt too has to leave these out.
const SLENDER: [f64; 2] = [2.0, 1.8];
/// Points: for a doubt, corners and middles may be so far off.
const LOOSE: f64 = 1.0;

/// Geometric limits derived from how sure the lines of the page are: exact PDF constants when `traced` is false,
/// or scaled from `Page::quality` on a traced picture.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub traced: bool,
    pub pos: f64,
    pub circle: f64,
    pub corner: f64,
    pub skew: f64,
    pub turn: f64,
    pub pixel: f64,
    /// See `WIDE` and `SLENDER`.
    pub wide: f64,
    pub slender: f64,
}

impl Limits {
    pub fn of(page: &Page) -> Self {
        let Some(q) = page.quality else {
            return Self {
                traced: false,
                pos: 0.3,
                circle: 0.1,
                corner: 0.3,
                skew: 0.0,
                turn: 0.0,
                pixel: 0.0,
                wide: WIDE[0],
                slender: SLENDER[0],
            };
        };
        let unc = q.pixel.max(q.blur) + q.fit;
        let skew = q.skew.clamp(-0.06, 0.06);
        Self {
            traced: true,
            pos: (0.3 + 0.9 * unc).min(1.5),
            circle: (0.1 + 0.8 * unc).min(1.1),
            corner: (0.3 + 3.6 * unc).min(3.2),
            skew,
            turn: skew.abs() + (0.016 * unc).min(0.015),
            pixel: q.pixel,
            wide: WIDE[0],
            slender: SLENDER[0],
        }
    }

    /// The same for a doubt: what a person still takes for a symbol, though it is drawn too badly for an answer.
    pub fn loose(self) -> Self {
        Self {
            pos: self.pos.max(LOOSE),
            corner: self.corner.max(LOOSE),
            wide: WIDE[1],
            slender: SLENDER[1],
            ..self
        }
    }

    /// Two circles, or two of their middles, are one when they are nearer than this.
    pub fn slip(self, radius: f64) -> f64 {
        self.circle + 0.03 * radius
    }

    /// Unit vectors `(along, across)` for sheet axis `k` (0 = horizontal, 1 = vertical), rotated by `skew`.
    pub fn frame(self, k: usize) -> (Point, Point) {
        let (s, c) = self.skew.sin_cos();
        if k == 0 {
            ([c, s], [-s, c])
        } else {
            ([-s, c], [c, s])
        }
    }
}
