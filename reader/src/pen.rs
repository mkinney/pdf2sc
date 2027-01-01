//! The pen of a stroke, from the way that the file sets it.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0).

use crate::shapes::{Arc, Point};
use hayro_interpret::kurbo::Affine;
use hayro_interpret::{Paint, StrokeProps};

/// Red, green and blue.
pub type Color = [u8; 3];

/// How a stroke is drawn: its width in points, and "none", "dash" or "chain" (as in linework.js).
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    pub width: f64,
    pub dash: &'static str,
    /// None for a pattern.
    pub color: Option<Color>,
}

/// The circles that `without_numbers` took out of a page. They are no edges, but who reads its sizes once more has to find them again.
#[derive(Clone, Default)]
pub(crate) struct TakenOut {
    pub lines: Vec<([Point; 2], Option<Pen>)>,
    pub arcs: Vec<(Arc, Pen)>,
}

impl Pen {
    /// Of a line that is drawn as a thin filled box.
    pub(crate) fn of_box(width: f64) -> Self {
        Self {
            width: (width * 100.0).round() / 100.0,
            dash: "none",
            color: None,
        }
    }

    pub(crate) fn of(props: &StrokeProps, transform: Affine, paint: &Paint<'_>) -> Self {
        let scale = transform.determinant().abs().sqrt();
        let mut long: Vec<i64> = props
            .dash_array
            .iter()
            .step_by(2)
            .map(|x| (f64::from(*x) * 100.0).round() as i64)
            .collect();
        long.sort_unstable();
        long.dedup();
        Self {
            width: (f64::from(props.line_width) * scale * 100.0).round() / 100.0,
            dash: match (props.dash_array.is_empty(), long.len()) {
                (true, _) => "none",
                (false, 1) => "dash",
                _ => "chain",
            },
            color: match paint {
                Paint::Color(c) => {
                    let [r, g, b, _] = c.to_rgba().to_rgba8();
                    Some([r, g, b])
                }
                Paint::Pattern(_) => None,
            },
        }
    }
}

/// The lines and arcs of a page that belong to its sizes, by their numbers on the page; and whether that is sure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfSizes {
    pub lines: Vec<(usize, bool)>,
    pub arcs: Vec<(usize, bool)>,
    /// The ends of edges that run on as the extension line of a size, each with the number of its line.
    pub ends: Vec<(usize, [Point; 2])>,
}
