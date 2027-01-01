//! The commands for SolidCraft: ordinary sketches and features, whose places and lengths are formulas of the
//! parameters. `{3}` stands for the parameter of size 3, `@sketch` for the sketch that was made last,
//! `@body` for the name of the part.
//! Provenance: original code against SolidCraft's commands (docs/commands, v0.68.0).

use super::corners::{Side, Spot, on_axis};
use super::num::{Num, named};
use super::page::Role;
use super::places::NO_SIZE;
use super::sides::toward;
use super::tolerances::{CURVE, DIMENSION, Held, Owned, Owns, TOLERANCE, tolerance};
use super::{Given, Res};
use crate::file::Kind;
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const SKETCH: &str = "@sketch";
pub const BODY: &str = "@body";
/// The taper of a cut whose sides lean inwards by half a right angle.
pub const HALF_RIGHT: &str = "-45 deg";

/// How far a cut goes, on the axis that its view looks along.
#[derive(Clone, PartialEq, Debug)]
pub enum Cut {
    Between([Num; 2]),
    /// Through all of the part, which lies there.
    Through([Num; 2]),
    /// From the face `top` so deep into the part, away from the eye; and from there on out to `end`.
    Blind {
        top: Num,
        depth: Num,
        sign: f64,
        end: Num,
    },
    /// From the floor `top` of a hole so deep, down to nothing: the point of a drill. `angle`: the size that says how wide open it is.
    Tip {
        top: Num,
        long: Num,
        angle: usize,
        sign: f64,
    },
    /// From the face `top` so deep, and narrower by as much on each side: the chamfer around the mouth of a hole.
    Mouth {
        top: Num,
        leg: Num,
        sign: f64,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum How {
    New,
    /// Keeps what both have.
    Keep,
    Cut,
    /// Adds to the part.
    Join,
}

impl How {
    fn operation(self) -> &'static str {
        match self {
            How::New => "new",
            How::Keep => "intersect",
            How::Cut => "cut",
            How::Join => "join",
        }
    }
}

/// One call to SolidCraft.
pub type Step = (String, Value);

#[derive(Default)]
pub struct Script {
    pub steps: Vec<Step>,
    /// The tolerances of the lengths and of the diameters, by the number of the size.
    lengths: Owns,
    diameters: Owns,
    /// The sizes that have theirs on a dimension.
    pub tolerated: BTreeSet<usize>,
}

/// SolidCraft's plane across an axis, and the axes and signs of its sketch.
pub fn plane(axis: usize) -> (&'static str, [(usize, f64); 2]) {
    match axis {
        0 => ("YZ", [(1, 1.0), (2, 1.0)]),
        1 => ("XZ", [(0, 1.0), (2, -1.0)]),
        _ => ("XY", [(0, 1.0), (1, 1.0)]),
    }
}

/// A place in a sketch. A place without a formula would not hold by itself, so the only one that can be
/// without one, the middle of all, is the sketch's own origin.
fn point(at: &Spot) -> Value {
    if at.iter().all(|n| n.is_plain() && n.value == 0.0) {
        return json!("origin");
    }
    json!([at[0].text(), at[1].text()])
}

impl Script {
    pub fn new(sizes: &[Given]) -> Self {
        let of = |kind: Kind| {
            let mine = sizes.iter().filter(|s| s.kind == kind);
            let owned = |s: &Given| {
                let (long, own, general) = (s.value, s.own.clone()?, s.general);
                Some((s.size, Owned { long, own, general }))
            };
            mine.filter_map(owned).collect()
        };
        Script {
            lengths: of(Kind::Length),
            diameters: of(Kind::Diameter),
            ..Script::default()
        }
    }

    fn add(&mut self, command: &str, args: Value) {
        self.steps.push((command.into(), args));
    }

    /// Lines that follow each other are one call: SolidCraft gives a plugin only so many.
    fn curves(&mut self, sides: &[Side]) {
        let held = Held::new(sides, &self.lengths, &self.tolerated);
        let place = |i: usize, at: &Spot| held.point(i, at).unwrap_or_else(|| point(at));
        let mut path: Vec<Value> = Vec::new();
        for (i, side) in sides.iter().enumerate() {
            if let Side::Line(p, q) = side {
                if path.is_empty() {
                    path.push(point(p));
                }
                path.push(place(i, q));
                continue;
            }
            self.line(&mut path);
            match side {
                Side::Arc(centre, p, q, clockwise) => self.add(
                    "sketch.arc.center_point",
                    json!({"center": point(centre), "start": point(p), "end": point(q), "clockwise": clockwise}),
                ),
                Side::Circle(centre, radius) => {
                    let wide = radius.times(2.0);
                    self.add(
                        "sketch.circle.center",
                        json!({"center": place(i, centre), "diameter": wide.text()}),
                    );
                    let own = wide.only().and_then(|s| Some((s, &self.diameters.get(&s)?.own)));
                    if let Some((size, own)) = own {
                        self.steps.push(tolerance(size, own));
                        self.tolerated.insert(size);
                    }
                }
                Side::Line(..) => {}
            }
        }
        self.line(&mut path);
        let (steps, sizes) = held.steps(sides, &self.lengths);
        self.steps.extend(steps);
        self.tolerated.extend(sizes);
    }

    fn line(&mut self, path: &mut Vec<Value>) {
        if path.len() > 1 {
            let points = std::mem::take(path);
            self.add("sketch.line", json!({"points": points, "infer": false}));
        }
    }

    fn sketch(&mut self, plane: &str, offset: &Num, sides: &[Side], name: &str) {
        let mut args = json!({"plane": plane, "name": format!("{BODY}, {name}")});
        if !offset.is_plain() || offset.value != 0.0 {
            args["offset"] = json!(offset.text());
        }
        self.add("sketch.create", args);
        self.curves(sides);
        self.add("sketch.finish", json!({}));
    }

    /// A body, a cut or a common part with these sides, which are given in the paper's directions of a view.
    pub fn extrude(&mut self, role: Role, sides: &[Side], cut: &Cut, how: How, name: &str) {
        let (plane, axes) = plane(toward(role).0);
        let turn = |at: &Spot| -> Spot {
            let true_places = [on_axis(role, 0, &at[0]), on_axis(role, 1, &at[1])];
            axes.map(|(axis, sign)| {
                let mine = &true_places[usize::from(true_places[0].0 != axis)];
                mine.1.times(sign)
            })
        };
        // Whether the paper's way round is the other one in the sketch.
        let unit = |x: f64, y: f64| turn(&[Num::plain(x), Num::plain(y)]).map(|n| n.value);
        let (right, up) = (unit(1.0, 0.0), unit(0.0, 1.0));
        let mirrored = right[0] * up[1] - right[1] * up[0] < 0.0;
        let sides: Vec<Side> = sides
            .iter()
            .map(|s| match s {
                Side::Line(p, q) => Side::Line(turn(p), turn(q)),
                Side::Arc(c, p, q, clockwise) => {
                    Side::Arc(turn(c), turn(p), turn(q), *clockwise != mirrored)
                }
                Side::Circle(c, r) => Side::Circle(turn(c), r.clone()),
            })
            .collect();
        let (offset, mut args) = match cut {
            Cut::Between([low, high]) => (low, json!({"distance": high.sub(low).text()})),
            Cut::Through([low, _]) => (low, json!({"through_all": true})),
            Cut::Blind {
                top,
                depth,
                sign,
                end,
            } => {
                let away = if *sign > 0.0 { "negative" } else { "positive" };
                let mut args = json!({"distance": depth.text(), "direction": away});
                if (end.value - top.value).abs() > super::places::AGREE {
                    args["distance2"] = json!(end.sub(top).times(*sign).text());
                }
                (top, args)
            }
            Cut::Tip {
                top,
                long,
                angle,
                sign,
            } => {
                let away = if *sign > 0.0 { "negative" } else { "positive" };
                let taper = format!("-({{{angle}}} / 2)");
                (
                    top,
                    json!({"distance": long.text(), "direction": away, "taper": taper}),
                )
            }
            Cut::Mouth { top, leg, sign } => {
                let away = if *sign > 0.0 { "negative" } else { "positive" };
                (
                    top,
                    json!({"distance": leg.text(), "direction": away, "taper": HALF_RIGHT}),
                )
            }
        };
        self.sketch(plane, offset, &sides, name);
        self.feature("solid.extrude", &mut args, how, name);
    }

    /// Turns sides, given along the axis and away from it, once around the axis X. They are drawn in the plane of the front
    /// view, above the axis.
    pub fn revolve(&mut self, sides: &[Side], how: How, name: &str) {
        let (plane, [_, (_, up)]) = plane(toward(Role::Front).0);
        let turn = |p: &Spot| [p[0].clone(), p[1].times(up)];
        let sides: Vec<Side> = sides
            .iter()
            .map(|s| match s {
                Side::Line(p, q) => Side::Line(turn(p), turn(q)),
                Side::Arc(c, p, q, way) => Side::Arc(turn(c), turn(p), turn(q), *way != (up < 0.0)),
                Side::Circle(c, r) => Side::Circle(turn(c), r.clone()),
            })
            .collect();
        self.sketch(plane, &Num::zero(), &sides, name);
        self.feature("solid.revolve", &mut json!({"axis": "X"}), how, name);
    }

    fn feature(&mut self, command: &str, args: &mut Value, how: How, name: &str) {
        args["sketch"] = json!(SKETCH);
        args["name"] = json!(format!("{BODY}, {name}"));
        args["operation"] = json!(how.operation());
        if how == How::New {
            args["body_name"] = json!(BODY);
        } else {
            args["targets"] = json!([BODY]);
        }
        self.add(command, args.take());
    }
}

/// What SolidCraft made last: its own names for what later steps speak of.
#[derive(Default)]
pub struct Made {
    pub body: String,
    sketch: Value,
    curves: Vec<String>,
    dimension: Option<String>,
}

impl Made {
    /// Takes the names from the reply to a step.
    pub fn take(&mut self, command: &str, reply: &Value) {
        if command == "sketch.create" {
            self.sketch = reply.get("sketch").cloned().unwrap_or(Value::Null);
            self.curves.clear();
        }
        let ids = |v: Option<&Value>| -> Vec<String> {
            let all = v.and_then(Value::as_array).into_iter().flatten();
            all.filter_map(Value::as_str).map(String::from).collect()
        };
        self.curves.extend(ids(reply.get("curves")));
        // Never the dimension from before: the tolerance would stand at another size.
        if command != TOLERANCE {
            let made = reply.get("created").and_then(|c| c.get("dimensions"));
            self.dimension = ids(made).pop();
        }
    }

    /// `@curve 3.end` in the names of SolidCraft. For a curve that is not there: a name that it refuses.
    fn curve(&self, text: &str) -> Option<String> {
        let (i, end) = text.strip_prefix(CURVE)?.split_once('.')?;
        let id = self.curves.get(i.parse::<usize>().ok()?);
        Some(format!("{}.{end}", id.map_or("none", String::as_str)))
    }
}

/// The arguments of a step with the true names in them.
pub fn filled(args: &Value, name: &dyn Fn(usize) -> String, made: &Made) -> Value {
    match args {
        Value::String(text) if text == SKETCH => made.sketch.clone(),
        Value::String(text) if text == DIMENSION => json!(made.dimension),
        Value::String(text) => match (text.strip_prefix(BODY), made.curve(text)) {
            (Some(rest), _) => json!(format!("{}{rest}", made.body)),
            (_, Some(id)) => json!(id),
            _ => json!(named(text, name)),
        },
        Value::Array(all) => all.iter().map(|v| filled(v, name, made)).collect(),
        Value::Object(all) => all
            .iter()
            .map(|(k, v)| (k.clone(), filled(v, name, made)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

/// A hole from end to end of the part. It goes through wherever it begins, such as in a slanted face, whose height there no size
/// gives (#373). Another reason why it is not known where that is stays one.
pub fn from_anywhere(face: Res<[Num; 2]>, ends: [Num; 2]) -> Res<Cut> {
    match face {
        Err(why) if why.rule != NO_SIZE => Err(why),
        _ => Ok(Cut::Through(ends)),
    }
}
