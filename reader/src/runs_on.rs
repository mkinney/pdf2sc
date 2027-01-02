//! An edge that runs on as the extension line of a size (#361): without a gap between them, a picture gives both as one line. The piece
//! between the corners of the outline is the edge, and what runs on behind the last corner, to an arrow, is of the size.
//! Provenance: original code; plane geometry.

use crate::one_pen::{AT, Line, dot, minus, off, way_of};
use crate::one_pen_heads::Head;
use crate::shapes::{Arc, Point, distance};
use crate::size_lines::{Is, Lines, cross_at, ends_of};

/// Points: a shorter piece is no edge that anybody can tell.
const LEAST: f64 = 4.0;

/// The first and the last place along a line where others meet it, as lengths from its first end.
type Reach = Option<(f64, f64)>;

fn along([a, b]: Line, p: Point) -> f64 {
    dot(minus(p, a), way_of([a, b]))
}

fn reach(line: Line, meets: impl Iterator<Item = Point>) -> Reach {
    meets.map(|p| along(line, p)).fold(None, |so_far, t| {
        let (from, to) = so_far.unwrap_or((t, t));
        Some((from.min(t), to.max(t)))
    })
}

/// Is this place one of the two?
fn is_end(line: Line, reach: Reach, p: Point) -> bool {
    let t = along(line, p);
    reach.is_some_and(|(from, to)| (t - from).abs() < 2.0 * AT || (t - to).abs() < 2.0 * AT)
}

impl Lines {
    /// Cuts such lines down to their edge, and gives what was cut off, each with the number of its line. A corner is where the line
    /// itself ends at another one, a place that is the first or the last one for both lines that meet there, or where an arc ends.
    /// So a line that crosses the outline on its way out of the view has none there.
    pub fn cut_at_corners(&mut self, heads: &[Head]) -> Vec<(usize, Line)> {
        let all = &self.all;
        let mut asked: Vec<usize> = (0..all.len()).filter(|i| self.is[*i] == Is::Edge).collect();
        // An extension line with a gap at its edge, that crosses one line on its way, is no side of an outline.
        let is_free = |i: &usize| {
            let line = all[*i];
            let others = asked.iter().filter(|j| *j != i);
            let met = reach(line, others.filter_map(|j| cross_at(line, all[*j])));
            line.iter().all(|end| self.is_loose(*i, *end))
                && met.is_none_or(|(from, to)| to - from < 2.0 * AT)
        };
        let free: Vec<usize> = asked.iter().copied().filter(is_free).collect();
        asked.retain(|i| free.binary_search(i).is_err());
        let round_ends = |line: Line| {
            let arcs = self.rounds.iter().zip(&self.round_is);
            let arcs = arcs.filter(|(_, is)| **is == Is::Edge).map(|(arc, _)| arc);
            let ends = arcs.flat_map(|arc: &Arc| ends_of(arc).map(|(end, _)| end));
            ends.filter(move |end| off(*end, line) < AT)
        };
        let meets = |i: usize| {
            let others = asked.iter().filter(move |j| **j != i);
            others.filter_map(move |j| Some((*j, cross_at(all[i], all[*j])?)))
        };
        // Only a line with an arrow head at it can be one.
        let has_tip = |line: Line| heads.iter().any(|h| off(h.tip, line) < AT);
        let mut reaches: Vec<Reach> = vec![None; all.len()];
        for &i in &asked {
            let line = all[i];
            reaches[i] = reach(line, meets(i).map(|(_, p)| p).chain(round_ends(line)));
        }
        let is_corner = |i: usize, t: f64| {
            let line = all[i];
            let here = |p: Point| (along(line, p) - t).abs() < 2.0 * AT;
            let own_end = line.iter().any(|end| here(*end));
            meets(i).any(|(j, p)| here(p) && (own_end || is_end(all[j], reaches[j], p)))
                || round_ends(line).any(here)
        };
        let mut cut = Vec::new();
        for &i in &asked {
            let line = all[i];
            let Some((from, to)) = reaches[i].filter(|_| has_tip(line)) else {
                continue;
            };
            if to - from < LEAST || !is_corner(i, from) || !is_corner(i, to) {
                continue;
            }
            let way = way_of(line);
            let at = |t: f64| [line[0][0] + t * way[0], line[0][1] + t * way[1]];
            let outer = [[line[0], at(from)], [at(to), line[1]]];
            let is_out = |l: &Line| distance(l[0], l[1]) > 2.0 * AT && has_tip(*l);
            let [first, last] = outer.map(|l| Some(l).filter(is_out));
            if first.is_none() && last.is_none() {
                continue;
            }
            let edge = [
                first.map_or(line[0], |l| l[1]),
                last.map_or(line[1], |l| l[0]),
            ];
            cut.push((i, edge, [first, last]));
        }
        let mut out = Vec::new();
        for (i, edge, pieces) in cut {
            self.all[i] = edge;
            out.extend(pieces.into_iter().flatten().map(|piece| (i, piece)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(all: &[Line]) -> Lines {
        Lines {
            all: all.to_vec(),
            is: vec![Is::Edge; all.len()],
            rounds: Vec::new(),
            round_is: Vec::new(),
        }
    }

    fn head(tip: Point, way: Point) -> Head {
        Head {
            tip,
            way,
            long: 6.0,
            slash: false,
            filled: true,
            own: Vec::new(),
            tick: None,
        }
    }

    /// Two sides of a rectangle run on below it, to the arrows of its width.
    const SIDES: [Line; 4] = [
        [[0.0, 0.0], [100.0, 0.0]],
        [[0.0, 0.0], [0.0, 90.0]],
        [[100.0, 90.0], [100.0, 0.0]],
        [[0.0, 60.0], [100.0, 60.0]],
    ];

    fn heads() -> Vec<Head> {
        vec![
            head([0.0, 80.0], [1.0, 0.0]),
            head([100.0, 80.0], [-1.0, 0.0]),
        ]
    }

    #[test]
    fn a_side_that_runs_on_to_an_arrow_is_cut_at_the_corner() {
        let mut all = lines(&SIDES);
        let cut = all.cut_at_corners(&heads());
        assert_eq!(all.all[1], [[0.0, 0.0], [0.0, 60.0]]);
        assert_eq!(all.all[2], [[100.0, 60.0], [100.0, 0.0]]);
        let ends = [
            (1, [[0.0, 60.0], [0.0, 90.0]]),
            (2, [[100.0, 90.0], [100.0, 60.0]]),
        ];
        assert_eq!(cut, ends);
        assert!(lines(&SIDES).cut_at_corners(&[]).is_empty(), "no arrow");
    }

    /// An edge ends at a round, and so does a leader with a slash there: the slash tells it.
    #[test]
    fn a_round_does_not_hold_a_leader_with_a_slash() {
        let leader = [[100.0, 0.0], [140.0, -30.0]];
        let is = |slashed: usize| {
            let mut all = lines(&[leader, [[140.0, -30.0], [140.0, 50.0]]]);
            all.rounds = vec![Arc {
                centre: [0.0, 0.0],
                radius: 100.0,
                from: 0.0,
                sweep: std::f64::consts::TAU,
                off: 0.0,
                flat: None,
            }];
            all.round_is = vec![Is::Edge];
            all.loose_ends(vec![0], slashed, None);
            all.is[0]
        };
        assert_eq!((is(1), is(0)), (Is::OfASize, Is::Edge));
    }

    #[test]
    fn an_extension_line_that_crosses_an_edge_has_no_corner_there() {
        let from_a_hole = [[50.0, 20.0], [50.0, 90.0]];
        let mut all = lines(&[&SIDES[..], &[from_a_hole]].concat());
        let mut more = heads();
        more.push(head([50.0, 80.0], [1.0, 0.0]));
        assert_eq!(all.cut_at_corners(&more).len(), 2);
        assert_eq!(all.all[4], from_a_hole);
        assert_eq!(all.all[3], SIDES[3]);
    }
}
