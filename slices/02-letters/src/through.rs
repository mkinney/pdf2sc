//! Lines of the drawing in a page of strokes: a straight stroke that is much longer than a letter is no part of a sign, even
//! where it crosses one or ends at it. And whether such a line runs through a row, so that a sign can be hidden in it.
//! Provenance: original code. A line is cut to a box by the four sides of the box, one after the other (the textbook way of
//! Liang and Barsky).

use crate::frame::{Frame, Span};
use crate::ink::Page;
use pdf2sc_sheet::Point;

/// A straight stroke that is longer than this many heights of a letter is a line of the drawing.
const LONG: f64 = 3.0;
/// A stroke is straight when no point of it is farther from the line between its ends than this part of its length,
/// or half its pen.
const BENT: f64 = 0.02;
/// Points: strokes of this size can be letters, when no one says how high the letters of the page are.
const LETTERS: [f64; 2] = [3.0, 30.0];

/// How long a stroke is when it is straight; none when it bends or turns back.
pub fn straight(points: &[Point], pen: f64) -> Option<f64> {
    let (a, b) = (*points.first()?, *points.last()?);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = (dx * dx + dy * dy).sqrt();
    if long <= 0.0 {
        return None;
    }
    let play = (BENT * long).max(pen.max(0.0) / 2.0);
    let mut before = 0.0;
    for p in points {
        let (px, py) = (p[0] - a[0], p[1] - a[1]);
        let (along, beside) = ((px * dx + py * dy) / long, (px * dy - py * dx) / long);
        if beside.abs() > play || along < before - play || along > long + play {
            return None;
        }
        before = before.max(along);
    }
    Some(long)
}

/// The one of these numbers below which `part` of them lie.
fn at_part(mut all: Vec<f64>, part: f64) -> Option<f64> {
    all.sort_by(f64::total_cmp);
    all.get((all.len() as f64 * part) as usize).copied()
}

/// Points: a straight stroke that is longer is a line of the drawing.
pub fn long(page: &Page) -> f64 {
    cap(page).map_or(f64::MAX, |cap| LONG * cap)
}

/// Points: how high a capital is. The one who asks says so, or the texts that the file names, or the larger ones of the
/// bent strokes that can be letters.
pub fn cap(page: &Page) -> Option<f64> {
    let named = || {
        let many = page.named.iter().filter(|n| n.letters.chars().count() > 1);
        let high = many.map(|n| (n.area.bottom - n.area.top).min(n.area.right - n.area.left));
        at_part(high.collect(), 0.9)
    };
    let bent = || {
        let sizes = page.strokes.iter().filter_map(|s| {
            let all = s.points.iter().fold(Span::NOTHING, |a, p| a.with(*p, 0.0));
            let size = all.wide().max(all.high());
            let fits = s.points.len() > 2 && (LETTERS[0]..=LETTERS[1]).contains(&size);
            (fits && straight(&s.points, s.pen).is_none()).then_some(size)
        });
        // small letters and commas are bent strokes too: the capitals are among the larger ones
        at_part(sizes.collect(), 0.75)
    };
    // a sheet has letters of more than one height: the larger ones say what is long
    let larger = || match (named(), bent()) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    page.cap.or_else(larger)
}

/// Does the line from `a` to `b` run through the box?
pub fn cuts(area: &Span, a: Point, b: Point) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    let sides = [
        (-dx, a[0] - area.u0),
        (dx, area.u1 - a[0]),
        (-dy, a[1] - area.v0),
        (dy, area.v1 - a[1]),
    ];
    for (p, q) in sides {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else if p < 0.0 {
            from = from.max(q / p);
        } else {
            to = to.min(q / p);
        }
    }
    from <= to
}

/// The lines of the drawing of a page, each with its box on the page.
#[derive(Clone, Debug, Default)]
pub struct Through {
    lines: Vec<(Span, usize)>,
}

impl Through {
    /// `strokes`: the numbers of the strokes that are lines of the drawing.
    pub fn new(page: &Page, strokes: &[usize]) -> Self {
        let boxed = |i: &usize| {
            let s = page.strokes.get(*i)?;
            let reach = s.pen.max(0.0) / 2.0;
            let all = s
                .points
                .iter()
                .fold(Span::NOTHING, |a, p| a.with(*p, reach));
            Some((all, *i))
        };
        Self {
            lines: strokes.iter().filter_map(boxed).collect(),
        }
    }

    /// Does a line of the drawing run through this box of a row? `level`: the same box as it lies on the page.
    pub fn crosses(&self, page: &Page, frame: &Frame, area: &Span, level: &Span) -> bool {
        let near = self.lines.iter().filter(|(all, _)| {
            let [x, y] = all.shared(level);
            x >= 0.0 && y >= 0.0
        });
        near.filter_map(|(_, i)| page.strokes.get(*i)).any(|s| {
            let on: Vec<Point> = s.points.iter().map(|p| frame.of(*p)).collect();
            on.windows(2).any(|w| cuts(area, w[0], w[1]))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::LEVEL;
    use crate::ink::Stroke;

    #[test]
    fn a_straight_stroke_has_a_length_and_a_bent_one_has_none() {
        let line = [[0.0, 0.0], [10.0, 0.1], [30.0, 0.0]];
        assert_eq!(straight(&line, 0.5), Some(30.0));
        assert!(straight(&[[0.0, 0.0], [10.0, 4.0], [30.0, 0.0]], 0.5).is_none());
        assert!(
            straight(&[[0.0, 0.0], [30.0, 0.0], [10.0, 0.0]], 0.5).is_none(),
            "back on itself"
        );
        assert!(straight(&[[1.0, 1.0]], 0.5).is_none());
    }

    #[test]
    fn a_line_through_a_box_cuts_it_and_one_beside_it_does_not() {
        let area = Span {
            u0: 0.0,
            u1: 10.0,
            v0: 0.0,
            v1: 6.0,
        };
        assert!(cuts(&area, [-5.0, 3.0], [15.0, 3.0]));
        assert!(cuts(&area, [5.0, -5.0], [6.0, 20.0]));
        assert!(!cuts(&area, [-5.0, 7.0], [15.0, 7.0]));
        assert!(!cuts(&area, [-5.0, 3.0], [-1.0, 3.0]), "ends before it");
        assert!(!cuts(&area, [11.0, -5.0], [20.0, 20.0]));
    }

    #[test]
    fn the_height_of_the_letters_says_what_is_long() {
        let s = |points: &[Point]| Stroke {
            points: points.to_vec(),
            pen: 0.5,
        };
        let mut page = Page {
            strokes: vec![
                s(&[[0.0, 0.0], [6.0, 0.0], [2.0, 10.0]]),
                s(&[[0.0, 20.0], [300.0, 20.0]]),
            ],
            ..Page::default()
        };
        assert_eq!(long(&page), 30.0, "three times the bent stroke");
        page.cap = Some(7.0);
        assert_eq!(long(&page), 21.0);
        let lines = Through::new(&page, &[1]);
        let row = Span {
            u0: 0.0,
            u1: 6.0,
            v0: 15.0,
            v1: 25.0,
        };
        assert!(lines.crosses(&page, &LEVEL, &row, &row));
        let above = Span {
            v0: 0.0,
            v1: 10.0,
            ..row
        };
        assert!(!lines.crosses(&page, &LEVEL, &above, &above));
    }
}
