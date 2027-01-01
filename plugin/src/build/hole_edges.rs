//! A length that goes to the edge of a hole and not to its middle (#572): its extension line stands at the outermost point of the round.
//! The middle is half the diameter farther, as a formula. Where the line stands says which of the two is meant. Where something else
//! stands there too, nothing is taken, and the place is asked or measured as before. A hole so small that both are one place on paper
//! comes first: a length there always has a mark with both values, whatever else stands there.
//! Provenance: original code; plane geometry.

use super::num::Num;
use super::over_round::{BESIDE, other_there, outermost};
use super::page::{Arc, MARK_OFF, P, View, dist, near};
use super::places::{ONE_PLACE, Round, Solver};
use super::sides::page_at;
use super::{Given, Res, stop};
use crate::file::{Drawing, Kind, Unit};
use crate::measure::tidy;

/// Behind what was taken at a hole whose edge and middle are one place on paper, for the mark at the size.
pub const SMALL: &str = ": its edge and its middle are one place on the drawing";
/// Between the size and what was taken.
pub const TAKEN: &str = " is taken to the ";

/// Points: so near to the edge the extension line stands.
const AT: f64 = 0.4;
/// Points: by so much the line has to stand nearer to the one than to the other, else nobody can tell which it is at.
const SURE: f64 = 0.25;
/// Points: two places that the file draws as one.
const ONE: f64 = 0.05;

/// What the distances and the words of this rule need of the sheet.
#[derive(Clone, Copy)]
pub struct Paper {
    /// So many times as large as the sheet the page is (small_sides.rs). All distances here are those on the sheet.
    larger: f64,
    unit: Unit,
    /// Points of the page: nearer places are one to what works out the places.
    joins: f64,
}

impl Paper {
    pub fn of(drawing: &Drawing) -> Self {
        Paper {
            larger: drawing.larger.unwrap_or(1.0),
            unit: drawing.unit.unwrap_or(Unit::Mm),
            joins: ONE_PLACE,
        }
    }

    /// For a builder to which places are one only when they are nearer than `joins` points.
    pub fn joining(self, joins: f64) -> Self {
        Paper { joins, ..self }
    }

    /// A length in mm for a person, in the unit of the sheet.
    fn said(self, mm: f64) -> String {
        let number = tidy(mm.abs() / self.unit.factor(), 4);
        format!("{number} {}", self.unit.sign())
    }
}

/// A hole that a length can be about.
#[derive(Clone, Copy)]
struct Hole<'a> {
    arc: &'a Arc,
    /// Its size is that of the round that is drawn: not so for a tapped hole, for one that only dashed lines show, and for another
    /// width of line, which can be only a mark (docs/decisions/201-drawn-holes.md).
    plain: bool,
}

impl Hole<'_> {
    /// Its edge and its middle are one place on paper.
    fn small(&self, larger: f64) -> bool {
        self.arc.radius / larger < 2.0 * AT
    }
}

/// What an end of a length is about.
struct Meant {
    /// The number of the hole among those that were asked about.
    hole: usize,
    /// From the edge to the middle along the paper, in radii: 1 or -1, and 0 when the length goes to the middle.
    way: f64,
    /// It has a mark with both values.
    both: bool,
    /// Something else can be meant too: the length stays where it ends.
    stays: bool,
}

/// What a length is about that ends here, along the paper's k. None when it is about the middle of a hole that is not small, about no
/// hole, or can be about something else. A small hole always has its answer.
fn meant(v: &View, holes: &[Hole], at: (usize, f64), paper: Paper) -> Option<Meant> {
    at_small(v, holes, at, paper).or_else(|| at_edge(v, holes, at, paper))
}

/// The small hole where a length ends: the nearest one. So is a hole whose edge and middle are about as far from the line. Of the two the
/// nearer one is taken.
fn at_small(v: &View, holes: &[Hole], (k, value): (usize, f64), paper: Paper) -> Option<Meant> {
    let larger = paper.larger;
    let off = |at: f64| (at - value).abs() / larger;
    let found = holes.iter().enumerate().filter_map(|(i, h)| {
        let middle = h.arc.centre[k];
        let edge = outermost(h.arc, k).min_by(|a, b| off(*a).total_cmp(&off(*b)))?;
        // What is one place to the builder gives the middle its place too, so it counts as well.
        let there = off(edge) <= AT || off(middle) < ONE_PLACE;
        let one = h.small(larger) || near(off(edge), off(middle), SURE);
        (there && one).then_some((i, *h, edge))
    });
    let away = |h: &Hole, edge: f64| off(edge).min(off(h.arc.centre[k]));
    let (hole, h, edge) = found.min_by(|a, b| away(&a.1, a.2).total_cmp(&away(&b.1, b.2)))?;
    let middle = h.arc.centre[k];
    // Its own rounds, such as the mouth of a chamfer or the ring of a thread, stand about its middle.
    let one = ONE * larger;
    let own = |a: &Arc| {
        dist(a.centre, h.arc.centre) < MARK_OFF * larger
            || near(a.centre[k], middle, one) && near(a.radius, h.arc.radius, one)
    };
    let stays = !h.plain || other_there(v, (k, value), own, Some(middle), (paper.joins, larger));
    Some(Meant {
        hole,
        way: if off(edge) < off(middle) && !stays {
            (middle - edge).signum()
        } else {
            0.0
        },
        both: true,
        stays,
    })
}

/// The edge of a hole that is not small, and the line stands clearly nearer to it than to the middle.
fn at_edge(v: &View, holes: &[Hole], (k, value): (usize, f64), paper: Paper) -> Option<Meant> {
    let larger = paper.larger;
    let off = |at: f64| (at - value).abs() / larger;
    let all = holes.iter().enumerate();
    let all = all.filter(|(_, h)| h.plain && !h.small(larger));
    let edges = all.flat_map(|(i, h)| outermost(h.arc, k).map(move |at| (i, h.arc, at)));
    let (hole, c, edge) = edges
        .filter(|e| off(e.2) <= AT)
        .min_by(|a, b| off(a.2).total_cmp(&off(b.2)))?;
    let middle = c.centre[k];
    // Equal holes in line have their edges there together.
    let one = ONE * larger;
    let like = |a: &Arc| near(a.centre[k], middle, one) && near(a.radius, c.radius, one);
    let near_by = |at: f64| off(at) < BESIDE;
    // The edge of its own chamfer can be meant in place of its own edge. Their middle is its own.
    let gone = |c: &Arc| {
        let other = !near(c.centre[k], middle, one);
        other && near_by(c.centre[k]) || outermost(c, k).any(near_by)
    };
    let within = (BESIDE * larger, larger);
    if other_there(v, (k, value), like, Some(middle), within) || v.taken_out.iter().any(gone) {
        return None;
    }
    Some(Meant {
        hole,
        way: (middle - edge).signum(),
        both: false,
        stays: false,
    })
}

/// What was taken at a small hole, with both values. `place`: which of the two was taken, None for neither. `sign`: 1 when the middle
/// lies farther away than the edge.
fn told(s: &Given, place: Option<&str>, radius: f64, sign: f64, paper: Paper) -> String {
    let name = s.name();
    // To the middle, the length is the number itself; to the edge, one radius more or less.
    let [middle, edge] = [s.value, s.value + sign * radius].map(|mm| paper.said(mm));
    let Some(place) = place else {
        return format!(
            "{name}{TAKEN}place beside a small hole: to the middle of the hole it is {edge} when its edge is meant, and {middle} when its middle is{SMALL}"
        );
    };
    let [taken, other] = match place {
        "edge" => [edge, middle],
        _ => [middle, edge],
    };
    format!(
        "{name}{TAKEN}{place} of a small hole: to its middle it is {taken}, and {other} when that is not meant{SMALL}"
    )
}

/// What to say about a length here. The places are those of the middle of the hole, of this end and of the other end, along one axis.
fn doubt(
    s: &Given,
    meant: &Meant,
    radius: f64,
    [middle, here, far]: [f64; 3],
    paper: Paper,
) -> Option<String> {
    let place = if meant.way != 0.0 {
        Some("edge")
    } else if !meant.stays || near(middle, here, paper.joins) {
        Some("middle")
    } else {
        None
    };
    let sign = beyond(middle, here, far);
    meant.both.then(|| told(s, place, radius, sign, paper))
}

/// 1 when the middle of this round lies on from its edge in the direction of the length, which comes from the other end; else -1. So it
/// is also where the middle lies on the other side of that end.
fn beyond(middle: f64, here: f64, other_end: f64) -> f64 {
    if (middle - here) * (here - other_end) >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// A length along the paper: which way.
fn along(s: &Given, larger: f64) -> Option<(usize, [P; 2])> {
    let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
        return None;
    };
    let k = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3 * larger))?;
    Some((k, [p, q]))
}

/// Both ends of a length with what they are about, when one of them is at a hole. One that goes across one hole is a question about its
/// size (over_round.rs). At a small hole it has the mark all the same, for its other end can be about something else.
fn ends(v: &View, holes: &[Hole], k: usize, ends: [P; 2], paper: Paper) -> [Option<Meant>; 2] {
    match ends.map(|e| meant(v, holes, (k, e[k]), paper)) {
        [Some(a), Some(b)] if a.hole == b.hole => {
            let (way, stays) = (0.0, true);
            [a.both.then_some(Meant { way, stays, ..a }), None]
        }
        both => both,
    }
}

impl Solver<'_> {
    /// Leads the lengths that end at the edge of a hole on to its middle.
    pub fn hole_edges(&mut self, paper: Paper) {
        // What was measured from the lines has a mark of its own, and no number of the sheet.
        let written = self.sizes.iter().enumerate().filter(|(_, s)| !s.measured);
        for (given, s) in written {
            let Some((k, [p, q])) = along(s, paper.larger) else {
                continue;
            };
            // Its wall in the view beside stands at the same place: the nearest view that shows either has the size.
            let Some(view) = self.view_at(p, q, k, true) else {
                continue;
            };
            let all = self.radii.iter().filter(|(_, r)| r.given != given);
            let all = all.filter(|(_, r)| r.arc.whole()).cloned();
            let (mine, others): (Vec<_>, Vec<_>) = all.partition(|(v, _)| *v == view);
            let holes: Vec<Hole> = mine.iter().map(|(_, r)| self.hole(view, r)).collect();
            let found = ends(&self.views[view], &holes, k, [p, q], paper);
            for (i, meant) in found.into_iter().enumerate() {
                let (axis, here) = self.on(view, k, [p, q][i][k]);
                let (_, far) = self.on(view, k, [q, p][i][k]);
                // A small hole that another view shows there comes before a larger one of this view.
                let small = meant.as_ref().is_some_and(|m| m.both);
                if !small
                    && let Some(told) = self.small_beside(s, &others, axis, [here, far], paper)
                {
                    self.taken.push(told);
                    continue;
                }
                let Some(meant) = meant else { continue };
                let Round { arc, radius, .. } = &mine[meant.hole].1;
                let (_, middle) = self.on(view, k, arc.centre[k]);
                let told = doubt(s, &meant, radius.value, [middle, here, far], paper);
                self.taken.extend(told);
                if meant.stays {
                    continue;
                }
                let (_, edge) = self.on(view, k, arc.centre[k] - meant.way * arc.radius);
                // On a larger sheet the line can stand beside the middle that it is taken for.
                let by = match meant.way {
                    0.0 => Num::zero(),
                    _ => radius.times((middle - edge).signum()),
                };
                self.lead_on(s.size, i == 1, axis, middle, &by);
            }
        }
    }

    fn hole<'r>(&self, view: usize, r: &'r Round) -> Hole<'r> {
        let same = |h: &Arc| dist(h.centre, r.arc.centre) < ONE && h.radius == r.arc.radius;
        let hidden = self.hidden.iter().any(|(v, h)| *v == view && same(&h.arc));
        // The wall of a tapped hole is not drawn where its drill is.
        let plain = self.sizes[r.given].tap.is_none() && r.arc.other.is_none() && !hidden;
        Hole { arc: &r.arc, plain }
    }

    /// What to say about an end of a length where only another view shows a small hole: its middle gets its place from there.
    fn small_beside(
        &self,
        s: &Given,
        others: &[(usize, Round)],
        axis: usize,
        [here, far]: [f64; 2],
        paper: Paper,
    ) -> Option<String> {
        others.iter().find_map(|(v, r)| {
            let view = &self.views[*v];
            let k = (0..2).find(|k| self.on(*v, *k, 0.0).0 == axis)?;
            let (arc, plain) = (&r.arc, false);
            let at = (k, page_at(view, k, here));
            let meant = at_small(view, &[Hole { arc, plain }], at, paper)?;
            let (_, middle) = self.on(*v, k, arc.centre[k]);
            doubt(s, &meant, r.radius.value, [middle, here, far], paper)
        })
    }
}

/// The same on a flat plate, whose sizes end at corners and middles only: the places that the length is between, how long it is from one
/// to the other, and what to say about it. `radii`: of the holes, in the order of the arcs of the view. It counts with the direction of
/// the length, for a middle can lie beyond the other end; where that is not clear, it is a question.
pub fn on_a_plate(
    v: &View,
    radii: &[Option<Num>],
    s: &Given,
    paper: Paper,
) -> Res<(Vec<P>, Num, Vec<String>)> {
    let (mut points, mut said) = (s.points.clone(), Vec::new());
    let Some((k, both)) = along(s, paper.larger) else {
        return Ok((points, s.num(), said));
    };
    let plain = |arc| Hole { arc, plain: true };
    let holes: Vec<Hole> = v.arcs.iter().map(plain).collect();
    let found = ends(v, &holes, k, both, paper);
    // How far each end goes on to its middle, along the paper.
    let mut on = [Num::zero(), Num::zero()];
    let mut edges = both.map(|e| e[k]);
    let mut led = false;
    for (i, meant) in found.into_iter().enumerate() {
        let Some(meant) = meant else { continue };
        let Some(radius) = &radii[meant.hole] else {
            continue;
        };
        let arc = holes[meant.hole].arc;
        let middle = arc.centre[k];
        let [here, far] = [both[i][k], both[1 - i][k]];
        said.extend(doubt(s, &meant, radius.value, [middle, here, far], paper));
        if meant.stays {
            continue;
        }
        points[i][k] = middle;
        edges[i] = middle - meant.way * arc.radius;
        if meant.way != 0.0 {
            on[i] = radius.times(meant.way);
            led = true;
        }
    }
    if !led {
        return Ok((points, s.num(), said));
    }
    let unclear = || stop("a size that ends at no edge", &s.name());
    // Which way it runs: the lines of the size and the edges that they stand at have to say the same.
    let way = |[from, to]: [f64; 2]| {
        let clear = (to - from).abs() >= SURE * paper.larger;
        clear.then(|| (to - from).signum())
    };
    let drawn = way(both.map(|e| e[k])).ok_or_else(unclear)?;
    if way(edges) != Some(drawn) {
        return Err(unclear());
    }
    // From the one middle to the other, which can be the other way round. The number has to agree with that.
    let back = (points[1][k] - points[0][k]).signum();
    let num = s.num().times(drawn * back);
    let num = num.add(&on[1].times(back)).sub(&on[0].times(back));
    if num.value <= 0.0 {
        return Err(unclear());
    }
    Ok((points, num, said))
}
