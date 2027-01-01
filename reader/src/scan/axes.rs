//! The center lines of a circle. In a small one they are two or three dashes with a point between them, too few to look like a dashed
//! line: where they stand says what they are.
//! Provenance: original code.

use super::fit::{Circle, dot, minus};
use super::held::{Hold, is_open, near, on_axis};
use super::lines::Bow;
use super::pens::{Drawn, Pens};
use super::rhythm::DASH;
use crate::shapes::{Point, distance};

/// Heights of a capital: so far a center line goes out of its circle, and so far a dash lies beside it.
const OUT: f64 = 1.6;
const OFF: f64 = 0.12;
/// So much one of two dashes can be longer than the other, when the middle of both is that of the circle.
const UNEVEN: f64 = 0.2;

/// The dashes on each axis of each whole circle become one center line, when they reach the circle at both sides. Edges stay: those in
/// the pen of the outline, and those that end at a rim or where another line begins.
pub fn centered(lines: &mut Vec<Drawn>, bows: &[Bow], pens: &Pens, cap: f64) {
    for c in bows.iter().filter(|b| b.is_whole()).map(|b| b.circle) {
        let has_middle = |b: &&Bow| distance(b.circle.centre, c.centre) < OFF * cap;
        let rims: Vec<&Bow> = bows.iter().filter(has_middle).collect();
        for way in [[1.0, 0.0], [0.0, 1.0]] {
            let on = |p: Point| dot(minus(p, c.centre), way);
            parted(lines, c, way, cap);
            let far = paired(lines, c, way, pens, cap);
            let out = far.map_or(c.radius + OUT * cap, |far| far + OFF * cap);
            let is_dash = |l: &Drawn| {
                let lies = |p: &Point| is_beside(*p, c, way, cap) && on(*p).abs() < out;
                l.ends.iter().all(lies) && !(l.dash == "none" && pens.is_outline(l.width))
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
            if has_edges(lines, &is_dash, (c, way), &rims, far.is_some(), cap) {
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

/// Is a gap between the pieces on this axis one of the part (held.rs)? `long`: the pieces go out so far that they can be edges, and one
/// end that lies at something is enough.
fn has_edges(
    lines: &[Drawn],
    is_dash: &dyn Fn(&Drawn) -> bool,
    (c, way): (Circle, Point),
    rims: &[&Bow],
    long: bool,
    cap: f64,
) -> bool {
    // The dashes of the other center line begin near the same middle.
    let is_on = |l: &Drawn, way: Point| l.ends.iter().all(|p| is_beside(*p, c, way, cap));
    let others = lines
        .iter()
        .filter(|l| !is_on(l, way) && !is_on(l, [way[1], way[0]]));
    let others: Vec<[Point; 2]> = others.map(|l| l.ends).collect();
    let on = |p: Point| dot(minus(p, c.centre), way);
    let mine = lines.iter().filter(|l| is_dash(l)).map(|l| l.ends);
    let mut mine: Vec<[Point; 2]> = mine
        .map(|[a, b]| if on(a) < on(b) { [a, b] } else { [b, a] })
        .collect();
    mine.sort_by(|a, b| on(a[0]).total_cmp(&on(b[0])));
    let hold = |p: Point| on_axis(p, way, &others, rims, near(cap));
    mine.windows(2).any(|two| {
        let (from, to) = (two[0][1], two[1][0]);
        // A center line crosses the rim of each circle about its middle: between its dashes there is none that both leave alone.
        let inner = on(from).max(-on(to)) - near(cap);
        let leaves = rims
            .iter()
            .any(|b| b.is_whole() && inner < -b.circle.radius);
        let ends = [hold(from), hold(to)];
        leaves || long && ends.contains(&Hold::Through) || !is_open(ends)
    })
}

/// How far two dashes go out of a circle that they cross from both sides, each as far as the other: also long ones are its center line then.
/// They are the only two on this axis, and each ends inside: an edge of the part ends at the rim, of this circle or of one in it.
fn paired(lines: &[Drawn], c: Circle, way: Point, pens: &Pens, cap: f64) -> Option<f64> {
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
        let is_thin = l.dash == "none" && !pens.is_outline(l.width);
        is_thin && long < DASH * cap && l.ends.iter().all(is_on)
    });
    let all: Vec<[f64; 2]> = on.map(ends).filter(crosses).collect();
    let [[p, a], [q, b]] = all[..] else {
        return None;
    };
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

    const ONE: Pens = Pens::with(1.0, 1.0);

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

    /// A parting line goes from the bore to the outside, across the rim of each chamfer. Between two arcs it does so too.
    #[test]
    fn edges_from_rim_to_rim_are_no_center_line() {
        let two = [
            line([100.0, 100.0], [150.0, 100.0]),
            line([250.0, 100.0], [300.0, 100.0]),
        ];
        let count = |pens: &Pens, radii: &[f64]| {
            let rounds: Vec<Bow> = radii.iter().map(|r| round(*r)).collect();
            let mut all = two.to_vec();
            centered(&mut all, &rounds, pens, 24.0);
            all.len()
        };
        // Nothing stands where they end.
        assert_eq!(count(&ONE, &[60.0]), 1);
        assert_eq!(count(&ONE, &[60.0, 50.0]), 2);
        assert_eq!(count(&ONE, &[60.0, 50.0, 100.0]), 2);
        // Lines as heavy as the outline, on a sheet with two pens and on one with this one alone.
        assert_eq!(count(&Pens::with(0.4, 1.0), &[60.0]), 2);
        assert_eq!(count(&Pens::with(1.0, 2.0), &[60.0]), 1);
    }

    /// On a pale scan the pieces between the bore and the chamfer are lost, and the others end a little before its rim.
    #[test]
    fn edges_that_leave_a_circle_free_are_no_center_line() {
        let mut all = vec![
            line([100.0, 100.0], [140.0, 100.0]),
            line([260.0, 100.0], [300.0, 100.0]),
        ];
        centered(&mut all, &[round(100.0), round(54.0)], &ONE, 24.0);
        assert_eq!(all.len(), 2);
    }

    /// A slot goes across the circle: its sides begin where the two edges end.
    #[test]
    fn edges_that_end_at_a_slot_are_no_center_line() {
        let mut all = vec![
            line([150.0, 100.0], [190.0, 100.0]),
            line([210.0, 100.0], [250.0, 100.0]),
            line([190.0, 100.0], [190.0, 130.0]),
            line([210.0, 100.0], [210.0, 130.0]),
        ];
        centered(&mut all, &[round(30.0)], &ONE, 24.0);
        assert!(all.len() == 4 && all.iter().all(|l| l.dash == "none"));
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
            centered(&mut all, std::slice::from_ref(&hole), &ONE, 24.0);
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
        centered(&mut dashed, std::slice::from_ref(&hole), &ONE, 24.0);
        assert_eq!((dashed.len(), dashed[0].dash), (1, "chain"));
        let next = Drawn {
            dash: "chain",
            ..line([140.0, 100.0], [260.0, 100.0])
        };
        let mut two = [all.clone(), vec![next]].concat();
        centered(&mut two, std::slice::from_ref(&hole), &ONE, 24.0);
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
        centered(&mut all, &[hole], &ONE, 24.0);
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
