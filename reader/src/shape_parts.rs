//! Which outlines of one filled path belong together (#492): many programs fill a whole word at once. An outline and its holes are one
//! letter, and so are outlines that lie over each other; outlines that only stand side by side are not.
//! Provenance: original code; whether a point is inside is told by the usual count of the edges on one side of it.

use crate::shape::{Shape, area_of};
use crate::shapes::{Point, Run};

/// A path with more outlines is no row of letters, and edges are not compared without an end.
const MOST: usize = 8000;
const MOST_WORK: usize = 20_000_000;
/// A path that is a word for sure: so many parts of it have more points than a box, and it is so much
/// wider than high. A letter alone can be tall, as an i with its dots, but is never so wide.
const WORD: usize = 3;
const BOX: usize = 6;
const LONG: f64 = 3.0;
/// Heights of a letter: the next one of its word is not farther away.
const BESIDE: f64 = 0.5;

fn is_inside(p: Point, ring: &[Point]) -> bool {
    let next = ring.iter().cycle().skip(1);
    let crossed = ring.iter().zip(next).filter(|(a, b)| {
        (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    });
    crossed.count() % 2 == 1
}

/// On which side of the line from `a` to `b` a point lies.
fn side(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn do_cross(one: &[Point], other: &[Point]) -> bool {
    let edges = |ring: &[Point]| -> Vec<[Point; 2]> {
        let next = ring.iter().cycle().skip(1);
        ring.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
    };
    let others = edges(other);
    edges(one).iter().any(|[a, b]| {
        others.iter().any(|[c, d]| {
            side(*a, *b, *c) * side(*a, *b, *d) < 0.0 && side(*c, *d, *a) * side(*c, *d, *b) < 0.0
        })
    })
}

/// The first of those that this one belongs to.
fn first(of: &mut [usize], mut n: usize) -> usize {
    while of[n] != n {
        of[n] = of[of[n]];
        n = of[n];
    }
    n
}

/// The numbers of the outlines of each part, in the order of the file. None: there are too many to tell.
pub(crate) fn parts(runs: &[Run]) -> Option<Vec<Vec<usize>>> {
    if runs.len() > MOST {
        return None;
    }
    let areas: Vec<[f64; 4]> = runs.iter().map(|r| area_of(r.points.iter())).collect();
    let mut of: Vec<usize> = (0..runs.len()).collect();
    let mut order = of.clone();
    order.sort_by(|a, b| areas[*a][0].total_cmp(&areas[*b][0]));
    let mut work = 0;
    for (at, &i) in order.iter().enumerate() {
        let a = areas[i];
        for &k in order[at + 1..].iter().take_while(|k| areas[**k][0] <= a[2]) {
            work += 1;
            let b = areas[k];
            if b[1] <= a[3] && a[1] <= b[3] && first(&mut of, i) != first(&mut of, k) {
                let (one, other) = (&runs[i].points, &runs[k].points);
                work += one.len() * other.len();
                if work > MOST_WORK {
                    return None;
                }
                let in_other = |p: Option<&Point>, ring| p.is_some_and(|p| is_inside(*p, ring));
                if in_other(one.first(), other)
                    || in_other(other.first(), one)
                    || do_cross(one, other)
                {
                    let (x, y) = (first(&mut of, i), first(&mut of, k));
                    of[x.max(y)] = x.min(y);
                }
            }
            if work > MOST_WORK {
                return None;
            }
        }
    }
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); runs.len()];
    for n in 0..runs.len() {
        out[first(&mut of, n)].push(n);
    }
    out.retain(|part| !part.is_empty());
    Some(out)
}

fn is_letter(shape: &Shape) -> bool {
    shape.rings.len() > 1 || shape.rings.iter().any(|r| r.len() > BOX)
}

fn is_word(path: &[Shape]) -> bool {
    let (sin, cos) = path.first().map_or((0.0, 1.0), |s| s.turned.sin_cos());
    let back = |p: &Point| [cos * p[0] + sin * p[1], cos * p[1] - sin * p[0]];
    let points: Vec<Point> = (path.iter().flat_map(|s| &s.rings))
        .flat_map(|r| r.iter().map(back))
        .collect();
    let [x0, y0, x1, y1] = area_of(points.iter());
    let (wide, high) = (x1 - x0, y1 - y0);
    path.iter().filter(|s| is_letter(s)).count() >= WORD && wide >= LONG * high
}

/// Is this a letter, and does the next path stand right beside it, as in a word that has a path for each letter?
fn goes_on(one: &[Shape], next: &[Shape]) -> bool {
    let [a, b] = [one, next].map(|p| area_of(p.iter().flat_map(|s| &s.rings).flatten()));
    let room = BESIDE * (a[2] - a[0]).max(a[3] - a[1]);
    one.iter().any(is_letter) && (0..2).all(|k| b[k] - a[k + 2] < room && a[k] - b[k + 2] < room)
}

/// The letters among the shapes of a page. Some programs fill each letter as one path, which can have parts, as an i and the letters of a
/// stencil; others a whole word. A short path does not say which, so the others of the page do. Where words are usual each part is a
/// letter or a piece of one; else only what is a word for sure is taken apart.
pub(crate) fn letters(shapes: Vec<Shape>) -> Vec<Shape> {
    let mut paths: Vec<Vec<Shape>> = Vec::new();
    for shape in shapes {
        match paths.last_mut() {
            Some(path) if path[0].path == shape.path => path.push(shape),
            _ => paths.push(vec![shape]),
        }
    }
    let words: Vec<bool> = paths.iter().map(|p| is_word(p)).collect();
    let pairs = paths.windows(2).zip(&words);
    let by_letter = pairs.filter(|(p, is_word)| !**is_word && goes_on(&p[0], &p[1]));
    let are_usual = words.iter().filter(|w| **w).count() >= by_letter.count();
    let mut out = Vec::new();
    for (path, is_word) in paths.into_iter().zip(words) {
        if is_word || are_usual {
            out.extend(path);
        } else {
            out.extend(Shape::joined(path));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, y: f64, side: f64) -> Run {
        let points = vec![
            [x, y],
            [x + side, y],
            [x + side, y + side],
            [x, y + side],
            [x, y],
        ];
        Run {
            bent: vec![false; 4],
            points,
        }
    }

    #[test]
    fn a_hole_belongs_to_its_letter_and_the_next_letter_does_not() {
        let word = [
            square(0.0, 0.0, 8.0),
            square(10.0, 0.0, 8.0),
            square(2.0, 2.0, 3.0),
            square(12.0, 2.0, 3.0),
        ];
        assert_eq!(parts(&word), Some(vec![vec![0, 2], vec![1, 3]]));
    }

    #[test]
    fn outlines_that_lie_over_each_other_are_one() {
        let wide = Run {
            points: vec![[-4.0, 3.0], [12.0, 3.0], [12.0, 4.0], [-4.0, 4.0]],
            bent: vec![false; 3],
        };
        assert_eq!(
            parts(&[square(0.0, 0.0, 8.0), wide]),
            Some(vec![vec![0, 1]])
        );
    }

    #[test]
    fn a_word_that_is_cut_out_of_a_large_shape_is_part_of_it() {
        let word = [
            square(0.0, 0.0, 100.0),
            square(10.0, 10.0, 8.0),
            square(20.0, 10.0, 8.0),
        ];
        assert_eq!(parts(&word), Some(vec![vec![0, 1, 2]]));
    }

    /// A letter of a path, with its hole, so many points wide and high.
    fn letter(path: usize, x: f64, side: f64) -> Shape {
        let rings = vec![
            square(x, 0.0, side).points,
            square(x + 1.0, 1.0, 1.0).points,
        ];
        Shape::new(path, rings)
    }

    fn counted(of: Vec<Shape>) -> Vec<usize> {
        letters(of).iter().map(|s| s.rings.len()).collect()
    }

    #[test]
    fn a_short_path_is_taken_apart_where_words_are_usual() {
        let word = (0..4).map(|n| letter(0, 10.0 * f64::from(n), 8.0));
        let two = [letter(1, 200.0, 8.0), letter(1, 210.0, 8.0)];
        assert_eq!(counted(word.chain(two).collect()), [2; 6]);
    }

    #[test]
    fn a_path_in_two_pieces_stays_one_letter_where_each_letter_has_a_path() {
        let row = (0..4).map(|n| letter(n, 10.0 * n as f64, 8.0));
        let pieces = [letter(4, 40.0, 3.0), letter(4, 44.0, 3.0)];
        assert_eq!(counted(row.chain(pieces).collect()), [2, 2, 2, 2, 4]);
    }

    #[test]
    fn a_word_is_taken_apart_also_where_each_letter_has_a_path() {
        let row = (0..4).map(|n| letter(n, 10.0 * n as f64, 8.0));
        let word = (0..4).map(|n| letter(9, 200.0 + 10.0 * f64::from(n), 8.0));
        assert_eq!(counted(row.chain(word).collect()), [2; 8]);
    }

    #[test]
    fn too_many_outlines_are_no_row_of_letters() {
        let all: Vec<Run> = (0..=MOST)
            .map(|n| square(n as f64 * 2.0, 0.0, 1.0))
            .collect();
        assert_eq!(parts(&all), None);
        assert_eq!(parts(&all[1..]).map(|p| p.len()), Some(MOST));
    }
}
