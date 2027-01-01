//! The center lines of a circle. In a small one they are two or three dashes with a point between them, too few to look like a dashed
//! line: where they stand says what they are.
//! Provenance: original code.

use super::fit::{Circle, dot, minus};
use super::lines::Bow;
use super::pens::Drawn;
use super::rhythm::{DASH, IsFree};
use crate::shapes::{Point, distance};

/// Heights of a capital: so far a center line goes out of its circle, and so far a dash lies beside it.
const OUT: f64 = 1.6;
const OFF: f64 = 0.12;
/// So much one of two dashes can be longer than the other, when the middle of both is that of the circle.
const UNEVEN: f64 = 0.2;

/// The dashes on each axis of each whole circle become one center line, when they reach the circle at both sides. Two plain
/// pieces are its dashes only when their ends in it are free (free.rs): an edge ends at something.
pub fn centered(lines: &mut Vec<Drawn>, bows: &[Bow], is_free: IsFree, cap: f64) {
    for c in bows.iter().filter(|b| b.is_whole()).map(|b| b.circle) {
        for way in [[1.0, 0.0], [0.0, 1.0]] {
            let on = |p: Point| dot(minus(p, c.centre), way);
            parted(lines, c, way, cap);
            let far = paired(lines, c, way, is_free, cap);
            let out = far.map_or(c.radius + OUT * cap, |far| far + OFF * cap);
            let is_dash = |l: &Drawn| {
                let lies = |p: &Point| is_beside(*p, c, way, cap) && on(*p).abs() < out;
                l.ends.iter().all(lies)
            };
            let mine = lines.iter().filter(|l| is_dash(l));
            let count = mine.clone().count();
            let all: Vec<f64> = mine.flat_map(|l| l.ends).map(on).collect();
            let dashed = lines.iter().any(|l| is_dash(l) && l.dash != "none");
            let least = c.radius - OFF * cap;
            let low = all.iter().copied().fold(0.0, f64::min);
            let high = all.iter().copied().fold(0.0, f64::max);
            // One line through all of it can be a line of the part.
            if count < 2 && !dashed || low > -least || high < least {
                continue;
            }
            let mut inward = lines.iter().filter(|l| is_dash(l)).map(|l| {
                let [a, b] = l.ends;
                if on(a).abs() > on(b).abs() {
                    [a, b]
                } else {
                    [b, a]
                }
            });
            if count == 2 && !dashed && !inward.all(is_free) {
                continue;
            }
            let width = lines.iter().filter(|l| is_dash(l)).map(|l| l.width);
            let width = width.fold(f64::MAX, f64::min);
            lines.retain(|l| !is_dash(l));
            lines.push(Drawn {
                ends: [low, high].map(|s| [0, 1].map(|k| c.centre[k] + way[k] * s)),
                width,
                dash: "chain",
            });
        }
    }
}

fn is_beside(p: Point, c: Circle, way: Point, cap: f64) -> bool {
    let [x, y] = minus(p, c.centre);
    (x * way[1] - y * way[0]).abs() < OFF * cap
}

/// How far two dashes go out of a circle that they cross from both sides, each as far as the other: also long ones are its center line then.
/// They are the only two on this axis, and each has a free end inside.
fn paired(lines: &[Drawn], c: Circle, way: Point, is_free: IsFree, cap: f64) -> Option<f64> {
    let is_on = |p: &Point| is_beside(*p, c, way, cap);
    let ends = |l: &Drawn| {
        let [a, b] = l.ends.map(|p| dot(minus(p, c.centre), way));
        if a.abs() < b.abs() { [a, b] } else { [b, a] }
    };
    let crosses = |[inner, outer]: &[f64; 2]| {
        inner.abs() < c.radius - OFF * cap && outer.abs() > c.radius && inner * outer > 0.0
    };
    let on = lines.iter().filter(|l| {
        let long = distance(l.ends[0], l.ends[1]);
        l.dash == "none" && long < DASH * cap && l.ends.iter().all(is_on)
    });
    let all: Vec<[f64; 2]> = on.map(ends).filter(crosses).collect();
    let [[p, a], [q, b]] = all[..] else {
        return None;
    };
    let place = |s: f64| [0, 1].map(|k| c.centre[k] + way[k] * s);
    if ![[a, p], [b, q]].iter().all(|l| is_free(l.map(place))) {
        return None;
    }
    let is_even = |v: f64, w: f64| v * w < 0.0 && (v + w).abs() < UNEVEN * cap;
    (is_even(a, b) && is_even(p, q)).then_some(a.abs().max(b.abs()))
}

/// The center line of the next hole in the row can have taken the last dash of this one: it is cut between them.
fn parted(lines: &mut Vec<Drawn>, c: Circle, way: Point, cap: f64) {
    let out = c.radius + OUT * cap;
    let cut = c.radius + OUT / 2.0 * cap;
    let mut more = Vec::new();
    for l in lines.iter_mut().filter(|l| l.dash == "chain") {
        let ends = l.ends.map(|p| minus(p, c.centre));
        if ends
            .iter()
            .any(|[x, y]| (x * way[1] - y * way[0]).abs() > OFF * cap)
        {
            continue;
        }
        let at = ends.map(|p| dot(p, way));
        let near = usize::from(at[1].abs() < at[0].abs());
        let side = at[1 - near].signum();
        // It begins at the rim of this one and goes away from it.
        let begins = (c.radius - OFF * cap..cut).contains(&(side * at[near]));
        if begins && at[1 - near].abs() > out {
            let place = |s: f64| [0, 1].map(|k| c.centre[k] + way[k] * side * s);
            more.push(Drawn {
                ends: [l.ends[near], place(cut)],
                ..*l
            });
            l.ends[near] = place(cut);
        }
    }
    lines.extend(more);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn line(a: Point, b: Point) -> Drawn {
        Drawn {
            ends: [a, b],
            width: 1.0,
            dash: "none",
        }
    }

    fn round(radius: f64) -> Bow {
        Bow {
            circle: Circle {
                centre: [200.0, 100.0],
                radius,
            },
            from: 0.0,
            sweep: TAU,
            weight: None,
        }
    }

    /// A parting line goes from the bore to the outside, wherever the bore is: what its ends lie at says so (free.rs).
    #[test]
    fn two_pieces_are_a_center_line_only_when_their_ends_in_the_circle_are_free() {
        let count = |is_free: IsFree, radius: f64| {
            let mut all = vec![
                line([100.0, 100.0], [150.0, 100.0]),
                line([300.0, 100.0], [250.0, 100.0]),
            ];
            centered(&mut all, &[round(radius)], is_free, 24.0);
            all.len()
        };
        // Short ones, which do not go far out of the circle, and long ones.
        for radius in [90.0, 60.0] {
            assert_eq!(count(&|_| true, radius), 1);
            assert_eq!(count(&|_| false, radius), 2);
            // One of them ends at something. Nobody asks for the ends outside.
            assert_eq!(count(&|l| l[1] == [150.0, 100.0], radius), 2);
            assert_eq!(count(&|l| (l[1][0] - 200.0).abs() < 51.0, radius), 1);
        }
    }

    /// Two long dashes cross the rim from both sides. Edges end at the rim, and what goes out farther at one side is no center line.
    #[test]
    fn two_long_dashes_are_a_center_line_when_their_middle_is_that_of_the_circle() {
        let hole = Bow {
            circle: Circle {
                centre: [200.0, 100.0],
                radius: 20.0,
            },
            from: 0.0,
            sweep: TAU,
            weight: None,
        };
        let dashes = |[a, b, c, d]: [f64; 4]| {
            let mut all = vec![line([a, 100.0], [b, 100.0]), line([c, 100.0], [d, 100.0])];
            centered(&mut all, std::slice::from_ref(&hole), &|_| true, 24.0);
            all.iter().map(|l| (l.ends, l.dash)).collect::<Vec<_>>()
        };
        let one = [([[100.0, 100.0], [301.0, 100.0]], "chain")];
        assert_eq!(dashes([100.0, 190.0, 211.0, 301.0]), one);
        assert_eq!(dashes([100.0, 180.0, 220.0, 300.0]).len(), 2);
        assert_eq!(dashes([100.0, 190.0, 210.0, 330.0]).len(), 2);
    }

    #[test]
    fn the_dashes_through_a_hole_are_its_center_line() {
        let hole = Bow {
            circle: Circle {
                centre: [100.0, 100.0],
                radius: 40.0,
            },
            from: 0.0,
            sweep: TAU,
            weight: None,
        };
        let edge = line([20.0, 160.0], [180.0, 160.0]);
        let mut all = vec![
            line([48.0, 100.0], [70.0, 100.0]),
            line([86.0, 101.0], [114.0, 100.0]),
            line([130.0, 100.0], [152.0, 100.0]),
            // One line through the hole is no center line for sure.
            line([100.0, 50.0], [100.0, 150.0]),
            edge,
        ];
        // One line with dashes is one, also when it ends at the circle.
        let mut dashed = vec![Drawn {
            dash: "dash",
            ..line([100.0, 61.0], [100.0, 150.0])
        }];
        centered(&mut dashed, std::slice::from_ref(&hole), &|_| true, 24.0);
        assert_eq!((dashed.len(), dashed[0].dash), (1, "chain"));
        let next = Drawn {
            dash: "chain",
            ..line([140.0, 100.0], [260.0, 100.0])
        };
        let mut two = [all.clone(), vec![next]].concat();
        centered(&mut two, std::slice::from_ref(&hole), &|_| true, 24.0);
        let ends: Vec<_> = two
            .iter()
            .filter(|l| l.dash == "chain")
            .map(|l| l.ends)
            .collect();
        // 40 and 0.8 capitals of 24 pixels from the middle.
        assert_eq!(ends[0], [[159.2, 100.0], [260.0, 100.0]]);
        assert!(
            crate::shapes::distance(ends[1][1], [159.2, 100.0]) < 1e-9,
            "{ends:?}"
        );
        centered(&mut all, &[hole], &|_| true, 24.0);
        let said: Vec<_> = all.iter().map(|l| (l.ends, l.dash)).collect();
        assert_eq!(
            said,
            [
                ([[100.0, 50.0], [100.0, 150.0]], "none"),
                (edge.ends, "none"),
                ([[48.0, 100.0], [152.0, 100.0]], "chain"),
            ]
        );
    }
}
