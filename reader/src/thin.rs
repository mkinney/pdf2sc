//! The short strokes of a page, each with the pen that drew it and with the lines and arcs that it left on the page: a letter that is
//! drawn with single strokes is a few of them (#492). Who groups them (thin_letters.rs) tells letters from the lines of the part.
//! Provenance: original code.

use crate::Page;
use crate::pen::Pen;
use crate::shape::{LARGEST, area_of};
use crate::shapes::{Arc, Point};
use std::ops::Range;

/// With more strokes, or with more corners in all, the page is a picture that is made of lines, and none is kept.
const MOST: usize = 30_000;
const MOST_POINTS: usize = 500_000;
/// An arc of the page is looked at in so many steps.
const STEPS: u32 = 24;

/// One stroke of a pen, from where it was put down to where it was taken up.
#[derive(Clone)]
pub(crate) struct Stroke {
    pub points: Vec<Point>,
    pub pen: Pen,
    /// The numbers of its lines and of its arcs on the page.
    pub lines: Vec<Range<usize>>,
    pub arcs: Vec<usize>,
}

#[derive(Clone, Default)]
pub(crate) struct Thin {
    pub all: Vec<Stroke>,
    points: usize,
    /// There were too many.
    full: bool,
}

/// What became of an arc of the page.
pub(crate) enum Moved {
    Arc(usize),
    Lines(Range<usize>),
}

impl Thin {
    /// Keeps a stroke that is no larger than a letter. `lines` and `arcs`: what it left on the page.
    pub fn keep(&mut self, points: &[Point], pen: &Pen, lines: Range<usize>, arcs: Range<usize>) {
        let [x0, y0, x1, y1] = area_of(points.iter());
        let is_small = (x1 - x0).max(y1 - y0) <= LARGEST;
        // A letter has no pattern of dashes.
        if self.full || !is_small || pen.dash != "none" || lines.is_empty() && arcs.is_empty() {
            return;
        }
        self.points += points.len();
        self.all.push(Stroke {
            points: points.to_vec(),
            pen: pen.clone(),
            lines: vec![lines],
            arcs: arcs.collect(),
        });
        if self.all.len() > MOST || self.points > MOST_POINTS {
            self.all = Vec::new();
            self.full = true;
        }
    }

    /// The arcs of the page were counted anew, and some of them are lines now: `to` has what became of each.
    pub fn moved(&mut self, to: &[Moved]) {
        for stroke in &mut self.all {
            for arc in std::mem::take(&mut stroke.arcs) {
                match to.get(arc) {
                    Some(Moved::Arc(now)) => stroke.arcs.push(*now),
                    Some(Moved::Lines(now)) => stroke.lines.push(now.clone()),
                    None => {}
                }
            }
        }
    }

    pub fn enlarge(&mut self, by: f64) {
        for stroke in &mut self.all {
            stroke.pen.width *= by;
            let all = stroke.points.iter_mut().flatten();
            all.for_each(|n| *n *= by);
        }
    }
}

fn steps(arc: &Arc) -> Vec<Point> {
    let on = |k: u32| {
        let (sin, cos) = (arc.from + arc.sweep * f64::from(k) / f64::from(STEPS)).sin_cos();
        let [x, y] = arc.centre;
        [x + arc.radius * cos, y + arc.radius * sin]
    };
    (0..=STEPS).map(on).collect()
}

impl Page {
    /// The lines and arcs of the page that are of none of these strokes.
    pub(crate) fn others(&self, strokes: &[Stroke]) -> Vec<Vec<Point>> {
        let mut lines = vec![true; self.lines.len()];
        let mut arcs = vec![true; self.arcs.len()];
        for stroke in strokes {
            for i in stroke.lines.iter().cloned().flatten() {
                lines[i] = false;
            }
            for i in &stroke.arcs {
                arcs[*i] = false;
            }
        }
        let lines = self.lines.iter().zip(lines).filter(|(_, is)| *is);
        let arcs = self.arcs.iter().zip(arcs).filter(|(_, is)| *is);
        let lines = lines.map(|((line, _), _)| line.to_vec());
        lines.chain(arcs.map(|((arc, _), _)| steps(arc))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen(dash: &'static str) -> Pen {
        Pen {
            width: 0.5,
            dash,
            color: None,
        }
    }

    #[test]
    fn long_strokes_and_dashes_are_none_of_a_letter() {
        let mut thin = Thin::default();
        thin.keep(&[[0.0, 0.0], [5.0, 5.0]], &pen("none"), 0..1, 0..0);
        thin.keep(&[[0.0, 0.0], [50.0, 5.0]], &pen("none"), 1..2, 0..0);
        thin.keep(&[[0.0, 0.0], [5.0, 5.0]], &pen("dash"), 2..3, 0..0);
        assert_eq!(thin.all.len(), 1);
    }

    #[test]
    fn a_stroke_knows_what_became_of_its_arcs() {
        let mut thin = Thin::default();
        thin.keep(&[[0.0, 0.0], [5.0, 5.0]], &pen("none"), 0..1, 0..2);
        thin.moved(&[Moved::Lines(7..9), Moved::Arc(0)]);
        assert_eq!(thin.all[0].arcs, [0]);
        assert_eq!(thin.all[0].lines, [0..1, 7..9]);
    }

    #[test]
    fn too_many_strokes_are_a_picture() {
        let mut thin = Thin::default();
        for n in 0..=MOST {
            thin.keep(&[[0.0, 0.0], [5.0, 5.0]], &pen("none"), n..n + 1, 0..0);
        }
        assert!(thin.all.is_empty());
    }
}
