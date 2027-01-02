//! The ink of one sign that is drawn as strokes or filled shapes, and its small picture. Pixels have their own way to the same
//! picture, in `blobs`.
//! Provenance: original code.

use crate::frame::{Frame, Lines, Span, beside, input, window};
use crate::ink::Stroke;
use crate::net::{INPUT, SIDE};
use crate::paint::{Grid, Map};
use pdf2sc_sheet::Point;

/// The thinnest line in the picture of a sign is one place wide: a hairline of a CAD program is still seen.
const THINNEST: f64 = 0.5;

/// Strokes, and filled shapes: each shape is an outline with its holes.
#[derive(Clone, Debug, Default)]
pub struct Ink<'a> {
    pub strokes: Vec<&'a Stroke>,
    pub shapes: Vec<Vec<&'a [Point]>>,
}

impl Ink<'_> {
    /// Its box in a frame, with the width of the pen.
    pub fn span(&self, frame: &Frame) -> Span {
        let mut all = Span::NOTHING;
        for s in &self.strokes {
            all = s
                .points
                .iter()
                .fold(all, |a, p| a.with(frame.of(*p), s.pen.max(0.0) / 2.0));
        }
        let corners = self.shapes.iter().flatten().flat_map(|ring| ring.iter());
        corners.fold(all, |a, p| a.with(frame.of(*p), 0.0))
    }

    /// Painted through `map`, which leads from the page into the picture of one sign.
    pub fn picture(&self, map: &Map) -> Grid {
        self.painted(map, SIDE, SIDE)
    }

    /// The same into a picture of another size.
    pub fn painted(&self, map: &Map, w: usize, h: usize) -> Grid {
        let mut grid = Grid::new(w, h);
        let on = |points: &[Point]| points.iter().map(|p| map.of(*p)).collect::<Vec<_>>();
        for s in &self.strokes {
            grid.stroke(&on(&s.points), (s.pen * map.scale() / 2.0).max(THINNEST));
        }
        // Each shape by itself: where two lie over each other there is ink, whichever way round they run.
        for shape in &self.shapes {
            let rings: Vec<Vec<Point>> = shape.iter().map(|ring| on(ring)).collect();
            let mut one = Grid::new(w, h);
            one.fill(&rings);
            grid.v
                .iter_mut()
                .zip(&one.v)
                .for_each(|(all, new)| *all = all.max(*new));
        }
        grid
    }

    /// What the readers get for this sign in a row. None: it has no ink.
    pub fn seen(&self, frame: &Frame, lines: &Lines) -> Option<[f32; INPUT]> {
        let span = self.span(frame);
        if !span.is_something() {
            return None;
        }
        let map = frame.map().followed_by(&window(&span, lines));
        Some(input(&self.picture(&map), beside(&span, lines)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{LEVEL, UPRIGHT};

    fn seven(turned: bool) -> Stroke {
        // a 7 that stands on the foot line y = 110, a capital is 10 high
        let points = [[100.0, 100.0], [106.0, 100.0], [102.0, 110.0]];
        let points = points.map(|[x, y]| if turned { [y, 300.0 - x] } else { [x, y] });
        Stroke {
            points: points.to_vec(),
            pen: 1.0,
        }
    }

    fn ink(s: &Stroke) -> Ink<'_> {
        Ink {
            strokes: vec![s],
            shapes: Vec::new(),
        }
    }

    #[test]
    fn the_same_sign_level_and_on_its_side() {
        let level = seven(false);
        let lines = Lines {
            top: 100.0,
            base: 110.0,
            placed: true,
        };
        let a = ink(&level).seen(&LEVEL, &lines).unwrap();
        let side = seven(true);
        let [_, top] = UPRIGHT.of([100.0, 200.0]);
        let b = ink(&side)
            .seen(
                &UPRIGHT,
                &Lines {
                    top,
                    base: top + 10.0,
                    placed: true,
                },
            )
            .unwrap();
        let apart = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f32::max);
        assert!(apart < 1e-4, "{apart}");
        // as high as a capital with its pen, on the foot line
        assert!((a[SIDE * SIDE] - 1.1).abs() < 1e-5 && (a[SIDE * SIDE + 3] - 0.05).abs() < 1e-5);
        // ink at the top of the picture, where the bar is, and none at the lower left
        assert!(a[2 * SIDE + 12] > 0.9 && a[20 * SIDE + 3] == 0.0);
    }

    #[test]
    fn two_shapes_over_each_other_are_ink() {
        let square: Vec<Point> = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let other_way: Vec<Point> = square.iter().rev().copied().collect();
        let ink = Ink {
            strokes: Vec::new(),
            shapes: vec![vec![&square[..]], vec![&other_way[..]]],
        };
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: false,
        };
        let seen = ink.seen(&LEVEL, &lines).unwrap();
        assert_eq!(seen[12 * SIDE + 12], 1.0);
        assert!(Ink::default().seen(&LEVEL, &lines).is_none());
    }
}
