//! The shapes in space that a feature adds, keeps or cuts away (solid.rs), from its sketch and how far it goes.
//! Provenance: original code; plane geometry.

use crate::model::{Curve, Extent, Feature, How, Spot};
use crate::solid::{FAR, Shape, Side};
use std::f64::consts::TAU;

fn sides(feature: &Feature) -> Option<Vec<Side>> {
    // On the plane XZ the second direction of a sketch is that of -z.
    let flip = if feature.axis == 1 { -1.0 } else { 1.0 };
    let at = |s: &Spot| [s[0].value, s[1].value * flip];
    let turn = |c: [f64; 2], p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let side = |c: &Curve| {
        Some(match c {
            Curve::Line(p, q) => Side::Line(at(p), at(q)),
            Curve::Circle { centre, diameter } => Side::Arc {
                centre: at(centre),
                radius: Some(diameter.value / 2.0).filter(|r| *r > 0.0)?,
                from: 0.0,
                sweep: TAU,
            },
            Curve::Arc {
                centre,
                from,
                to,
                clockwise,
            } => {
                let (c, p, q) = (at(centre), at(from), at(to));
                let (p, q) = if *clockwise == (flip > 0.0) {
                    (q, p)
                } else {
                    (p, q)
                };
                let (from, radius) = (turn(c, p), (p[0] - c[0]).hypot(p[1] - c[1]));
                let even = (radius - (q[0] - c[0]).hypot(q[1] - c[1])).abs() < 1e-6;
                let sweep = (turn(c, q) - from).rem_euclid(TAU);
                (even && radius > 0.0).then_some(Side::Arc {
                    centre: c,
                    radius,
                    from,
                    sweep,
                })?
            }
        })
    };
    feature.curves.iter().map(side).collect()
}

fn shape(feature: &Feature) -> Option<Shape> {
    let sides = sides(feature)?;
    let at = feature.offset.as_ref().map_or(0.0, |o| o.value);
    let reach = match &feature.extent {
        Extent::Around { up } => return (feature.axis != 0 && !up).then_some(Shape::Around(sides)),
        Extent::Through => [at, FAR],
        Extent::Far {
            distance,
            negative,
            back,
            ..
        } => {
            let back = back.as_ref().map_or(0.0, |b| b.value);
            if *negative {
                [at - distance.value, at + back]
            } else {
                [at - back, at + distance.value]
            }
        }
    };
    let axis = feature.axis;
    (reach[1] > reach[0]).then_some(Shape::Long { axis, sides, reach })
}

/// The shapes of a feature: one, or one for each circle of a chamfer around the mouths of holes, or of the points of drills.
pub fn shapes(feature: &Feature) -> Option<Vec<(Shape, How)>> {
    let one = shape(feature)?;
    let Extent::Far {
        lean: Some(lean),
        negative,
        ..
    } = &feature.extent
    else {
        return Some(vec![(one, feature.how)]);
    };
    let Shape::Long { axis, sides, reach } = one else {
        return None;
    };
    // The end of the reach at which the sketch lies: there it is as wide as the circle.
    let by = (-lean.value).to_radians().tan();
    let (at, grow) = if *negative {
        (reach[1], by)
    } else {
        (reach[0], -by)
    };
    let mouth = |side: &Side| match *side {
        Side::Arc {
            centre,
            radius,
            sweep,
            ..
        } if sweep >= TAU && radius > by * (reach[1] - reach[0]) - 1e-6 => {
            let start = radius - grow * at;
            let shape = Shape::Mouth {
                axis,
                centre,
                start,
                grow,
                reach,
            };
            Some((shape, feature.how))
        }
        _ => None,
    };
    let cut = feature.how == How::Cut;
    cut.then(|| sides.iter().map(mouth).collect()).flatten()
}
