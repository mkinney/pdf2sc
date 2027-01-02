//! The second look at a picture (#360), with its views alone in the pen of the edges: it counts only when it brings a part whose views the
//! first look had too. In each other case all that the person gets is that of the first look.
//! Decision: docs/decisions/360-one-or-several.md.
//! Provenance: original code; which lines lose the pen of the edges, `reader/src/views_alone.rs` says.

use crate::Opened;
use pdf2sc_plugin::sketches::{Outline, Sketches};

type Bounds = [f64; 4];

/// Points: so nearly equal is the same size.
const SAME: f64 = 1.0;

/// Why a part of the second look does not count. Nobody reads it: the person gets the first look.
pub const OTHER_VIEWS: &str = "views that the first look did not have";

/// How one way through the page ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    Part,
    /// All of it was understood, and SolidCraft made another shape: no other look at the page helps.
    Another,
    NoPart,
}

pub struct Way {
    pub opened: Opened,
    pub end: End,
    /// The colors of the sheet said which lines are edges.
    pub by_color: bool,
    /// No part, and strokes of the page were put together to dashed lines (reader/src/strokes.rs).
    pub joined: bool,
    /// The views, when there is no part.
    pub sketches: Option<Sketches>,
}

/// Which look at the page it is.
#[derive(Clone, Copy, Default)]
pub struct Look<'a> {
    /// How many lines of it were taken out of the pen of the edges.
    pub taken: usize,
    /// Of a picture that is looked at again: the views of the first look.
    pub before: Option<&'a Sketches>,
    /// Of a PDF without the dashed lines that its strokes are: one flat plate, which leaves out what the other views show, does not count.
    pub apart: bool,
}

impl Look<'_> {
    /// Whether a part of this look counts. `now`: the views of this look. `picked`: the numbers of those that the part is made of; none: all.
    pub fn counts(&self, now: Option<&Sketches>, picked: &[usize]) -> bool {
        let Some(before) = self.before else {
            return true;
        };
        let now = now.map(Sketches::outlines).unwrap_or_default();
        let is_of_it = |o: &&Outline| picked.is_empty() || picked.contains(&o.number);
        let its: Vec<Bounds> = now.iter().filter(is_of_it).map(|o| o.bounds).collect();
        its.len() >= picked.len().max(1) && were_there(&before.outlines(), before.drawn(), &its)
    }
}

/// Each of these views was a closed outline of the same size, or nothing was drawn at its place. `drawn`: all that was. A view that stands
/// a little out of line can be moved into line (as_drawn.rs), so it need not stand where it stood.
fn were_there(before: &[Outline], drawn: &[Bounds], now: &[Bounds]) -> bool {
    let meets = |a: &Bounds, b: &Bounds| (0..2).all(|k| a[k] < b[k + 2] && b[k] < a[k + 2]);
    let is_same = |b: &Bounds| {
        let long = |b: &Bounds, k: usize| b[k + 2] - b[k];
        let is_as_large = |o: &Bounds| (0..2).all(|k| (long(o, k) - long(b, k)).abs() < SAME);
        let same = |o: &Outline| o.is_closed && is_as_large(&o.bounds) && meets(&o.bounds, b);
        before.iter().any(same)
    };
    let is_new = |b: &Bounds| !drawn.iter().any(|d| meets(d, b));
    now.iter().all(|b| is_same(b) || is_new(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: Bounds = [100.0, 100.0, 300.0, 200.0];
    const SIDE: Bounds = [360.0, 100.0, 410.0, 200.0];

    /// `open`: a view of the first look whose outline has a loose end.
    fn there(closed: &[Bounds], open: &[Bounds], now: &[Bounds]) -> bool {
        let one = |is_closed| {
            move |b: &Bounds| Outline {
                number: 1,
                bounds: *b,
                is_closed,
            }
        };
        let before = closed
            .iter()
            .map(one(true))
            .chain(open.iter().map(one(false)));
        were_there(&before.collect::<Vec<_>>(), &[closed, open].concat(), now)
    }

    #[test]
    fn a_view_that_was_closed_and_as_large_is_the_same() {
        assert!(there(&[FRONT, SIDE], &[], &[FRONT, SIDE]));
        // It stood out of line.
        let moved = [360.0, 92.0, 410.0, 192.0];
        assert!(there(&[FRONT, moved], &[], &[FRONT, SIDE]));
    }

    #[test]
    fn a_view_that_grew_or_was_open_is_another_one() {
        // With the lines of a size as edges.
        let larger = [100.0, 60.0, 340.0, 200.0];
        assert!(!there(&[FRONT, SIDE], &[], &[larger, SIDE]));
        assert!(!there(&[larger, SIDE], &[], &[FRONT, SIDE]));
        assert!(!there(&[SIDE], &[FRONT], &[FRONT, SIDE]));
    }

    #[test]
    fn a_view_where_nothing_was_drawn_is_new() {
        assert!(there(&[FRONT], &[], &[FRONT, SIDE]));
        // A piece of it was there.
        let piece = [360.0, 100.0, 380.0, 200.0];
        assert!(!there(&[FRONT, piece], &[], &[FRONT, SIDE]));
    }
}
