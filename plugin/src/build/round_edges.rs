//! Round edges of a turned part (#377): its side view shows each as two quarters of a circle, one above the axis and one below. They are
//! taken out of the views, with the lines and the circles where a round begins, so that the part is turned from sharp corners; then
//! profile.rs puts each round into its corner. Which corner an arc rounds, and to which side, says the arc alone.
//! Provenance: original code; plane geometry. The rule is docs/decisions/377-round-edges.md.

use super::axis_holes::{outside, without};
use super::bent::unsized_round;
use super::lack::Open;
use super::num::Num;
use super::page::{Arc, Line, P, View, circle, dist, near};
use super::profile::Bend;
use super::round_sizes::ONE_OF_MORE;
use super::turned::turned_view;
use super::unplaced::{EQUAL, own};
use super::{Given, Res, Stop, stop};
use crate::file::Kind;
use std::f64::consts::FRAC_PI_2;

/// Points: the end of an arc, and of the line that goes on there.
const MEET: f64 = 0.3;

/// A quarter of a circle between a line along the axis and one across it.
#[derive(Clone, Copy)]
struct Quarter {
    /// The one that it is a part of: two of them can be one arc.
    arc: Arc,
    corner: P,
    /// Where it meets the line along the axis, and the one across it.
    ends: [P; 2],
}

/// One round edge: its arc above the axis and the one below.
struct Edge {
    both: [Quarter; 2],
    hidden: bool,
}

#[derive(Default)]
pub struct RoundEdges {
    /// The number of the view from the side.
    side: usize,
    edges: Vec<Edge>,
}

/// The quarters that an arc consists of; none when it begins or ends elsewhere.
fn quarters(arc: &Arc) -> Option<Vec<Quarter>> {
    let slip = MEET / arc.radius;
    let (first, many) = (
        (arc.from / FRAC_PI_2).round(),
        (arc.sweep / FRAC_PI_2).round(),
    );
    let even = near(arc.from, first * FRAC_PI_2, slip) && near(arc.sweep, many * FRAC_PI_2, slip);
    if arc.whole() || !even || many < 1.0 {
        return None;
    }
    let at = |n: f64| arc.toward((first + n) * FRAC_PI_2);
    let quarter = |n: u32| {
        let [p, q] = [at(f64::from(n)), at(f64::from(n) + 1.0)];
        // Below and above its middle the circle runs along the axis.
        let level = near(p[0], arc.centre[0], 1e-6 + 1e-3 * arc.radius);
        let [wall, face] = if level { [p, q] } else { [q, p] };
        Quarter {
            arc: *arc,
            corner: [face[0], wall[1]],
            ends: [wall, face],
        }
    };
    Some((0..many as u32).map(quarter).collect())
}

/// The round edges of these arcs. None when one of them is no such round, or stands on one side of the axis only.
fn pairs(arcs: &[Arc], middle: f64, hidden: bool) -> Option<Vec<Edge>> {
    let all: Vec<Quarter> = arcs
        .iter()
        .map(quarters)
        .collect::<Option<Vec<_>>>()?
        .concat();
    let (above, mut below): (Vec<_>, Vec<_>) = all.into_iter().partition(|q| q.corner[1] < middle);
    let mut out = Vec::new();
    for q in above {
        let mirrored = |p: P| [p[0], 2.0 * middle - p[1]];
        let is = |o: &Quarter| {
            dist(o.corner, mirrored(q.corner)) < 2.0 * MEET
                && dist(o.arc.centre, mirrored(q.arc.centre)) < 2.0 * MEET
        };
        let other = below.swap_remove(below.iter().position(is)?);
        out.push(Edge {
            both: [q, other],
            hidden,
        });
    }
    below.is_empty().then_some(out)
}

/// Lets the line that ends where a round begins go on to the corner. `k`: which way it runs. `others`: lines that may reach there
/// already.
fn reach(lines: &mut Vec<Line>, others: &[Line], k: usize, from: P, corner: P) {
    let on = |l: &Line| near(l.0[1 - k], from[1 - k], MEET) && near(l.1[1 - k], from[1 - k], MEET);
    let spans = |l: &Line| {
        let (low, high) = (l.0[k].min(l.1[k]), l.0[k].max(l.1[k]));
        on(l)
            && [from, corner]
                .iter()
                .all(|p| low - MEET < p[k] && p[k] < high + MEET)
    };
    if lines.iter().chain(others).any(spans) {
        return;
    }
    let mut all = lines.iter_mut().filter(|l| on(l));
    let ends = all.find_map(|l| {
        let near_it = [near(l.0[k], from[k], MEET), near(l.1[k], from[k], MEET)];
        match near_it {
            [true, false] => Some(&mut l.0),
            [false, true] => Some(&mut l.1),
            _ => None,
        }
    });
    match ends {
        Some(end) => end[k] = corner[k],
        None => {
            let mut to = from;
            to[k] = corner[k];
            lines.push((from, to));
        }
    }
}

impl RoundEdges {
    /// Takes the round edges out of the views of a turned part, and gives the views as they are drawn too. `plate`: the person calls
    /// it a flat plate.
    pub fn taken(views: &mut Vec<View>, sizes: &[Given], plate: bool) -> (Self, Vec<View>) {
        let drawn = views.clone();
        let mut out = RoundEdges::default();
        if !plate {
            out = RoundEdges::new(views, sizes);
            out.sharp(views);
        }
        // Holes beside the axis are looked for later.
        if !out.edges.is_empty() && turned_view(&without(views).0) != Some(out.side) {
            views.clone_from(&drawn);
            out = RoundEdges::default();
        }
        (out, drawn)
    }

    /// The views as they are drawn, each with the place that it has now.
    pub fn restored(&self, views: &mut [View], drawn: &[View]) {
        for (v, d) in views
            .iter_mut()
            .zip(drawn)
            .filter(|_| !self.edges.is_empty())
        {
            let role = v.role;
            *v = d.clone();
            v.role = role;
        }
    }

    /// None in a drawing that shows no turned part with them: one view with round corners, and the others have only circles. A view
    /// alone needs a diameter across it, or it can be a plate.
    pub fn new(views: &[View], sizes: &[Given]) -> Self {
        let of = |at: usize| -> Option<RoundEdges> {
            let v = &views[at];
            let middle = (v.y0 + v.y1) / 2.0;
            let mut others = views.iter().enumerate().filter(|(i, _)| *i != at);
            if v.arcs.iter().any(Arc::whole) || !others.all(|(_, o)| outside(o).is_some()) {
                return None;
            }
            let across = |s: &Given| {
                let round = circle(&s.points).filter(|_| s.kind == Kind::Diameter);
                round.is_some_and(|(c, _)| near(c[1], middle, 1.0))
            };
            if views.len() == 1 && !sizes.iter().any(across) {
                return None;
            }
            let mut edges = pairs(&v.arcs, middle, false)?;
            edges.extend(pairs(&v.dashed_arcs, middle, true)?);
            (!edges.is_empty()).then_some(RoundEdges { side: at, edges })
        };
        (0..views.len()).find_map(of).unwrap_or_default()
    }

    /// The views as they would be with sharp corners.
    pub fn sharp(&self, views: &mut [View]) {
        if self.edges.is_empty() {
            return;
        }
        let side = &mut views[self.side];
        let middle = (side.y0 + side.y1) / 2.0;
        let off = |p: P| (p[1] - middle).abs();
        side.arcs.clear();
        side.dashed_arcs.clear();
        // A line where a round begins goes from one of its two arcs to the other, or as far as the axis.
        let begins = |l: &Line| {
            self.edges.iter().any(|e| {
                let wall = e.both[0].ends[0];
                let is = |p: P| {
                    near(p[0], wall[0], MEET) && (near(off(p), off(wall), MEET) || off(p) < MEET)
                };
                is(l.0) && is(l.1)
            })
        };
        side.lines.retain(|l| !begins(l));
        side.dashed.retain(|l| !begins(l));
        for e in &self.edges {
            for q in &e.both {
                // The wall runs along the axis, and the face across it.
                for (k, from) in q.ends.into_iter().enumerate() {
                    let (seen, hidden) = (side.lines.clone(), side.dashed.clone());
                    let (own, others) = if e.hidden {
                        (&mut side.dashed, seen)
                    } else {
                        (&mut side.lines, hidden)
                    };
                    reach(own, &others, k, from, q.corner);
                }
            }
        }
        let level = |l: &&Line| near(l.0[1], l.1[1], MEET) && !near(l.0[0], l.1[0], MEET);
        let walls: Vec<f64> = side
            .lines
            .iter()
            .chain(&side.dashed)
            .filter(level)
            .map(|l| off(l.0))
            .collect();
        let faces: Vec<f64> = self.edges.iter().map(|e| off(e.both[0].ends[1])).collect();
        let begins = |c: &Arc| {
            let is = |all: &[f64]| all.iter().any(|r| near(*r, c.radius, MEET));
            c.whole() && is(&faces) && !is(&walls)
        };
        for (_, v) in views
            .iter_mut()
            .enumerate()
            .filter(|(i, _)| *i != self.side)
        {
            v.arcs.retain(|c| !begins(c));
            v.dashed_arcs.retain(|c| !begins(c));
        }
    }

    /// Takes the radii out of the sizes, and gives each round its own. `views`: as they are drawn. In `told` stands what was assumed.
    pub fn sized(
        &self,
        views: &[View],
        sizes: &mut Vec<Given>,
        told: &mut Vec<String>,
    ) -> Res<(Vec<Bend>, Vec<Given>)> {
        let radii: Vec<Given> = sizes.extract_if(.., |s| s.kind == Kind::Radius).collect();
        let mut v = views[self.side].clone();
        let shown = v.arcs.len();
        // What is hidden has its size there too.
        for a in v.dashed_arcs.clone() {
            v.arcs.push(Arc {
                id: v.arcs.len(),
                ..a
            });
        }
        let is_at = |e: &Edge, a: &Arc| {
            e.hidden == (a.id >= shown)
                && e.both.iter().any(|q| {
                    q.arc.centre == a.centre && q.arc.radius == a.radius && q.arc.from == a.from
                })
        };
        let mut its: Vec<Option<&Given>> = vec![None; self.edges.len()];
        let mut at = Vec::new();
        for s in &radii {
            let place = own(&v, s).and_then(|a| self.edges.iter().position(|e| is_at(e, a)));
            let i = place.ok_or_else(|| stop("a radius on a turned part", &s.name()))?;
            if let Some(other) = its[i].filter(|o| o.value != s.value) {
                return Err(stop(
                    "two sizes for one round",
                    &format!("{} and {}", other.name(), s.name()),
                ));
            }
            its[i] = Some(its[i].unwrap_or(s));
            at.push(i);
        }
        for (s, i) in radii.iter().zip(at) {
            let arc = &self.edges[i].both[0].arc;
            // Those that are drawn as large and have no size, and this one.
            let equal = |k: &usize| {
                let own = its[*k].is_none_or(|o| std::ptr::eq(o, s) || o.value == s.value);
                own && near(self.edges[*k].both[0].arc.radius, arc.radius, EQUAL)
            };
            let open = (0..self.edges.len())
                .filter(equal)
                .filter(|k| its[*k].is_none())
                .collect::<Vec<_>>();
            let said = radii
                .iter()
                .filter(|o| o.value == s.value && !o.typical)
                .map(|o| o.count as usize)
                .sum::<usize>();
            let many = (0..self.edges.len()).filter(equal).count();
            let all = s.typical && s.count == 1;
            // The side view shows each edge twice, and a count can be about the arcs.
            if !all && s.count > 1 && said != many && said != 2 * many {
                let about = format!("{}: {said} times, and {many} in {}", s.name(), v.called());
                return Err(stop(
                    "a round size that counts more or fewer rounds than the view shows",
                    &about,
                ));
            }
            if !all && s.count == 1 && !open.is_empty() && said < many {
                let about = format!("{}, {many} equal rounds in {}", s.name(), v.called());
                let rounds = Open::Rounds {
                    view: self.side,
                    size: s.size,
                    many: open.len() + 1,
                    radius: arc.radius,
                };
                return Err(Stop {
                    open: Some(rounds.into()),
                    ..stop(ONE_OF_MORE, &about)
                });
            }
            if all && !open.is_empty() {
                told.push(super::alike::by_typ(&s.name(), many));
            }
            open.into_iter().for_each(|k| its[k] = Some(s));
        }
        let bend = |(e, s): (&Edge, Option<&Given>)| {
            let q = &e.both[0];
            let Some(s) = s else {
                return Err(unsized_round(self.side, &v, &q.arc));
            };
            let way = [q.ends[0][0] - q.corner[0], q.corner[1] - q.ends[1][1]];
            Ok(Bend {
                corner: q.corner,
                way: way.map(f64::signum),
                radius: Num::size(s.size, s.value),
            })
        };
        let bends = self
            .edges
            .iter()
            .zip(its)
            .map(bend)
            .collect::<Res<Vec<Bend>>>()?;
        Ok((bends, radii))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// The right upper round of a disc, and the one below.
    fn arcs(radius: f64) -> [Arc; 2] {
        [(20.0 + radius, 1.5 * PI), (80.0 - radius, 0.0)].map(|(y, from)| Arc {
            centre: [40.0 - radius, y],
            radius,
            from,
            sweep: FRAC_PI_2,
            id: 0,
            other: None,
        })
    }

    #[test]
    fn an_arc_says_which_corner_it_rounds() {
        let [above, _] = arcs(5.0);
        let q = quarters(&above).unwrap();
        assert_eq!(q.len(), 1);
        assert!(dist(q[0].corner, [40.0, 20.0]) < 1e-9);
        assert!(dist(q[0].ends[0], [35.0, 20.0]) < 1e-9);
        assert!(dist(q[0].ends[1], [40.0, 25.0]) < 1e-9);
        let bow = Arc {
            sweep: 1.0,
            ..above
        };
        assert!(quarters(&bow).is_none());
    }

    #[test]
    fn a_round_edge_stands_on_both_sides_of_the_axis() {
        let both = arcs(5.0);
        assert_eq!(pairs(&both, 50.0, false).unwrap().len(), 1);
        assert!(pairs(&both[..1], 50.0, false).is_none());
        assert!(pairs(&[both[0], arcs(6.0)[1]], 50.0, false).is_none());
    }

    #[test]
    fn a_line_goes_on_to_the_corner_once() {
        let (from, corner) = ([35.0, 20.0], [40.0, 20.0]);
        let mut lines = vec![([10.0, 20.0], from)];
        reach(&mut lines, &[], 0, from, corner);
        reach(&mut lines, &[], 0, from, corner);
        assert_eq!(lines, [([10.0, 20.0], corner)]);
    }
}
