//! The grey of a picture under the lines that were found on it, for who has to know whether a round line goes on or is in dashes:
//! pieces of a circle that are joined, or a few chords in its place, do not say it any more.
//! Provenance: original code; the darkness across a line, added up, is the same wherever the line lies between the pixels, and a
//! blur across the line does not change it. Along the line a blur fills the gaps from both sides, so the limit follows the blur.

use super::grey::{FAINT, Grey, Ink};
use crate::shapes::Point;
use std::f64::consts::TAU;

/// A share of what the line has at its middle place: with less there is a gap. This is for a sharp picture with grey edges, where a
/// line that goes on is uneven by its pixels, down to 0.76, and a gap is nearly empty.
const SHARP: f64 = 0.72;
/// The same in pure black and white: a line is a whole number of pixels wide there, so one that goes on is
/// down to 0.50 where it jumps from two pixels to one. In a gap of 0.5 points there was at most 0.11.
const NO_GREY: f64 = 0.45;
/// So much more for each pixel that an edge is wider than one: a blur makes a line even, and a gap shallow.
const SOFTER: f64 = 0.25;
/// On the softest pictures a line that goes on has mostly 0.96 to 0.99, and in a gap of 0.5 points there is up to 0.94.
const SOFTEST: f64 = 0.955;
/// Points: where an edge is wider than this, a gap of 0.6 points is as shallow as a line that goes on is uneven.
const TOO_SOFT: f64 = 1.35;

#[derive(Clone)]
pub struct Light {
    pub(super) pic: Grey,
    pub(super) paper: u8,
    /// How many points a pixel is.
    pub(super) scale: f64,
    /// How wide an edge is, in pixels of the input picture: about 1 when it is sharp.
    pub(super) edge: f64,
    /// The same in points.
    pub(super) blur: f64,
    /// The input picture is in pure black and white. A narrow edge does not say so: with grey it can be 1, too.
    pub(super) no_grey: bool,
}

impl Light {
    /// Less than this share of the line is a gap. `None`: the picture is too soft to tell.
    fn limit(&self) -> Option<f64> {
        let limit = if self.no_grey {
            NO_GREY
        } else {
            SHARP + SOFTER * (self.edge - 1.0).max(0.0)
        };
        (self.blur <= TOO_SOFT).then_some(limit.min(SOFTEST))
    }

    /// How many gaps this circle has, all in points. `slip`: so far the line may be from where the circle says.
    /// `None`: the picture is too soft to tell.
    pub fn gaps(&self, centre: Point, radius: f64, slip: f64) -> Option<usize> {
        let limit = self.limit()?;
        let [x, y] = centre.map(|v| v / self.scale - 0.5);
        let (r, slip) = (radius / self.scale, slip / self.scale);
        let across = (2.0 * slip).ceil().max(2.0) as usize;
        let n = (2.0 * TAU * r).ceil().clamp(24.0, 4000.0) as usize;
        let dark = |k: usize| -> f64 {
            let (sin, cos) = (TAU * k as f64 / n as f64).sin_cos();
            let at = |i: usize| r - slip + 2.0 * slip * i as f64 / across as f64;
            let light = |far: f64| self.pic.between(x + far * cos, y + far * sin);
            (0..=across)
                .map(|i| (f64::from(self.paper) - light(at(i))).max(0.0))
                .sum()
        };
        let all: Vec<f64> = (0..n).map(dark).collect();
        let mut sorted = all.clone();
        sorted.sort_by(f64::total_cmp);
        let least = limit * sorted[n / 2];
        // A gap begins where paper follows ink, all the way round.
        let begins = |k: &usize| all[*k] < least && all[(k + n - 1) % n] >= least;
        Some((0..n).filter(begins).count())
    }
}

impl Grey {
    /// Median transition width across ink edges, in pixels: about 1 on a sharp picture and larger when blurred.
    pub fn edge_blur(&self, ink: &Ink, paper: u8) -> f64 {
        let (w, h) = (self.w, self.h);
        if w < 5 || h < 5 {
            return 1.0;
        }
        let mut widths: Vec<f64> = Vec::new();
        let dark = |i: usize| paper.saturating_sub(self.g[i]);
        let step_of = |a: usize, b: usize| self.g[a].abs_diff(self.g[b]);
        for y in 2..h - 2 {
            let row = y * w;
            for x in 2..w - 2 {
                let i = row + x;
                if ink.b[i] == 0 {
                    continue;
                }
                let border = ink.b[i - 1] == 0
                    || ink.b[i + 1] == 0
                    || ink.b[i - w] == 0
                    || ink.b[i + w] == 0;
                if !border {
                    continue;
                }
                let peak = [
                    i - 2,
                    i - 1,
                    i,
                    i + 1,
                    i + 2,
                    i - 2 * w,
                    i - w,
                    i + w,
                    i + 2 * w,
                ]
                .into_iter()
                .map(dark)
                .max()
                .unwrap_or(0);
                if peak < FAINT {
                    continue;
                }
                let step = [
                    step_of(i - 2, i - 1),
                    step_of(i - 1, i),
                    step_of(i, i + 1),
                    step_of(i + 1, i + 2),
                    step_of(i - 2 * w, i - w),
                    step_of(i - w, i),
                    step_of(i, i + w),
                    step_of(i + w, i + 2 * w),
                ]
                .into_iter()
                .max()
                .unwrap_or(1)
                .max(1);
                widths.push((f64::from(peak) / f64::from(step)).clamp(0.5, 5.0));
            }
        }
        if widths.is_empty() {
            return 1.0;
        }
        widths.sort_by(f64::total_cmp);
        widths[widths.len() / 2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circle with a radius of 12 pixels, two wide, whose line is there where `is` says so.
    fn drawn(is: impl Fn(f64) -> bool) -> Light {
        let (w, h) = (40, 40);
        let mut g = vec![255_u8; w * h];
        for (i, to) in g.iter_mut().enumerate() {
            let [x, y] = [i % w, i / w].map(|v| v as f64 - 19.3);
            let off = (x.hypot(y) - 12.0).abs();
            if is(y.atan2(x).rem_euclid(TAU)) {
                *to = (255.0 * (off - 0.5).clamp(0.0, 1.0)) as u8;
            }
        }
        Light {
            pic: Grey { w, h, g },
            paper: 255,
            scale: 0.5,
            edge: 1.0,
            blur: 0.5,
            no_grey: false,
        }
    }

    #[test]
    fn a_line_that_goes_on_has_no_gap_and_dashes_have_theirs() {
        let gaps = |l: Light| l.gaps([9.9, 9.9], 6.0, 1.0);
        assert_eq!(gaps(drawn(|_| true)), Some(0));
        assert_eq!(gaps(drawn(|a| a > 0.4)), Some(1));
        assert_eq!(gaps(drawn(|a| (a * 8.0 / TAU).fract() < 0.7)), Some(8));
    }

    #[test]
    fn the_limit_follows_how_soft_the_picture_is() {
        let of = |edge, blur| {
            let l = Light {
                edge,
                blur,
                ..drawn(|_| true)
            };
            l.limit()
        };
        assert_eq!(of(0.9, 0.6), Some(SHARP));
        assert!(of(1.3, 0.6) > of(1.1, 0.6));
        assert_eq!(of(2.3, 0.9), Some(SOFTEST));
        assert_eq!(of(2.2, 1.4), None);
        let no_grey = Light {
            no_grey: true,
            ..drawn(|_| true)
        };
        assert_eq!(no_grey.limit(), Some(NO_GREY));
    }
}
