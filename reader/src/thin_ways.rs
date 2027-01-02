//! The lines of a sheet that a row of drawn letters can stand at (#492): the slanted ways in which they run, and whether one is beside a box.
//! Provenance: original code; plane geometry.

use crate::shapes::{Point, distance};
use std::f64::consts::{FRAC_PI_2, PI};

/// Radians: a line that is less slanted is level or upright, and two that differ less run the same way.
const SLANTED: f64 = 0.03;
const SAME_WAY: f64 = 0.01;
/// So many slanted ways are looked at, those of the longest lines.
const WAYS: usize = 24;
/// Points: a shorter slanted line can be one of a letter.
const LONG: f64 = 12.0;

/// How a line runs, from -90° to 90°.
fn way([a, b]: [Point; 2]) -> f64 {
    let way = (b[1] - a[1]).atan2(b[0] - a[0]);
    (way + FRAC_PI_2).rem_euclid(PI) - FRAC_PI_2
}

fn is_slanted(way: f64) -> bool {
    let off = way.abs();
    off > SLANTED && off < FRAC_PI_2 - SLANTED
}

/// The slanted ways of the lines of the page, each with its lines.
pub(crate) fn slanted(others: &[Vec<Point>]) -> Vec<(f64, Vec<[Point; 2]>)> {
    let mut all: Vec<[Point; 2]> = (others.iter())
        .filter_map(|l| <[Point; 2]>::try_from(l.as_slice()).ok())
        .filter(|l| is_slanted(way(*l)) && distance(l[0], l[1]) > LONG)
        .collect();
    let long = |l: &[Point; 2]| distance(l[0], l[1]);
    all.sort_by(|a, b| long(b).total_cmp(&long(a)));
    let mut out: Vec<(f64, Vec<[Point; 2]>)> = Vec::new();
    for line in all {
        let own = way(line);
        let known = out.iter().position(|(w, _)| (w - own).abs() < SAME_WAY);
        if let Some(k) = known {
            out[k].1.push(line);
        } else if out.len() < WAYS {
            out.push((own, vec![line]));
        }
    }
    out
}

/// Does this line come as near to a box as this?
pub(crate) fn is_beside(area: &[f64; 4], line: &[Point], room: f64) -> bool {
    line.windows(2).any(|ends| {
        // Cut off what lies outside of the box: what is left of the line is in it.
        let (mut from, mut to) = (0.0_f64, 1.0_f64);
        for k in 0..2 {
            let (start, step) = (ends[0][k], ends[1][k] - ends[0][k]);
            let (low, high) = (area[k] - room, area[k + 2] + room);
            if step.abs() < 1e-9 {
                if start < low || start > high {
                    return false;
                }
            } else {
                let [a, b] = [(low - start) / step, (high - start) / step];
                from = from.max(a.min(b));
                to = to.min(a.max(b));
            }
        }
        from <= to
    })
}
