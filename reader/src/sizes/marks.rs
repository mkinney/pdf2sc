//! Numbers that are part of a sign and no size: of a part in a circle, of a note in a hexagon, of a surface.
//! Provenance: port of `inHexagon`, `atSurface` and `stackedScale` in `web/page/read-signs.js` and of `round` and `check` in
//! `web/page/read-sheet.js`, of this repository.

use super::geometry::{around, box_of};
use super::ground::Ground;
use super::inspection::{is_ringed, tight};
use super::run::{Run, over};
use crate::shapes::{Point, distance};

/// A number alone in a circle is the number of a part or of a step.
pub fn in_circle(ground: &Ground, r: &Run) -> bool {
    let at = r.middle();
    let all = ground.arcs_in(around(at, 1.0));
    all.iter().any(|(_, a)| {
        a.sweep > 6.0
            && a.radius < 2.0 * r.size
            && a.radius > tight(r).min(0.6 * r.size)
            && distance(a.centre, at) < 0.4 * r.size
    }) || is_ringed(ground, r)
}

/// The two ends of each line at a place in the axes of the run, the lower one first.
fn slanted(ground: &Ground, r: &Run, u0: f64, u1: f64, v0: f64, v1: f64) -> Vec<[Point; 2]> {
    let lines = r.lines(ground, r.area(u0, u1, v0, v1)).into_iter();
    lines
        .map(|(_, [a, b])| if b[1] < a[1] { [b, a] } else { [a, b] })
        .collect()
}

fn slope([a, b]: &[Point; 2]) -> f64 {
    (b[1] - a[1]).abs() / (b[0] - a[0]).abs().max(1e-9)
}

/// The sign of a surface: two slanted lines that meet at a point, beside the number.
pub fn at_check(ground: &Ground, r: &Run) -> bool {
    let em = r.size;
    let (u0, u1) = (r.x0 - 1.5 * em, r.x1 + 1.5 * em);
    let mut slant = slanted(ground, r, u0, u1, r.y - 1.6 * em, r.y + 2.2 * em);
    slant.retain(|l| {
        let high = l[1][1] - l[0][1];
        slope(l) > 1.3 && slope(l) < 2.4 && high > 0.5 * em && high < 4.0 * em
    });
    slant.iter().any(|[a, b]| {
        slant.iter().any(|[c, d]| {
            (distance(*a, *c) < 0.6 || distance(*b, *d) < 0.6)
                && (b[0] - a[0]) * (d[0] - c[0]) < 0.0
        })
    })
}

/// Does the number stand over the short leg of a surface sign? Two slanted lines meet in a point below it, the right one is
/// clearly longer and goes up beside the number. The legs of an open arrow or of a groove are equally long.
pub fn at_surface(ground: &Ground, r: &Run) -> bool {
    let em = r.size;
    let (u0, u1) = (r.x0 - 0.5 * em, r.x1 + 2.0 * em);
    let high = |l: &[Point; 2]| l[1][1] - l[0][1];
    let mut legs = slanted(ground, r, u0, u1, r.y - 1.4 * em, r.y + 1.2 * em);
    legs.retain(|l| {
        let foot = l[0];
        slope(l) > 0.85
            && slope(l) < 2.6
            && high(l) > 0.3 * em
            && high(l) < 3.0 * em
            && foot[1] > r.y - 1.3 * em
            && foot[1] < r.y - 0.3 * em
            && foot[0] > r.x0
            && foot[0] < r.x1 + 0.8 * em
    });
    legs.iter().any(|left| {
        left[1][0] < left[0][0]
            && left[1][1] < r.y + 0.2 * em
            && legs.iter().any(|right| {
                right[1][0] > right[0][0]
                    && distance(left[0], right[0]) < 0.1 * em
                    && high(right) > 1.6 * high(left)
                    && right[1][1] > r.y + 0.2 * em
            })
    })
}

/// The end of the left leg, the foot and the end of the right leg of the surface sign at this number, on the page.
pub fn surface_legs(ground: &Ground, r: &Run) -> Option<[Point; 3]> {
    let em = r.size;
    let (u0, u1) = (r.x0 - 1.5 * em, r.x1 + 1.5 * em);
    let mut legs = slanted(ground, r, u0, u1, r.y - 1.6 * em, r.y + 2.2 * em);
    let high = |l: &[Point; 2]| l[1][1] - l[0][1];
    legs.retain(|l| slope(l) > 0.85 && slope(l) < 2.6 && high(l) > 0.3 * em && high(l) < 4.0 * em);
    let pair = legs.iter().find_map(|left| {
        let right = legs.iter().find(|right| {
            distance(left[0], right[0]) < 0.6
                && left[1][0] < left[0][0]
                && right[1][0] > right[0][0]
        });
        right.map(|right| [left[1], left[0], right[1]])
    });
    pair.map(|all| all.map(|[u, v]| r.corner(u, v)))
}

/// Does the number stand alone in a small hexagon? Six lines of one length go around it from end to end, with their corners
/// equally far from its middle.
pub fn in_hexagon(ground: &Ground, r: &Run) -> bool {
    let (at, em) = (r.middle(), r.size);
    let mut sides = ground.lines_in(around(at, 2.0 * em));
    sides.retain(|(_, [a, b])| {
        let long = distance(*a, *b);
        long > 0.5 * em
            && long < 2.0 * em
            && distance(*a, at) < 2.2 * em
            && distance(*b, at) < 2.2 * em
    });
    let touch = |p: Point, q: Point| distance(p, q) < 0.08 * em;
    let even = |list: &[f64]| {
        let least = list.iter().copied().fold(f64::INFINITY, f64::min);
        list.iter().all(|x| *x < 1.2 * least)
    };
    sides.len() <= 60
        && (0..sides.len()).any(|first| {
            let (mut used, mut corners) = (vec![first], vec![sides[first].1[0]]);
            let mut end = sides[first].1[1];
            while corners.len() < 6 {
                let next = (0..sides.len()).find(|i| {
                    let l = sides[*i].1;
                    !used.contains(i) && (touch(l[0], end) || touch(l[1], end))
                });
                let Some(next) = next else { return false };
                corners.push(end);
                used.push(next);
                let [a, b] = sides[next].1;
                end = if touch(a, end) { b } else { a };
            }
            let centre = [0, 1].map(|i| corners.iter().map(|p| p[i]).sum::<f64>() / 6.0);
            let reach: Vec<f64> = corners.iter().map(|p| distance(*p, centre)).collect();
            let long: Vec<f64> = used
                .iter()
                .map(|i| distance(sides[*i].1[0], sides[*i].1[1]))
                .collect();
            touch(end, corners[0]) && distance(centre, at) < 0.4 * em && even(&reach) && even(&long)
        })
}

/// Is there a bar between these two numbers?
fn has_bar(ground: &Ground, up: &Run, down: &Run) -> bool {
    let em = up.size.max(down.size);
    let (low, high) = (down.y + 0.5 * down.size, up.y + 0.1 * up.size);
    let area = box_of(&[up.corner(up.x0, low), up.corner(up.x1, high)]);
    up.lines(ground, area).into_iter().any(|(_, [a, b])| {
        let (from, to) = (a[0].min(b[0]), a[0].max(b[0]));
        (a[1] - b[1]).abs() < 0.1
            && a[1] > low
            && a[1] < high
            && from < up.x0.min(down.x0) + 0.3 * em
            && to > up.x1.max(down.x1) - 0.3 * em
            && to - from < 4.0 * em
    })
}

/// The two numbers of a scale that stand above each other, with a bar between them, right behind the word SCALE.
pub fn stacked_scale(ground: &Ground, runs: &[Run]) -> Vec<usize> {
    let whole =
        |r: &Run| (1..=3).contains(&r.text.len()) && r.text.bytes().all(|c| c.is_ascii_digit());
    let mut out = Vec::new();
    for word in runs {
        let text = word.text.to_uppercase();
        if !text.trim_end_matches([' ', ':', '=']).ends_with("SCALE") {
            continue;
        }
        let beside: Vec<usize> = (0..runs.len())
            .filter(|i| {
                let (r, em) = (&runs[*i], word.size);
                whole(r)
                    && r.same_way(word)
                    && r.x0 > word.x1 - 0.3 * em
                    && r.x0 < word.x1 + 3.0 * em
            })
            .collect();
        for a in &beside {
            for b in &beside {
                let (up, down) = (&runs[*a], &runs[*b]);
                let em = up.size.max(down.size);
                if up.y > word.y
                    && down.y < word.y + 0.2 * em
                    && up.y - down.y <= 2.2 * em
                    && over(up, down) > 0.0
                    && has_bar(ground, up, down)
                {
                    out.extend([*a, *b]);
                }
            }
        }
    }
    out
}
