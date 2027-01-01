//! Paints the shapes into grids, as PNG pictures, for a person who reads each of them once. The two pale lines are the foot
//! and the top of the capitals of the row: they tell o from O and a comma from a tick.
//! Provenance: original code; the digits under the shapes are dots of our own, and the form of a PNG file is that of the crate png.

use crate::shapes::Kind;
use crate::take::{corners, to_side};
use hayro::hayro_interpret::kurbo::{Affine, Point, Shape};
use std::path::Path;

const ACROSS: usize = 12;
const DOWN: usize = 8;
/// Pixels: a cell, and a capital in it.
const CELL: (usize, usize) = (112, 124);
const CAPITAL: f64 = 50.0;
/// The digits 0 to 9, three dots wide and five high, row by row from the top, the left dot is the highest bit.
const DIGITS: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_010_010_010,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

struct Canvas {
    w: usize,
    h: usize,
    grey: Vec<u8>,
}

impl Canvas {
    fn dot(&mut self, x: usize, y: usize, grey: u8) {
        if x < self.w && y < self.h {
            let at = &mut self.grey[y * self.w + x];
            *at = (*at).min(grey);
        }
    }

    fn number(&mut self, x: usize, y: usize, number: usize) {
        for (k, c) in number.to_string().bytes().enumerate() {
            let dots = DIGITS[usize::from(c - b'0') % 10];
            for bit in 0..15 {
                if dots >> (14 - bit) & 1 == 1 {
                    for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let (column, line) = (x + k * 9 + 2 * (bit % 3) + i, y + 2 * (bit / 3) + j);
                        self.dot(column, line, 90);
                    }
                }
            }
        }
    }
}

/// How often the outlines go round a point.
fn winds(lines: &[Vec<Point>], p: Point) -> i32 {
    let sides = lines.iter().flat_map(|l| l.windows(2));
    let of = |w: &[Point]| {
        let (a, b) = (w[0], w[1]);
        let left = (b - a).cross(p - a) > 0.0;
        match (a.y <= p.y, b.y <= p.y) {
            (true, false) if left => 1,
            (false, true) if !left => -1,
            _ => 0,
        }
    };
    sides.map(of).sum()
}

fn paint(canvas: &mut Canvas, left: usize, top: usize, kind: &Kind) {
    let area = kind.shown.bounding_box();
    // A sign that is higher or wider than its cell is made smaller, with its lines.
    let by = CAPITAL
        .min(96.0 / area.width().max(0.01))
        .min(92.0 / (area.y1.max(0.0) - area.y0.min(-1.0)));
    let foot = 8.0 + by * (-area.y0).max(1.0);
    for line in [foot, foot - by] {
        for x in 2..CELL.0 - 2 {
            canvas.dot(left + x, top + line as usize, 215);
        }
    }
    let middle = (CELL.0 as f64 - by * area.width()) / 2.0;
    let place = Affine::translate((middle - by * area.x0, foot)) * Affine::scale(by);
    let lines = corners(&(place * kind.shown.clone()), 0.1);
    let pen = (by * kind.pen / 2.0).clamp(0.8, 4.0);
    for y in 0..CELL.1 - 18 {
        for x in 0..CELL.0 {
            let mut dark = 0;
            for k in 0..9 {
                let p = Point::new(
                    x as f64 + (k % 3) as f64 / 3.0 + 0.17,
                    y as f64 + (k / 3) as f64 / 3.0 + 0.17,
                );
                let ink = if kind.filled {
                    winds(&lines, p) != 0
                } else {
                    let mut sides = lines.iter().flat_map(|l| l.windows(2));
                    sides.any(|w| to_side(p, w[0], w[1]) < pen)
                };
                dark += u32::from(ink);
            }
            if dark > 0 {
                canvas.dot(left + x, top + y, (255 - dark * 255 / 9) as u8);
            }
        }
    }
}

fn write(path: &Path, canvas: &Canvas) -> Result<(), String> {
    let wrong = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = std::fs::File::create(path).map_err(|e| wrong(&e))?;
    let mut encoder = png::Encoder::new(file, canvas.w as u32, canvas.h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().map_err(|e| wrong(&e))?;
    writer.write_image_data(&canvas.grey).map_err(|e| wrong(&e))
}

/// Writes `grid-01.png` and so on. The number under each shape is its place in `kinds`.
pub fn grids(out: &Path, kinds: &[&Kind]) -> Result<usize, String> {
    let pages = kinds.chunks(ACROSS * DOWN);
    for (n, page) in pages.clone().enumerate() {
        let (w, h) = (ACROSS * CELL.0, page.len().div_ceil(ACROSS) * CELL.1);
        let mut canvas = Canvas {
            w,
            h,
            grey: vec![255; w * h],
        };
        for (k, kind) in page.iter().enumerate() {
            let (left, top) = (k % ACROSS * CELL.0, k / ACROSS * CELL.1);
            paint(&mut canvas, left, top, kind);
            canvas.number(left + 6, top + CELL.1 - 14, n * ACROSS * DOWN + k);
            (0..CELL.1).for_each(|y| canvas.dot(left, top + y, 180));
            (0..CELL.0).for_each(|x| canvas.dot(left + x, top, 180));
        }
        write(&out.join(format!("grid-{:02}.png", n + 1)), &canvas)?;
    }
    Ok(pages.len())
}
