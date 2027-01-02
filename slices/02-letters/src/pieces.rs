//! Pieces of ink that can be a letter: strokes that touch are one piece, outlines that lie over or in each other are one, and
//! in a picture the ink that hangs together is one. What is larger than a letter can be is a line of the drawing: it is
//! counted and left alone.
//! Provenance: original code. Two lines cross when the ends of each lie on both sides of the other; a place is inside an
//! outline when a ray from it crosses the outline an odd number of times: both are textbook ways.

use crate::blobs::Blobs;
use crate::frame::{Frame, Span};
use crate::heads::heads;
use crate::ink::{Page, Refusal};
use crate::short::{Bars, among};
use crate::through::{cap, long, straight};
use pdf2sc_sheet::Point;

/// Points: ink that is higher and wider than this is no letter (25 mm), unless the one who asks says that capitals are
/// higher than a third of it.
pub const LARGEST: f64 = 72.0;

/// The largest ink that is looked at as a letter on this page.
pub fn largest(page: &Page) -> f64 {
    LARGEST.max(2.5 * page.cap.unwrap_or(0.0))
}
/// Strokes are one piece when the end of one comes this near to the other, in parts of the smaller one's size: a hand
/// misses an end. The smaller one, so that a long line of the drawing does not take the sign that stands beside it.
/// Elsewhere two strokes are one piece only where their ink touches: two digits of a thick pen stay two.
const TOUCH: f64 = 0.07;
/// So many pairs are looked at closely, then the page is too much.
const MOST_PAIRS: usize = 20_000_000;
/// So many are looked at in all, also those that lie far apart above each other: about a second of work.
const MOST_LOOKS: usize = 400_000_000;

/// One piece of ink of the size of a letter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    /// Its strokes, by their numbers in the page.
    pub strokes: Vec<usize>,
    /// Its outlines: the filled shape of the page, and which of its outlines.
    pub rings: Vec<[usize; 2]>,
    /// In a picture: which picture, and which of its blobs.
    pub blob: Option<[usize; 2]>,
}

/// The pieces of a page, and the ink that is no piece.
pub struct Pieces {
    pub list: Vec<Piece>,
    /// How many strokes, outlines and blobs are too large for a letter.
    pub large: usize,
    /// The strokes that are lines of the drawing: too large for a letter, or straight and much longer than one.
    pub lines: Vec<usize>,
    /// Those of them that are hardly longer than the signs that they cross.
    pub short: Vec<usize>,
    /// One of these has the form of the bar of a fraction.
    pub bar: bool,
}

/// One stroke, or one outline of a filled shape. `reach`: half its pen.
pub struct Mark {
    piece: Piece,
    pub lines: Vec<Point>,
    pub closed: bool,
    pub reach: f64,
    pub area: Span,
}

pub fn gap(a: &Span, b: &Span) -> f64 {
    let [u, v] = a.shared(b);
    (-u).max(-v).max(0.0)
}

/// The square of how far a place is from a line.
fn away(p: Point, [a, b]: [Point; 2]) -> f64 {
    let (dx, dy, px, py) = (b[0] - a[0], b[1] - a[1], p[0] - a[0], p[1] - a[1]);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        ((px * dx + py * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - t * dx).powi(2) + (py - t * dy).powi(2)
}

fn cross([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    let side = |p: Point, q: Point, r: Point| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    (side(a, b, c) > 0.0) != (side(a, b, d) > 0.0) && (side(c, d, a) > 0.0) != (side(c, d, b) > 0.0)
}

fn inside(p: Point, ring: &[Point]) -> bool {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let cuts = sides.filter(|(a, b)| {
        (a[1] <= p[1]) != (b[1] <= p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    });
    cuts.count() % 2 == 1
}

fn sides(m: &Mark) -> impl Iterator<Item = [Point; 2]> + '_ {
    let last = m.closed.then(|| [m.lines[m.lines.len() - 1], m.lines[0]]);
    m.lines.windows(2).map(|w| [w[0], w[1]]).chain(last)
}

/// Does this stroke cross or touch the ink of the other mark?
pub fn crosses(stroke: &Mark, other: &Mark) -> bool {
    match other.closed {
        true => {
            sides(stroke).any(|s| sides(other).any(|t| cross(s, t)))
                || inside(stroke.lines[0], &other.lines)
        }
        false => one(stroke, other),
    }
}

/// Two marks are one piece: strokes that come near each other, outlines that cross or lie in each other.
pub fn one(a: &Mark, b: &Mark) -> bool {
    if a.closed != b.closed {
        return false;
    }
    if a.closed {
        return sides(a).any(|s| sides(b).any(|t| cross(s, t)))
            || inside(a.lines[0], &b.lines)
            || inside(b.lines[0], &a.lines);
    }
    let size = |m: &Mark| m.area.wide().max(m.area.high());
    let (ink, miss) = (a.reach + b.reach, TOUCH * size(a).min(size(b)));
    let close = |m: &Mark, o: &Mark| {
        let last = m.lines.len() - 1;
        m.lines.iter().enumerate().any(|(i, p)| {
            let near = if i == 0 || i == last { ink + miss } else { ink };
            sides(o).any(|s| away(*p, s) <= near * near)
        })
    };
    sides(a).any(|s| sides(b).any(|t| cross(s, t))) || close(a, b) || close(b, a)
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

impl Pieces {
    pub fn of(page: &Page, blobs: &[Blobs], bars: Bars) -> Result<Self, Refusal> {
        let mut marks = Vec::new();
        let (mut large, mut lines) = (0, Vec::new());
        let largest = largest(page);
        let long = long(page);
        let small = |area: &Span| area.wide().max(area.high()) <= largest && area.is_something();
        for (i, s) in page.strokes.iter().enumerate() {
            let reach = s.pen.max(0.0) / 2.0;
            let area = s
                .points
                .iter()
                .fold(Span::NOTHING, |a, p| a.with(*p, reach));
            let line = straight(&s.points, s.pen).is_some_and(|l| l > long);
            match small(&area) && !line {
                true => marks.push(Mark {
                    piece: Piece {
                        strokes: vec![i],
                        ..Piece::default()
                    },
                    lines: s.points.clone(),
                    closed: false,
                    reach,
                    area,
                }),
                false if area.is_something() => {
                    large += 1;
                    lines.push(i);
                }
                false => {}
            }
        }
        let rings = page
            .fills
            .iter()
            .enumerate()
            .flat_map(|(i, f)| f.rings.iter().enumerate().map(move |(j, r)| (i, j, r)));
        let heads = heads(page);
        for (i, j, ring) in rings.filter(|(_, _, r)| r.len() > 2) {
            let area = ring.iter().fold(Span::NOTHING, |a, p| a.with(*p, 0.0));
            match small(&area) && !heads.contains(&[i, j]) {
                true => marks.push(Mark {
                    piece: Piece {
                        rings: vec![[i, j]],
                        ..Piece::default()
                    },
                    lines: ring.clone(),
                    closed: true,
                    reach: 0.0,
                    area,
                }),
                false => large += 1,
            }
        }
        let (mut short_lines, mut bar): (Vec<usize>, bool) = (Vec::new(), false);
        if let Some(cap) = cap(page) {
            let (short, found) = among(&marks, cap, bars);
            bar = found;
            let mut short = short.into_iter();
            marks.retain(|m| {
                let line = short.next().unwrap_or(false);
                if line {
                    large += 1;
                    lines.extend(&m.piece.strokes);
                    short_lines.extend(&m.piece.strokes);
                }
                !line
            });
        }
        marks.sort_by(|a, b| a.area.u0.total_cmp(&b.area.u0));
        let mut parents: Vec<usize> = (0..marks.len()).collect();
        let (mut pairs, mut looks) = (0, 0);
        for i in 0..marks.len() {
            let a = &marks[i];
            let most = a.area.u1 + a.reach + TOUCH * largest;
            for (j, b) in marks.iter().enumerate().skip(i + 1) {
                if b.area.u0 > most {
                    break;
                }
                looks += 1;
                if looks > MOST_LOOKS {
                    return Err(Refusal::TooMuch);
                }
                let size = a
                    .area
                    .wide()
                    .max(a.area.high())
                    .max(b.area.wide())
                    .max(b.area.high());
                if gap(&a.area, &b.area) > TOUCH * size
                    || root(&mut parents, i) == root(&mut parents, j)
                {
                    continue;
                }
                pairs += a.lines.len() * b.lines.len();
                if pairs > MOST_PAIRS {
                    return Err(Refusal::TooMuch);
                }
                if one(a, b) {
                    let (p, q) = (root(&mut parents, i), root(&mut parents, j));
                    parents[p.max(q)] = p.min(q);
                }
            }
        }
        let mut list: Vec<Piece> = Vec::new();
        let mut areas: Vec<Span> = Vec::new();
        let mut at = vec![usize::MAX; marks.len()];
        for (i, mark) in marks.iter().enumerate() {
            let r = root(&mut parents, i);
            if at[r] == usize::MAX {
                at[r] = list.len();
                list.push(Piece::default());
                areas.push(Span::NOTHING);
            }
            let piece = &mut list[at[r]];
            piece.strokes.extend(&mark.piece.strokes);
            piece.rings.extend(&mark.piece.rings);
            areas[at[r]] = areas[at[r]].and(&mark.area);
        }
        // Pieces that became too large together are lines of the drawing that meet.
        let mut kept: Vec<Piece> = Vec::new();
        for (piece, area) in list.into_iter().zip(&areas) {
            match small(area) {
                true => kept.push(piece),
                false => large += 1,
            }
        }
        for (p, found) in blobs.iter().enumerate() {
            kept.extend((0..found.list.len()).map(|b| Piece {
                blob: Some([p, b]),
                ..Piece::default()
            }));
            large += found.large;
        }
        Ok(Self {
            list: kept,
            large,
            lines,
            short: short_lines,
            bar,
        })
    }
}

/// The box of some pieces in a frame.
pub fn span(page: &Page, blobs: &[Blobs], pieces: &[&Piece], frame: &Frame) -> Span {
    let mut all = Span::NOTHING;
    for piece in pieces {
        for s in piece.strokes.iter().filter_map(|i| page.strokes.get(*i)) {
            all = s
                .points
                .iter()
                .fold(all, |a, p| a.with(frame.of(*p), s.pen.max(0.0) / 2.0));
        }
        let rings = piece
            .rings
            .iter()
            .filter_map(|[f, r]| page.fills.get(*f)?.rings.get(*r));
        all = rings.flatten().fold(all, |a, p| a.with(frame.of(*p), 0.0));
        if let Some([p, b]) = piece.blob
            && let (Some(picture), Some(found)) = (page.pictures.get(p), blobs.get(p))
        {
            all = all.and(&found.span(picture, b, frame));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::{Fill, Stroke};

    fn stroke(points: &[Point]) -> Stroke {
        Stroke {
            points: points.to_vec(),
            pen: 0.5,
        }
    }

    fn square(x: f64, y: f64, side: f64) -> Vec<Point> {
        vec![[x, y], [x + side, y], [x + side, y + side], [x, y + side]]
    }

    #[test]
    fn strokes_that_touch_are_one_piece_and_a_long_line_is_none() {
        // an H whose bar misses the right post by a hair, a 1 beside it, and a dimension line under both
        let h = [
            stroke(&[[0.0, 0.0], [0.0, 10.0]]),
            stroke(&[[6.0, 0.0], [6.0, 10.0]]),
            stroke(&[[0.0, 5.0], [5.6, 5.0]]),
        ];
        let one = stroke(&[[9.0, 0.0], [9.0, 10.0]]);
        let line = stroke(&[[-50.0, 12.0], [150.0, 12.0]]);
        let page = Page {
            strokes: [&h[..], &[one, line]].concat(),
            ..Page::default()
        };
        let pieces = Pieces::of(&page, &[], Bars::Out).unwrap();
        let mut sizes: Vec<usize> = pieces.list.iter().map(|p| p.strokes.len()).collect();
        sizes.sort();
        assert_eq!((sizes, pieces.large), (vec![1, 3], 1));
    }

    #[test]
    fn many_marks_above_each_other_are_refused_before_all_are_compared() {
        let dash = |i: usize| stroke(&[[0.0, i as f64], [3.0, i as f64]]);
        let page = |many: usize| Page {
            strokes: (0..many).map(dash).collect(),
            ..Page::default()
        };
        assert!(Pieces::of(&page(2_000), &[], Bars::Out).is_ok());
        let refused = Pieces::of(&page(40_000), &[], Bars::Out).err();
        assert_eq!(refused, Some(Refusal::TooMuch));
    }

    #[test]
    fn a_hole_belongs_to_its_outline_and_a_shape_beside_it_does_not() {
        let o = Fill {
            rings: vec![square(0.0, 0.0, 10.0), square(3.0, 3.0, 4.0)],
        };
        let over = Fill {
            rings: vec![square(8.0, 8.0, 4.0)],
        };
        let beside = Fill {
            rings: vec![square(14.0, 0.0, 5.0)],
        };
        let page = Page {
            fills: vec![o, over, beside],
            ..Page::default()
        };
        let pieces = Pieces::of(&page, &[], Bars::Out).unwrap();
        let mut sizes: Vec<usize> = pieces.list.iter().map(|p| p.rings.len()).collect();
        sizes.sort();
        assert_eq!(sizes, [1, 3]);
        let all: Vec<&Piece> = pieces.list.iter().collect();
        assert_eq!(span(&page, &[], &all, &crate::frame::LEVEL).wide(), 19.0);
    }
}
