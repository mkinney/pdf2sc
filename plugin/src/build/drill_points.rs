//! The floor of the drill of a tapped hole, and the point behind it, in a turned part and in a block (#371). How deep and how pointed
//! it is says tap_drill.rs.
//! Provenance: original code; the geometry of a cone.

use super::num::Num;
use super::page::{Role, near};
use super::places::Solver;
use super::prism::Hole;
use super::steps::{Cut, How, Script};
use super::{Depth, Draft, Given};

/// How long the point of this hole is.
fn long(s: &Given, point: &Depth) -> Num {
    let what = format!("/ tan({{{}}} / 2)", point.size);
    let by = 1.0 / (point.value.to_radians() / 2.0).tan();
    s.num().times(0.5).by(&what, by)
}

/// On a turned part the depth of a tapped hole says where its floor is.
pub fn floors(solver: &mut Solver, sizes: &[Given]) {
    for s in sizes {
        let (Some(d), Some(depth)) = (&s.drilled, &s.depth) else {
            continue;
        };
        let (axis, from) = solver.on(0, d.along, d.mouth);
        let (_, to) = solver.on(0, d.along, d.floor);
        let sign = if to > from { 1.0 } else { -1.0 };
        solver.step(axis, from, to, depth.num().times(sign));
    }
}

/// Lets the bores of a turned part end in the points of their drills, each at its own floor: two equal holes can begin at both ends.
/// `ends`: where the part begins and ends.
pub fn pointed(bores: &mut [Vec<[Num; 2]>], ends: [f64; 2], sizes: &[Given], draft: &mut Draft) {
    for s in sizes {
        let Some(point) = s.drilled.as_ref().and_then(|d| d.point.as_ref()) else {
            continue;
        };
        let (half, long) = (s.num().times(0.5), long(s, point));
        for bore in bores.iter_mut() {
            let at_left = |p: &[Num; 2]| near(p[0].value, ends[0], 1e-6);
            let from_right = !bore.first().is_some_and(at_left);
            let end = if from_right {
                bore.first()
            } else {
                bore.last()
            };
            let Some([at, _]) = end.filter(|e| e[1] == half).cloned() else {
                continue;
            };
            if from_right {
                bore.insert(0, [at.sub(&long), Num::zero()]);
            } else {
                bore.push([at.add(&long), Num::zero()]);
            }
            told(s, point, draft);
        }
    }
}

fn told(s: &Given, point: &Depth, draft: &mut Draft) {
    let name = s.tap.as_ref().map(|t| t.role()).unwrap_or_default();
    let role = name.replace("_drill", "_point_angle");
    draft.roles.entry(point.size).or_insert(role);
    let text = format!("the point of {}, {{{}}} wide open", s.name(), point.size);
    draft.will.push(text);
}

/// Cuts the points at the floors of the holes of a plate or a block.
pub fn drill_points(
    role: Role,
    s: &Given,
    hole: &Hole,
    name: &str,
    (script, draft): (&mut Script, &mut Draft),
) {
    let point = s.drilled.as_ref().and_then(|d| d.point.as_ref());
    let (
        Some(point),
        Cut::Blind {
            top, depth, sign, ..
        },
    ) = (point, &hole.cut)
    else {
        return;
    };
    let cut = Cut::Tip {
        top: top.sub(&depth.times(*sign)),
        long: long(s, point),
        angle: point.size,
        sign: *sign,
    };
    script.extrude(
        role,
        &hole.circles,
        &cut,
        How::Cut,
        &format!("{name}, point"),
    );
    told(s, point, draft);
}
