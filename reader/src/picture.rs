//! Paints one page as a PNG picture, so that a person sees the drawing behind its lines.
//! Provenance: original code on the public interface of hayro (MIT or Apache-2.0).

use crate::upright::Turned;
use crate::{Drawing, Refusal, Turn};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

/// Two pixels for each point, 144 to the inch: the thinnest lines and the numbers of a sheet stay sharp.
const SCALE: f32 = 2.0;
/// A larger page gets fewer pixels for each point: the picture is held in memory, four bytes for each pixel. This is its longer
/// side.
const MOST_PIXELS: f32 = 8000.0;
/// And this is all of it, 64 MiB: an A1 sheet keeps its two pixels, and an A0 sheet gets 1.4. SolidCraft gives the plugin 128 MiB
/// for everything, and 8000 lines with 1500 texts were measured to need 40 of them.
const MOST_AREA: f32 = 16_777_216.0;

pub struct Picture {
    pub png: Vec<u8>,
    pub pixels: [u32; 2],
}

/// A page that is painted and not packed yet. To pack a full sheet takes as long as to paint it, so it is done once, when all that
/// comes into the picture is there (#288).
#[derive(Clone)]
pub struct Painted(Pixmap);

impl Painted {
    /// Of a picture in grey, row by row. `None` when it has more pixels on one side than can be counted, or none.
    pub(crate) fn grey([wide, high]: [usize; 2], rows: impl Iterator<Item = u8>) -> Option<Self> {
        let [w, h] = [u16::try_from(wide).ok()?, u16::try_from(high).ok()?];
        if w == 0 || h == 0 {
            return None;
        }
        let mut out = Pixmap::new(w, h);
        for (pixel, v) in out.data_as_u8_slice_mut().chunks_mut(4).zip(rows) {
            pixel.copy_from_slice(&[v, v, v, u8::MAX]);
        }
        Some(Self(out))
    }

    pub fn pixels(&self) -> [u32; 2] {
        [self.0.width(), self.0.height()].map(u32::from)
    }

    /// Row by row, red, green and blue of each pixel, without allocating a row. The paper is white, so nothing shines through.
    pub fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = [u8; 3]> + '_> {
        let rows = self
            .0
            .data_as_u8_slice()
            .chunks(usize::from(self.0.width()) * 4);
        rows.map(|row| row.chunks(4).map(|p| [p[0], p[1], p[2]]))
    }

    /// `None` when no PNG could be made of it.
    pub fn packed(&self) -> Option<Picture> {
        let pixels = self.pixels();
        let png = self.0.clone().into_png().ok()?;
        Some(Picture { png, pixels })
    }
}

/// Each pixel is mixed from the four around its place before the turn. Outside of the sheet it is white.
fn turned(old: &Pixmap, turn: Turn) -> Pixmap {
    let [wide, high] = [old.width(), old.height()].map(usize::from);
    let to = Turned::new(turn, [wide as f64, high as f64]);
    let [width, height] = to.size().map(|n| n.round().max(1.0) as u16);
    let bytes = old.data_as_u8_slice();
    let at = |x: f64, y: f64, k: usize| {
        let inside = x >= 0.0 && y >= 0.0 && x < wide as f64 && y < high as f64;
        let place = || (y as usize * wide + x as usize) * 4 + k;
        f64::from(if inside { bytes[place()] } else { u8::MAX })
    };
    let mut new = Pixmap::new(width, height);
    let row = usize::from(width) * 4;
    for (i, pixel) in new.data_as_u8_slice_mut().chunks_mut(4).enumerate() {
        let i = i * 4;
        let middle = [(i % row / 4) as f64 + 0.5, (i / row) as f64 + 0.5];
        let [x, y] = to.back(middle).map(|n| n - 0.5);
        // A quarter hits each pixel in its middle, but for the last digits.
        let ([left, top], [u, v]) = ([x, y].map(|n| (n + 1e-6).floor()), [x, y]);
        let [u, v] = [(u - left).max(0.0), (v - top).max(0.0)];
        for (k, out) in pixel.iter_mut().enumerate() {
            let above = at(left, top, k) * (1.0 - u) + at(left + 1.0, top, k) * u;
            let below = at(left, top + 1.0, k) * (1.0 - u) + at(left + 1.0, top + 1.0, k) * u;
            *out = (above * (1.0 - v) + below * v).round() as u8;
        }
    }
    new
}

impl Drawing {
    /// Page `number` (from 0) as a picture; `None` when it is too narrow for one.
    pub fn paint(&self, number: usize) -> Result<Option<Painted>, Refusal> {
        self.paint_turned(number, None)
    }

    /// The same, turned as `Drawing::read_upright` says.
    pub fn paint_turned(
        &self,
        number: usize,
        turn: Option<Turn>,
    ) -> Result<Option<Painted>, Refusal> {
        self.paint_at(number, turn, SCALE)
    }

    /// The same, with so many pixels for each point.
    pub fn paint_at(
        &self,
        number: usize,
        turn: Option<Turn>,
        scale: f32,
    ) -> Result<Option<Painted>, Refusal> {
        let (page, _) = self.page(number)?;
        let (width, height) = page.render_dimensions();
        // Turned, it is there twice for a moment.
        let most = MOST_PIXELS / if turn.is_some() { 2.0 } else { 1.0 };
        let scale = scale.min(most / width.max(height));
        // A very long and narrow page would lose its shorter side.
        if width.min(height) * scale < 1.0 {
            return Ok(None);
        }
        let copies = if turn.is_some() { 2.0 } else { 1.0 };
        let scale = scale.min((MOST_AREA / copies / (width * height)).sqrt());
        let settings = PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        };
        let picture = render(
            page,
            &RenderCache::new(),
            &InterpreterSettings::default(),
            &RenderSettings::default(),
            &settings,
        );
        let picture = match turn {
            Some(turn) => turned(&picture, turn),
            None => picture,
        };
        Ok(Some(Painted(picture)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture has to lie on the lines that `Page::turned` gives.
    #[test]
    fn a_dark_place_goes_where_the_lines_go() {
        let mut old = Pixmap::new(40, 20);
        old.data_as_u8_slice_mut().fill(u8::MAX);
        let dark = (5 * 40 + 30) * 4;
        old.data_as_u8_slice_mut()[dark..dark + 3].fill(0);
        for (quarters, askew) in [(1, 0.0), (2, 0.0), (3, 0.0), (0, 0.03), (1, -0.02)] {
            let turn = Turn { quarters, askew };
            let to = Turned::new(turn, [40.0, 20.0]);
            let new = turned(&old, turn);
            let wide = f64::from(new.width());
            let mut sum = [0.0; 3];
            for (i, pixel) in new.data_as_u8_slice().chunks(4).enumerate() {
                let weight = f64::from(u8::MAX - pixel[0]);
                let place = [i as f64 % wide + 0.5, (i as f64 / wide).floor() + 0.5];
                sum = [
                    sum[0] + weight * place[0],
                    sum[1] + weight * place[1],
                    sum[2] + weight,
                ];
            }
            let wanted = to.on([30.5, 5.5]);
            let near = (0..2).all(|k| (sum[k] / sum[2] - wanted[k]).abs() < 0.3);
            assert!(sum[2] > 200.0 && near, "{turn:?}: {sum:?}, {wanted:?}");
        }
    }
}
