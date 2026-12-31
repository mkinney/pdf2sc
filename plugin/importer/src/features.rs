//! The part in SolidCraft's design file: a sketch and a solid for each feature, whose places are formulas of the parameters,
//! so that the part follows when one is changed.
//! Provenance: original code; the fields are those of SolidCraft's design format (docs/plugins.md, crates/doc and
//! crates/sketch, v0.75.0).

use crate::formula::Formula;
use crate::model::{Curve, Extent, Feature, How, Spot};
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::steps::taper;
use serde_json::{Value, json};

/// mm: two ends that are one corner.
const SAME: f64 = 1e-6;

/// What goes into the design: its parameters and its features.
#[derive(Default)]
pub struct Written {
    pub params: Vec<Value>,
    pub features: Vec<Value>,
}

struct Writer<'a> {
    /// How each size is called in the design.
    names: &'a [Option<String>],
    /// The id that the next feature gets.
    next: u64,
    out: Written,
}

struct Sketch {
    points: Vec<Value>,
    at: Vec<[f64; 2]>,
    curves: Vec<Value>,
    constraints: Vec<Value>,
}

impl Sketch {
    fn point(&mut self, spot: &Spot, formula: &dyn Fn(&Formula) -> Option<String>) -> usize {
        let pos = [spot[0].value, spot[1].value];
        let same = |p: &[f64; 2]| (0..2).all(|k| (p[k] - pos[k]).abs() < SAME);
        if let Some(i) = self.at.iter().position(same) {
            return i;
        }
        let mut exprs = json!({});
        for (axis, n) in ["x", "y"].into_iter().zip(spot) {
            if let Some(text) = formula(n) {
                exprs[axis] = json!(text);
            }
        }
        let id = format!("p{}", self.points.len());
        self.points
            .push(json!({"id": id, "pos": pos, "fixed": true, "exprs": exprs}));
        self.at.push(pos);
        self.points.len() - 1
    }
}

impl Writer<'_> {
    fn formula(&self, n: &Formula) -> String {
        let name = |i: usize| self.names.get(i).cloned().flatten().unwrap_or_default();
        named(&n.text, name)
    }

    /// None for a number that goes by no size: it stays where it is.
    fn driven(&self, n: &Formula) -> Option<String> {
        sizes_in(&n.text).next().map(|_| self.formula(n))
    }

    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next - 1
    }

    fn sketch(&mut self, curves: &[Curve]) -> Value {
        let mut out = Sketch {
            points: vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})],
            at: vec![[0.0, 0.0]],
            curves: Vec::new(),
            constraints: Vec::new(),
        };
        for (i, curve) in curves.iter().enumerate() {
            let formula = |n: &Formula| self.driven(n);
            let mut point = |spot: &Spot| out.point(spot, &formula);
            let made = match curve {
                Curve::Line(p, q) => {
                    let (a, b) = (point(p), point(q));
                    json!({"id": format!("l{}", i + 1), "type": "line", "a": a, "b": b})
                }
                Curve::Arc {
                    centre,
                    from,
                    to,
                    clockwise,
                } => {
                    let (c, a, b) = (point(centre), point(from), point(to));
                    let id = format!("a{}", i + 1);
                    // An arc of the file runs counter-clockwise.
                    if *clockwise {
                        json!({"id": id, "type": "arc", "c": c, "a": b, "b": a, "reversed": true})
                    } else {
                        json!({"id": id, "type": "arc", "c": c, "a": a, "b": b})
                    }
                }
                Curve::Circle { centre, diameter } => {
                    let c = point(centre);
                    let name = format!("d{}", self.out.params.len() + 1);
                    self.out.params.push(json!({
                        "name": name, "expr": self.formula(diameter), "unit": "mm", "model": true,
                    }));
                    out.constraints.push(json!({
                        "id": format!("k{}", i + 1), "type": "diameter", "c": out.curves.len(),
                        "value": diameter.value, "param": name,
                    }));
                    json!({"id": format!("c{}", i + 1), "type": "circle", "c": c, "r": diameter.value / 2.0})
                }
            };
            out.curves.push(made);
        }
        json!({"points": out.points, "curves": out.curves, "constraints": out.constraints})
    }

    fn feature(&mut self, feature: &Feature, body: &str) {
        let name = ["YZ", "XZ", "XY"][feature.axis.min(2)];
        let plane = json!({"type": "origin", "name": name});
        let plane = match &feature.offset {
            None => plane,
            Some(far) => {
                json!({"type": "offset", "base": plane, "distance": self.formula(far)})
            }
        };
        let sketch = self.sketch(&feature.curves);
        let id = self.id();
        self.out.features.push(json!({
            "id": id, "name": format!("Sketch of {}", feature.name), "type": "sketch", "plane": plane, "sketch": sketch,
        }));
        let operation = match feature.how {
            How::New => "new_body",
            How::Keep => "intersect",
            How::Cut => "cut",
            How::Join => "join",
        };
        let mut solid = json!({
            "id": self.id(), "name": feature.name, "sketch": id, "profiles": {"type": "all"}, "operation": operation,
        });
        if feature.how == How::New {
            solid["targets"] = json!([]);
            solid["body_names"] = json!([body]);
        } else {
            solid["targets"] = json!([body]);
        }
        let extent = |distance: String, direction: &str| json!({"distance": distance, "convention": "total_distance", "direction": direction});
        match &feature.extent {
            Extent::Around { up } => {
                solid["type"] = json!("revolve");
                solid["axis"] = json!({"type": "world", "axis": if *up { "Z" } else { "X" }});
                solid["angle"] = json!("360 deg");
                solid["convention"] = json!("sketch_normal");
                solid["join_profile_arcs"] = json!(true);
                solid["join_profile_curves"] = json!(true);
            }
            Extent::Through => {
                solid["type"] = json!("extrude");
                // The file always has a distance; with `through_all` it says nothing.
                solid["extent"] = extent("1 mm".into(), "positive");
                solid["extent"]["through_all"] = json!(true);
            }
            Extent::Far {
                distance,
                negative,
                back,
                lean,
            } => {
                let way = if *negative { "negative" } else { "positive" };
                solid["type"] = json!("extrude");
                solid["extent"] = extent(self.formula(distance), way);
                if let Some(back) = back {
                    solid["extent"]["distance2"] = json!(self.formula(back));
                }
                if let Some(lean) = lean {
                    solid["extent"]["taper"] = json!(taper(*lean));
                }
            }
        }
        self.out.features.push(solid);
    }
}

/// `names`: how each size is called in the design. `first`: the id of the first feature.
pub fn written(features: &[Feature], names: &[Option<String>], body: &str, first: u64) -> Written {
    let mut writer = Writer {
        names,
        next: first,
        out: Written::default(),
    };
    for feature in features {
        writer.feature(feature, body);
    }
    writer.out
}
