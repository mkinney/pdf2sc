//! Each different shape once. First the exact drawing commands with place, size and turn taken out; then shapes that differ by
//! less than a small tolerance. A shape is only held against the first one of its kind, never against a chain of them, so two
//! signs that a person tells apart do not run together over the ones between them.
//! Provenance: original code.

use crate::rows::{Row, Sign};
use crate::take::{corners, to_side};
use hayro::hayro_interpret::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape};
use std::collections::HashMap;

/// In heights of an em: letters of one font that were written with fewer digits after the point.
const SAME_IN_FONT: f64 = 0.012;
/// In sizes of the sign: places on the page are often written with one digit after the point.
const SAME_ON_PAGE: f64 = 0.035;
/// A side is looked at in steps of so many tolerances.
const STEP: f64 = 2.0;

pub struct Kind {
    /// Made from its drawing commands, and the same in each run: labels find their shape again when the numbers have changed.
    pub key: u64,
    /// Level, y down, from the left end of its foot line, in heights of a capital.
    pub shown: BezPath,
    pub filled: bool,
    pub em: bool,
    pub pen: f64,
    lines: Vec<Vec<Point>>,
    area: Rect,
}

/// The path with its place and size taken out, and by how much two of them may differ.
fn bare(sign: &Sign, cap: f64) -> BezPath {
    match &sign.em {
        Some(mark) => mark.path.clone(),
        None => {
            let a = sign.area;
            let by = 1.0 / a.width().max(a.height()).max(1e-9);
            // Where it stands in its row tells a comma from a tick: low, in the middle or high, and only for small marks.
            let small = a.height() < 0.45 * cap;
            let middle = -(a.y0 + a.y1) / 2.0 / cap;
            let seat = if small { (middle * 3.0).floor() } else { 0.0 };
            let size = if small { 4.0 } else { 0.0 };
            Affine::translate((size, 2.0 * seat))
                * Affine::scale(by)
                * Affine::translate((-a.x0, -a.y0))
                * sign.path.clone()
        }
    }
}

/// The drawing commands as a key.
fn key(path: &BezPath, sign: &Sign) -> String {
    let fine = if sign.em.is_some() { 1000.0 } else { 200.0 };
    let mut out = String::from(if sign.filled { "f" } else { "s" });
    out.push(if sign.em.is_some() { 'e' } else { 'p' });
    let mut add = |name: char, points: &[Point]| {
        out.push(name);
        for p in points {
            let (x, y) = ((p.x * fine).round(), (p.y * fine).round());
            out.push_str(&format!("{x} {y},"));
        }
    };
    for el in path.elements() {
        match el {
            PathEl::MoveTo(p) => add('m', &[*p]),
            PathEl::LineTo(p) => add('l', &[*p]),
            PathEl::QuadTo(a, p) => add('q', &[*a, *p]),
            PathEl::CurveTo(a, b, p) => add('c', &[*a, *b, *p]),
            PathEl::ClosePath => add('h', &[]),
        }
    }
    out
}

/// FNV-1a, a hash that is in the public domain (Fowler, Noll and Vo): short, and the same on each computer.
fn short(key: &str) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    key.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// Each side of one outline lies so near to the sides of the other, and the other way round. The corners alone do not tell: those
/// of an H and an N of one width all lie on the same two stems.
fn alike(a: &[Vec<Point>], b: &[Vec<Point>], most: f64) -> bool {
    let within = |x: &[Vec<Point>], y: &[Vec<Point>]| {
        let near = |p: Point| {
            let mut sides = y.iter().flat_map(|l| l.windows(2));
            sides.any(|w| to_side(p, w[0], w[1]) <= most)
        };
        x.iter().flat_map(|l| l.windows(2)).all(|w| {
            let steps = (w[0].distance(w[1]) / (STEP * most))
                .ceil()
                .clamp(1.0, 100.0) as usize;
            (0..=steps).all(|i| near(w[0].lerp(w[1], i as f64 / steps as f64)))
        })
    };
    within(a, b) && within(b, a)
}

fn same_box(a: Rect, b: Rect, most: f64) -> bool {
    let sides = [a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1];
    sides.iter().all(|d| d.abs() <= most)
}

#[derive(Default)]
pub struct Shapes {
    pub kinds: Vec<Kind>,
    pub exact: HashMap<String, usize>,
}

impl Shapes {
    /// The number of the shape of each sign of a row.
    pub fn add(&mut self, row: &Row) -> Vec<usize> {
        let of = |sign: &Sign| {
            let path = bare(sign, row.cap);
            let key = key(&path, sign);
            let found = self.exact.get(&key).copied();
            found.unwrap_or_else(|| {
                let which = self.find(&path, sign, row.cap, short(&key));
                self.exact.insert(key, which);
                which
            })
        };
        row.signs.iter().map(of).collect()
    }

    fn find(&mut self, path: &BezPath, sign: &Sign, cap: f64, key: u64) -> usize {
        let em = sign.em.is_some();
        let most = if em { SAME_IN_FONT } else { SAME_ON_PAGE };
        let (lines, area) = (corners(path, most / 8.0), path.bounding_box());
        let same = |k: &Kind| {
            (k.em, k.filled, k.lines.len()) == (em, sign.filled, lines.len())
                && same_box(k.area, area, most)
                && alike(&k.lines, &lines, most)
        };
        if let Some(which) = self.kinds.iter().position(same) {
            return which;
        }
        let shown =
            Affine::scale(1.0 / cap) * Affine::translate((-sign.area.x0, 0.0)) * sign.path.clone();
        self.kinds.push(Kind {
            key,
            shown,
            filled: sign.filled,
            em,
            pen: sign.pen / cap,
            lines,
            area,
        });
        self.kinds.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(path: &str, filled: bool) -> Sign {
        let path = BezPath::from_svg(path).unwrap();
        Sign {
            area: path.bounding_box(),
            path,
            em: None,
            filled,
            pen: 0.0,
            gap: crate::rows::Gap::No,
        }
    }

    fn row(signs: Vec<Sign>) -> Row {
        Row {
            signs,
            turned: 0.0,
            cap: 10.0,
            page: Rect::ZERO,
            alone: false,
        }
    }

    #[test]
    fn one_letter_at_two_places_and_sizes_is_one_shape() {
        let mut shapes = Shapes::default();
        let signs = vec![
            sign("M0 0 L0 -10 L6 -10", false),
            sign("M40 0 L40 -5.01 L43 -5.01", false),
        ];
        assert_eq!(shapes.add(&row(signs)), [0, 0]);
    }

    #[test]
    fn a_zero_and_an_o_stay_two_shapes() {
        let mut shapes = Shapes::default();
        let oval = |wide: f64| {
            format!(
                "M0 -5 Q0 -10 {} -10 Q{wide} -10 {wide} -5 Q{wide} 0 {} 0 Q0 0 0 -5",
                wide / 2.0,
                wide / 2.0
            )
        };
        let signs = vec![sign(&oval(6.0), false), sign(&oval(8.0), false)];
        assert_eq!(shapes.add(&row(signs)), [0, 1]);
    }

    #[test]
    fn an_h_and_an_n_of_one_width_stay_two_shapes() {
        // All corners of both lie on the same two stems: only what is between the stems tells them apart.
        let mut shapes = Shapes::default();
        let h = "M0 0 L0 -10 L1 -10 L1 -6 L6 -6 L6 -10 L7 -10 L7 0 L6 0 L6 -5 L1 -5 L1 0 Z";
        let n = "M0 0 L0 -10 L1 -10 L6 -2 L6 -10 L7 -10 L7 0 L6 0 L1 -8 L1 0 Z";
        let signs = vec![sign(h, true), sign(n, true), sign(h, true)];
        assert_eq!(shapes.add(&row(signs)), [0, 1, 0]);
    }

    #[test]
    fn a_comma_and_a_tick_are_told_by_where_they_stand() {
        let mut shapes = Shapes::default();
        let signs = vec![sign("M0 1 L1 -1", false), sign("M9 -8 L10 -10", false)];
        assert_eq!(shapes.add(&row(signs)), [0, 1]);
    }
}
