//! A view whose sizes hold it (#359): which size drives the sketch, which only measures because the others say it already or because
//! it does not agree with the lines, and which places no size holds, so that they stay where they are drawn.
//! Provenance: original code.

use super::solve::{Curve, Rule, Shape, System, Work, miss};
use super::ties::{Finder, Size, Tie};
use crate::build::page::{P, bounds, dist};
use std::collections::BTreeSet;
use std::rc::Rc;

/// More places than this stay as they are drawn, and the sizes only measure them: to work them out would take too long.
pub const MOST: usize = 100;
/// The sine between two curves that touch.
const TOUCH: f64 = 0.03;
/// Radians: so far can an angle be from the lines.
pub const TURNED: f64 = 0.0175;
/// A share of the view: when the sizes move a place farther than that, they do not say what the lines show.
const MOVED: f64 = 0.03;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Drives,
    /// The others say it already, or no size moves the view.
    Follows,
    /// It says something else than the lines or than the others. What the sketch has, and what the others say when that is known to be
    /// something else than the size: mm or radians.
    Off {
        now: f64,
        others: Option<f64>,
    },
    /// It only measures, and to compare it with the others would take too much work.
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Dim {
    pub size: usize,
    /// mm or radians.
    pub value: f64,
    pub tie: Tie,
    pub how: How,
}

/// How exact the drawing is, in mm.
#[derive(Clone, Copy)]
pub struct Exact {
    /// A mark and its place.
    pub mark: f64,
    /// The two ends of a level line.
    pub level: f64,
    /// Rounded numbers: of a length, and of an angle in radians.
    pub slack: [f64; 2],
}

pub struct Held {
    pub system: System,
    pub dims: Vec<Dim>,
    /// Places that stay because no size holds them. The corner that the sketch hangs on is not counted.
    pub loose: usize,
    /// The sizes that have no two places here, or do not fit its scale.
    pub untied: Vec<usize>,
    /// Most sizes say something else than the lines, so that the view has another scale: then it has none of them.
    pub other_scale: bool,
    /// The sizes of such a view: they are no dimensions.
    pub gone: Vec<Dim>,
    /// No size moves it, so its sizes were not compared with each other yet (agree.rs).
    pub stays: bool,
}

/// What a drawing in lines says by itself: level, upright, and curves that meet and touch.
pub fn rules(shape: &Shape, exact: Exact) -> Vec<Rule> {
    let s = &shape.spots;
    let mut out = Vec::new();
    for curve in &shape.curves {
        if let Curve::Line(a, b) = *curve {
            let by = [0, 1].map(|k| (s[a][k] - s[b][k]).abs());
            let flat = |k: &usize| by[*k] < exact.level && by[*k] < 0.02 * by[1 - k];
            out.extend((0..2).find(flat).map(|k| Rule::Level(k, a, b)));
        }
    }
    let curves = || shape.curves.iter().enumerate();
    let ends: BTreeSet<usize> = curves()
        .filter(|(_, c)| !matches!(c, Curve::Circle(_)))
        .flat_map(|(_, c)| places(c))
        .collect();
    let arcs = curves().filter(|(_, c)| matches!(c, Curve::Arc(..)));
    out.extend(arcs.map(|(i, _)| Rule::Closed(i)));
    // An edge that ends on another one.
    for (i, c) in curves() {
        let Curve::Line(a, b) = *c else { continue };
        let long = dist(s[a], s[b]);
        let on = |p: &usize| {
            let off = shape.off(s[*p], i).is_some_and(|o| o.abs() < exact.level);
            off && dist(s[*p], s[a]).max(dist(s[*p], s[b])) < long && !places(c).contains(p)
        };
        out.extend(ends.iter().copied().filter(on).map(|p| Rule::On(p, i)));
    }
    for (i, c) in curves() {
        let Curve::Arc(_, a, b) = *c else { continue };
        for at in [a, b] {
            let meets = |(k, o): &(usize, &Curve)| match **o {
                Curve::Line(p, q) => p == at || q == at,
                Curve::Arc(_, p, q) => *k > i && (p == at || q == at),
                Curve::Circle(_) => false,
            };
            let touch = curves()
                .filter(meets)
                .map(|(k, _)| Rule::Touch(i, k, at))
                .filter(|r| shape.measure(*r).is_some_and(|sine| sine.abs() < TOUCH));
            out.extend(touch);
        }
    }
    out
}

pub fn places(curve: &Curve) -> Vec<usize> {
    match *curve {
        Curve::Line(a, b) => vec![a, b],
        Curve::Circle(m) => vec![m],
        Curve::Arc(m, a, b) => vec![m, a, b],
    }
}

/// SolidCraft cannot solve an arc whose three places stay and whose ends are not as far from its middle, be it by a rounded
/// number. A middle that no other curve uses goes to the next place that is as far from both.
fn round_off(shape: &mut Shape) {
    let used: Vec<usize> = shape.curves.iter().flat_map(places).collect();
    for curve in &shape.curves {
        let Curve::Arc(m, a, b) = *curve else {
            continue;
        };
        let [c, a, b] = [m, a, b].map(|p| shape.spots[p]);
        let long = dist(a, b);
        if long > 0.0 && used.iter().filter(|p| **p == m).count() == 1 {
            let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            let off = (0..2).map(|k| (c[k] - (a[k] + b[k]) / 2.0) * way[k]);
            let off: f64 = off.sum();
            shape.spots[m] = [c[0] - off * way[0], c[1] - off * way[1]];
        }
    }
}

/// Whether a size is what the lines have. `turned`: so far can an angle be from them.
pub fn same(
    rule: Rule,
    is: f64,
    wanted: f64,
    turned: f64,
    fits: &dyn Fn(f64, f64) -> bool,
) -> bool {
    match rule {
        Rule::Turn(..) => miss(rule, is, wanted).abs() < turned,
        _ => fits(is, wanted),
    }
}

fn is_straight(rule: Rule) -> bool {
    matches!(
        rule,
        Rule::Level(..) | Rule::Along(..) | Rule::Hold(..) | Rule::Equal(..)
    )
}

/// Takes the rule when it says something new and the places can follow it.
pub fn take(system: &mut System, rule: Rule, wanted: f64) -> bool {
    if is_straight(rule) {
        return system.add(rule, wanted);
    }
    tried(system, rule, wanted)
}

/// Only where all rules hold it is seen whether a bent one says something new.
pub fn tried(system: &mut System, rule: Rule, wanted: f64) -> bool {
    let Some(mut with) = system.copy() else {
        return false;
    };
    if with.settle() && with.add(rule, wanted) && with.settle() {
        *system = with;
        return true;
    }
    false
}

impl Held {
    /// All places stay, and the sizes only measure.
    pub fn still(mut shape: Shape, mut dims: Vec<Dim>, untied: Vec<usize>) -> Self {
        round_off(&mut shape);
        let mut system = System::new(shape);
        for p in 0..system.shape.spots.len() {
            for k in 0..2 {
                system.rules.push((Rule::Hold(k, p), 0.0));
            }
        }
        for dim in dims.iter_mut().filter(|d| d.how == How::Drives) {
            dim.how = How::Follows;
        }
        Held {
            loose: system.shape.spots.len(),
            system,
            dims,
            untied,
            other_scale: false,
            gone: Vec::new(),
            stays: true,
        }
    }

    /// `outline`: how many of the first places belong to the edges. `fits`: whether a length in mm is so long as the lines say.
    /// `sizes`: those that are to drive first come first. `work`: when it is over, the view stays as it is drawn, because few places
    /// can have thousands of lines between them.
    pub fn new(
        shape: Shape,
        outline: usize,
        sizes: &[Size],
        exact: Exact,
        fits: &dyn Fn(f64, f64) -> bool,
        work: &Rc<Work>,
    ) -> Self {
        let drawn = shape.clone();
        let mut system = System::within(shape, work.clone());
        let low = |i: &usize| drawn.spots[*i][0] + drawn.spots[*i][1];
        let corner = (0..outline).min_by(|a, b| low(a).total_cmp(&low(b)));
        if let Some(corner) = corner {
            for (k, is) in drawn.spots[corner].into_iter().enumerate() {
                system.add(Rule::Hold(k, corner), is);
            }
        }
        let few = drawn.spots.len() <= MOST;
        if few {
            for rule in rules(&drawn, exact) {
                take(&mut system, rule, 0.0);
            }
        }
        let mut ties = Finder {
            system: &mut system,
            outline,
            off: exact.mark,
        };
        let (mut dims, mut untied) = (Vec::new(), Vec::new());
        for s in sizes {
            match ties.tie(s) {
                Some(tie) => dims.push((s, tie)),
                None => untied.push(s.size),
            }
        }
        // The places that the rounds got for their sizes are there now too.
        let before = system.shape.clone();
        let is = |shape: &Shape, tie: &Tie| shape.measure(tie.rule).unwrap_or_default().abs();
        let mut dims: Vec<Dim> = dims
            .into_iter()
            .map(|(s, tie)| {
                let drawn = is(&before, &tie);
                let how = if same(tie.rule, drawn, s.value, TURNED, fits) {
                    How::Drives
                } else {
                    How::Off {
                        now: drawn,
                        others: None,
                    }
                };
                Dim {
                    size: s.size,
                    value: s.value,
                    tie,
                    how,
                }
            })
            .collect();
        let off = dims.iter().filter(|d| d.how != How::Drives).count();
        if 2 * off > dims.len() {
            untied.extend(dims.iter().map(|d| d.size));
            let mut out = Held::still(before, Vec::new(), untied);
            out.other_scale = true;
            // Their lines say nothing here. The sizes can contradict each other all the same.
            dims.iter_mut().for_each(|d| d.how = How::Follows);
            out.gone = dims;
            return out;
        }
        if !few {
            return Held::still(before, dims, untied);
        }
        for dim in dims.iter_mut().filter(|d| d.how == How::Drives) {
            for with in &dim.tie.with {
                take(&mut system, *with, 0.0);
            }
            let side = before.measure(dim.tie.rule).unwrap_or(1.0).signum();
            if !take(&mut system, dim.tie.rule, dim.value * side) {
                dim.how = How::Follows;
            }
        }
        let b = bounds(&before.spots);
        let room = MOVED * (b[2] - b[0]).max(b[3] - b[1]) + 2.0 * exact.mark;
        let moved = |now: &[P]| {
            now.iter()
                .zip(&before.spots)
                .any(|(a, b)| dist(*a, *b) > room)
        };
        if !system.settle() || moved(&system.shape.spots) {
            return Held::still(before, dims, untied);
        }
        // When the view stays after all, its sizes are compared with the lines as they are drawn.
        let as_drawn = dims.clone();
        for dim in &mut dims {
            let now = is(&system.shape, &dim.tie);
            let turn = matches!(dim.tie.rule, Rule::Turn(..));
            let far = miss(dim.tie.rule, now, dim.value).abs();
            if dim.how == How::Follows && far > 2.0 * exact.slack[usize::from(turn)] + 1e-6 {
                dim.how = How::Off { now, others: None };
            }
        }
        let loose = hold_the_rest(&mut system, &before.spots, exact.level);
        let Some(loose) = loose.filter(|_| !work.is_over()) else {
            return Held::still(before, as_drawn, untied);
        };
        Held {
            system,
            dims,
            loose,
            untied,
            other_scale: false,
            gone: Vec::new(),
            stays: false,
        }
    }
}

/// What no size gives: a place that is drawn level with one that is held follows it, as in a finished part, and what is left
/// stays where it is. How many places that are, with the rounds whose width nothing says. None when the places do not come together.
fn hold_the_rest(system: &mut System, drawn: &[P], level: f64) -> Option<usize> {
    let all = || -> Vec<(usize, usize)> {
        let all = (0..drawn.len()).flat_map(|p| [(0, p), (1, p)]);
        all.collect()
    };
    // What is held stays so: only at the end all of them are looked at again.
    let (mut left, mut is_all, mut held) = (all(), true, 0);
    loop {
        left.retain(|(k, p)| system.is_new(Rule::Hold(*k, *p)));
        let Some(&(_, first)) = left.first() else {
            if is_all {
                break;
            }
            (left, is_all) = (all(), true);
            continue;
        };
        is_all = false;
        let mut followed = false;
        for &(k, p) in &left {
            let next = |q: &usize| {
                let beside = (drawn[*q][k] - drawn[p][k]).abs() < level;
                beside && *q != p && !left.contains(&(k, *q))
            };
            if let Some(q) = (0..drawn.len()).find(next) {
                followed |= system.add(Rule::Level(k, q, p), 0.0);
            }
        }
        if !followed {
            for k in 0..2 {
                system.add(Rule::Hold(k, first), system.shape.spots[first][k]);
            }
            held += 1;
        } else if !system.settle() {
            return None;
        }
    }
    let circles = 0..system.shape.curves.len();
    let open = circles.filter(|c| {
        matches!(system.shape.curves[*c], Curve::Circle(_)) && system.is_new(Rule::Wide(*c, false))
    });
    Some(held + open.count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixed_arc_has_its_middle_as_far_from_both_ends() {
        let off = [0.02, 0.01];
        let mut shape = Shape {
            spots: vec![off, [10.0, 0.0], [0.0, 10.0]],
            curves: vec![Curve::Arc(0, 1, 2)],
            radii: vec![0.0],
        };
        round_off(&mut shape);
        let [c, a, b] = [0, 1, 2].map(|i| shape.spots[i]);
        assert!((dist(c, a) - dist(c, b)).abs() < 1e-9);
        assert!(dist(c, off) < 0.02);
        // A middle that belongs to an edge too stays.
        shape.curves.push(Curve::Line(0, 1));
        shape.radii.push(0.0);
        shape.spots[0] = off;
        round_off(&mut shape);
        assert_eq!(shape.spots[0], off);
    }
}
