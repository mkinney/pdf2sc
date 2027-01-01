//! What is on a page and in no case: it is counted and named. The counts are lower bounds: each filled shape of four corners or
//! fewer that is not in units of a font, and each bare upright stroke, is dropped before (`is_line` in `examples/catalogue/rows.rs`)
//! without a row in `left.tsv`, also when it is a minus or a point of the value (#618). Only filled triangles close to a value are
//! counted (`Why::Head`).
//! Provenance: original code. That an arrow has two equal sides which meet in a sharp tip is ISO 129-1.

use crate::group::{Part, Placed, Says};
use crate::take::corners;
use hayro::hayro_interpret::kurbo::{BezPath, Point, Rect, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// A row whose digits lie over each other: nobody can say which digit is of which text.
    Mixed,
    /// An arrow in the row of a value: by its label it is no writing, and it has a tip.
    Tip,
    /// Another shape in the row of a value that is no writing by its label: a line, a ring, a piece of the drawing.
    Other,
    /// A filled triangle that stands nearer to a value than a blank is wide. It is never taken for a letter.
    Head,
}

impl Why {
    pub const ALL: [Why; 4] = [Why::Mixed, Why::Tip, Why::Other, Why::Head];

    pub fn name(self) -> &'static str {
        match self {
            Why::Mixed => "rows whose digits lie over each other",
            Why::Tip => "arrows in the row of a value",
            Why::Other => "other shapes in the row of a value that are no writing",
            Why::Head => "filled arrow tips close to a value",
        }
    }
}

pub struct Left {
    pub why: Why,
    pub signs: Vec<Placed>,
    /// Turned so that it is read level.
    pub area: Rect,
    pub turned: f64,
}

/// Do two straight sides of one length meet at a sharp angle?
pub fn has_tip(path: &BezPath) -> bool {
    let near = 0.02 * path.bounding_box().size().max_side();
    let lines = corners(path, 0.05);
    let sides: Vec<[Point; 2]> = lines
        .iter()
        .flat_map(|l| l.windows(2).map(|w| [w[0], w[1]]))
        .filter(|[a, b]| a.distance(*b) > 2.0 * near)
        .collect();
    let sharp = |a: &[Point; 2], b: &[Point; 2]| {
        let (long, other) = (a[0].distance(a[1]), b[0].distance(b[1]));
        let ends = [(0, 0), (0, 1), (1, 0), (1, 1)];
        (long / other - 1.0).abs() < 0.12
            && ends.iter().any(|(i, j)| {
                let (u, v) = (a[1 - i] - a[*i], b[1 - j] - b[*j]);
                let turn = u.cross(v).atan2(u.dot(v)).to_degrees().abs();
                a[*i].distance(b[*j]) < near && (5.0..45.0).contains(&turn)
            })
    };
    let pairs = sides.iter().enumerate();
    pairs
        .flat_map(|(n, a)| sides[..n].iter().map(move |b| (a, b)))
        .any(|(a, b)| sharp(a, b))
}

/// Do digits lie over each other? Then two texts are printed on one place, and nobody knows which digit is of which. A point is
/// not asked: its box lies under that of a slanted digit, and over no other text.
pub fn is_mixed(part: &Part, says: &[Says]) -> bool {
    let high = |s: &&Placed| s.sign.area.height() > 0.5 * part.cap;
    let digit = |s: &&Placed| says[s.shape] == Says::Digit;
    let digits = part.signs.iter().filter(digit).filter(high);
    let areas: Vec<Rect> = digits.map(|s| s.sign.area).collect();
    areas.iter().enumerate().any(|(i, a)| {
        areas[..i].iter().any(|b| {
            let wide = a.x1.min(b.x1) - a.x0.max(b.x0);
            let high = a.y1.min(b.y1) - a.y0.max(b.y0);
            wide > 0.3 * a.width().min(b.width()) && high > 0.3 * a.height().min(b.height())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::{Gap, Sign};

    #[test]
    fn an_arrow_has_a_tip_and_a_line_or_a_cross_has_none() {
        let tip = |path: &str| has_tip(&BezPath::from_svg(path).unwrap());
        assert!(tip("M0 0 L10 -2 L10 2 Z"));
        // As strokes, with its line; and with a hollow back.
        assert!(tip("M0 0 L10 -2 M10 -2 L10 2 M10 2 L0 0 M0 0 L30 0"));
        assert!(tip("M0 0 L10 -2 Q8 0 10 2 Z"));
        assert!(!tip("M0 0 L10 0"));
        assert!(!tip("M0 0 L10 0 M5 -5 L5 5"));
        assert!(!tip("M0 0 L10 0 L10 2 L0 2 Z"));
    }

    fn part(areas: &[[f64; 4]]) -> Part {
        let sign = |a: &[f64; 4]| Placed {
            sign: Sign {
                path: BezPath::new(),
                area: Rect::new(a[0], a[1], a[2], a[3]),
                em: None,
                filled: true,
                pen: 0.0,
                gap: Gap::No,
            },
            shape: 0,
        };
        Part {
            area: Rect::ZERO,
            signs: areas.iter().map(sign).collect(),
            foot: 0.0,
            cap: 10.0,
            turned: 0.0,
            alone: false,
            around: None,
        }
    }

    #[test]
    fn two_sizes_over_each_other_are_mixed_and_a_slanted_number_with_a_point_is_not() {
        let over = part(&[[0.0, -10.0, 6.0, 0.0], [3.0, -9.0, 9.0, 1.0]]);
        assert!(is_mixed(&over, &[Says::Digit]));
        let slanted = part(&[
            [0.0, -10.0, 8.0, 0.0],
            [6.5, -1.0, 8.0, 0.0],
            [9.0, -10.0, 17.0, 0.0],
        ]);
        assert!(!is_mixed(&slanted, &[Says::Digit]));
    }
}
