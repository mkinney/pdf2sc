//! A view that is as wide as the page (#385). A frame has no sizes on it and stands around everything else: so a closed shape that
//! is measured from end to end is a view, when the sizes tie each shape inside that has one of its own to the shape around it.
//! Provenance: original code; plane geometry.

use super::Given;
use super::bridges::{join, root};
use super::closed::closed_shapes;
use super::heaps::Heap;
use super::page::{Arc, Bounds, Group, P, TOUCH, bounds, near, way_of};
use crate::file::Kind;

/// A share of the page: as wide as the frame of the sheet.
const WIDE: f64 = 0.9;
/// Points: so near a mark of a size is to a place of its shape.
const AT: f64 = 0.5;

/// Whether it is as wide as the page, and nothing shows that it is a view and not the frame.
pub fn may_be_frame(h: &Heap, sizes: &[Given], page: Bounds) -> bool {
    h.bounds[2] - h.bounds[0] >= WIDE * (page[2] - page[0]) && !is_view(h, sizes)
}

/// The two marks of a length, and along which way of the paper it runs.
fn length(s: &Given) -> Option<(usize, [P; 2])> {
    match s.points.as_slice() {
        &[p, q] => Some((way_of(p, q), [p, q])),
        _ => None,
    }
}

/// The arcs that carry the marks of a diameter or a radius.
fn carry<'a>(arcs: &'a [Arc], s: &'a Given) -> impl Iterator<Item = &'a Arc> {
    let is_round = matches!(s.kind, Kind::Diameter | Kind::Radius) && !s.points.is_empty();
    arcs.iter()
        .filter(move |c| is_round && s.points.iter().all(|p| c.carries(*p)))
}

fn is_view(h: &Heap, sizes: &[Given]) -> bool {
    let all = Group {
        lines: h.lines.clone(),
        arcs: h.arcs.clone(),
        ..Group::default()
    };
    // More lines than can be looked through say nothing.
    let Some(closed) = closed_shapes(&[&all]) else {
        return false;
    };
    // The lines of a size that hang on it can reach beyond it.
    let holds = |own: &Bounds, b: &Bounds| {
        (0..2).all(|k| own[k] - TOUCH < b[k] && b[k + 2] < own[k + 2] + TOUCH)
    };
    let around = |own: &&Bounds| closed.whole.iter().all(|b| holds(own, b));
    let Some(outer) = closed.whole.iter().find(around).copied() else {
        return false;
    };
    let inner: Vec<Bounds> = closed
        .whole
        .iter()
        .filter(|b| **b != outer)
        .copied()
        .collect();
    let shapes = Shapes::new(&closed.edges, &inner);
    shapes.is_measured(outer, sizes) && shapes.are_tied(sizes)
}

/// One shape of several: its places along x and along y where a size can have a mark, and its arcs.
struct Shape {
    places: [Vec<f64>; 2],
    arcs: Vec<Arc>,
}

impl Shape {
    fn has(&self, k: usize, at: f64) -> bool {
        self.places[k].iter().any(|v| near(*v, at, AT))
    }
}

/// The shape around the others, and then those inside of it.
struct Shapes(Vec<Shape>);

impl Shapes {
    /// `edges`: without the lines that close nothing, such as those that lead to a size, which are at the place of something else.
    fn new(edges: &Group, inner: &[Bounds]) -> Self {
        let whose = |b: Bounds| {
            let holds = |own: &Bounds| {
                (0..2).all(|k| own[k] - TOUCH < b[k] && b[k + 2] < own[k + 2] + TOUCH)
            };
            inner.iter().position(holds).map_or(0, |i| i + 1)
        };
        let empty = || Shape {
            places: [Vec::new(), Vec::new()],
            arcs: Vec::new(),
        };
        let mut all: Vec<Shape> = (0..=inner.len()).map(|_| empty()).collect();
        let mut add = |i: usize, spots: &[P]| {
            for (k, places) in all[i].places.iter_mut().enumerate() {
                places.extend(spots.iter().map(|p| p[k]));
            }
        };
        for l in &edges.lines {
            add(whose(bounds(&[l.0, l.1])), &[l.0, l.1]);
        }
        let arcs: Vec<(usize, Arc)> = edges
            .arcs
            .iter()
            .map(|c| (whose(bounds(&c.extremes())), *c))
            .collect();
        for (i, c) in &arcs {
            add(*i, &[c.extremes(), vec![c.centre]].concat());
        }
        for (i, c) in arcs {
            all[i].arcs.push(c);
        }
        Shapes(all)
    }

    /// Does a size begin or end at each of the two ends of the shape around the others, along x or along y?
    fn is_measured(&self, ends: Bounds, sizes: &[Given]) -> bool {
        let outer = &self.0[0];
        let at = |k: usize, end: f64| {
            sizes.iter().any(|s| {
                let long = length(s).filter(|(way, both)| {
                    *way == k && both.iter().all(|p| self.0.iter().any(|o| o.has(k, p[k])))
                });
                let long = long.is_some_and(|(_, both)| both.iter().any(|p| near(p[k], end, AT)));
                let round = |c: &Arc| c.extremes().iter().any(|p| near(p[k], end, AT));
                long || carry(&outer.arcs, s).any(round)
            })
        };
        (0..2).any(|k| at(k, ends[k]) && at(k, ends[k + 2]))
    }

    /// Is each shape inside that has a size of its own tied to the one around it, also by way of another one? A hole has its place on
    /// a plate. A view has none on the frame.
    fn are_tied(&self, sizes: &[Given]) -> bool {
        let n = self.0.len();
        let mut of: Vec<usize> = (0..n).collect();
        let mut own = vec![false; n];
        for s in sizes {
            for (own, shape) in own.iter_mut().zip(&self.0) {
                *own |= carry(&shape.arcs, s).next().is_some();
            }
            let Some((k, both)) = length(s) else {
                continue;
            };
            let [from, to] = both.map(|p| {
                let its = |i: &usize| self.0[*i].has(k, p[k]);
                (0..n).filter(its).collect::<Vec<_>>()
            });
            let mine: Vec<usize> = from.iter().filter(|i| to.contains(i)).copied().collect();
            if mine.is_empty() {
                // From one shape to another. What is in line with an end of it has its place with it.
                let all: Vec<usize> = from.iter().chain(&to).copied().collect();
                if !from.is_empty() && !to.is_empty() {
                    all.windows(2).for_each(|w| join(&mut of, w[0], w[1]));
                }
            } else if !mine.contains(&0) {
                mine.into_iter().for_each(|i| own[i] = true);
            }
        }
        (1..n).all(|i| !own[i] || root(&mut of, i) == root(&mut of, 0))
    }
}
