//! Opens a PNG, JPEG or WebP file as grey pixels. The size of the picture is looked at before anything is unpacked, and a
//! large one is made smaller while its rows come in, so that a hostile file cannot fill the memory. Its colors are kept beside it.
//! Provenance: original code on the public interfaces of the crates png, zune-jpeg and image-webp (MIT or Apache-2.0).

use super::grey::Grey;
use super::tint::{Cells, Tint};
use crate::Refusal;
use std::io::Cursor;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

/// Pixels of the picture that is read. One of 4000 x 3000 has fewer.
const WORKED: usize = 12_500_000;
/// Pixels of a PNG, whose rows come one after the other.
const MOST_ROWS: usize = 100_000_000;
/// Pixels of a JPEG or a WebP, which is unpacked as a whole: three or four bytes for each.
const MOST_WHOLE: usize = 12_500_000;
/// A JPEG that comes sharper and sharper is kept in the memory a second time, with two bytes for each value.
const MOST_PROGRESSIVE: usize = 6_000_000;
/// Pixels on one side.
const LONGEST: usize = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Webp,
}

/// By its first bytes, whatever the file is called.
pub fn format_of(bytes: &[u8]) -> Option<Format> {
    if bytes.starts_with(b"\x89PNG") {
        Some(Format::Png)
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(Format::Jpeg)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some(Format::Webp)
    } else {
        None
    }
}

/// How a color becomes grey.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// Of a drawing on light paper: a yellow or a light blue line is as dark as its darkest color.
    Light,
    /// Of one on a dark screen, turned around: a line is as dark as its lightest color is light.
    Dark,
}

impl Tone {
    fn of(self, [r, g, b, a]: [u8; 4]) -> u8 {
        let over = |v: u8| (u16::from(v) * u16::from(a) / 255) as u8;
        match self {
            // What can be seen through is paper.
            Tone::Light => over(r.min(g).min(b)).saturating_add(255 - a),
            Tone::Dark => 255 - over(r.max(g).max(b)),
        }
    }
}

/// Takes the rows of the picture, and makes it just so much smaller that it can be worked on: a large sheet at 300 dpi is not halved.
struct Rows {
    /// How many pixels of the file go into one, along a side.
    by: f64,
    wide: usize,
    out: Grey,
    /// The row that is being filled, and the next one.
    sums: [Vec<f32>; 2],
    seen: usize,
    tone: Tone,
    cells: Cells,
}

/// Which pixel of the small picture this one goes into, and how much of it does: the rest goes into the next one.
fn share(n: usize, by: f64) -> (usize, f32) {
    let from = n as f64 / by;
    let into = from.floor();
    let part = ((into + 1.0 - from) * by).min(1.0);
    (into as usize, part as f32)
}

/// A picture in grey, and its colors when it has some.
type Seen = (Grey, Option<Tint>);

impl Rows {
    fn new(w: usize, h: usize, tone: Tone) -> Self {
        let by = ((w * h) as f64 / WORKED as f64).sqrt();
        let by = by.min(w.min(h) as f64).max(1.0);
        let [small, high] = [w, h].map(|n| ((n as f64 / by) as usize).max(1));
        Self {
            by,
            wide: w,
            out: Grey {
                w: small,
                h: high,
                g: Vec::with_capacity(small * high),
            },
            sums: [vec![0.0; small], vec![0.0; small]],
            seen: 0,
            tone,
            cells: Cells::new([w, h], by),
        }
    }

    fn row(&mut self, color: impl Fn(usize) -> [u8; 4]) {
        self.cells.row((0..self.wide).map(&color));
        let tone = self.tone;
        let pixel = |x: usize| tone.of(color(x));
        if self.by == 1.0 {
            self.out.g.extend((0..self.wide).map(pixel));
            return;
        }
        let (_, down) = share(self.seen, self.by);
        self.seen += 1;
        let [here, next] = &mut self.sums;
        for x in 0..self.wide {
            let (i, part) = share(x, self.by);
            let v = f32::from(pixel(x));
            for (i, part) in [(i, part), (i + 1, 1.0 - part)] {
                if let (Some(here), Some(next)) = (here.get_mut(i), next.get_mut(i)) {
                    *here += v * part * down;
                    *next += v * part * (1.0 - down);
                }
            }
        }
        // The next row of the file begins in another one.
        if share(self.seen, self.by).0 > self.out.g.len() / self.out.w {
            let n = (self.by * self.by) as f32;
            self.out.g.extend(here.iter().map(|s| (s / n + 0.5) as u8));
            here.fill(0.0);
            self.sums.swap(0, 1);
        }
    }

    fn finish(mut self) -> Seen {
        self.out.g.resize(self.out.w * self.out.h, u8::MAX);
        (self.out, self.cells.finish())
    }
}

fn fits(w: usize, h: usize, most: usize) -> Result<(), Refusal> {
    if w == 0 || h == 0 {
        return Err(Refusal::BadPicture);
    }
    if w > LONGEST || h > LONGEST || w * h > most {
        return Err(Refusal::LargePicture);
    }
    Ok(())
}

/// A pixel of 1 to 4 bytes: grey, grey and clear, color, color and clear.
fn pixel(row: &[u8], x: usize, bytes: usize) -> [u8; 4] {
    match row.get(x * bytes..(x + 1) * bytes) {
        Some(&[v]) => [v, v, v, 255],
        Some(&[v, a]) => [v, v, v, a],
        Some(&[r, g, b]) => [r, g, b, 255],
        Some(&[r, g, b, a]) => [r, g, b, a],
        _ => [255; 4],
    }
}

fn whole(all: &[u8], w: usize, h: usize, samples: usize, tone: Tone) -> Seen {
    let mut rows = Rows::new(w, h, tone);
    for row in all.chunks((w * samples).max(1)).take(h) {
        rows.row(|x| pixel(row, x, samples));
    }
    rows.finish()
}

fn png(bytes: &[u8], tone: Tone) -> Result<Seen, Refusal> {
    let limits = png::Limits { bytes: 16 << 20 };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|_| Refusal::BadPicture)?;
    let (w, h) = (reader.info().width as usize, reader.info().height as usize);
    // The rows of an interlaced one come seven times, each time finer.
    let laced = reader.info().interlaced;
    fits(w, h, if laced { MOST_WHOLE } else { MOST_ROWS })?;
    let samples = reader.output_color_type().0.samples();
    if laced {
        let size = reader.output_buffer_size().ok_or(Refusal::LargePicture)?;
        let mut all = vec![0; size];
        reader
            .next_frame(&mut all)
            .map_err(|_| Refusal::BadPicture)?;
        return Ok(whole(&all, w, h, samples, tone));
    }
    let mut rows = Rows::new(w, h, tone);
    for _ in 0..h {
        // A picture with rows that are missing can lack a size, and nobody would see it.
        let row = reader.next_row().map_err(|_| Refusal::BadPicture)?;
        let row = row.ok_or(Refusal::BadPicture)?;
        rows.row(|x| pixel(row.data(), x, samples));
    }
    Ok(rows.finish())
}

fn jpeg(bytes: &[u8], tone: Tone) -> Result<Seen, Refusal> {
    let options = DecoderOptions::default()
        .set_max_width(LONGEST)
        .set_max_height(LONGEST)
        .set_strict_mode(true)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(|_| Refusal::BadPicture)?;
    let info = decoder.info().ok_or(Refusal::BadPicture)?;
    let (w, h) = (usize::from(info.width), usize::from(info.height));
    let most = if info.sof.is_progressive() {
        MOST_PROGRESSIVE
    } else {
        MOST_WHOLE
    };
    fits(w, h, most)?;
    let all = decoder.decode().map_err(|_| Refusal::BadPicture)?;
    Ok(whole(&all, w, h, all.len() / (w * h), tone))
}

fn webp(bytes: &[u8], tone: Tone) -> Result<Seen, Refusal> {
    let mut decoder =
        image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(|_| Refusal::BadPicture)?;
    let (w, h) = decoder.dimensions();
    let (w, h) = (w as usize, h as usize);
    fits(w, h, MOST_WHOLE)?;
    decoder.set_memory_limit(64 << 20);
    let size = decoder.output_buffer_size().ok_or(Refusal::LargePicture)?;
    let mut all = vec![0; size];
    decoder
        .read_image(&mut all)
        .map_err(|_| Refusal::BadPicture)?;
    let samples = if decoder.has_alpha() { 4 } else { 3 };
    Ok(whole(&all, w, h, samples, tone))
}

/// The picture in grey, dark lines on light paper. Also whether it was light on dark.
pub fn open(bytes: &[u8], format: Format) -> Result<(Seen, bool), Refusal> {
    let open = |tone| match format {
        Format::Png => png(bytes, tone),
        Format::Jpeg => jpeg(bytes, tone),
        Format::Webp => webp(bytes, tone),
    };
    let first = open(Tone::Light)?;
    if first.0.is_dark() {
        drop(first);
        return Ok((open(Tone::Dark)?, true));
    }
    Ok((first, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_picture_is_made_no_smaller_than_needed_and_keeps_its_grey() {
        // An A3 sheet at 300 dpi, white with a black half.
        let (w, h) = (4961, 3508);
        let mut rows = Rows::new(w, h, Tone::Light);
        for _ in 0..h {
            rows.row(|x| {
                let v = if x < w / 2 { 0 } else { 200 };
                [v, v, v, 255]
            });
        }
        let (got, tint) = rows.finish();
        assert!(tint.is_none());
        assert!(got.w * got.h <= WORKED && got.w * got.h > WORKED * 99 / 100);
        let (first, last) = (&got.g[..got.w], &got.g[got.w * (got.h - 1)..]);
        assert_eq!(first, last);
        assert!(first[..got.w / 2 - 2].iter().all(|v| *v == 0));
        assert!(first[got.w / 2 + 2..].iter().all(|v| *v == 200));
    }
}
