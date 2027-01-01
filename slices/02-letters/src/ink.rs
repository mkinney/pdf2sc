//! What slice 1 hands to this slice: the ink of a page in the three forms in which a letter can come, and the texts that the PDF
//! names. Places are points of 1/72 inch from the top left corner of the page, y down, as in the crate `sheet`.
//! Provenance: original code. The limits follow `reader/src/page.rs` of this repository: a drawing is hostile input.

use pdf2sc_sheet::{Area, Point};

/// A page with more than this is no drawing of one part, or it is hostile.
pub const MOST_MARKS: usize = 200_000;
pub const MOST_POINTS: usize = 4_000_000;
/// All pictures of a page together: 60 million grey pixels.
pub const MOST_PIXELS: usize = 60_000_000;

/// A line of a pen. `pen`: how wide it is; 0 is the thinnest line that a screen can show.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<Point>,
    pub pen: f64,
}

/// A filled shape: its outlines, each closed. An outline that runs the other way round inside another is a hole (nonzero
/// winding, as the PDF operator `f` and the outlines of a font).
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    pub rings: Vec<Vec<Point>>,
}

/// A picture: `w` times `h` grey pixels row by row, 0 is black. The middle of the pixel `i, j` lies on the page at
/// `a i + c j + e`, `b i + d j + f`, with `to_page` as `[a, b, c, d, e, f]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub grey: Vec<u8>,
    pub to_page: [f64; 6],
}

/// Letters that the PDF names: they go through this slice as they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub letters: String,
    pub area: Area,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub width: f64,
    pub height: f64,
    pub strokes: Vec<Stroke>,
    pub fills: Vec<Fill>,
    pub pictures: Vec<Picture>,
    pub named: Vec<Named>,
    /// How high a capital is, where the one who asks knows it: a sign alone cannot tell.
    pub cap: Option<f64>,
    /// How high the capitals are that were read before and painted over. It says which ink of a picture is too long for a
    /// sign, and which number is too high: what is left there can be lower than the letters of the page.
    pub usual: Option<f64>,
}

/// Why a page is not read at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooMuch,
    /// A picture has not as many pixels as its width and height say, or a number is no number.
    Broken,
}

impl Picture {
    pub fn at(&self, i: f64, j: f64) -> Point {
        let [a, b, c, d, e, f] = self.to_page;
        [a * i + c * j + e, b * i + d * j + f]
    }

    /// Points of the page for one pixel.
    pub fn step(&self) -> f64 {
        let [a, b, c, d, ..] = self.to_page;
        (a * d - b * c).abs().sqrt()
    }
}

impl Page {
    pub fn check(&self) -> Result<(), Refusal> {
        let rings = || self.fills.iter().flat_map(|f| &f.rings);
        // Each outline inside a filled shape is a mark of its own.
        let outlines = rings().count().max(self.fills.len());
        let marks = self.strokes.len() + outlines + self.named.len();
        let of_strokes: usize = self.strokes.iter().map(|s| s.points.len()).sum();
        let of_fills: usize = rings().map(Vec::len).sum();
        let pixels = self.pictures.iter().map(|p| p.w.saturating_mul(p.h));
        let pixels = pixels.fold(0, usize::saturating_add);
        if marks > MOST_MARKS || of_strokes + of_fills > MOST_POINTS || pixels > MOST_PIXELS {
            return Err(Refusal::TooMuch);
        }
        let points = self
            .strokes
            .iter()
            .flat_map(|s| &s.points)
            .chain(rings().flatten());
        let numbers = points.flatten().chain([&self.width, &self.height]);
        let numbers = numbers.chain(self.strokes.iter().map(|s| &s.pen));
        let numbers = numbers.chain(self.pictures.iter().flat_map(|p| &p.to_page));
        let whole = |p: &Picture| p.grey.len() == p.w.saturating_mul(p.h) && p.step() > 0.0;
        if !self.pictures.iter().all(whole) || !numbers.into_iter().all(|n| n.is_finite()) {
            return Err(Refusal::Broken);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outlines_inside_one_shape_are_counted() {
        let of = |many: usize| Page {
            fills: vec![Fill {
                rings: vec![vec![[0.0, 0.0]]; many],
            }],
            ..Page::default()
        };
        assert_eq!(of(MOST_MARKS).check(), Ok(()));
        assert_eq!(of(MOST_MARKS + 1).check(), Err(Refusal::TooMuch));
    }
}
