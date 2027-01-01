//! Short strokes in a pen as wide as the edges whose kind is not proven: each can be a dash, a piece of a middle line or an edge, and
//! the pen does not say which. They neither lay a view nor speak against a part. Proven to be an edge is a stroke that is longer than
//! the dashes of its view, or one side of a closed outline: it ends at other proven strokes at both of its ends. What has another
//! stroke in line with it behind a gap, as each dash has, needs a corner at both ends: the top of a rib has them, and a dash that
//! happens to end at a line and at a circle does not.
//! Provenance: original code; plane geometry.

use crate::dash::{AHEAD, MEET, dashes, dot, end, gap_between};
use crate::flat::Path;
use crate::geo::{P2, far};
use crate::given::{Look, Stroke};
use crate::ink::in_view;

/// Points: so far a middle line can go on beyond its view.
const BEYOND: f64 = 24.0;
/// Points: as ink.rs takes the strokes of a view.
const OVER: f64 = 2.0;

/// The strokes of one view that are not proven.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Undecided {
    pub paths: Vec<Path>,
    /// The longest stroke of the view that can be a dash; 0 where none can.
    pub dash: f64,
    /// The widest gap from one of them to the next stroke in line with it.
    pub gap: f64,
}

/// One stroke, or several that go on without a corner.
struct One {
    strokes: Vec<usize>,
    long: f64,
    ends: [(P2, P2); 2],
    /// For each end the gap to the nearest stroke in line with it.
    next: [Option<f64>; 2],
}

/// Another one at an end: which, and the way out of it there. None: it runs by.
type Touch = (usize, Option<P2>);

fn touches(
    (all, closed): (&[One], &[usize]),
    strokes: &[Stroke],
    (n, e): (usize, usize),
    meet: f64,
) -> Vec<Touch> {
    let p = all[n].ends[e].0;
    let on = |i: &usize| strokes[*i].path.off(p) < meet;
    let mut out = Vec::new();
    for (m, other) in all.iter().enumerate().filter(|(m, _)| *m != n) {
        let mut ends = other.ends.iter().filter(|(q, _)| far(*q, p) < meet);
        match ends.next() {
            Some((_, way)) => out.push((m, Some(*way))),
            None if other.strokes.iter().any(on) => out.push((m, None)),
            None => {}
        }
    }
    // What closes in itself is proven, and has no ends.
    if closed.iter().any(on) {
        out.push((all.len(), None));
    }
    out
}

/// Is this end a corner: just the ends of others are here, and no line runs through it?
fn is_corner(its: &[&Touch], own: P2) -> bool {
    let ways: Option<Vec<P2>> = its.iter().map(|t| t.1).collect();
    let Some(ways) = ways.filter(|w| !w.is_empty()) else {
        return false;
    };
    let goes_on = |a: P2, b: P2| dot(a, b) < -AHEAD;
    let all: Vec<P2> = ways.into_iter().chain([own]).collect();
    (0..all.len()).all(|i| all[..i].iter().all(|b| !goes_on(all[i], *b)))
}

/// What is not proven in this view. `strokes`: those of the sheet, with each row of dashes that is known as one dashed line.
/// `thick`: how wide the edges are. `meet`: how far from each other two ends may lie that meet.
pub fn undecided(strokes: &[Stroke], look: &Look, thick: f64, meet: f64) -> Undecided {
    let full = |s: &Stroke| s.dash.is_empty();
    let wide = |s: &Stroke| s.width >= 0.8 * thick && s.path.long() > 1e-6;
    let of = |its: &dyn Fn(&Stroke) -> bool, grow: f64| -> Vec<usize> {
        let here = |i: &usize| its(&strokes[*i]) && in_view(look, &strokes[*i].path, grow);
        (0..strokes.len()).filter(here).collect()
    };
    let its = of(&|s| full(s) && wide(s), BEYOND);
    let found = dashes(strokes, &its);
    let mut is_open = vec![false; strokes.len()];
    let mut all: Vec<One> = Vec::new();
    for dash in found {
        let strokes: Vec<usize> = dash.strokes.iter().map(|s| s.0).collect();
        strokes.iter().for_each(|i| is_open[*i] = true);
        all.push(One {
            strokes,
            long: dash.long,
            ends: dash.ends,
            next: [None; 2],
        });
    }
    let closed: Vec<usize> = its.iter().copied().filter(|i| !is_open[*i]).collect();
    // What can be in line: the full ones, and the dashed lines that were put together of such strokes.
    let rows = of(&|s| !full(s) && wide(s), BEYOND);
    let row_ends = rows.iter().flat_map(|i| {
        let path = &strokes[*i].path;
        [false, true].map(|last| (usize::MAX, path.long(), end(path, last)))
    });
    let own = all.iter().enumerate();
    let own = own.flat_map(|(n, one)| one.ends.map(|e| (n, one.long, e)));
    let others: Vec<(usize, f64, (P2, P2))> = own.chain(row_ends).collect();
    for (n, one) in all.iter_mut().enumerate() {
        for (e, next) in one.ends.iter().zip(&mut one.next) {
            let some = others.iter().filter(|o| o.0 != n);
            let gaps = some.filter_map(|(_, long, f)| gap_between(*e, *f, one.long.max(*long)));
            *next = gaps.min_by(f64::total_cmp);
        }
    }
    // How long a dash is here. Each has an end at which nothing is drawn, not even a thin line, and another one behind a gap there; or
    // it lies free in the view.
    let drawn = of(&|s| full(s), BEYOND);
    let is_free = |one: &One, e: usize| {
        let p = one.ends[e].0;
        let on = |i: &&usize| !one.strokes.contains(i) && strokes[**i].path.off(p) < meet;
        !drawn.iter().any(|i| on(&i))
    };
    let inside = |one: &One| {
        let mut its = one.strokes.iter();
        its.all(|i| in_view(look, &strokes[*i].path, OVER))
    };
    let is_dash = |one: &&One| {
        let free = [0, 1].map(|e| is_free(one, e));
        (0..2).any(|e| free[e] && one.next[e].is_some()) || free == [true; 2]
    };
    let can_be = all.iter().filter(|one| inside(one)).filter(is_dash);
    let dash = can_be.map(|one| one.long).fold(0.0, f64::max);
    // Whatever ends at nothing is taken away, and then what ended at it, until all that is left is proven.
    let touched: Vec<[Vec<Touch>; 2]> = (0..all.len())
        .map(|n| [0, 1].map(|e| touches((&all, &closed), strokes, (n, e), meet)))
        .collect();
    let mut proven = vec![true; all.len() + 1];
    loop {
        let holds = |n: usize| {
            let in_line = all[n].next.iter().any(Option::is_some);
            (0..2).all(|e| {
                let its: Vec<&Touch> = touched[n][e].iter().filter(|t| proven[t.0]).collect();
                match in_line {
                    true => is_corner(&its, all[n].ends[e].1),
                    false => !its.is_empty(),
                }
            })
        };
        let short = |n: &usize| proven[*n] && all[*n].long <= dash + MEET;
        let gone: Vec<usize> = (0..all.len())
            .filter(short)
            .filter(|n| !holds(*n))
            .collect();
        if gone.is_empty() {
            break;
        }
        gone.into_iter().for_each(|n| proven[n] = false);
    }
    let left = all.iter().zip(&proven).filter(|(_, is)| !**is);
    let mut out = Undecided {
        dash,
        ..Undecided::default()
    };
    for (one, _) in left {
        let its = one.strokes.iter().map(|i| strokes[*i].path);
        let before = out.paths.len();
        out.paths.extend(its.filter(|p| in_view(look, p, OVER)));
        let nearest = one.next.iter().flatten().copied().min_by(f64::total_cmp);
        if out.paths.len() > before {
            out.gap = out.gap.max(nearest.unwrap_or(0.0));
        }
    }
    out
}
