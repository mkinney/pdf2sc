//! A view whose edges have a gap at one place is one view, and not the two pieces beside the gap (#360): a weak place of a picture, or
//! lines that were cut for a text. Two edges or more end at the gap, meet nothing there and go on in line behind it. Two views never
//! stand so: their edges end at a corner. Where a view is drawn broken, the line of the break meets the ends (broken.rs).
//! Provenance: original code; plane geometry.

use super::frame::{from_line, place};
use super::given::Turn;
use super::heaps::Heap;
use super::page::{Arc, Line, P, TOUCH, near};
use super::views::Chosen;
use crate::file::{Dash, File, LineKind};

/// Points: a wider gap is the room between two views. Heaps that are nearer than the first number are one already.
const GAP: [f64; 2] = [0.9, 8.0];
/// Points: so exactly an edge goes on behind the gap, and so far apart two edges are.
const STRAIGHT: f64 = 0.4;
const APART: f64 = 3.0;
/// More shapes are no views, and more lines nobody looks through.
const SHAPES: usize = 40;
const LINES: usize = 4000;
/// More gaps than this are something else.
const MOST: usize = 12;

/// The ends of the edges of a shape that lie loose at its high end along `k`, or at its low one. `all`: every line of the sheet.
fn loose(shape: &Heap, k: usize, high: bool, all: &[Line]) -> Vec<P> {
    let edge = shape.bounds[if high { k + 2 } else { k }];
    let one = |(a, b): &Line| {
        let (end, other) = if (a[k] > b[k]) == high {
            (*a, *b)
        } else {
            (*b, *a)
        };
        let along = near(end[1 - k], other[1 - k], STRAIGHT) && !near(end[k], other[k], APART);
        // The line itself lies at its end, and no other one may.
        let meets = || all.iter().filter(|l| from_line(end, **l) < TOUCH).count() > 1;
        (along && near(end[k], edge, STRAIGHT) && !meets()).then_some(end)
    };
    shape.lines.iter().filter_map(one).collect()
}

/// Where the edges of `a` go on in `b` along `k`: two or more, or none.
fn pairs(a: &Heap, b: &Heap, k: usize, all: &[Line]) -> Vec<[P; 2]> {
    if !(GAP[0]..GAP[1]).contains(&(b.bounds[k] - a.bounds[k + 2])) {
        return Vec::new();
    }
    let behind = loose(b, k, false, all);
    let mut out: Vec<[P; 2]> = Vec::new();
    for p in loose(a, k, true, all) {
        let its = behind.iter().find(|q| near(p[1 - k], q[1 - k], STRAIGHT));
        let is_new = out.iter().all(|o| !near(o[0][1 - k], p[1 - k], APART));
        out.extend(its.filter(|_| is_new).map(|q| [p, *q]));
    }
    if out.len() > 1 { out } else { Vec::new() }
}

/// The two lines that end there become one. False when they are not of one pen.
fn join(kinds: &mut [LineKind], [p, q]: [P; 2], k: usize) -> bool {
    let ends = |l: &[f64; 4], at: P| {
        let is = |x: f64, y: f64| near(x, at[0], STRAIGHT) && near(y, at[1], STRAIGHT);
        is(l[0], l[1]) || is(l[2], l[3])
    };
    for kind in kinds.iter_mut().filter(|g| g.dash == Dash::None) {
        let at = |to: P| kind.lines.iter().position(|l| ends(l, to));
        if let (Some(i), Some(n)) = (at(p), at(q))
            && i != n
        {
            let far = kind.lines[n];
            let l = &mut kind.lines[i];
            (l[k], l[k + 2]) = (l[k].min(l[k + 2]), far[k].max(far[k + 2]));
            kind.lines.remove(n);
            return true;
        }
    }
    false
}

fn round(c: &[f64; 5]) -> Vec<Line> {
    let [x, y, radius, from, sweep] = *c;
    let arc = Arc {
        centre: [x, y],
        radius,
        from,
        sweep,
        id: 0,
        other: None,
    };
    arc.pieces()
}

fn close_one(file: &mut File, turn: &Turn) -> Option<String> {
    let chosen = Chosen::new(file, turn).ok()?;
    let shapes = &chosen.shapes;
    let kinds = file.drawing.lines.as_mut()?;
    let straight = kinds.iter().flat_map(|g| &g.lines);
    let mut all: Vec<Line> = straight.map(|l| ([l[0], l[1]], [l[2], l[3]])).collect();
    if shapes.len() > SHAPES || all.len() > LINES {
        return None;
    }
    all.extend(kinds.iter().flat_map(|g| &g.arcs).flat_map(round));
    let both = shapes
        .iter()
        .flat_map(|a| shapes.iter().map(move |b| (a, b)));
    for (a, b) in both {
        for k in 0..2 {
            let pairs = pairs(a, b, k, &all);
            let closed = pairs.iter().filter(|p| join(kinds, **p, k)).count();
            if closed > 0 {
                let [one, other] = [a, b].map(|h| place(h.bounds, chosen.page));
                let [low, high] = [["left", "right"], ["upper", "lower"]][k];
                return Some(format!(
                    "The {low} piece {one} and the {high} piece {other} are one view: {closed} edges go on behind the gap"
                ));
            }
        }
    }
    None
}

/// Closes the gaps in the edges of the views, and says which ones there were. Places are points of the page there, as `<12.5>`.
pub fn close_gaps(file: &mut File) -> Vec<String> {
    let by_person = !file.picked.is_empty() || file.plate.is_some();
    // A page that the person has turned stays as it is.
    let turn = Turn::new(file.drawing.turn).ok();
    let Some(turn) = turn.filter(|t| t.by == 0.0 && !by_person) else {
        return Vec::new();
    };
    (0..MOST).map_while(|_| close_one(file, &turn)).collect()
}
