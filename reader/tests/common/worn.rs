//! Makes a clean picture of a made-up sheet look like a scan: noise, tilt, blur, gray ink, thin lines, specks. Original code.
#![allow(dead_code)] // the tests and examples/worn.rs each use a part of it

use pdf2sc_reader::Drawing;
use pdf2sc_reader::scan::Shot;

/// Grey pixels, row by row.
#[derive(Clone)]
pub struct Pixels {
    pub w: usize,
    pub h: usize,
    pub g: Vec<u8>,
}

/// Numbers that look like chance and are the same each time.
pub struct Lot(u64);

impl Lot {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    /// From 0 to 1.
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Around 0, nearly as a bell.
    fn bell(&mut self) -> f64 {
        (0..6).map(|_| self.next()).sum::<f64>() - 3.0
    }
}

/// The first page of a PDF, painted with so many pixels to the inch.
pub fn painted(pdf: Vec<u8>, dpi: f64) -> Pixels {
    let drawing = Drawing::open(pdf).unwrap();
    let (_, turn) = drawing.read_upright(0).unwrap();
    let scale = (dpi / 72.0) as f32;
    let picture = drawing.paint_at(0, turn, scale).unwrap().unwrap();
    let shot = Shot::open(&picture.packed().unwrap().png).unwrap();
    let ([w, h], g) = shot.picture();
    Pixels {
        w,
        h,
        g: g.to_vec(),
    }
}

impl Pixels {
    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&self.g).unwrap();
        writer.finish().unwrap();
        out
    }

    fn at(&self, x: isize, y: isize) -> f64 {
        let is = x >= 0 && y >= 0 && x < self.w as isize && y < self.h as isize;
        f64::from(if is {
            self.g[y as usize * self.w + x as usize]
        } else {
            255
        })
    }

    /// Turned about its middle by so many degrees, as a sheet that lies askew.
    pub fn tilted(&self, degrees: f64) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (cx, cy) = (self.w as f64 / 2.0, self.h as f64 / 2.0);
        self.each(|x, y| {
            let (dx, dy) = (x as f64 - cx, y as f64 - cy);
            let (u, v) = (cx + cos * dx + sin * dy, cy - sin * dx + cos * dy);
            let (i, j) = (u.floor(), v.floor());
            let (s, t) = (u - i, v - j);
            let (i, j) = (i as isize, j as isize);
            let above = self.at(i, j) * (1.0 - s) + self.at(i + 1, j) * s;
            let below = self.at(i, j + 1) * (1.0 - s) + self.at(i + 1, j + 1) * s;
            above * (1.0 - t) + below * t
        })
    }

    fn each(&self, of: impl Fn(usize, usize) -> f64) -> Self {
        let all = (0..self.w * self.h).map(|i| of(i % self.w, i / self.w).round() as u8);
        Self {
            g: all.collect(),
            ..*self
        }
    }

    /// Mixed with what is around, so many pixels far.
    pub fn blurred(&self, far: f64) -> Self {
        let n = (2.5 * far).ceil() as isize;
        let weights: Vec<f64> = (-n..=n)
            .map(|k| (-(k as f64 / far).powi(2) / 2.0).exp())
            .collect();
        let sum: f64 = weights.iter().sum();
        let along = |p: &Self, dx: isize, dy: isize| {
            p.each(|x, y| {
                let on = |(k, w): (usize, &f64)| {
                    let k = k as isize - n;
                    w * p.at(x as isize + k * dx, y as isize + k * dy)
                };
                weights.iter().enumerate().map(on).sum::<f64>() / sum
            })
        };
        along(&along(self, 1, 0), 0, 1)
    }

    /// Each pixel is as light as the lightest one beside it, mixed half with its own: thin lines nearly go.
    pub fn thinned(&self) -> Self {
        self.each(|x, y| {
            let (x, y) = (x as isize, y as isize);
            let around = [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]];
            let most = around.iter().map(|p| self.at(p[0], p[1]));
            let most = most.fold(self.at(x, y), f64::max);
            (most + self.at(x, y)) / 2.0
        })
    }

    /// Ink of this grey on paper of this one.
    pub fn toned(&self, ink: f64, paper: f64) -> Self {
        self.each(|x, y| ink + (paper - ink) * self.at(x as isize, y as isize) / 255.0)
    }

    pub fn noisy(mut self, far: f64, seed: u64) -> Self {
        let mut lot = Lot::new(seed);
        for g in &mut self.g {
            *g = (f64::from(*g) + far * 1.41 * lot.bell()).clamp(0.0, 255.0) as u8;
        }
        self
    }

    /// Black and white only, as old scans are.
    pub fn two_toned(mut self) -> Self {
        self.g
            .iter_mut()
            .for_each(|g| *g = if *g < 150 { 0 } else { 255 });
        self
    }

    /// `n` specks for each square inch, up to `size` pixels wide.
    pub fn specked(mut self, n: f64, dpi: f64, size: usize, seed: u64) -> Self {
        let mut lot = Lot::new(seed);
        let all = n * (self.w * self.h) as f64 / (dpi * dpi);
        for _ in 0..all as usize {
            let x = (lot.next() * (self.w - size) as f64) as usize;
            let y = (lot.next() * (self.h - size) as f64) as usize;
            let [w, h] = [0, 1].map(|_| 1 + (lot.next() * size as f64) as usize);
            for j in y..y + h.min(size) {
                self.g[j * self.w + x..j * self.w + x + w.min(size)].fill(0);
            }
        }
        self
    }
}

pub const LOOKS: [&str; 7] = ["clean", "noise", "tilt", "blur", "gray", "thin", "specks"];

/// The sheet in one of the looks. All but the first are a little blurred, as each scan is.
pub fn worn(sheet: &Pixels, look: &str, dpi: f64, seed: u64) -> Pixels {
    let soft = |far: f64| sheet.blurred(far * dpi / 200.0);
    match look {
        "clean" => sheet.clone(),
        "noise" => soft(0.5).toned(20.0, 235.0).noisy(5.0, seed),
        "tilt" => sheet.tilted(0.6).blurred(0.4).noisy(3.0, seed),
        "blur" => soft(1.2).toned(10.0, 245.0).noisy(3.0, seed),
        "gray" => soft(0.5).toned(120.0, 225.0).noisy(3.0, seed),
        "thin" => sheet.thinned().blurred(0.4).noisy(3.0, seed),
        "specks" => {
            let size = (dpi / 75.0).round().max(1.0) as usize;
            let scan = soft(0.5).noisy(6.0, seed).two_toned();
            scan.specked(60.0, dpi, size, seed)
        }
        _ => panic!("no look {look}"),
    }
}
