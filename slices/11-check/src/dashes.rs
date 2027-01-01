//! Dashes that are strokes of their own in a pen as wide as the edges, as simple programs draw them, put together to the dashed line
//! that they stand for. The pen does not tell them from edges there, but their ends do: an edge that is seen ends at another line, and
//! a dash ends at nothing. So a row is strokes in one run that are alike, with gaps that are alike and with free ends between them.
//! The tops of equal ribs, teeth or slots are such a row too, but each of them ends at a corner: they stay edges.
//! Provenance: original code; plane geometry. The rule for a hidden line and a middle line is that of ink.rs; that many programs write
//! each dash as a line by itself is docs/decisions/201-dashes.md.

use crate::dash::{AHEAD, Dash, dashes, dot, end, gap_between, way_at};
use crate::flat::Path;
use crate::geo::{FULL, P2, far, turn};
use crate::given::{Look, Stroke};
use crate::ink::in_view;

/// How a dashed line that was put together is written down: a hidden line, and a middle line.
pub const DASHES: [f64; 2] = [4.0, 2.0];
pub const CHAIN: [f64; 4] = [10.0, 2.0, 2.0, 2.0];
/// Points: how far the dashes may lie beside their line or their round.
const OFF: f64 = 0.3;
/// So many gaps of one size make dashes of strokes that stand in pairs, as the hidden lines of a thin plate do.
const PAIRS: usize = 3;
/// And one of a pair is at most so many gaps long: an edge that is broken off and goes on behind the break is longer.
const SHORT: f64 = 6.0;
/// Points: so far a middle line can go on beyond its view.
const BEYOND: f64 = 24.0;
/// A dash that lies a point beside the line of another one is as far from being the next as one that is so many points farther on.
const BESIDE: f64 = 20.0;

/// Dashes in one run.
struct Row {
    view: usize,
    dashes: Vec<Dash>,
    gaps: Vec<f64>,
    closed: bool,
    /// Whether this row says by itself that it is one: three dashes or more.
    alone: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Is {
    Hidden,
    Middle,
}

fn usual(all: &[f64]) -> Option<f64> {
    let mut all = all.to_vec();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}

impl Row {
    fn long(&self) -> Vec<f64> {
        self.dashes.iter().map(|d| d.long).collect()
    }

    /// The dashes between two gaps.
    fn inner(&self) -> Vec<f64> {
        let all = self.long();
        if self.closed {
            return all;
        }
        all.get(1..all.len() - 1).unwrap_or(&[]).to_vec()
    }

    /// The dashes of a hidden line are all as long, but where the line begins or ends; those of a middle line are not. `dash`: how
    /// long one is on this sheet, for a pair that cannot say it.
    fn is(&self, dash: Option<f64>) -> Is {
        let (all, inner) = (self.long(), self.inner());
        let Some(one) = usual(&inner).or(dash) else {
            return Is::Middle;
        };
        let outer = [all[0], all[all.len() - 1]];
        let begun = inner.len() != 1 || outer.iter().any(|d| *d >= 0.75 * one);
        // Where a round closes, the last dash can end in the first one.
        let odd = inner.iter().filter(|d| (**d - one).abs() > 0.25 * one);
        let alike = odd.count() <= usize::from(self.closed);
        let most = self.closed || outer.iter().all(|d| *d <= 1.34 * one);
        if begun && alike && most {
            Is::Hidden
        } else {
            Is::Middle
        }
    }

    /// Its strokes, each for itself.
    fn paths(&self, strokes: &[Stroke]) -> Vec<Path> {
        let its = self.dashes.iter().flat_map(|d| &d.strokes);
        its.map(|s| strokes[s.0].path).collect()
    }

    /// The whole of it as one line or one round. None: it is neither.
    fn path(&self, strokes: &[Stroke]) -> Option<Path> {
        let mut places: Vec<P2> = Vec::new();
        for (i, back) in self.dashes.iter().flat_map(|d| &d.strokes) {
            let at = [0.0, 0.5, 1.0].map(|t| if *back { 1.0 - t } else { t });
            places.extend(at.map(|t| strokes[*i].path.at(t)));
        }
        let (a, b) = (*places.first()?, *places.last()?);
        let line = Path::Line { a, b };
        if !self.closed && places.iter().all(|p| line.off(*p) < OFF) {
            return Some(line);
        }
        // Three places far from each other: the last one of a closed row lies beside the first.
        let share = if self.closed { 3 } else { 2 };
        let [p, q] = [1, 2].map(|n| places[(n * places.len() / share).min(places.len() - 1)]);
        let (u, v) = ([p[0] - a[0], p[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
        let twice = 2.0 * (u[0] * v[1] - u[1] * v[0]);
        if twice.abs() < 1e-9 {
            return None;
        }
        let (uu, vv) = (dot(u, u), dot(v, v));
        let c = [
            a[0] + (v[1] * uu - u[1] * vv) / twice,
            a[1] + (u[0] * vv - v[0] * uu) / twice,
        ];
        let r = far(a, c);
        if !places.iter().all(|p| (far(*p, c) - r).abs() < OFF) {
            return None;
        }
        let angle = |p: P2| (p[1] - c[1]).atan2(p[0] - c[0]);
        let gone = if twice > 0.0 {
            turn(angle(b) - angle(a))
        } else {
            -turn(angle(a) - angle(b))
        };
        Some(Path::Arc {
            c,
            r,
            from: angle(a),
            sweep: if self.closed { FULL } else { gone },
        })
    }
}

/// The rows of one view. `its`: the strokes that can be dashes. `solid`: all that are no dashed line, the thin ones too.
fn rows(strokes: &[Stroke], its: &[usize], solid: &[usize], view: usize, near: f64) -> Vec<Row> {
    let (mut all, strong) = (dashes(strokes, its), its);
    let ends: Vec<(P2, P2)> = all.iter().flat_map(|d| d.ends).collect();
    let goes_on = |e: usize, f: usize| {
        gap_between(ends[e], ends[f], all[e / 2].long.max(all[f / 2].long)).is_some()
    };
    let nearest: Vec<Option<(usize, f64)>> = (0..ends.len())
        .map(|e| {
            let some = (0..ends.len()).filter(|&f| f / 2 != e / 2 && goes_on(e, f));
            // Two lines can touch, as the round through the middles of holes and the cross of each do: a line goes on straight.
            let beside = |e: usize, f: usize| {
                let ((p, [x, y]), q) = (ends[e], ends[f].0);
                ((q[0] - p[0]) * y - (q[1] - p[1]) * x).abs()
            };
            let some = some.map(|f| {
                let gap = far(ends[e].0, ends[f].0);
                (f, gap, gap + BESIDE * (beside(e, f) + beside(f, e)))
            });
            let best = some.min_by(|a, b| a.2.total_cmp(&b.2));
            best.map(|(f, gap, _)| (f, gap))
        })
        .collect();
    let link = |e: usize| {
        let (f, gap) = nearest[e]?;
        nearest[f].filter(|back| back.0 == e).map(|_| (f, gap))
    };
    // Whether another line ends here or runs by, so that this can be the end of an edge. One beside it that goes the same way does not
    // count: the two walls of a thread and its drill lie that near.
    let touched = |by_these: &[usize], e: usize, gap: f64| {
        let ((p, out), by) = (ends[e], near.min(0.4 * gap));
        let own = &all[e / 2].strokes;
        by_these.iter().any(|&i| {
            let path = &strokes[i].path;
            if path.off(p) > by || own.iter().any(|s| s.0 == i) {
                return false;
            }
            let meets = [false, true].map(|last| end(path, last));
            meets
                .iter()
                .any(|(q, its)| far(*q, p) <= by && dot(*its, out).abs() < AHEAD)
                || dot(way_at(path, p), out).abs() < AHEAD
        })
    };
    let mut used = vec![false; all.len()];
    let mut found: Vec<(Vec<usize>, Vec<f64>, bool, bool)> = Vec::new();
    for n in 0..all.len() {
        if used[n] {
            continue;
        }
        let (mut first, mut closed) = (2 * n, false);
        while let Some((before, _)) = link(first) {
            first = before ^ 1;
            if first == 2 * n {
                closed = true;
                break;
            }
        }
        let (mut at, mut some, mut gaps) = (first, Vec::new(), Vec::new());
        loop {
            used[at / 2] = true;
            some.push(at);
            let Some((e, gap)) = link(at ^ 1) else { break };
            gaps.push((gap, [at ^ 1, e]));
            if used[e / 2] {
                break;
            }
            at = e;
        }
        let sizes: Vec<f64> = gaps.iter().map(|g| g.0).collect();
        let Some(one) = usual(&sizes) else { continue };
        // Behind a gap that is not like the others another line begins. A round is dashed from some place on, and has one such gap
        // where it closes.
        let odd = |g: &(f64, [usize; 2])| (g.0 - one).abs() > 0.25 * one;
        if let Some(i) = gaps.iter().position(odd).filter(|_| closed) {
            some.rotate_left(i + 1);
            gaps.rotate_left(i + 1);
            gaps.pop();
            closed = false;
        }
        let mut from = 0;
        for i in 0..some.len() {
            if gaps.get(i).is_some_and(|g| !odd(g)) && i + 1 < some.len() {
                continue;
            }
            let (its, between) = (&some[from..=i], &gaps[from..i.max(from)]);
            from = i + 1;
            let held = between
                .iter()
                .flat_map(|(gap, ends)| ends.map(|e| (e, *gap)));
            // Two strokes say little: a thin line ends them too, as the line of a break does.
            let pair = its.len() == 2;
            let these = if pair { solid } else { strong };
            let held = held.filter(|(e, gap)| touched(these, *e, *gap)).count();
            let long = its.iter().any(|e| all[e / 2].long > SHORT * one);
            // A line that crosses a row can pass just where one of its dashes ends.
            if its.len() > 1 && 2 * held <= between.len() && !(pair && long) {
                let alone = its.len() > 2;
                let mut gaps: Vec<f64> = between.iter().map(|g| g.0).collect();
                let closed = closed && alone;
                gaps.extend(closed.then_some(one));
                found.push((its.to_vec(), gaps, closed, alone));
            }
        }
    }
    let mut take = |e: usize| {
        let none = Dash {
            strokes: Vec::new(),
            long: 0.0,
            ends: [ends[e], ends[e ^ 1]],
        };
        let mut dash = std::mem::replace(&mut all[e / 2], none);
        if e % 2 == 1 {
            dash.strokes.reverse();
            dash.strokes.iter_mut().for_each(|s| s.1 = !s.1);
        }
        dash
    };
    let row = |(some, gaps, closed, alone): (Vec<usize>, Vec<f64>, bool, bool)| Row {
        view,
        dashes: some.into_iter().map(&mut take).collect(),
        gaps,
        closed,
        alone,
    };
    found.into_iter().map(row).collect()
}

/// The strokes, with each row of dashes in the views as one dashed line, and the longest gap in such a row for each view: 0 where there
/// is none. Only strokes about as wide as the edges are looked at (`thick`: how wide these are), for thinner ones are no edges anyway.
/// `near`: how far from its place a line may lie.
pub fn put_together(
    strokes: Vec<Stroke>,
    views: &[Look],
    thick: f64,
    near: f64,
) -> (Vec<Stroke>, Vec<f64>) {
    let mut taken = vec![false; strokes.len()];
    let mut all: Vec<Row> = Vec::new();
    for (view, look) in views.iter().enumerate() {
        let can = |i: &usize| {
            let s = &strokes[*i];
            let wide = s.dash.is_empty() && s.width >= 0.8 * thick && s.path.long() > 1e-6;
            wide && !taken[*i] && in_view(look, &s.path, BEYOND)
        };
        let its: Vec<usize> = (0..strokes.len()).filter(can).collect();
        let here = |i: &usize| strokes[*i].dash.is_empty() && in_view(look, &strokes[*i].path, 2.0);
        let solid: Vec<usize> = (0..strokes.len()).filter(here).collect();
        let mut found = rows(&strokes, &its, &solid, view, near);
        let inside = |s: &(usize, bool)| in_view(look, &strokes[s.0].path, 2.0);
        found.retain(|r| r.dashes.iter().flat_map(|d| &d.strokes).any(inside));
        let of = found
            .iter()
            .flat_map(|r| &r.dashes)
            .flat_map(|d| &d.strokes);
        of.for_each(|s| taken[s.0] = true);
        all.extend(found);
    }
    // A pair of strokes is a row only where the gap between them is one that the sheet has more often.
    let gaps: Vec<f64> = all.iter().flat_map(|r| r.gaps.clone()).collect();
    let often = |gap: f64| {
        let same = gaps.iter().filter(|g| (*g - gap).abs() <= 0.15 * gap);
        same.count() >= PAIRS
    };
    all.retain(|r| r.alone || often(r.gaps[0]));
    let hidden = all.iter().filter(|r| r.alone && r.is(None) == Is::Hidden);
    let dash = usual(&hidden.flat_map(Row::inner).collect::<Vec<f64>>()).or_else(|| {
        let longest = all.iter().map(|r| r.long().into_iter().fold(0.0, f64::max));
        usual(&longest.collect::<Vec<f64>>())
    });
    // Of two middle lines that lie on each other, as the line of a part and the cross of a hole in it, the dashes run into one another
    // and can look like those of a hidden line.
    let of_middles = all.iter().filter(|r| r.is(dash) == Is::Middle);
    let of_middles = of_middles.flat_map(|r| match r.path(&strokes) {
        Some(path) => vec![path],
        None => r.paths(&strokes),
    });
    let middles: Vec<Path> = of_middles.collect();
    let on_a_middle = |path: &Path| {
        [0.0, 0.25, 0.5, 0.75, 1.0]
            .map(|t| path.at(t))
            .iter()
            .any(|p| {
                let along = way_at(path, *p);
                let on = |m: &Path| m.off(*p) < OFF && dot(way_at(m, *p), along).abs() > AHEAD;
                middles.iter().any(on)
            })
    };
    let (mut gone, mut widest) = (vec![false; strokes.len()], vec![0.0f64; views.len()]);
    let mut more = Vec::new();
    for row in &all {
        let its = row.dashes.iter().flat_map(|d| &d.strokes).map(|s| s.0);
        let its: Vec<usize> = its.collect();
        let paths = match row.path(&strokes) {
            Some(path) => vec![path],
            None => row.paths(&strokes),
        };
        let kind = match row.is(dash) {
            Is::Hidden if !paths.iter().any(on_a_middle) => DASHES.to_vec(),
            _ => CHAIN.to_vec(),
        };
        let width = strokes[its[0]].width;
        more.extend(paths.into_iter().map(|path| Stroke {
            path,
            width,
            dash: kind.clone(),
        }));
        its.iter().for_each(|i| gone[*i] = true);
        let gap = row.gaps.iter().copied().fold(0.0, f64::max);
        widest[row.view] = widest[row.view].max(gap);
    }
    let left = strokes.into_iter().zip(gone).filter(|(_, gone)| !gone);
    (left.map(|(s, _)| s).chain(more).collect(), widest)
}
