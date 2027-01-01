//! Where a dashed line ends says whether it is the hidden wall of a hole or a center line.
//! Provenance: original code; it was a part of walls.rs.

use super::fit::{cross, dot, minus};
use super::pens::Drawn;
use super::walls::{GAP, OFF, OUT, meets};
use crate::shapes::distance;

/// So far past an edge a line is no wall: what is hidden ends there, and only a center line goes on over the paper.
const OVER: f64 = 0.2;

/// Where a line ends says what it is, also when others cross it and its dashes look odd: a hidden wall goes from edge to edge, and a
/// center line past them, to where nothing is.
pub fn by_ends(lines: &mut [Drawn], cap: f64) {
    let all = lines.to_vec();
    for (k, l) in lines
        .iter_mut()
        .enumerate()
        .filter(|(_, l)| l.dash != "none")
    {
        let long = distance(l.ends[0], l.ends[1]);
        let others = all.iter().enumerate().filter(|(i, _)| *i != k);
        let met = others.filter_map(|(_, o)| Some((meets(l, o, OFF * cap)?, o)));
        let met: Vec<(f64, &Drawn)> = met.collect();
        let edge = |o: &Drawn| o.dash == "none" && o.width > l.width;
        let is_at = |at: f64, most: f64, edges: bool| {
            met.iter()
                .any(|(e, o)| (e - at).abs() < most && (!edges || edge(o)))
        };
        let gap = GAP * cap;
        let over = OVER * cap;
        let inner = |from: f64, to: f64| {
            let all = met.iter();
            all.filter(|(e, o)| edge(o) && (from..to).contains(e))
                .count()
        };
        // The ends of a center line can stand apart from it, behind the edges.
        let way = minus(l.ends[1], l.ends[0]).map(|v| v / long.max(1e-9));
        let goes_on = all
            .iter()
            .filter(|o| o.dash == "none" && !edge(o))
            .any(|o| {
                let ends = o.ends.map(|p| minus(p, l.ends[0]));
                let out = |u: f64| (-u).max(u - long);
                ends.iter().all(|p| cross(way, *p).abs() < OFF * cap)
                    && ends
                        .iter()
                        .all(|p| (0.0..OUT * cap).contains(&out(dot(way, *p))))
            });
        let is_past = goes_on || inner(over, gap) + inner(long - gap, long - over) > 0;
        if l.dash == "chain" && !is_past && is_at(0.0, gap, true) && is_at(long, gap, true) {
            l.dash = "dash";
        } else if l.dash == "dash"
            && inner(over, long - over) > 1
            && !is_at(0.0, over, false)
            && !is_at(long, over, false)
        {
            l.dash = "chain";
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::walls::tests::{line, plate};
    use super::super::walls::walls;

    #[test]
    fn a_wall_ends_at_the_edges_and_a_center_line_goes_past_them() {
        let mut all = plate(100.0);
        all[2].dash = "chain";
        all[3].ends = [[300.0, 200.0], [300.0, 80.0]];
        // Its ends stand apart behind the edges.
        all.push(line([100.0, 180.0], [100.0, 100.0], 1.0, "chain"));
        // It ends inside of the part: nothing says that it is no center line.
        all.push(line([350.0, 200.0], [350.0, 140.0], 1.0, "chain"));
        all.push(line([100.0, 92.0], [100.0, 80.0], 1.0, "none"));
        walls(&mut all, 24.0);
        let dashes: Vec<&str> = all[2..6].iter().map(|l| l.dash).collect();
        assert_eq!(dashes, ["dash", "chain", "chain", "chain"]);
    }

    /// A quarter of a capital past both edges: that is far less than the gap in which a wall may stop.
    #[test]
    fn a_center_line_that_goes_a_little_past_the_edges_is_one() {
        for (past, kind) in [(6.0, "chain"), (1.0, "dash")] {
            let mut all = plate(100.0);
            all[2].dash = "chain";
            for l in &mut all[2..] {
                l.ends = [180.0 + past, 100.0 - past].map(|y| [l.ends[0][0], y]);
            }
            walls(&mut all, 24.0);
            assert!(all[2..].iter().all(|l| l.dash == kind), "{past} {all:?}");
        }
    }
}
