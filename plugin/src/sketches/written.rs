//! A view as a sketch of SolidCraft's design file: its places and curves, and its sizes as dimensions (#359). A size that drives the
//! sketch has a parameter of its own, whose formula is the name of the size, as in a finished part.
//! Provenance: original code; the fields are those of SolidCraft's design format (crates/sketch and crates/doc, v0.78.0).

use super::folded::Place;
use super::held::{Dim, Held, How};
use super::solve::{Curve, Rule, Shape};
use crate::CHECK;
use crate::build::page::{Arc, Line, P, dist};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// Points of the page: ends that are one corner. Files round their places, and an outline with gaps encloses nothing.
const CORNER: f64 = 0.1;
/// How a dimension that has to be looked at is called in Parameters. A name has no blanks and no signs.
const LOOK: &str = "check_this_";

/// How the sizes are called in the design, by their numbers in the file, and why some of them are not sure.
#[derive(Clone, Default)]
pub struct Called {
    pub names: Vec<Option<String>>,
    pub asked: BTreeMap<usize, Vec<String>>,
}

/// The lines of a view, on the way to a sketch.
pub struct Pen {
    place: Place,
    spots: Vec<P>,
    /// Which of them are in a square of the page as wide as `CORNER`.
    cells: BTreeMap<[i64; 2], Vec<usize>>,
    /// The lines that are there, by their ends.
    drawn: BTreeSet<[usize; 2]>,
    pub shape: Shape,
}

impl Pen {
    pub fn new(place: Place) -> Self {
        Pen {
            place,
            spots: Vec::new(),
            cells: BTreeMap::new(),
            drawn: BTreeSet::new(),
            shape: Shape::default(),
        }
    }

    fn spot(&mut self, p: P) -> usize {
        let [x, y] = p.map(|v| (v / CORNER).floor() as i64);
        let near = |v: i64| [v.saturating_sub(1), v, v.saturating_add(1)];
        let cells = near(x).into_iter().flat_map(|x| near(y).map(|y| [x, y]));
        let here = cells.filter_map(|c| self.cells.get(&c)).flatten();
        let there = here.filter(|i| dist(self.spots[**i], p) < CORNER).min();
        there.copied().unwrap_or_else(|| {
            self.cells.entry([x, y]).or_default().push(self.spots.len());
            self.spots.push(p);
            self.shape.spots.push(self.place.at(p));
            self.spots.len() - 1
        })
    }

    fn add(&mut self, curve: Curve, radius: f64) {
        self.shape.curves.push(curve);
        self.shape.radii.push(radius);
    }

    pub fn draw(&mut self, lines: &[Line], arcs: &[Arc]) {
        for (a, b) in lines {
            let (a, b) = (self.spot(*a), self.spot(*b));
            // The same edge once more is no other one.
            if a != b && self.drawn.insert([a.min(b), a.max(b)]) {
                self.add(Curve::Line(a, b), 0.0);
            }
        }
        for arc in arcs {
            let c = self.spot(arc.centre);
            let ends = arc.ends();
            // All of a circle but a gap that nobody sees is one too.
            if arc.whole() || arc.sweep > PI && dist(ends[0], ends[1]) < CORNER {
                self.add(Curve::Circle(c), arc.radius * self.place.by());
                continue;
            }
            // Where the sketch has y up and the page has it down the arc runs the other way round.
            let [mut a, mut b] = ends.map(|p| self.spot(p));
            if !self.place.is_same_way() {
                (a, b) = (b, a);
            }
            if a != b && a != c && b != c {
                self.add(Curve::Arc(c, a, b), 0.0);
            }
        }
    }
}

/// The number of a place in the sketch, whose first one is the origin.
fn at(spot: usize) -> usize {
    spot + 1
}

fn geometry(rule: Rule, shape: &Shape) -> Option<Value> {
    Some(match rule {
        Rule::Level(k, p, q) => {
            let ends = [Curve::Line(p, q), Curve::Line(q, p)];
            let name = ["vertical", "horizontal"][k];
            match shape.curves.iter().position(|c| ends.contains(c)) {
                Some(l) => json!({"type": name, "l": l}),
                None => json!({"type": format!("{name}_points"), "p": at(p), "q": at(q)}),
            }
        }
        Rule::On(p, c) => json!({"type": "point_on_curve", "p": at(p), "c": c}),
        Rule::Touch(a, b, _) => json!({"type": "tangent", "a": a, "b": b}),
        Rule::Equal(a, b) => json!({"type": "equal", "a": a, "b": b}),
        Rule::Parallel(a, b) => json!({"type": "parallel", "a": a, "b": b}),
        // An arc is closed by itself; the others are fixed places, or dimensions.
        _ => return None,
    })
}

fn measured(rule: Rule) -> Option<Value> {
    Some(match rule {
        Rule::Along(k, p, q) => {
            let name = ["distance_x", "distance_y"][k];
            json!({"type": name, "p": at(p), "q": at(q)})
        }
        Rule::Far(p, q) => json!({"type": "distance", "p": at(p), "q": at(q)}),
        Rule::Apart(p, l) => json!({"type": "point_line_distance", "p": at(p), "l": l}),
        Rule::Wide(c, true) => json!({"type": "diameter", "c": c}),
        Rule::Wide(c, false) => json!({"type": "radius", "c": c}),
        Rule::Turn(a, b, back) => json!({"type": "angle", "a": a, "b": b, "flip": back}),
        _ => return None,
    })
}

/// One dimension, and the parameter of its own that drives it. `n`: its number in the design.
fn dimension(dim: &Dim, n: usize, called: &Called) -> Option<(Value, Option<Value>)> {
    let mut out = measured(dim.tie.rule)?;
    out["id"] = json!(format!("k{n}"));
    out["text"] = json!(dim.tie.text);
    out["value"] = json!(dim.value);
    let asked = called.asked.get(&dim.size);
    match dim.how {
        How::Drives => {}
        How::Follows | How::Unknown => {
            out["driven"] = json!(true);
            if asked.is_some() {
                out["driven_param"] = json!(format!("{LOOK}d{n}"));
            }
            return Some((out, None));
        }
        How::Off { now, .. } => {
            out["driven"] = json!(true);
            out["value"] = json!(now);
            out["driven_param"] = json!(format!("{LOOK}d{n}"));
            return Some((out, None));
        }
    }
    let turn = matches!(dim.tie.rule, Rule::Turn(..));
    let (unit, value) = if turn {
        ("deg", dim.value.to_degrees())
    } else {
        ("mm", dim.value)
    };
    let name = called.names.get(dim.size).cloned().flatten();
    let look = if asked.is_some() { LOOK } else { "" };
    let own = format!("{look}d{n}");
    out["param"] = json!(own);
    let mut param = json!({
        "name": own, "expr": name.unwrap_or(format!("{value} {unit}")), "unit": unit, "model": true,
    });
    if let Some(why) = asked {
        param["comment"] = json!(format!("{CHECK}{}", crate::short(&why.join(" "), 600)));
    }
    Some((out, Some(param)))
}

/// The sketch, and the parameters of its dimensions. `edges`: how many of the first curves are edges; the others, which are
/// hidden, are only for construction. `n`: how many dimensions the design has already.
pub fn sketch(held: &Held, edges: usize, called: &Called, n: &mut usize) -> (Value, Vec<Value>) {
    let shape = &held.system.shape;
    let rules = || held.system.rules.iter().map(|r| r.0);
    let holds = |rule: Rule| matches!(rule, Rule::Hold(..));
    let stays: BTreeSet<(usize, usize)> = rules()
        .filter_map(|r| match r {
            Rule::Hold(k, p) => Some((p, k)),
            _ => None,
        })
        .collect();
    let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    for (i, p) in shape.spots.iter().enumerate() {
        let fixed = (0..2).all(|k| stays.contains(&(i, k)));
        points.push(json!({"id": format!("p{}", at(i)), "pos": p, "fixed": fixed}));
    }
    let mut constraints: Vec<Value> = rules()
        .filter(|r| !holds(*r))
        .filter_map(|r| geometry(r, shape))
        .collect();
    // A place that a size holds along one axis only: beside it stands a fixed one, and it stays level with that.
    for &(p, k) in stays.iter().filter(|(p, k)| !stays.contains(&(*p, 1 - k))) {
        let name = ["vertical_points", "horizontal_points"][k];
        constraints.push(json!({"type": name, "p": at(p), "q": points.len()}));
        points.push(
            json!({"id": format!("stays{}", points.len()), "pos": shape.spots[p], "fixed": true}),
        );
    }
    for (i, one) in constraints.iter_mut().enumerate() {
        one["id"] = json!(format!("g{}", i + 1));
    }
    let mut params = Vec::new();
    // A person can call a size d1 too.
    let is_taken = |n: usize| {
        let own = ["", LOOK].map(|look| format!("{look}d{n}"));
        called.names.iter().flatten().any(|name| own.contains(name))
    };
    for dim in &held.dims {
        *n += 1;
        while is_taken(*n) {
            *n += 1;
        }
        if let Some((one, param)) = dimension(dim, *n, called) {
            constraints.push(one);
            params.extend(param);
        }
    }
    let curve = |(i, c): (usize, &Curve)| {
        let mut out = match *c {
            Curve::Line(a, b) => json!({"type": "line", "a": at(a), "b": at(b)}),
            Curve::Circle(m) => json!({"type": "circle", "c": at(m), "r": shape.radii[i]}),
            Curve::Arc(m, a, b) => json!({"type": "arc", "c": at(m), "a": at(a), "b": at(b)}),
        };
        out["id"] = json!(format!("c{}", i + 1));
        out["construction"] = json!(i >= edges);
        out
    };
    let curves: Vec<Value> = shape.curves.iter().enumerate().map(curve).collect();
    let sketch = json!({"points": points, "curves": curves, "constraints": constraints});
    (sketch, params)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen() -> Pen {
        Pen::new(Place::flat([0.0, 0.0, 800.0, 600.0], 1.0))
    }

    /// Also from its other end, and when its places are rounded.
    #[test]
    fn the_same_edge_is_drawn_once() {
        let mut pen = pen();
        let (a, b) = ([100.0, 100.0], [200.0, 100.0]);
        pen.draw(&[(a, b), (b, a), ([100.02, 100.0], b)], &[]);
        assert_eq!(pen.shape.curves, [Curve::Line(0, 1)]);
    }

    #[test]
    fn a_circle_with_a_gap_that_nobody_sees_is_a_circle() {
        let arc = |gap: f64| Arc {
            centre: [300.0, 300.0],
            radius: 3.0,
            from: 0.0,
            sweep: 2.0 * PI - gap,
            id: 0,
            other: None,
        };
        let drawn = |gap: f64| {
            let mut pen = pen();
            pen.draw(&[], &[arc(gap)]);
            pen.shape.curves
        };
        // 0.09 points wide, and more than what counts as whole by its angle.
        assert!(!arc(0.03).whole());
        assert_eq!(drawn(0.03), [Curve::Circle(0)]);
        assert!(matches!(drawn(0.1)[..], [Curve::Arc(..)]));
    }
}
