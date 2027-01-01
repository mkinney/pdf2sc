//! The point of a drill as this library works it out (#371): its volume and the lines that a view has of it. What SolidCraft makes of
//! it, in a block and in a turned part, is in ci/test_tapped.py. Original code.

use crate::edges::Skin;
use crate::model::features;
use crate::solid::Solid;
use pdf2sc_plugin::build::steps::Step;
use serde_json::{Value, json};
use std::f64::consts::PI;

const TIP: f64 = 3.0;

fn step(command: &str, args: Value) -> Step {
    (command.into(), args)
}

fn cut(name: &str, distance: &str, taper: Option<&str>) -> Step {
    let mut args =
        json!({"name": name, "operation": "cut", "distance": distance, "direction": "negative"});
    if let Some(taper) = taper {
        args["taper"] = json!(taper);
    }
    step("solid.extrude", args)
}

/// A block of 40 x 40 x 20 with a hole of 8, 10 deep, and a point of `tip` behind it.
fn block(tip: &str) -> Vec<Step> {
    let square = [
        ["0 mm", "0 mm"],
        ["40 mm", "0 mm"],
        ["40 mm", "40 mm"],
        ["0 mm", "40 mm"],
        ["0 mm", "0 mm"],
    ];
    let sketch = |at: &str| step("sketch.create", json!({"plane": "XY", "offset": at}));
    let circle = || {
        let centre = ["12 mm", "25 mm"];
        let args = json!({"center": centre, "diameter": "8 mm"});
        step("sketch.circle.center", args)
    };
    let whole = json!({"name": "a", "operation": "new", "distance": "20 mm"});
    // Half of its angle, by how long it is.
    let taper = format!("-{} deg", (4.0 / TIP).atan().to_degrees());
    vec![
        sketch("0 mm"),
        step("sketch.line", json!({"points": square})),
        step("solid.extrude", whole),
        sketch("20 mm"),
        circle(),
        cut("b", "10 mm", None),
        sketch("10 mm"),
        circle(),
        cut("c", tip, Some(&taper)),
    ]
}

#[test]
fn a_drill_ends_in_a_cone() {
    let features = features(&block("3 mm"), &[]).expect("known steps");
    let solid = Solid::new(&features).expect("a solid");
    let right = 32_000.0 - PI * 16.0 * (10.0 + TIP / 3.0);
    let volume = solid.volume();
    assert!((volume / right - 1.0).abs() < 1e-3, "{volume}, not {right}");
    // From the side it has two slanted lines that meet at its tip.
    for side in [0, 1] {
        let lines = Skin::new(&solid).outlines(side);
        let slanted = lines.iter().filter(|p| (p.long() - 5.0).abs() < 1e-6);
        assert_eq!(slanted.count(), 2);
    }
}

/// SolidCraft would make something else of it, or nothing.
#[test]
fn a_cone_that_is_longer_than_its_tip_is_not_known() {
    let features = features(&block("3.1 mm"), &[]).expect("known steps");
    assert!(Solid::new(&features).is_none());
}
