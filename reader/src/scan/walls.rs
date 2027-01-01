//! The hidden walls of a hole: a dashed line that ends in a gap reaches the edge behind the gap, and the pieces in the middle between
//! two walls are the center line of the hole.
//! Provenance: original code.

use super::ends::by_ends;
use super::fit::{cross, dot, minus};
use super::floors::is_floor;
use super::mirror::whole;
use super::pens::Drawn;
use super::rejoined::joined;
use crate::shapes::{Point, distance};

/// Heights of a capital: the largest gap at the end of a dashed line, how far a center line goes past the walls, and how far off a line
/// can be.
pub const GAP: f64 = 0.55;
pub const OUT: f64 = 1.6;
pub const OFF: f64 = 0.12;
/// The longest first dash.
const STUB: f64 = 0.7;
/// So far a line goes on that crosses another one.
pub const PAST: f64 = 0.3;

/// Where `l` or its longer self meets the line `other`: how far along `l` from its first end, when it does so between the ends of the other.
pub fn meets(l: &Drawn, other: &Drawn, slack: f64) -> Option<f64> {
    let [a, b] = l.ends;
    let long = distance(a, b).max(1e-9);
    let way = minus(b, a).map(|v| v / long);
    let [p, q] = other.ends.map(|p| minus(p, a));
    let [u, v] = [cross(way, p), cross(way, q)];
    // Nearly along the line is no crossing.
    if (u - v).abs() < 0.5 * distance(p, q) || u.min(v) > slack || u.max(v) < -slack {
        return None;
    }
    let t = u / (u - v);
    Some(dot(way, p) + t * dot(way, minus(q, p)))
}

/// The first dash at a corner is often too short or too crooked to look like one of the row: it goes to the wall that it goes on with.
fn with_stubs(lines: &mut Vec<Drawn>, cap: f64) {
    let is_stub = |l: &Drawn| l.dash == "none" && distance(l.ends[0], l.ends[1]) < STUB * cap;
    let mut gone = vec![false; lines.len()];
    for k in (0..lines.len())
        .filter(|k| lines[*k].dash == "dash")
        .collect::<Vec<_>>()
    {
        let wall = lines[k];
        let long = distance(wall.ends[0], wall.ends[1]);
        let way = minus(wall.ends[1], wall.ends[0]).map(|v| v / long.max(1e-9));
        for i in 0..lines.len() {
            let l = lines[i];
            if gone[i] || !is_stub(&l) || l.width > wall.width {
                continue;
            }
            let from = l.ends.map(|p| minus(p, wall.ends[0]));
            if from.iter().any(|p| cross(way, *p).abs() > OFF * cap) {
                continue;
            }
            let at = from.map(|p| dot(way, p));
            let (low, high) = (at[0].min(at[1]), at[0].max(at[1]));
            let to = if high < 0.0 && -high < GAP * cap {
                (0, low)
            } else if low > long && low - long < GAP * cap {
                (1, high)
            } else {
                continue;
            };
            lines[k].ends[to.0] = [0, 1].map(|j| wall.ends[0][j] + way[j] * to.1);
            gone[i] = true;
        }
    }
    let mut gone = gone.into_iter();
    lines.retain(|_| !gone.next().unwrap_or(false));
}

/// Does this end of the wall stand at an edge, or one gap before it?
pub fn is_at_edge(l: &Drawn, end: usize, lines: &[Drawn], cap: f64) -> bool {
    let long = distance(l.ends[0], l.ends[1]);
    let at = if end == 0 { 0.0 } else { long };
    let edges = lines
        .iter()
        .filter(|o| o.dash == "none" && o.width > l.width);
    edges
        .filter_map(|o| meets(l, o, OFF * cap))
        .any(|e| (e - at).abs() < GAP * cap)
}

/// A wall that begins at an edge and stops one gap before the next edge goes on to it. What ends at another line than an edge, as at the
/// floor of a blind hole, stays: also at a floor that is too short to look dashed, or that begins one gap beside the wall (floors.rs).
fn reached(lines: &mut [Drawn], cap: f64) {
    let all = lines.to_vec();
    let slack = OFF * cap;
    for l in lines.iter_mut().filter(|l| l.dash == "dash") {
        let long = distance(l.ends[0], l.ends[1]);
        let is_edge = |o: &&Drawn| o.dash == "none" && o.width >= l.width;
        let edges: Vec<f64> = all
            .iter()
            .filter(is_edge)
            .filter_map(|o| meets(l, o, slack))
            .collect();
        let hidden = all.iter().filter(|o| o.dash == "dash");
        let hidden: Vec<f64> = hidden.filter_map(|o| meets(l, o, GAP * cap)).collect();
        let is_at = |all: &[f64], at: f64, most: f64| all.iter().any(|e| (e - at).abs() < most);
        let ends = l.ends;
        let way = minus(ends[1], ends[0]).map(|v| v / long.max(1e-9));
        for (k, [own, other]) in [[0.0, long], [long, 0.0]].into_iter().enumerate() {
            let out = |e: &f64| if k == 0 { -e } else { e - long };
            let next = edges.iter().copied().filter(|e| out(e) > 0.0);
            let Some(next) = next.min_by(|a, b| out(a).total_cmp(&out(b))) else {
                continue;
            };
            let near = out(&next) < GAP * cap && !is_at(&edges, own, slack);
            // From its end on, up to the edge.
            let (from, on) = (ends[k], way.map(|v| if k == 0 { -v } else { v }));
            let before = [-slack, out(&next) - slack];
            let floor = || {
                all.iter()
                    .any(|o| is_floor(o, l.width, from, on, before, cap))
            };
            let blind = is_at(&hidden, own, GAP * cap) || floor();
            if near && is_at(&edges, other, slack) && !blind {
                l.ends[k] = [0, 1].map(|j| ends[0][j] + way[j] * next);
            }
        }
    }
}

/// The middle line between two walls that lie beside each other, and how far it goes.
fn middle(a: &Drawn, b: &Drawn, cap: f64) -> Option<[Point; 2]> {
    let far = |k: usize| distance(a.ends[k], b.ends[0]).min(distance(a.ends[k], b.ends[1]));
    let long = distance(a.ends[0], a.ends[1]);
    let way = minus(a.ends[1], a.ends[0]).map(|v| v / long.max(1e-9));
    let mut other = b.ends.map(|p| minus(p, a.ends[0]));
    if dot(way, other[0]) > dot(way, other[1]) {
        other.reverse();
    }
    let off = other.map(|p| cross(way, p));
    let even = (off[0] - off[1]).abs() < OFF * cap
        && dot(way, other[0]).abs() < GAP * cap
        && (dot(way, other[1]) - long).abs() < GAP * cap;
    (even && far(0) > 2.0 * OFF * cap).then(|| {
        let [p, q] = other.map(|p| [0, 1].map(|k| p[k] + a.ends[0][k]));
        [[a.ends[0], p], [a.ends[1], q]].map(|[p, q]| [0, 1].map(|k| (p[k] + q[k]) / 2.0))
    })
}

/// Two or more thin pieces in the middle between two hidden walls are the center line of that hole.
fn centered(lines: &mut Vec<Drawn>, cap: f64) {
    let walls: Vec<Drawn> = lines.iter().filter(|l| l.dash == "dash").copied().collect();
    for (k, a) in walls.iter().enumerate() {
        for b in &walls[k + 1..] {
            let Some([from, to]) = middle(a, b, cap) else {
                continue;
            };
            let long = distance(from, to).max(1e-9);
            let way = minus(to, from).map(|v| v / long);
            let on = |p: Point| dot(way, minus(p, from));
            let is_piece = |l: &Drawn| {
                l.width <= a.width
                    && l.ends.iter().all(|p| {
                        let u = on(*p);
                        cross(way, minus(*p, from)).abs() < OFF * cap
                            && (-OUT * cap..long + OUT * cap).contains(&u)
                    })
            };
            let pieces: Vec<&Drawn> = lines.iter().filter(|l| is_piece(l)).collect();
            let dashed = pieces.iter().any(|l| l.dash != "none");
            let mine: Vec<f64> = pieces.iter().flat_map(|l| l.ends.map(on)).collect();
            let low = mine.iter().copied().fold(f64::MAX, f64::min);
            let high = mine.iter().copied().fold(f64::MIN, f64::max);
            // It goes past the part at both sides.
            if pieces.len() < 2 && !dashed || low > -PAST * cap || high < long + PAST * cap {
                continue;
            }
            lines.retain(|l| !is_piece(l));
            lines.push(Drawn {
                ends: [low, high].map(|s| [0, 1].map(|k| from[k] + way[k] * s)),
                width: a.width,
                dash: "chain",
            });
        }
    }
}

pub fn walls(lines: &mut Vec<Drawn>, cap: f64) {
    // Each pair is looked at: a sheet with so many dashed lines has no holes that could be told apart.
    if lines.iter().filter(|l| l.dash == "dash").count() > MOST {
        return;
    }
    // A stub can close the gap to the next piece.
    for _ in 0..4 {
        let before = lines.len();
        joined(lines, cap);
        with_stubs(lines, cap);
        if lines.len() == before {
            break;
        }
    }
    by_ends(lines, cap);
    whole(lines, cap);
    reached(lines, cap);
    centered(lines, cap);
}

/// Dashed lines.
const MOST: usize = 200;

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn line(a: Point, b: Point, width: f64, dash: &'static str) -> Drawn {
        Drawn {
            ends: [a, b],
            width,
            dash,
        }
    }

    /// A plate from y = 100 to y = 180, with two walls that begin at its lower edge.
    pub fn plate(top: f64) -> Vec<Drawn> {
        vec![
            line([0.0, 100.0], [400.0, 100.0], 3.0, "none"),
            line([0.0, 180.0], [400.0, 180.0], 3.0, "none"),
            line([150.0, 180.0], [150.0, top], 1.0, "dash"),
            line([250.0, 180.0], [250.0, top], 1.0, "dash"),
        ]
    }

    #[test]
    fn a_wall_that_stops_in_a_gap_reaches_the_edge() {
        let mut all = plate(108.0);
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends, [[150.0, 180.0], [150.0, 100.0]]);
        // Farther than a gap it is a blind hole.
        let mut all = plate(125.0);
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends[1], [150.0, 125.0]);
        // And so it is when its floor is there.
        let mut all = plate(108.0);
        all.push(line([150.0, 108.0], [250.0, 108.0], 1.0, "dash"));
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends[1], [150.0, 108.0]);
    }

    #[test]
    fn a_wall_that_others_cross_is_one_line_and_two_blind_holes_are_two() {
        let halves = |more: &[Drawn]| {
            let mut all = plate(100.0);
            all[2].ends = [[150.0, 180.0], [150.0, 150.0]];
            all.push(line([150.0, 128.0], [150.0, 100.0], 1.0, "dash"));
            all.extend(more);
            walls(&mut all, 24.0);
            all[2].ends[1]
        };
        // The gap is as wide as a dash with its gaps.
        assert_eq!(
            halves(&[line([90.0, 139.0], [300.0, 139.0], 1.0, "chain")]),
            [150.0, 100.0]
        );
        assert_eq!(halves(&[]), [150.0, 150.0]);
        let floors = [150.0, 128.0].map(|y| line([150.0, y], [250.0, y], 1.0, "dash"));
        assert_eq!(halves(&floors), [150.0, 150.0]);
    }

    #[test]
    fn the_middle_one_of_three_walls_is_no_center_line() {
        let mut all = plate(100.0);
        all.push(line([200.0, 180.0], [200.0, 100.0], 1.0, "dash"));
        walls(&mut all, 24.0);
        assert!(all[2..].iter().all(|l| l.dash == "dash"), "{all:?}");
    }

    #[test]
    fn a_crooked_first_dash_goes_to_its_wall() {
        let mut all = plate(100.0);
        all[2].ends[0] = [150.0, 163.0];
        let own = all.len();
        all.push(line([150.4, 171.0], [152.0, 180.0], 1.0, "none"));
        // Farther beside the wall it is another line.
        all.push(line([255.0, 185.0], [255.0, 192.0], 1.0, "none"));
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends, [[150.0, 180.0], [150.0, 100.0]]);
        assert_eq!((all.len(), all[own].ends[0]), (own + 1, [255.0, 185.0]));
    }

    /// Each wall lacks a piece at another place, wider than a gap, and a center line lies between them.
    #[test]
    fn two_walls_of_a_hole_make_each_other_whole() {
        let mut all = plate(100.0);
        all[0].ends = [[0.0, 0.0], [400.0, 0.0]];
        all[1].ends = [[0.0, 200.0], [400.0, 200.0]];
        all[2].ends = [[150.0, 0.0], [150.0, 90.0]];
        all[3].ends = [[210.0, 0.0], [210.0, 20.0]];
        all.push(line([150.0, 130.0], [150.0, 200.0], 1.0, "dash"));
        all.push(line([210.0, 50.0], [210.0, 200.0], 1.0, "dash"));
        all.push(line([180.0, 60.0], [180.0, 140.0], 1.0, "none"));
        walls(&mut all, 24.0);
        let is_whole = |l: &&Drawn| l.dash == "dash" && distance(l.ends[0], l.ends[1]) == 200.0;
        assert_eq!(all.iter().filter(is_whole).count(), 2, "{all:?}");
    }

    #[test]
    fn pieces_between_two_walls_are_their_center_line() {
        let mut all = plate(100.0);
        all.push(line([200.0, 80.0], [200.0, 140.0], 1.0, "none"));
        all.push(line([200.5, 165.0], [200.5, 200.0], 1.0, "none"));
        let mut one = all.clone();
        walls(&mut all, 24.0);
        assert_eq!((all.len(), all[4].dash), (5, "chain"));
        assert_eq!(all[4].ends, [[200.0, 200.0], [200.0, 80.0]]);
        // One piece alone says nothing, and neither do pieces beside the middle.
        one.pop();
        walls(&mut one, 24.0);
        assert_eq!(one[4].dash, "none");
        one.push(line([210.0, 165.0], [210.0, 200.0], 1.0, "none"));
        walls(&mut one, 24.0);
        assert_eq!(one.len(), 6);
    }
}
