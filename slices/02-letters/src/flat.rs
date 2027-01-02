//! Whether a stroke is a plain flat one: at no place along it is there more ink than it is thick. Where a comma has grown into
//! the bar of a fraction, or ends so close to it that the two are one piece, its ink comes on top of that of the bar. Only for
//! strokes and filled shapes: in a picture no measure of the ink tells this (#620), and a fraction there always has a doubt.
//! Provenance: original code.

use crate::frame::Frame;
use crate::look::Ink;
use crate::paint::Map;

/// So many places along a stroke are looked at.
const PLACES: usize = 60;
/// At no place is there more ink than this many times what there is usually, and half a place more.
const MORE: f64 = 1.5;
const GRAIN: f64 = 0.5;

/// `ink`: how much ink there is at each place along the stroke.
fn is_even(mut ink: Vec<f64>) -> bool {
    ink.sort_by(f64::total_cmp);
    let usual = ink.get(ink.len() / 2).copied().unwrap_or(0.0);
    let most = ink.last().copied().unwrap_or(0.0);
    most <= MORE * usual + GRAIN
}

/// Strokes and filled shapes, painted so that the whole width is `PLACES` wide.
pub fn is_drawn_flat(ink: &Ink, frame: &Frame) -> bool {
    let span = ink.span(frame);
    if !span.is_something() || span.wide() <= 0.0 {
        return false;
    }
    let scale = PLACES as f64 / span.wide();
    // What is higher than wide is no bar.
    let high = (span.high() * scale).ceil().min(PLACES as f64) as usize + 2;
    let place = Map([
        scale,
        0.0,
        0.0,
        scale,
        -scale * span.u0,
        1.0 - scale * span.v0,
    ]);
    let grid = ink.painted(&frame.map().followed_by(&place), PLACES, high);
    let at = |x: usize| -> f32 { (0..high).map(|y| grid.v[y * PLACES + x]).sum() };
    is_even((0..PLACES).map(|x| f64::from(at(x))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{LEVEL, UPRIGHT};
    use crate::ink::Stroke;
    use pdf2sc_sheet::Point;

    fn flat(lines: &[&[Point]], pen: f64) -> [bool; 2] {
        let strokes = |turned: bool| -> Vec<Stroke> {
            let of = |p: &Point| if turned { [p[1], 99.0 - p[0]] } else { *p };
            let all = lines.iter().map(|l| Stroke {
                points: l.iter().map(of).collect(),
                pen,
            });
            all.collect()
        };
        [(false, LEVEL), (true, UPRIGHT)].map(|(turned, frame)| {
            let strokes = strokes(turned);
            let ink = Ink {
                strokes: strokes.iter().collect(),
                shapes: Vec::new(),
            };
            is_drawn_flat(&ink, &frame)
        })
    }

    #[test]
    fn a_stroke_is_flat_also_aslant_and_a_comma_in_it_or_close_to_it_is_not() {
        for pen in [0.0, 0.5, 0.9, 1.5] {
            assert_eq!(flat(&[&[[0.0, 9.0], [18.0, 9.0]]], pen), [true; 2]);
            assert_eq!(flat(&[&[[0.0, 7.0], [18.0, 9.0]]], pen), [true; 2]);
            for tail in [8.7, 7.0] {
                let comma: [Point; 2] = [[8.0, 5.5], [7.2, tail]];
                let found = flat(&[&[[0.0, 9.0], [18.0, 9.0]], &comma], pen);
                assert_eq!(found, [false; 2], "pen {pen}, tail to {tail}");
            }
        }
    }
}
