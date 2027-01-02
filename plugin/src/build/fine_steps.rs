//! Curves in very fine steps, made coarse (#637). Many programs write one ellipse of a picture as hundreds of short strokes or arcs.
//! Each step is then hardly longer than a joint, and the rounding of the file turns it to either side, so that no curve could be
//! followed along them. Steps that follow each other and turn little become one.
//! Provenance: original code; plane geometry.

use super::page::{Line, P, dist};
use std::collections::HashMap;

/// Points: the next step begins where this one ends.
const SAME: f64 = 0.01;
/// One step turns no more than this, in radians: a circle keeps about 32 of them.
const TURN: f64 = 0.2;
/// The part of the size of the shape that a step grows to, no more.
const PART: f64 = 1.0 / 40.0;

/// At a place with more ends than this nothing is joined: it is no curve, and a file made for it would take long.
const MOST: usize = 8;

/// The same lines, and runs of short ones as longer ones. `size`: that of the shape.
pub(super) fn coarse(lines: impl Iterator<Item = Line>, size: f64) -> Vec<Line> {
    let mut all: Vec<Line> = Vec::new();
    let mut ends: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    for l in lines.filter(|l| dist(l.0, l.1) > 1e-6) {
        if dist(l.0, l.1) < size * PART {
            for p in [l.0, l.1] {
                ends.entry(cell(p)).or_default().push(all.len());
            }
        }
        all.push(l);
    }
    let mut used = vec![false; all.len()];
    let mut out = Vec::new();
    for i in 0..all.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        // The whole run through this step, from its one end to the other.
        let (a, b) = all[i];
        let mut run = vec![b, a];
        while let Some((k, far)) = next(&all, &used, &ends, &run) {
            used[k] = true;
            run.push(far);
        }
        run.reverse();
        while let Some((k, far)) = next(&all, &used, &ends, &run) {
            used[k] = true;
            run.push(far);
        }
        out.extend(longer(&run, size * PART));
    }
    out
}

/// The steps of a run as longer ones, each up to this long.
fn longer(run: &[P], most: f64) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut first: P = [0.0, 0.0];
    for w in run.windows(2) {
        let step = (w[0], w[1]);
        match out.last_mut() {
            Some(last) if dist(last.0, step.1) < most && turn(first, way(step)) < TURN => {
                last.1 = step.1;
            }
            _ => {
                first = way(step);
                out.push(step);
            }
        }
    }
    // What is left at the end goes to the step before: alone it can be shorter than a joint.
    if let [.., before, last] = out.as_mut_slice()
        && dist(last.0, last.1) * 2.0 < dist(before.0, before.1)
        && turn(way(*before), way(*last)) < 2.0 * TURN
    {
        before.1 = last.1;
        out.pop();
    }
    out
}

fn cell(p: P) -> [i64; 2] {
    p.map(|v| (v / SAME).round() as i64)
}

fn way((a, b): Line) -> P {
    [b[0] - a[0], b[1] - a[1]]
}

fn turn(a: P, b: P) -> f64 {
    let cross = a[0] * b[1] - a[1] * b[0];
    cross.atan2(a[0] * b[0] + a[1] * b[1]).abs()
}

/// The short step that goes on from the end of this run and turns least, and where it ends.
fn next(
    all: &[Line],
    used: &[bool],
    ends: &HashMap<[i64; 2], Vec<usize>>,
    run: &[P],
) -> Option<(usize, P)> {
    let &[.., before, at] = run else {
        return None;
    };
    let here = ends.get(&cell(at)).filter(|its| its.len() <= MOST)?;
    let on = |k: &usize| {
        let (a, b) = all[*k];
        let (near, far) = if cell(a) == cell(at) { (a, b) } else { (b, a) };
        let by = turn(way((before, at)), way((near, far)));
        (!used[*k] && by < TURN).then_some((*k, far, by))
    };
    let best = here.iter().filter_map(on);
    let best = best.min_by(|a, b| a.2.total_cmp(&b.2))?;
    Some((best.0, best.1))
}

#[cfg(test)]
mod tests {
    use super::super::heaps::Heap;
    use super::super::ovals::seen_aslant;
    use super::super::page::bounds;
    use super::*;
    use std::f64::consts::TAU;

    fn round(r: f64, many: u32) -> Vec<Line> {
        let at = |i: u32| {
            let t = f64::from(i) * TAU / f64::from(many);
            [r * t.cos(), r * t.sin()]
        };
        (0..many).map(|i| (at(i), at(i + 1))).collect()
    }

    #[test]
    fn fine_steps_become_coarse_and_the_curve_stays_whole() {
        for r in [5.0, 50.0] {
            let all = coarse(round(r, 512).into_iter(), 100.0);
            assert!((24..=150).contains(&all.len()), "{r}: {}", all.len());
            assert!(all.windows(2).all(|w| dist(w[0].1, w[1].0) < SAME));
            assert!(dist(all[0].0, all[all.len() - 1].1) < SAME);
        }
    }

    #[test]
    fn a_step_that_is_long_enough_stays_as_it_is() {
        let all = round(50.0, 32);
        assert_eq!(coarse(all.iter().copied(), 100.0).len(), 32);
        // A corner stays one, however short its sides are.
        let corner = [([0.0, 0.0], [1.0, 0.0]), ([1.0, 0.0], [1.0, 1.0])];
        assert_eq!(coarse(corner.into_iter(), 100.0).len(), 2);
    }

    /// A mark of ellipses around one middle, as a file with two digits has it, also on a page that is looked at so many times as large.
    #[test]
    fn ellipses_around_one_middle_are_no_picture_however_large_the_page_is() {
        let ovals = |middle: f64, by: f64| -> Vec<Line> {
            let one = |k: u32| {
                let r = 20.0 - 1.7 * f64::from(k);
                let at = move |p: P| {
                    let on = [middle + 1.3 * r * p[0], 30.0 + r * p[1]];
                    on.map(|v| (v * 100.0).round() / 100.0 * by)
                };
                round(1.0, 51).into_iter().map(move |(a, b)| (at(a), at(b)))
            };
            (0..8).flat_map(one).collect()
        };
        for by in [1.0, 16.0, 32.0] {
            let shape = |lines: Vec<Line>| Heap {
                bounds: bounds(&lines.iter().flat_map(|l| [l.0, l.1]).collect::<Vec<P>>()),
                lines,
                arcs: Vec::new(),
            };
            assert!(!seen_aslant(&shape(ovals(40.0, by))), "{by}");
            let two = [ovals(40.0, by), ovals(120.0, by)].concat();
            assert!(seen_aslant(&shape(two)), "{by}");
        }
    }
}
