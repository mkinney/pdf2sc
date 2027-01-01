//! One dash that is a stroke of its own, or several that go on without a corner, and the way that a stroke has where it ends: what
//! dashes.rs makes its rows of.
//! Provenance: original code; plane geometry.

use crate::flat::Path;
use crate::geo::{P2, far};
use crate::given::Stroke;

/// Points: one stroke ends where the next one begins.
pub const MEET: f64 = 0.05;
/// Points: no PDF writes two places so near to each other and means two.
const TOUCH: f64 = 0.001;
/// The cosine of 25 degrees: a line goes on so far aslant, and no more.
pub const AHEAD: f64 = 0.906;

pub fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn way(a: P2, b: P2) -> P2 {
    let long = far(a, b).max(1e-12);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

/// Where a stroke ends, and the way that it has there, out of itself. `last`: at its end and not where it begins.
pub fn end(path: &Path, last: bool) -> (P2, P2) {
    let sign = if last { 1.0 } else { -1.0 };
    let along = match *path {
        Path::Line { a, b } => way(a, b),
        Path::Arc { from, sweep, .. } => {
            let at = if last { from + sweep } else { from };
            [-at.sin() * sweep.signum(), at.cos() * sweep.signum()]
        }
    };
    (
        path.at(if last { 1.0 } else { 0.0 }),
        along.map(|x| x * sign),
    )
}

/// The way of a stroke where it is nearest to a point.
pub fn way_at(path: &Path, p: P2) -> P2 {
    match *path {
        Path::Line { a, b } => way(a, b),
        Path::Arc { c, .. } => {
            let [x, y] = way(c, p);
            [-y, x]
        }
    }
}

/// The gap from the end of one dash to that of the next one, when the one goes on to the other. `long`: how long the longer one is.
pub fn gap_between(a: (P2, P2), b: (P2, P2), long: f64) -> Option<f64> {
    let (gap, across) = (far(a.0, b.0), way(a.0, b.0));
    let on = gap > MEET
        && gap <= 0.9 * long
        && dot(a.1, across) > AHEAD
        && dot(b.1, across) < -AHEAD
        && dot(a.1, b.1) < -0.5;
    on.then_some(gap)
}

/// One stroke, or several that go on from one to the next without a corner, as a dash on a round that is drawn in short lines.
pub struct Dash {
    /// The strokes by their number, in their order, and whether each is run through backwards.
    pub strokes: Vec<(usize, bool)>,
    pub long: f64,
    /// Where it begins and where it ends, each with the way out.
    pub ends: [(P2, P2); 2],
}

/// All the strokes that can be dashes, as whole dashes. `its`: their numbers.
pub fn dashes(strokes: &[Stroke], its: &[usize]) -> Vec<Dash> {
    let ends: Vec<(P2, P2)> = its
        .iter()
        .flat_map(|&i| [false, true].map(|last| end(&strokes[i].path, last)))
        .collect();
    // The one end that goes on at each end: just two meet there, and there is no corner. A piece can be so short that its other end lies
    // as near, so of several the one counts that is touched, when it is the only one.
    let next: Vec<Option<usize>> = (0..ends.len())
        .map(|e| {
            let off = |f: usize| (f, far(ends[e].0, ends[f].0));
            let others = (0..ends.len()).filter(|f| f / 2 != e / 2).map(off);
            let here: Vec<(usize, f64)> = others.filter(|o| o.1 < MEET).collect();
            let least = here.iter().map(|o| o.1).fold(f64::INFINITY, f64::min);
            let mut all = here.iter().filter(|o| o.1 <= least + TOUCH);
            let one = all.next().filter(|_| all.next().is_none())?.0;
            (dot(ends[e].1, ends[one].1) < -AHEAD).then_some(one)
        })
        .collect();
    let next = |e: usize| next[e].filter(|f| next[*f] == Some(e));
    let mut used = vec![false; its.len()];
    let mut out = Vec::new();
    for n in 0..its.len() {
        if used[n] {
            continue;
        }
        let mut first = 2 * n;
        while let Some(before) = next(first) {
            first = before ^ 1;
            if first == 2 * n {
                break;
            }
        }
        let (mut at, mut some, mut long) = (first, Vec::new(), 0.0);
        loop {
            used[at / 2] = true;
            some.push((its[at / 2], at % 2 == 1));
            long += strokes[its[at / 2]].path.long();
            match next(at ^ 1).filter(|e| !used[e / 2]) {
                Some(e) => at = e,
                None => break,
            }
        }
        // What closes, such as a circle or a slot with round ends, or turns back, such as the end of an open one, is no dash.
        let its = [ends[first], ends[at ^ 1]];
        let closes = long > 2.0 * MEET && far(its[0].0, its[1].0) < MEET;
        if !closes && dot(its[0].1, its[1].1) < 0.0 {
            out.push(Dash {
                strokes: some,
                long,
                ends: its,
            });
        }
    }
    out
}
