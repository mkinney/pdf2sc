//! Is a shape that touches the frame of the sheet nothing but the frame and its title block (#358)? A view that hangs on them is one
//! shape with them. So each face between their lines has to be known: as a cell with a text that the reader found in a title block or a
//! table, or with the sign of the projection, as an empty cell among such cells, as the margin of the sheet, or as the place where the views stand.
//! A text proves no cell that sticks out: the cells that touch each other have to be one rectangle, in a corner of the frame or along a
//! whole side of it. The lines of a view that hangs on a block make the block larger for the reader, and its texts are then in the block.
//! Provenance: original code; plane geometry.

use super::Given;
use super::faces::{Face, Grid, holds, overlap};
use super::left_lines::Shape;
use super::page::{Bounds, P, TOUCH, View, near};
use std::collections::BTreeSet;

/// Points: a mark of a size that is no farther away stands at the line.
const AT: f64 = 1.0;

/// A closed shape that stands where a frame or a title block does.
pub struct Block {
    pub shape: Shape,
    /// The box of each piece of its lines.
    pub pieces: Vec<Bounds>,
    /// The frame of the sheet, and whether there is room for something else beside it.
    pub frame: (Bounds, bool),
    /// Its lines are in `Left::frame`, which says that they are of the sheet.
    pub counted: bool,
}

/// Whether a size is measured at this face: it has a mark in it or at its edge, or two in line with its two sides.
fn is_measured(b: &Bounds, marks: &[&[P]]) -> bool {
    let wide = [b[0] - AT, b[1] - AT, b[2] + AT, b[3] + AT];
    marks.iter().any(|points| {
        let level = |k: usize, v: f64| points.iter().any(|p| near(p[k], v, AT));
        points.iter().any(|p| holds(&wide, p))
            || (0..2).any(|k| level(k, b[k]) && level(k, b[k + 2]))
    })
}

/// Whether a rectangle stands in a corner of the frame, or outside of it along a whole side.
fn is_at_home(b: &Bounds, frame: &Bounds) -> bool {
    let same = |i: usize| near(b[i], frame[i], TOUCH);
    let strip = |k: usize| {
        let beside = near(b[k], frame[k + 2], TOUCH) || near(b[k + 2], frame[k], TOUCH);
        beside && same(1 - k) && same(3 - k)
    };
    (0..2).all(|k| same(k) || same(k + 2)) || (0..2).any(strip)
}

/// Whether faces of `rest` that touch each other are not one rectangle, or stand where no title block and no table does.
/// `of`: the number of the face of each field. A line of the frame parts what is on both sides of it.
fn sticks_out(grid: &Grid, of: &[Vec<usize>], rest: &[bool], frame: &Bounds) -> bool {
    let is_rest = |[x, y]: [usize; 2]| rest[of[x][y]];
    let mut seen = BTreeSet::new();
    for first in (0..of.len()).flat_map(|x| (0..of[x].len()).map(move |y| [x, y])) {
        if !is_rest(first) || !seen.insert(first) {
            continue;
        }
        let (mut its, mut next) = (vec![first], vec![first]);
        while let Some(p) = next.pop() {
            for (k, line, to) in grid.around(p) {
                let at = grid.at[k][line];
                let on_frame = near(at, frame[k], TOUCH) || near(at, frame[k + 2], TOUCH);
                if !on_frame && is_rest(to) && seen.insert(to) {
                    its.push(to);
                    next.push(to);
                }
            }
        }
        let ends = [0, 1].map(|k| {
            let all = || its.iter().map(|p| p[k]);
            (all().min().unwrap_or(0), all().max().unwrap_or(0))
        });
        let [(x0, x1), (y0, y1)] = ends;
        let (low, high) = (grid.field([x0, y0]), grid.field([x1, y1]));
        let whole = its.len() == (x1 + 1 - x0) * (y1 + 1 - y0);
        if !whole || !is_at_home(&[low[0], low[1], high[2], high[3]], frame) {
            return true;
        }
    }
    false
}

/// Whether something stands out of the outline of the whole shape: a frame, with the strips around it, is a rectangle.
fn has_step(grid: &Grid, faces: &[Face]) -> bool {
    let all = faces.iter().skip(1).map(|f| f.bounds);
    let whole = all.reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    });
    let in_it = |p: &[usize; 2]| whole.is_some_and(|w| overlap(&grid.field(*p), &w));
    faces[0].places.iter().any(in_it)
}

impl Block {
    /// `words`: the middles of the texts that the reader found in the title block, in a table and at the edge of the sheet, and of the
    /// sign of the projection.
    pub fn is_sure(&self, words: &[P], views: &[View], sizes: [&[Given]; 2]) -> bool {
        let marks = sizes.into_iter().flatten().map(|s| s.points.as_slice());
        let marks: Vec<&[P]> = marks.collect();
        let Some(grid) = Grid::new(&self.pieces) else {
            return false;
        };
        let (faces, of) = grid.faces();
        let (frame, has_room) = &self.frame;
        let views: Vec<Bounds> = views.iter().map(|v| [v.x0, v.y0, v.x1, v.y1]).collect();
        // Outside of the shape, or where the views stand.
        let is_open = |(n, f): (usize, &Face)| {
            let shows = |p: &[usize; 2]| views.iter().any(|v| overlap(&grid.field(*p), v));
            n == 0 || f.places.iter().any(shows)
        };
        let open: Vec<bool> = faces.iter().enumerate().map(is_open).collect();
        let has_word = |f: &Face| {
            let mut near = words.iter().filter(|w| holds(&f.bounds, w));
            near.any(|w| f.places.iter().any(|p| holds(&grid.field(*p), w)))
        };
        let said: Vec<bool> = faces.iter().map(has_word).collect();
        let is_cell = |n: &usize| !open[*n] && said[*n];
        let cells: Vec<Bounds> = (0..faces.len())
            .filter(is_cell)
            .map(|n| faces[n].bounds)
            .collect();
        // The strip between the two lines of a frame, and a field of it, which goes from one of them to the other.
        let outer = [0, 1].map(|k| (grid.at[k][1], grid.at[k][grid.at[k].len() - 2]));
        let is_margin = |f: &Face| {
            let b = &f.bounds;
            let same = |v: f64, at: f64| near(v, at, TOUCH);
            let field = |k: usize| {
                same(b[k], outer[k].0) && same(b[k + 2], frame[k])
                    || same(b[k], frame[k + 2]) && same(b[k + 2], outer[k].1)
            };
            let goes_around = |v: &Bounds| (0..2).all(|k| b[k] < v[k] && v[k + 2] < b[k + 2]);
            !has_room && (0..2).any(field) || !views.is_empty() && views.iter().all(goes_around)
        };
        let rest: Vec<bool> = (0..faces.len())
            .map(|n| !open[n] && !is_margin(&faces[n]))
            .collect();
        if has_step(&grid, &faces) || sticks_out(&grid, &of, &rest, frame) {
            return false;
        }
        let known = |n: usize| {
            let (f, b) = (&faces[n], &faces[n].bounds);
            if is_measured(b, &marks) {
                return false;
            }
            // An empty cell: it is as wide or as high as one with a text, or it is closed in by cells and the frame. A view that
            // hangs on a block has a side where the block ends.
            let same =
                |c: &Bounds| (0..2).any(|k| near(b[k], c[k], AT) && near(b[k + 2], c[k + 2], AT));
            let ends = |p: &[usize; 2]| {
                grid.around(*p).iter().any(|(k, line, [x, y])| {
                    let v = grid.at[*k][*line];
                    let on_frame = near(v, frame[*k], TOUCH) || near(v, frame[k + 2], TOUCH);
                    open[of[*x][*y]] && !on_frame
                })
            };
            said[n] || cells.iter().any(same) || !cells.is_empty() && !f.places.iter().any(ends)
        };
        (0..faces.len()).all(|n| !rest[n] || known(n))
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::bounds;
    use super::*;

    const FRAME: Bounds = [20.0, 20.0, 780.0, 580.0];
    const WORDS: [P; 3] = [[550.0, 520.0], [700.0, 520.0], [550.0, 560.0]];

    /// A frame with a block of two rows in its lower right corner, and more lines.
    fn sure(more: &[Bounds], words: &[P]) -> bool {
        sure_in([false, false], more, words)
    }

    /// The same on a sheet that is turned over, from left to right or from above to below.
    fn sure_in(turned: [bool; 2], more: &[Bounds], words: &[P]) -> bool {
        let to = |p: P| {
            [0, 1].map(|k| {
                if turned[k] {
                    [800.0, 600.0][k] - p[k]
                } else {
                    p[k]
                }
            })
        };
        let own = [
            [20.0, 20.0, 780.0, 20.0],
            [780.0, 20.0, 780.0, 580.0],
            [20.0, 580.0, 780.0, 580.0],
            [20.0, 20.0, 20.0, 580.0],
            [500.0, 500.0, 780.0, 500.0],
            [500.0, 540.0, 780.0, 540.0],
            [500.0, 500.0, 500.0, 580.0],
            [640.0, 500.0, 640.0, 580.0],
        ];
        let block = Block {
            shape: Shape {
                bounds: FRAME,
                around_a_view: true,
            },
            pieces: [&own[..], more]
                .concat()
                .iter()
                .map(|b| bounds(&[to([b[0], b[1]]), to([b[2], b[3]])]))
                .collect(),
            frame: (FRAME, false),
            counted: false,
        };
        let view = View::new(vec![(to([100.0, 100.0]), to([300.0, 200.0]))], &[]);
        let words: Vec<P> = words.iter().map(|p| to(*p)).collect();
        block.is_sure(&words, &[view], [&[], &[]])
    }

    #[test]
    fn a_frame_with_its_title_block_is_known_and_an_empty_cell_of_it_too() {
        assert!(sure(&[], &WORDS));
        assert!(!sure(&[], &[]), "cells without a text");
        // A line around it, and a mark between the two.
        let margin = [
            [10.0, 10.0, 790.0, 10.0],
            [790.0, 10.0, 790.0, 590.0],
            [10.0, 590.0, 790.0, 590.0],
            [10.0, 10.0, 10.0, 590.0],
            [400.0, 10.0, 400.0, 20.0],
        ];
        assert!(sure(&margin, &WORDS));
        // One more row of empty cells above it, as in a list of changes.
        let row = [
            [500.0, 460.0, 780.0, 460.0],
            [500.0, 460.0, 500.0, 500.0],
            [640.0, 460.0, 640.0, 500.0],
        ];
        assert!(sure(&row, &WORDS));
    }

    #[test]
    fn what_hangs_on_a_title_block_or_on_the_frame_is_not_known() {
        let on_top = [
            [560.0, 420.0, 620.0, 420.0],
            [560.0, 420.0, 560.0, 500.0],
            [620.0, 420.0, 620.0, 500.0],
        ];
        assert!(!sure(&on_top, &WORDS));
        let on_the_frame = [
            [20.0, 300.0, 90.0, 300.0],
            [20.0, 360.0, 90.0, 360.0],
            [90.0, 300.0, 90.0, 360.0],
        ];
        assert!(!sure(&on_the_frame, &WORDS));
        assert!(!sure(&[[560.0, 420.0, 600.0, 500.0]], &WORDS), "slanted");
    }

    /// Boxes with a text in each of them, in the frame with this block, in each of the four corners of the sheet.
    fn sure_with(boxes: &[Bounds]) -> [bool; 4] {
        let sides = |b: &Bounds| {
            let [x0, y0, x1, y1] = *b;
            [
                [x0, y0, x1, y0],
                [x0, y1, x1, y1],
                [x0, y0, x0, y1],
                [x1, y0, x1, y1],
            ]
        };
        let middle = |b: &Bounds| [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
        let lines: Vec<Bounds> = boxes.iter().flat_map(sides).collect();
        let words: Vec<P> = WORDS.into_iter().chain(boxes.iter().map(middle)).collect();
        [[false, false], [true, false], [false, true], [true, true]]
            .map(|turned| sure_in(turned, &lines, &words))
    }

    /// On top of the block, at each side and below, since the block stands in each corner.
    #[test]
    fn a_text_does_not_prove_a_face_that_sticks_out() {
        for (place, b) in [
            ("on it", [560.0, 420.0, 620.0, 500.0]),
            ("on it, at its end", [500.0, 420.0, 560.0, 500.0]),
            ("on it, at the frame", [720.0, 420.0, 780.0, 500.0]),
            ("on it, as wide as a cell", [500.0, 460.0, 640.0, 500.0]),
            ("beside it", [440.0, 510.0, 500.0, 535.0]),
            ("beside it, at the frame", [440.0, 540.0, 500.0, 580.0]),
            ("on the frame", [20.0, 300.0, 90.0, 360.0]),
            ("below its upper side", [300.0, 20.0, 360.0, 60.0]),
            ("outside of the frame", [300.0, 580.0, 360.0, 595.0]),
        ] {
            assert_eq!(sure_with(&[b]), [false; 4], "{place}");
        }
        // Two of them, one on the other, and two on both sides of a corner of the block.
        let two = [[560.0, 420.0, 620.0, 460.0], [560.0, 460.0, 620.0, 500.0]];
        assert_eq!(sure_with(&two), [false; 4]);
        let two = [[440.0, 510.0, 500.0, 535.0], [560.0, 420.0, 620.0, 500.0]];
        assert_eq!(sure_with(&two), [false; 4]);
        // Rows of the block itself, and a table in another corner.
        let rows = [[500.0, 460.0, 640.0, 500.0], [640.0, 460.0, 780.0, 500.0]];
        assert_eq!(sure_with(&rows), [true; 4]);
        assert_eq!(sure_with(&[[20.0, 20.0, 90.0, 60.0]]), [true; 4]);
        // What hangs in the strip between the two lines of a frame does not reach the outer one, as the fields of the strip do.
        let around = [10.0, 5.0, 790.0, 595.0];
        let field = [300.0, 580.0, 360.0, 595.0];
        assert_eq!(sure_with(&[around, field]), [true; 4]);
        let hangs = [300.0, 580.0, 360.0, 590.0];
        assert_eq!(sure_with(&[around, hangs]), [false; 4]);
    }

    #[test]
    fn a_cell_at_which_a_size_is_measured_is_none() {
        let cell = [500.0, 500.0, 640.0, 540.0];
        let is = |p: P, q: P| is_measured(&cell, &[&[p, q]]);
        assert!(is([500.0, 440.0], [640.0, 440.0]), "its width");
        assert!(is([640.0, 520.0], [700.0, 520.0]), "from its side");
        assert!(!is([500.0, 440.0], [600.0, 440.0]), "something else");
    }
}
