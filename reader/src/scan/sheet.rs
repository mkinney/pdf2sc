//! Makes a page of what was found on a picture, as the rules for the sizes know it from a PDF: in points, with letters as high as the
//! rules expect them.
//! Provenance: original code; the size of the letters is that of `web/page/scan.js`, of this repository.

use super::arrows::Arrow;
use super::dots::Dot;
use super::fit::{Circle, cross, dot, minus};
use super::grey::Grey;
use super::light::Light;
use super::lines::{Bow, Stroke};
use super::pens::{Drawn, Pens};
use super::text::Said;
use crate::pen::{Color, Pen};
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc as Shared;

/// Points: the letters of a drawing are about this large, with the part of it that a capital is high.
const EM: f64 = 9.0;
pub const CAPITAL: f64 = 0.72;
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

/// A row that stands aslant.
#[derive(Clone, Debug)]
pub struct Slanted {
    pub text: String,
    /// Where its foot begins, and the way in which it goes on.
    pub at: Point,
    pub along: Point,
    pub long: f64,
    pub cap: f64,
    pub unsure: Vec<Doubtful>,
}

impl Slanted {
    /// Is this place in its box, or so many heights of a capital beside it?
    pub fn holds(&self, p: Point, beside: f64) -> bool {
        let d = minus(p, self.at);
        let (u, v) = (dot(d, self.along), cross(d, self.along));
        let more = beside * self.cap;
        (-more..=self.long + more).contains(&u) && (-more..=self.cap + more).contains(&v)
    }

    pub fn middle(&self) -> Point {
        let [a, b] = self.along;
        let (u, v) = (self.long / 2.0, self.cap / 2.0);
        [self.at[0] + a * u + b * v, self.at[1] + b * u - a * v]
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
    /// The color of each (tint.rs), None where nobody can say it.
    pub line_colors: Vec<Option<Color>>,
    pub bow_colors: Vec<Option<Color>>,
    pub arrows: Vec<Arrow>,
    /// Small filled rounds on the lines: a dimension line can end in one.
    pub dots: Vec<Dot>,
    /// The ends of dimension lines that have no arrows.
    pub bare: Vec<[Point; 2]>,
    pub said: Vec<Said>,
    /// The rows along a dimension line aslant.
    pub slanted: Vec<Slanted>,
    /// Those outside of the frame of a crowded sheet.
    pub outside: Vec<Said>,
    pub pens: Pens,
    /// The boxes of shaded pictures of the part.
    pub shaded: Vec<[usize; 4]>,
    /// The boxes of the ink that belongs to nothing here (leftover.rs).
    pub unexplained: Vec<[f64; 4]>,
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

/// Is this a stroke of a row aslant? Its letters were followed as lines before they were read.
fn in_slanted(places: &[Point], rows: &[Slanted]) -> bool {
    rows.iter()
        .any(|r| places.iter().all(|p| r.holds(*p, 0.15)))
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
        let pen = |width: f64, dash, color| Pen {
            width: (width * q * 100.0).round() / 100.0,
            dash,
            color,
        };
        let lines = self.lines.iter().zip(&self.line_colors);
        let lines =
            lines.filter(|(l, _)| !in_word(l, &self.said) && !in_slanted(&l.ends, &self.slanted));
        page.lines = lines
            .map(|(l, color)| (l.ends.map(to), Some(pen(l.width, l.dash, *color))))
            .collect();
        page.arcs = self
            .bows
            .iter()
            .zip(&self.bow_colors)
            .filter(|(b, _)| !in_slanted(&[0.0, 0.3, 0.6, 1.0].map(|s| b.at(s)), &self.slanted))
            .map(|(b, color)| {
                let Circle { centre, radius } = b.circle;
                let arc = Arc {
                    centre: to(centre),
                    radius: radius * q,
                    from: b.from.rem_euclid(TAU),
                    sweep: b.sweep,
                    off: 0.0,
                    flat: None,
                };
                (arc, pen(self.pens.width(b.weight), "none", *color))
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
        let unclear = |signs: &[Doubtful]| {
            let on_page = signs.iter().map(|d| Doubtful {
                at: to(d.at),
                ..d.clone()
            });
            on_page.collect()
        };
        let text = |s: &Said| Text {
            text: s.text.clone(),
            at: to(s.at),
            along: s.way.map(|n| n as f64),
            width: s.long * q,
            by_shape: Vec::new(),
            height: s.cap * q / CAPITAL,
            unsure: false,
            parts: Vec::new(),
            unclear: unclear(&s.unsure),
        };
        page.texts.extend(self.said.iter().map(text));
        page.texts.extend(self.slanted.iter().map(|s| Text {
            text: s.text.clone(),
            at: to(s.at),
            along: s.along,
            width: s.long * q,
            by_shape: Vec::new(),
            height: s.cap * q / CAPITAL,
            unsure: false,
            parts: Vec::new(),
            unclear: unclear(&s.unsure),
        }));
        page.outside = self.outside.iter().map(text).collect();
        page.scanned = true;
        page.bare = self.bare.iter().map(|ends| ends.map(to)).collect();
        page.opaque.add(self.shaded.iter().map(|b| {
            let [x0, y0, x1, y1] = b.map(|v| v as f64);
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 + 0.5, y1 + 0.5]));
            [a[0], a[1], b[0], b[1]]
        }));
        page.unexplained = self
            .unexplained
            .iter()
            .map(|b| {
                let (a, b) = (to([b[0], b[1]]), to([b[2], b[3]]));
                [a[0], a[1], b[0], b[1]]
            })
            .collect();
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
        page.light = Some(Shared::new(Light {
            pic,
            paper,
            scale: q,
            edge: self.edge_blur,
            blur: self.edge_blur * pixel,
            no_grey,
        }));
        page
    }
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
