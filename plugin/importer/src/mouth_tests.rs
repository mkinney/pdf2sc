//! The chamfer around the mouth of a hole as this library works it out (#201), along each axis and beside the middle: its volume,
//! its edges, and the lines that a view has of it. Original code.

use crate::edges::Skin;
use crate::model::features;
use crate::path::Path;
use crate::solid::Solid;
use pdf2sc_plugin::build::steps::Step;
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

/// A block of 40 x 40 x 10 across an axis, with a hole of 8 at (12, 25) and a chamfer of 1 at the face at 10, or at 0.
fn steps(plane: &str, at_top: bool, taper: &str) -> Vec<Step> {
    let step = |command: &str, args: Value| (command.to_string(), args);
    let mm = |n: f64| format!("{n} mm");
    let sketch = |at: f64| step("sketch.create", json!({"plane": plane, "offset": mm(at)}));
    let circle = |d: f64| {
        let centre = [mm(12.0), mm(25.0)];
        step(
            "sketch.circle.center",
            json!({"center": centre, "diameter": mm(d)}),
        )
    };
    let square = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 40.0],
        [0.0, 40.0],
        [0.0, 0.0],
    ];
    let square = square.map(|p| p.map(mm));
    let (face, way) = if at_top {
        (10.0, "negative")
    } else {
        (0.0, "positive")
    };
    vec![
        sketch(0.0),
        step("sketch.line", json!({"points": square})),
        step(
            "solid.extrude",
            json!({"name": "a", "operation": "new", "distance": "10 mm"}),
        ),
        sketch(0.0),
        circle(8.0),
        step(
            "solid.extrude",
            json!({"name": "b", "operation": "cut", "through_all": true}),
        ),
        sketch(face),
        circle(10.0),
        step(
            "solid.extrude",
            json!({"name": "c", "operation": "cut", "distance": "1 mm", "direction": way, "taper": taper}),
        ),
    ]
}

#[test]
fn it_has_its_volume_and_its_edges_along_each_axis() {
    let ring = PI / 3.0 * (25.0 + 20.0 + 16.0) - PI * 16.0;
    let right = 16000.0 - PI * 160.0 - ring;
    for plane in ["YZ", "XZ", "XY"] {
        for at_top in [true, false] {
            let features = features(&steps(plane, at_top, "-45 deg"), &[]).expect("known steps");
            let solid = Solid::new(&features).expect("a solid");
            let volume = solid.volume();
            assert!(
                (volume / right - 1.0).abs() < 1e-3,
                "{plane}: {volume}, not {right}"
            );
            let edges = Skin::new(&solid).edges().expect("lines and circles");
            let round = |e: &&crate::edges::Piece| matches!(e.path, Path::Circle { .. });
            let mut long: Vec<f64> = edges.iter().filter(round).map(|e| e.long()).collect();
            long.sort_by(f64::total_cmp);
            let wanted = [4.0, 4.0, 5.0].map(|r| TAU * r);
            assert!(
                long.len() == 3 && long.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-6),
                "{plane}: {long:?}"
            );
            // From the side it has two slanted lines, each as long as the way over the chamfer.
            let skin = Skin::new(&solid);
            let axis = ["YZ", "XZ", "XY"].iter().position(|p| *p == plane);
            let side = (axis.expect("an axis") + 1) % 3;
            let slanted = skin.outlines(side);
            let slanted = slanted
                .iter()
                .filter(|p| (p.long() - 2f64.sqrt()).abs() < 1e-6);
            assert_eq!(slanted.count(), 2, "{plane}");
        }
    }
}

/// The cone of a countersink with a full angle of 82 degrees: 1 deep, and narrower by the tangent of half of it (#379).
#[test]
fn a_cone_leans_by_the_angle_of_its_taper() {
    let floor = 5.0 - 41f64.to_radians().tan();
    let ring = PI / 3.0 * (25.0 + 5.0 * floor + floor * floor) - PI * 16.0;
    let right = 16000.0 - PI * 160.0 - ring;
    for plane in ["YZ", "XZ", "XY"] {
        for at_top in [true, false] {
            let features = features(&steps(plane, at_top, "-41 deg"), &[]).expect("known steps");
            let volume = Solid::new(&features).expect("a solid").volume();
            assert!(
                (volume - right).abs() < 0.5,
                "{plane}: {volume}, not {right}"
            );
        }
    }
}

/// What SolidCraft would do and this library does not know is never compared as something else.
#[test]
fn another_taper_is_not_known() {
    for taper in ["45 deg", "-90 deg", "-0 deg", "-45"] {
        assert!(
            features(&steps("XY", true, taper), &[]).is_none(),
            "{taper}"
        );
    }
}
