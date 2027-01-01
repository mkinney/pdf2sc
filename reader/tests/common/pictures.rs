//! A made-up sheet as an exact PDF and as pictures of it: three resolutions, a light blur and a tilt of 1 degree (#360).
//! Original code.
#![allow(dead_code)] // each test file uses a part of it

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::{Drawing, Page, Refusal, Turn};

#[derive(Clone, Copy, Debug)]
pub enum Quality {
    Pdf,
    Dpi200,
    Dpi150,
    Dpi100,
    Blur,
    Tilt1Deg,
    /// So many dots to the inch, and blurred so many times.
    Soft(f32, usize),
    /// So many dots to the inch, each of them black or white, as many scanners save a drawing.
    BlackWhite(f32),
}

pub const QUALITIES: [Quality; 6] = [
    Quality::Pdf,
    Quality::Dpi200,
    Quality::Dpi150,
    Quality::Dpi100,
    Quality::Blur,
    Quality::Tilt1Deg,
];

impl Quality {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Dpi200 => "200dpi",
            Self::Dpi150 => "150dpi",
            Self::Dpi100 => "100dpi",
            Self::Blur => "blur",
            Self::Tilt1Deg => "1deg",
            Self::Soft(..) => "soft",
            Self::BlackWhite(_) => "black/white",
        }
    }
}

/// Encodes grayscale pixels into a PNG.
fn to_png(w: usize, h: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

/// Light 3x3 Gaussian blur `[1, 2, 1; 2, 4, 2; 1, 2, 1] / 16` on grayscale pixels.
fn blur(w: usize, h: usize, src: &[u8]) -> Vec<u8> {
    let at = |x: usize, y: usize| u16::from(src[y * w + x]);
    let mut out = vec![255_u8; w * h];
    for y in 0..h {
        let (y0, y2) = (y.saturating_sub(1), (y + 1).min(h - 1));
        for x in 0..w {
            let (x0, x2) = (x.saturating_sub(1), (x + 1).min(w - 1));
            let sum = at(x0, y0)
                + 2 * at(x, y0)
                + at(x2, y0)
                + 2 * at(x0, y)
                + 4 * at(x, y)
                + 2 * at(x2, y)
                + at(x0, y2)
                + 2 * at(x, y2)
                + at(x2, y2);
            out[y * w + x] = ((sum + 8) / 16) as u8;
        }
    }
    out
}

pub fn read_as(pdf: &[u8], quality: Quality) -> Page {
    try_as(pdf, quality).unwrap()
}

/// The same for a picture that the reader may refuse.
pub fn try_as(pdf: &[u8], quality: Quality) -> Result<Page, Refusal> {
    let drawing = Drawing::open(pdf.to_vec()).unwrap();
    let tilt = Turn {
        quarters: 0,
        askew: 1.0_f64.to_radians(),
    };
    let (dpi, turn, blurs) = match quality {
        Quality::Pdf => return Ok(drawing.read_upright(0)?.0),
        Quality::Dpi200 => (200.0, None, 0),
        Quality::Dpi150 => (150.0, None, 0),
        Quality::Dpi100 => (100.0, None, 0),
        Quality::Blur => (150.0, None, 1),
        Quality::Tilt1Deg => (150.0, Some(tilt), 0),
        Quality::Soft(dpi, blurs) => (dpi, None, blurs),
        Quality::BlackWhite(dpi) => (dpi, None, 0),
    };
    let painted = drawing.paint_at(0, turn, dpi / 72.0).unwrap().unwrap();
    let no_grey = matches!(quality, Quality::BlackWhite(_));
    let png = if blurs > 0 || no_grey {
        let [w, h] = painted.pixels().map(|n| n as usize);
        let mut grey: Vec<u8> = painted.rows().flatten().map(|[r, _, _]| r).collect();
        if no_grey {
            grey.iter_mut()
                .for_each(|g| *g = if *g < 128 { 0 } else { 255 });
        }
        to_png(w, h, &(0..blurs).fold(grey, |g, _| blur(w, h, &g)))
    } else {
        painted.packed().unwrap().png
    };
    Shot::open(&png)?.read()
}
