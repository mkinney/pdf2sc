//! Slashes at the ends of dimension lines, where the line meets the one that it goes to. They are lost when lines are traced, so it is
//! looked at the ink around each such place. The dots are those of dots.rs.
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::Arrow;
use super::fit::{cross, dot, minus};
use super::grey::Ink;
use super::lines::Bow;
use super::pens::Drawn;
use super::text::Said;
use super::tidy::{crossing, off};
use crate::shapes::{Point, distance};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

/// Heights of a capital: the shortest line that has one, how far a line may end from the place, and the half of a slash.
const LONG: f64 = 1.2;
const SLIP: f64 = 0.3;
const SLASH: [f64; 2] = [0.3, 1.25];
/// How square a dimension line meets the lines that it goes to, as the sine between them.
const SQUARE: f64 = 0.99;
/// More of them are no ends of dimension lines.
const MOST: usize = 2000;

/// How far it reaches to each side, and whether it is the way of the line turned to the right or to the left.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slash {
    half: f64,
    sign: f64,
}

/// A line without dashes, and long enough.
pub fn is_long(l: &Drawn, cap: f64) -> bool {
    l.dash == "none" && distance(l.ends[0], l.ends[1]) > LONG * cap
}

pub fn way_of([a, b]: [Point; 2]) -> Point {
    let long = distance(a, b).max(1e-9);
    minus(b, a).map(|v| v / long)
}

/// `p`, so far on.
pub fn on(p: Point, way: Point, by: f64) -> Point {
    [0, 1].map(|k| p[k] + way[k] * by)
}

/// Does the number stand along this line: over it, under it or in it?
pub fn is_along(s: &Said, [a, b]: [Point; 2], cap: f64) -> bool {
    let is_number = s.text.contains(|c: char| c.is_ascii_digit());
    let [x, y] = s.way.map(|n| n as f64);
    let way = way_of([a, b]);
    if !is_number || dot(way, [x, y]).abs() < 0.99 {
        return false;
    }
    let middle = on(s.at, [x, y], s.long / 2.0);
    let along = dot(minus(middle, a), way);
    // Up from the foot of the letters to the line.
    let d = minus(on(a, way, along), middle);
    let up = y * d[0] - x * d[1];
    along > 0.0 && along < distance(a, b) && up > -1.2 * cap && up < 1.6 * cap
}

/// How far the ink goes on from a place.
fn reach(ink: &Ink, p: Point, way: Point, most: f64, near: bool) -> f64 {
    let is = |s: f64| {
        let [x, y] = on(p, way, s);
        if near { ink.near(x, y) } else { ink.is(x, y) }
    };
    let mut s = 0.0;
    while s < most && is(s + 0.5) {
        s += 0.5;
    }
    s
}

fn turned([x, y]: Point, by: f64) -> Point {
    let (sin, cos) = by.sin_cos();
    [x * cos - y * sin, x * sin + y * cos]
}

fn slash_at(ink: &Ink, p: Point, way: Point, cap: f64) -> Option<Slash> {
    let most = 1.6 * cap;
    let both = |angle: f64| {
        let u = turned(way, angle);
        [u, u.map(|v| -v)].map(|u| reach(ink, p, u, most, true))
    };
    for sign in [-1.0, 1.0] {
        let all = (-4..=4).map(|k| {
            let angle = FRAC_PI_4 + 0.06 * f64::from(k);
            (both(sign * angle), both(-sign * angle))
        });
        let least = |v: &[f64; 2]| v[0].min(v[1]);
        let all: Vec<_> = all.collect();
        let Some((own, _)) = all
            .iter()
            .max_by(|a, b| least(&a.0).total_cmp(&least(&b.0)))
        else {
            continue;
        };
        let other = all.iter().map(|a| a.1[0].max(a.1[1])).fold(0.0, f64::max);
        let (low, high) = (own[0].min(own[1]), own[0].max(own[1]));
        // An arrow has ink on both sides of its line, and a line of the part goes on.
        if low > SLASH[0] * cap
            && high < SLASH[1] * cap
            && high - low < (0.35 * high).max(2.0)
            && other < 0.6 * low
        {
            let half = (low + high) / 2.0;
            return Some(Slash { half, sign });
        }
    }
    None
}

/// A place where two lines meet, with what the ink there shows.
struct Place {
    at: Point,
    of: [usize; 2],
    slash: Slash,
}

fn places(lines: &[Drawn], ink: &Ink, cap: f64) -> Vec<Place> {
    let long: Vec<usize> = (0..lines.len())
        .filter(|i| is_long(&lines[*i], cap))
        .collect();
    let mut out: Vec<Place> = Vec::new();
    for (k, i) in long.iter().enumerate() {
        let one = lines[*i].ends;
        let way = way_of(one);
        for j in &long[k + 1..] {
            let two = lines[*j].ends;
            // A leader that runs aslant over a thick edge looks like a slash.
            if cross(way, way_of(two)).abs() < SQUARE {
                continue;
            }
            let Some(at) = crossing(one, two) else {
                continue;
            };
            if off(one, at) > SLIP * cap || off(two, at) > SLIP * cap {
                continue;
            }
            if out.iter().any(|o| distance(o.at, at) < SLIP * cap) {
                continue;
            }
            out.extend(slash_at(ink, at, way, cap).map(|slash| Place {
                at,
                of: [*i, *j],
                slash,
            }));
            if out.len() >= MOST {
                return out;
            }
        }
    }
    out
}

/// The line in parts from mark to mark. The rules know a slash at the end of a line, not one inside of it.
fn cut(line: &Drawn, at: &[Point], cap: f64) -> Vec<Drawn> {
    let [a, b] = line.ends;
    let way = way_of(line.ends);
    let on_line = |p: Point| dot(minus(p, a), way);
    let mut all: Vec<Point> = at.to_vec();
    all.sort_by(|p, q| on_line(*p).total_cmp(&on_line(*q)));
    for end in [a, b] {
        if !all.iter().any(|p| distance(*p, end) < SLIP * cap) {
            all.push(end);
        }
    }
    all.sort_by(|p, q| on_line(*p).total_cmp(&on_line(*q)));
    let parts = all.windows(2).map(|w| Drawn {
        ends: [w[0], w[1]],
        ..*line
    });
    parts.collect()
}

/// Puts the slashes among the lines, each at exactly 45 degrees, and says where they are. What was traced of them goes.
pub fn slashed(
    lines: &mut Vec<Drawn>,
    bows: &mut Vec<Bow>,
    arrows: &mut Vec<Arrow>,
    said: &[Said],
    ink: &Ink,
    cap: f64,
) -> Vec<Point> {
    let places = places(lines, ink, cap);
    let mut slashes = Vec::new();
    for p in &places {
        let Slash { half, sign } = p.slash;
        let far = half + 0.2 * cap;
        let inside = |q: &Point| distance(*q, p.at) < far;
        lines.iter_mut().enumerate().for_each(|(i, l)| {
            let is_rest = !p.of.contains(&i) && l.ends.iter().all(inside);
            // Without a length it is taken out below: the numbers of the lines stay.
            if is_rest {
                l.ends = [p.at; 2];
            }
        });
        bows.retain(|b| b.is_whole() || ![0.0, 0.5, 1.0].iter().all(|s| inside(&b.at(*s))));
        arrows.retain(|a| distance(a.tip, p.at) > 0.5 * cap);
        let line = &lines[p.of[0]];
        let [x, y] = way_of(line.ends);
        let way = [x - sign * y, y + sign * x].map(|v| v * FRAC_1_SQRT_2);
        slashes.push(Drawn {
            ends: [on(p.at, way, -half), on(p.at, way, half)],
            ..*line
        });
    }
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let mine: Vec<Point> = places
            .iter()
            .filter(|p| p.of.contains(&i))
            .map(|p| p.at)
            .collect();
        let is_dimension = !mine.is_empty() && said.iter().any(|s| is_along(s, l.ends, cap));
        if is_dimension {
            out.extend(cut(l, &mine, cap));
        } else if l.ends[0] != l.ends[1] {
            out.push(*l);
        }
    }
    out.extend(slashes);
    *lines = out;
    places.iter().map(|p| p.at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level line and an upright one that cross, 3 pixels thick, and more ink around that place.
    fn seen(more: impl Fn(f64, f64) -> bool) -> Option<Slash> {
        let (w, h) = (200, 200);
        let mut b = vec![0; w * h];
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f64 - 100.0, y as f64 - 100.0);
                let is = (v.abs() < 1.6 && u > -2.0) || (u.abs() < 1.6 && v > -20.0) || more(u, v);
                b[y * w + x] = u8::from(is);
            }
        }
        let ink = Ink { w, h, b };
        slash_at(&ink, [100.0, 100.0], [1.0, 0.0], 24.0)
    }

    #[test]
    fn a_slash_a_dot_and_an_arrow_are_told_apart() {
        let slash = |u: f64, v: f64| (u + v).abs() < 2.2 && u.abs() < 11.0;
        let Slash { half, sign } = seen(slash).expect("a slash");
        assert!((half - 15.5).abs() < 2.0 && sign == -1.0, "{half} {sign}");
        assert_eq!(seen(|u, v| u.hypot(v) < 6.0), None, "a dot");
        assert_eq!(seen(|_, _| false), None);
        assert_eq!(seen(|u, v| v.abs() < 0.2 * u && u < 24.0), None);
        assert_eq!(seen(|u, v| v.abs() < 0.6 * u && u < 14.0), None);
        // A line of the part goes on.
        assert_eq!(seen(|u, v| (u + v).abs() < 2.2), None);
    }

    /// The leader of a hole runs over the edge of the part.
    #[test]
    fn a_line_that_crosses_an_edge_aslant_ends_nowhere() {
        let (w, h) = (200, 200);
        let ink = Ink {
            w,
            h,
            b: (0..w * h)
                .map(|i| {
                    let (u, v) = ((i % w) as f64 - 100.0, (i / w) as f64 - 100.0);
                    u8::from(
                        u.abs() < 3.0
                            || (v + 0.36 * u).abs() < 1.6
                            || (u + v).abs() < 1.6 && u.abs() < 9.0,
                    )
                })
                .collect(),
        };
        let line = |a, b| Drawn {
            ends: [a, b],
            width: 2.0,
            dash: "none",
        };
        let edge = line([100.0, 0.0], [100.0, 199.0]);
        let of = |other: Drawn| places(&[edge, other], &ink, 24.0).len();
        assert_eq!(of(line([20.0, 128.8], [180.0, 71.2])), 0);
        assert_eq!(of(line([20.0, 100.0], [180.0, 100.0])), 1);
    }
}
