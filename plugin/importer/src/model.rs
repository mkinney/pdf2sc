//! The steps of a plan as sketches and features: from these the design is written (features.rs), and what the part has to
//! look like is worked out (solid.rs).
//! Provenance: original code; the steps are those of `plugin/src/build/steps.rs` of this repository.

use crate::formula::Formula;
use pdf2sc_plugin::build::steps::{BODY, Step};
use serde_json::Value;

/// A place in a sketch.
pub type Spot = [Formula; 2];

#[derive(Clone, Debug)]
pub enum Curve {
    Line(Spot, Spot),
    Arc {
        centre: Spot,
        from: Spot,
        to: Spot,
        clockwise: bool,
    },
    Circle {
        centre: Spot,
        diameter: Formula,
    },
}

#[derive(Clone, Debug)]
pub enum Extent {
    /// Through everything on the positive side of the sketch.
    Through,
    /// So far to the positive or the negative side, and so far to the other one.
    Far {
        distance: Formula,
        negative: bool,
        back: Option<Formula>,
        /// Its sides lean inwards by so many degrees: half a right angle around a mouth, or half of the point of a drill.
        lean: Option<Formula>,
    },
    /// Once around the axis X, or around Z when the part stands `up` (stands.rs).
    Around { up: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    New,
    Keep,
    Cut,
    Join,
}

/// A sketch and what is made from it.
#[derive(Clone, Debug)]
pub struct Feature {
    /// What it is on the part: `hole 1`.
    pub name: String,
    /// The axis that the plane of the sketch stands across: 0 is YZ, 1 is XZ, 2 is XY.
    pub axis: usize,
    pub offset: Option<Formula>,
    pub curves: Vec<Curve>,
    pub extent: Extent,
    pub how: How,
}

struct Reader<'a> {
    sizes: &'a [f64],
}

impl Reader<'_> {
    fn formula(&self, v: Option<&Value>) -> Option<Formula> {
        Formula::new(v?.as_str()?, self.sizes)
    }

    fn spot(&self, v: Option<&Value>) -> Option<Spot> {
        let v = v?;
        if v.as_str() == Some("origin") {
            let zero = Formula::new("0 mm", &[])?;
            return Some([zero.clone(), zero]);
        }
        Some([self.formula(v.get(0))?, self.formula(v.get(1))?])
    }

    fn curves(&self, command: &str, args: &Value) -> Option<Vec<Curve>> {
        let spot = |key: &str| self.spot(args.get(key));
        Some(match command {
            "sketch.line" => {
                let points = args.get("points")?.as_array()?.iter();
                let points: Option<Vec<Spot>> = points.map(|p| self.spot(Some(p))).collect();
                let line = |two: &[Spot]| Curve::Line(two[0].clone(), two[1].clone());
                points?.windows(2).map(line).collect()
            }
            "sketch.arc.center_point" => vec![Curve::Arc {
                centre: spot("center")?,
                from: spot("start")?,
                to: spot("end")?,
                clockwise: args.get("clockwise")?.as_bool()?,
            }],
            "sketch.circle.center" => vec![Curve::Circle {
                centre: spot("center")?,
                diameter: self.formula(args.get("diameter"))?,
            }],
            _ => return None,
        })
    }

    fn extent(&self, command: &str, args: &Value) -> Option<Extent> {
        if command == "solid.revolve" {
            return (args.get("axis")? == "X").then_some(Extent::Around { up: false });
        }
        if args.get("through_all").is_some_and(|t| t == true) {
            return Some(Extent::Through);
        }
        let back = args.get("distance2");
        // Any other taper is not known here, and one for two ways would have to say for which.
        let lean = match args.get("taper") {
            None => None,
            some => {
                let by = self.formula(some).filter(|_| back.is_none())?;
                Some(by)
                    .filter(|by| -89.0 < by.value && by.value < -1.0)?
                    .into()
            }
        };
        Some(Extent::Far {
            lean,
            distance: self.formula(args.get("distance"))?,
            negative: args.get("direction").is_some_and(|d| d == "negative"),
            back: match back {
                Some(_) => Some(self.formula(back)?),
                None => None,
            },
        })
    }
}

/// The features of a plan. `sizes`: how large each size is, in mm or degrees. None when a step is of a kind that is not known
/// here: then nothing is built.
pub fn features(steps: &[Step], sizes: &[f64]) -> Option<Vec<Feature>> {
    let read = Reader { sizes };
    let mut out: Vec<Feature> = Vec::new();
    // The plane, its offset and the curves of the sketch that is open or was made last.
    let mut sketch: Option<(usize, Option<Formula>, Vec<Curve>)> = None;
    for (command, args) in steps {
        match command.as_str() {
            "sketch.create" => {
                let axis = match args.get("plane")?.as_str()? {
                    "YZ" => 0,
                    "XZ" => 1,
                    "XY" => 2,
                    _ => return None,
                };
                let offset = match args.get("offset") {
                    None => None,
                    some => Some(read.formula(some)?),
                };
                sketch = Some((axis, offset, Vec::new()));
            }
            "sketch.finish" => {}
            "solid.extrude" | "solid.revolve" => {
                let (axis, offset, curves) = sketch.take()?;
                let name = args.get("name")?.as_str()?;
                let name = name.strip_prefix(BODY).unwrap_or(name);
                let how = match args.get("operation")?.as_str()? {
                    "new" => How::New,
                    "intersect" => How::Keep,
                    "cut" => How::Cut,
                    "join" => How::Join,
                    _ => return None,
                };
                // One body, and it is there from the first feature on.
                if (how == How::New) != out.is_empty() || curves.is_empty() {
                    return None;
                }
                out.push(Feature {
                    name: name.trim_start_matches([',', ' ']).into(),
                    axis,
                    offset,
                    curves,
                    extent: read.extent(command, args)?,
                    how,
                });
            }
            _ => sketch
                .as_mut()?
                .2
                .extend(read.curves(command.as_str(), args)?),
        }
    }
    (!out.is_empty() && sketch.is_none()).then_some(out)
}
