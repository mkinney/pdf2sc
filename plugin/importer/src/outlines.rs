//! The lines on a face along which it turns away from an eye, and lines that run over all of it.
//! Provenance: original code; the geometry of cylinders and cones, as in any schoolbook.

use crate::meet::meet;
use crate::path::{Path, at_axis, go, unit};
use crate::surfaces::Surface;
use std::f64::consts::{PI, TAU};

/// The lines on a surface along which it turns away from an eye that looks along `way`.
pub fn outline(surface: &Surface, way: usize) -> Vec<Path> {
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } if axis != way => {
            let side = 3 - axis - way;
            let middle = at_axis(centre, axis, 0.0);
            let line = |s: f64| Path::Line {
                from: go(middle, unit(side), s * radius),
                way: unit(axis),
            };
            vec![line(-1.0), line(1.0)]
        }
        Surface::Cone { axis, centre, .. } if way != axis => {
            let through = Surface::Plane {
                normal: unit(way),
                at: at_axis(centre, axis, 0.0)[way],
            };
            meet(&through, surface).unwrap_or_default()
        }
        Surface::Ring(ring) => ring.outline(way),
        _ => Vec::new(),
    }
}

/// Lines on a round surface, from one end to the other, close enough to each other to find where another one runs across it.
pub fn rulings(surface: &Surface) -> Vec<Path> {
    const N: usize = 90;
    let turn = |i: usize| (i as f64 + 0.37) * TAU / N as f64;
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } => (0..N)
            .map(|i| {
                let (sin, cos) = turn(i).sin_cos();
                let at = [centre[0] + radius * cos, centre[1] + radius * sin];
                Path::Line {
                    from: at_axis(at, axis, 0.0),
                    way: unit(axis),
                }
            })
            .collect(),
        Surface::Cone { axis, centre, .. } => (0..N)
            .flat_map(|i| {
                let (sin, cos) = (turn(i) * PI / TAU).sin_cos();
                let through = Surface::Plane {
                    normal: at_axis([cos, sin], axis, 0.0),
                    at: cos * centre[0] + sin * centre[1],
                };
                meet(&through, surface).unwrap_or_default()
            })
            .collect(),
        Surface::Ring(ring) => ring.rulings((0..N).map(turn)),
        Surface::Plane { .. } => Vec::new(),
    }
}
