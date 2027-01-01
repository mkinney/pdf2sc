//! Makes a page of what was found on a picture, as the rules for the sizes know it from a PDF: in points, with letters as high as the
//! rules expect them.
//! Provenance: original code; the size of the letters is that of `web/page/scan.js`, of this repository.

use super::arrows::Arrow;
use super::dots::Dot;
use super::fit::{Circle, minus};
use super::grey::Grey;
use super::light::Light;
use super::lines::{Bow, Stroke};
use super::pens::{Drawn, Pens};
use super::text::Said;
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Points: the letters of a drawing are about this large, with the part of it that a capital is high.
const EM: f64 = 9.0;
const CAPITAL: f64 = 0.72;
/// Points: so high a capital is on each page that was a picture.
pub const CAPITAL_HIGH: f64 = EM * CAPITAL;

/// How sure the lines traced from a picture are, in points and radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// One pixel of the input picture, in points (larger at lower DPI).
    pub pixel: f64,
    /// Typical edge transition width across ink lines, in points (larger when blurred).
    pub blur: f64,
    /// Typical perpendicular residual of thinned pixels from their fitted lines, in points.
    pub fit: f64,
    /// Signed tilt of the sheet's long lines from level/upright, in radians (0 when upright).
    pub skew: f64,
}

/// A sign of a text that is not sure, where it stands, and what else it can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Doubtful {
    pub at: Point,
    pub sign: char,
    pub other: Option<char>,
    /// It does not stand in the text: there is room for it, and it can be lost.
    pub lost: bool,
    /// Only the second reader saw the number that it is in (second.rs).
    pub second: bool,
}

impl Doubtful {
    /// Can it change a number? A letter that can only be another letter cannot.
    pub fn is_of_number(&self) -> bool {
        !self.sign.is_alphabetic() || self.other.is_some_and(|o| !o.is_alphabetic())
    }
}

/// All that was found on a picture, in its own pixels.
pub struct Trace {
    pub size: [usize; 2],
    /// How high a capital is.
    pub cap: f64,
    /// Factor by which the input picture was enlarged before tracing (1 when not enlarged).
    pub enlarged: f64,
    /// Edge transition width measured on the input picture, in input pixels.
    pub edge_blur: f64,
    /// Line-fit residual measured before levelling, in working pixels.
    pub fit_px: f64,
    /// Signed tilt of the sheet's long lines, in radians.
    pub skew: f64,
    pub lines: Vec<Drawn>,
    pub bows: Vec<Bow>,
    pub arrows: Vec<Arrow>,
    /// Small filled rounds on the lines: a dimension line can end in one.
    pub dots: Vec<Dot>,
    /// The ends of dimension lines that have no arrows.
    pub bare: Vec<[Point; 2]>,
    pub said: Vec<Said>,
    /// Those outside of the frame of a crowded sheet.
    pub outside: Vec<Said>,
    pub pens: Pens,
    /// The boxes of shaded pictures of the part.
    pub shaded: Vec<[usize; 4]>,
    /// So many short pieces of lines were left out, as the sheet has too many.
    pub left: usize,
    /// The boxes of what is as large as letters, and that nobody read.
    pub unread: Vec<[f64; 4]>,
}

/// Measures the typical line-fit residual (in working pixels) and signed sheet tilt (in radians) from traced strokes before levelling.
pub fn measure_strokes(strokes: &[Stroke], size: [usize; 2], cap: f64) -> (f64, f64) {
    let mut rms: Vec<f64> = strokes
        .iter()
        .filter(|s| s.long() >= 0.8 * cap)
        .map(|s| s.sums.rms())
        .collect();
    rms.sort_by(f64::total_cmp);
    let fit_px = rms.get(rms.len() * 3 / 4).copied().unwrap_or(0.0);
    let long_min = (0.05 * size[0].max(size[1]) as f64).max(2.5 * cap);
    let mut angles: Vec<(f64, f64)> = strokes
        .iter()
        .filter_map(|s| {
            let len = s.long();
            if len < long_min {
                return None;
            }
            let a = (s.b[1] - s.a[1]).atan2(s.b[0] - s.a[0]);
            let off = a - (a / FRAC_PI_2).round() * FRAC_PI_2;
            (off.abs() <= 0.09).then_some((off, len))
        })
        .collect();
    angles.sort_by(|a, b| a.0.total_cmp(&b.0));
    let whole: f64 = angles.iter().map(|a| a.1).sum();
    let skew = if whole >= 10.0 * cap {
        let mut sum = 0.0;
        let mid = angles
            .iter()
            .find(|a| {
                sum += a.1;
                sum >= whole / 2.0
            })
            .map_or(0.0, |a| a.0);
        let (w, s) = angles
            .iter()
            .filter(|a| (a.0 - mid).abs() <= 0.008)
            .fold((0.0, 0.0), |(w, s), a| (w + a.1, s + a.0 * a.1));
        if w >= 0.7 * whole {
            let mean = s / w;
            if mean.abs() > 0.0015 { mean } else { 0.0 }
        } else {
            0.0
        }
    } else {
        0.0
    };
    (fit_px, skew)
}

/// The part of a line that lies in a row of letters is a stroke of one: an underline does not go through them. A row that took no ink
/// (second.rs) has no strokes: what lies in it stays a line.
fn in_word(l: &Drawn, said: &[Said]) -> bool {
    said.iter().filter(|w| !w.ids.is_empty()).any(|w| {
        let [a, b] = w.way.map(|n| n as f64);
        let inside = |p: &Point| {
            let [x, y] = minus(*p, w.at);
            let (u, v) = (a * x + b * y, b * x - a * y);
            u > 0.0 && u < w.long && v > 0.12 * w.cap && v < 0.95 * w.cap
        };
        distance(l.ends[0], l.ends[1]) < w.cap && l.ends.iter().all(inside)
    })
}

impl Trace {
    /// How many points a pixel is.
    fn scale(&self) -> f64 {
        EM * CAPITAL / self.cap
    }

    /// `pic`: the picture that the lines were found on, and the grey of its paper. `no_grey`: the input was in pure black and white.
    pub fn page(&self, pic: Grey, paper: u8, no_grey: bool) -> Page {
        let q = self.scale();
        let to = |p: Point| p.map(|v| (v + 0.5) * q);
        let [w, h] = self.size.map(|n| n as f64 * q);
        let mut page = Page::new(w, h, false);
        let pen = |width: f64, dash| Pen {
            width: (width * q * 100.0).round() / 100.0,
            dash,
            // A picture is read in grey.
            color: None,
        };
        let lines = self.lines.iter().filter(|l| !in_word(l, &self.said));
        page.lines = lines
            .map(|l| (l.ends.map(to), Some(pen(l.width, l.dash))))
            .collect();
        page.arcs = self
            .bows
            .iter()
            .map(|b| {
                let Circle { centre, radius } = b.circle;
                let arc = Arc {
                    centre: to(centre),
                    radius: radius * q,
                    from: b.from.rem_euclid(TAU),
                    sweep: b.sweep,
                    off: 0.0,
                };
                (arc, pen(self.pens.width(b.weight), "none"))
            })
            .collect();
        page.fills = self
            .arrows
            .iter()
            .map(|a| a.corners().into_iter().map(to).collect())
            .collect();
        // A dot is a round of twelve corners, as a program draws it.
        page.fills.extend(self.dots.iter().map(|d| {
            let corner = |k: usize| {
                let a = TAU * k as f64 / 12.0;
                let (x, y) = (a.cos() * d.wide / 2.0, a.sin() * d.wide / 2.0);
                to([d.centre[0] + x, d.centre[1] + y])
            };
            (0..12).map(corner).collect()
        }));
        let text = |s: &Said| Text {
            text: s.text.clone(),
            at: to(s.at),
            along: s.way.map(|n| n as f64),
            width: s.long * q,
            by_shape: Vec::new(),
            height: s.cap * q / CAPITAL,
            unsure: false,
            parts: Vec::new(),
            unclear: (s.unsure.iter())
                .map(|d| Doubtful {
                    at: to(d.at),
                    ..d.clone()
                })
                .collect(),
        };
        page.texts.extend(self.said.iter().map(text));
        page.outside = self.outside.iter().map(text).collect();
        page.scanned = true;
        page.bare = self.bare.iter().map(|ends| ends.map(to)).collect();
        page.opaque.add(self.shaded.iter().map(|b| {
            let [x0, y0, x1, y1] = b.map(|v| v as f64);
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 + 0.5, y1 + 0.5]));
            [a[0], a[1], b[0], b[1]]
        }));
        page.images = self.shaded.len();
        page.lines_left = self.left;
        let weighed = self.arrows.iter().filter(|a| a.weighed);
        page.faint_heads = weighed.map(|a| to(a.tip)).collect();
        let boxes = self.unread.iter().map(|[x0, y0, x1, y1]| {
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 - 0.5, y1 - 0.5]));
            [a[0], a[1], b[0], b[1]]
        });
        page.unread = boxes.collect();
        let pixel = self.enlarged * q;
        page.quality = Some(Quality {
            pixel,
            blur: self.edge_blur * pixel,
            fit: self.fit_px * q,
            skew: self.skew,
        });
        page.light = Some(Light {
            pic,
            paper,
            scale: q,
            edge: self.edge_blur,
            blur: self.edge_blur * pixel,
            no_grey,
        });
        page
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::Sums;
    use crate::scan::grey::Grey;

    fn stroke(a: Point, b: Point, pts: &[Point]) -> Stroke {
        Stroke {
            a,
            b,
            weight: Some(2.0),
            sums: Sums::of(pts),
        }
    }

    #[test]
    fn line_fit_residual_and_sheet_skew_are_measured() {
        let upright = [
            stroke(
                [20.0, 20.0],
                [320.0, 20.0],
                &[[20.0, 20.0], [170.0, 20.0], [320.0, 20.0]],
            ),
            stroke(
                [20.0, 220.0],
                [320.0, 220.0],
                &[[20.0, 220.0], [170.0, 220.0], [320.0, 220.0]],
            ),
            stroke(
                [20.0, 20.0],
                [20.0, 220.0],
                &[[20.0, 20.0], [20.0, 120.0], [20.0, 220.0]],
            ),
        ];
        let (fit, skew) = measure_strokes(&upright, [400, 300], 24.0);
        assert!(fit < 1e-9 && skew == 0.0, "{fit} {skew}");

        let ang = 1.0_f64.to_radians();
        let (s, c) = ang.sin_cos();
        let rot = |p: Point| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
        let tilted: Vec<Stroke> = upright
            .iter()
            .map(|st| {
                let (a, b) = (rot(st.a), rot(st.b));
                let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 + 0.5];
                stroke(a, b, &[a, mid, b])
            })
            .collect();
        let (fit, skew) = measure_strokes(&tilted, [400, 300], 24.0);
        assert!(fit > 0.1 && (skew - ang).abs() < 1e-3, "{fit} {skew}");
    }

    #[test]
    fn edge_blur_distinguishes_sharp_and_soft_lines() {
        let (w, h) = (60, 40);
        let mut sharp = vec![255_u8; w * h];
        for y in 10..30 {
            for x in 15..45 {
                if y == 10 || y == 11 || y == 28 || y == 29 {
                    sharp[y * w + x] = 0;
                }
            }
        }
        let pic_sharp = Grey {
            w,
            h,
            g: sharp.clone(),
        };
        let b_sharp = pic_sharp.edge_blur(&pic_sharp.ink(255, 3), 255);
        // Apply 3x3 Gaussian blur.
        let mut soft = vec![255_u8; w * h];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let at = |u: usize, v: usize| u16::from(sharp[v * w + u]);
                let sum = at(x - 1, y - 1)
                    + 2 * at(x, y - 1)
                    + at(x + 1, y - 1)
                    + 2 * at(x - 1, y)
                    + 4 * at(x, y)
                    + 2 * at(x + 1, y)
                    + at(x - 1, y + 1)
                    + 2 * at(x, y + 1)
                    + at(x + 1, y + 1);
                soft[y * w + x] = ((sum + 8) / 16) as u8;
            }
        }
        let pic_soft = Grey { w, h, g: soft };
        let b_soft = pic_soft.edge_blur(&pic_soft.ink(255, 3), 255);
        assert!(b_soft > b_sharp + 0.4, "sharp={b_sharp}, soft={b_soft}");
    }
}
