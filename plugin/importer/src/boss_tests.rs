//! A round boss that is put onto a plate as this library works it out (#110): its volume, its edges, and one piece with the plate.
//! Original code.

use crate::edges::Skin;
use crate::model::features;
use crate::path::Path;
use crate::solid::Solid;
use pdf2sc_plugin::build::steps::Step;
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

/// A block of 40 x 40 x 15 across an axis, of which 5 are cut away again but for a boss of 16 at (12, 25).
fn steps(plane: &str) -> Vec<Step> {
    let step = |command: &str, args: Value| (command.to_string(), args);
    let mm = |n: f64| format!("{n} mm");
    let sketch = |at: f64| step("sketch.create", json!({"plane": plane, "offset": mm(at)}));
    let square = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 40.0],
        [0.0, 40.0],
        [0.0, 0.0],
    ];
    let square = step("sketch.line", json!({"points": square.map(|p| p.map(mm))}));
    let extrude = |how: &str, far: f64| {
        let args = json!({"name": how, "operation": how, "distance": mm(far)});
        step("solid.extrude", args)
    };
    let centre = [mm(12.0), mm(25.0)];
    let circle = json!({"center": centre, "diameter": mm(16.0)});
    vec![
        sketch(0.0),
        square.clone(),
        extrude("new", 15.0),
        sketch(10.0),
        square,
        extrude("cut", 5.0),
        sketch(10.0),
        step("sketch.circle.center", circle),
        extrude("join", 5.0),
    ]
}

#[test]
fn a_boss_is_one_piece_with_its_plate_along_each_axis() {
    let right = 16000.0 + PI * 64.0 * 5.0;
    for (axis, plane) in ["YZ", "XZ", "XY"].into_iter().enumerate() {
        let features = features(&steps(plane), &[]).expect("known steps");
        let solid = Solid::new(&features).expect("a solid");
        let volume = solid.volume();
        assert!(
            (volume / right - 1.0).abs() < 1e-3,
            "{plane}: {volume}, not {right}"
        );
        // On the plane XZ the second direction of a sketch is that of -z.
        let mut middle = [12.0, 25.0].into_iter();
        let mut p = [0.0; 3];
        for (k, at) in p.iter_mut().enumerate().filter(|(k, _)| *k != axis) {
            let sign = if axis == 1 && k == 2 { -1.0 } else { 1.0 };
            *at = sign * middle.next().expect("two places");
        }
        assert_eq!(solid.along(p, axis), [[0.0, 15.0]], "{plane}");
        let edges = Skin::new(&solid).edges();
        let round = edges
            .iter()
            .filter(|e| matches!(e.path, Path::Circle { .. }) && !e.smooth);
        let long: Vec<f64> = round.map(|e| e.long()).collect();
        let whole = |l: &f64| (l - TAU * 8.0).abs() < 1e-6;
        assert!(
            long.len() == 2 && long.iter().all(whole),
            "{plane}: {long:?}"
        );
    }
}
