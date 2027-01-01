//! The views as they lie on the page, so that two looks at one picture can be compared (#360).
//! Provenance: original code.

use super::{Drawn, Sketches};

/// A view as it lies on the page.
pub struct Outline {
    pub number: usize,
    /// Left, upper, right and lower end.
    pub bounds: [f64; 4],
    /// Each end of its lines meets another one.
    pub is_closed: bool,
}

impl Sketches {
    pub fn outlines(&self) -> Vec<Outline> {
        let one = |v: &Drawn| Outline {
            number: v.number,
            bounds: v.shape.bounds,
            is_closed: v.shape.closed(),
        };
        self.views.iter().map(one).collect()
    }

    /// Where anything was drawn in the pen of the outlines: left, upper, right and lower end.
    pub fn drawn(&self) -> &[[f64; 4]] {
        &self.drawn
    }
}
