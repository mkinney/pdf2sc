//! Made-up sheets that build right, for the test with a wrong size on purpose (#301): plates, blocks and turned parts, with chains,
//! counts, depths and radii. Provenance: original code.

use crate::answers_tests::common::sheet::{
    Drawing, P, across, angle, box_of, clamp, down, pin, plate_among_views, ring, round,
    tapped_plate,
};
use crate::answers_tests::common::shop::shop;
use serde_json::Value;
use std::f64::consts::{FRAC_PI_2, TAU};

const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// Points for a mm.
const BY: f64 = 3.0;
/// With it a mm is 0.75 points, as on a sheet of about 1:4.
const SMALL: f64 = 0.25;

pub struct Sheet {
    pub name: &'static str,
    pub file: Value,
    /// What the person typed for a sheet with one view.
    pub thick: Option<f64>,
    /// It is drawn smaller than it was made up.
    pub small: bool,
}

/// All numbers in here become smaller.
fn less(v: &mut Value, by: f64) {
    match v {
        Value::Array(list) => list.iter_mut().for_each(|v| less(v, by)),
        Value::Number(n) => *v = (n.as_f64().unwrap_or(0.0) * by).into(),
        _ => {}
    }
}

/// The same sheet with all lines and marks in a smaller scale.
pub fn smaller(file: &mut Value, by: f64) {
    for one in file["dimensions"].as_array_mut().expect("sizes") {
        less(&mut one["points"], by);
    }
    let drawing = &mut file["drawing"];
    for end in ["from", "to"] {
        less(&mut drawing["scale"][end], by);
    }
    for kind in drawing["lines"].as_array_mut().expect("lines") {
        less(&mut kind["lines"], by);
        for arc in kind["arcs"].as_array_mut().expect("arcs") {
            // The angles stay.
            let long = arc.as_array_mut().expect("an arc").iter_mut().take(3);
            long.for_each(|v| less(v, by));
        }
    }
}

fn hole(d: &mut Drawing, mm: f64, c: P) {
    d.arcs.push([c[0], c[1], mm / 2.0 * BY, 0.0, TAU]);
}

/// 80 x 40 x 10 with a hole and a window.
fn window() -> Drawing {
    let mut d = plate_among_views();
    // Its third view has a line that this part does not have.
    d.solid.truncate(d.solid.len() - 4);
    d.thin.pop();
    d.sizes.pop();
    d
}

/// 100 x 60 x 12 with four holes of 8: the chain 10 + 80 + 10 has its total. `count`: one size for all four.
fn four(count: bool) -> Drawing {
    let (x, y) = (100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 300.0, y + 180.0));
    d.solid.extend(box_of(460.0, y, 496.0, y + 180.0));
    let centres = [[10.0, 10.0], [90.0, 10.0], [90.0, 50.0], [10.0, 50.0]];
    for c in centres {
        hole(&mut d, 8.0, [x + BY * c[0], y + BY * c[1]]);
    }
    for at in [10.0, 50.0] {
        for off in [-4.0, 4.0] {
            let level = y + BY * (at + off);
            d.dashed.push([460.0, level, 496.0, level]);
        }
    }
    d.sizes.extend([
        across(100.0, x, x + 300.0, 370.0),
        down(60.0, y, y + 180.0, 50.0),
        across(10.0, x, x + 30.0, 350.0),
        across(80.0, x + 30.0, x + 270.0, 350.0),
        across(10.0, x + 270.0, x + 300.0, 350.0),
        down(10.0, y, y + 30.0, 70.0),
        down(40.0, y + 30.0, y + 150.0, 70.0),
        across(12.0, 460.0, 496.0, 370.0),
    ]);
    for c in &centres[..if count { 1 } else { 4 }] {
        let at = [x + BY * c[0], y + BY * c[1]];
        let one = round("diameter", 8.0, at, 12.0, ALL);
        d.sizes.push(if count { one.times(4) } else { one });
    }
    d
}

/// Stairs of 20 + 30 + 50 = 100, 16 deep, each step with its height. `total`: with the size over all of them.
fn stairs(total: bool) -> Drawing {
    let wide = [20.0, 30.0, 50.0];
    stairs_of(wide, wide, total.then_some(100.0))
}

/// The same with other numbers, `wide`, and other lengths on the paper, `lines`.
pub fn stairs_of(wide: [f64; 3], lines: [f64; 3], total: Option<f64>) -> Drawing {
    let (x, y) = (100.0, 450.0);
    let high = [12.0, 26.0, 45.0];
    let mut d = Drawing::new();
    let mut outline = vec![[0.0, 0.0]];
    let mut from = 0.0;
    d.solid
        .extend(box_of(x, 200.0, x + BY * lines.iter().sum::<f64>(), 248.0));
    for (i, (long, high)) in lines.into_iter().zip(high).enumerate() {
        outline.extend([[from, high], [from + long, high]]);
        let [a, b] = [from, from + long].map(|mm| x + BY * mm);
        d.sizes.push(across(wide[i], a, b, 480.0));
        let side = [440.0, 460.0, 480.0][i];
        d.sizes.push(down(high, y - BY * high, y, side));
        if i > 0 {
            d.solid.push([a, 200.0, a, 248.0]);
        }
        from += long;
    }
    outline.push([from, 0.0]);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let line = [x + BY * a[0], y - BY * a[1], x + BY * b[0], y - BY * b[1]];
        d.solid.push(line);
    }
    d.sizes.push(down(16.0, 200.0, 248.0, 440.0));
    if let Some(total) = total {
        d.sizes.push(across(total, x, x + BY * from, 500.0));
    }
    d
}

/// A shaft of Ø20 x 30, Ø36 x 25 and Ø16 x 45. `total`: with the size over all of them.
fn shaft(total: bool) -> Drawing {
    let m = 210.0;
    let mut d = Drawing::new();
    let mut from = 100.0;
    let steps = [(20.0, 30.0), (36.0, 25.0), (16.0, 45.0)];
    for (i, (wide, long)) in steps.into_iter().enumerate() {
        let (to, r) = (from + BY * long, BY * wide / 2.0);
        d.solid.extend(box_of(from, m - r, to, m + r));
        d.sizes.push(across(long, from, to, 300.0));
        let at = [(from + to) / 2.0 - 4.0 * i as f64, m];
        d.sizes.push(round("diameter", wide, at, r, ALL));
        from = to;
    }
    if total {
        d.sizes.push(across(100.0, 100.0, from, 320.0));
    }
    d
}

/// A bush of Ø40 x 30 with a bore of 10, and one of 20 that is 10 deep.
fn bush() -> Drawing {
    let m = 210.0;
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, m - 60.0, 190.0, m + 60.0));
    d.dashed.extend([
        [100.0, m - 30.0, 130.0, m - 30.0],
        [100.0, m + 30.0, 130.0, m + 30.0],
        [130.0, m - 30.0, 130.0, m + 30.0],
        [130.0, m - 15.0, 190.0, m - 15.0],
        [130.0, m + 15.0, 190.0, m + 15.0],
    ]);
    d.arcs.extend([60.0, 15.0].map(|r| [440.0, m, r, 0.0, TAU]));
    d.dashed_arcs.push([440.0, m, 30.0, 0.0, TAU]);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 300.0),
        across(10.0, 100.0, 130.0, 285.0),
    ]);
    for (mm, x) in [(40.0, 60.0), (20.0, 80.0), (10.0, 215.0)] {
        let r = BY * mm / 2.0;
        d.sizes.push(round("diameter", mm, [x, m], r, ALL));
    }
    d
}

/// 90 x 50 x 8 with round corners of 10 and a hole of 12.
fn rounded() -> Drawing {
    let (x, y, r) = (100.0, 150.0, 30.0);
    let (x1, y1) = (x + 270.0, y + 150.0);
    let mut d = Drawing::new();
    d.solid.extend([
        [x + r, y, x1 - r, y],
        [x1, y + r, x1, y1 - r],
        [x1 - r, y1, x + r, y1],
        [x, y1 - r, x, y + r],
    ]);
    for (cx, cy, from) in [
        (x + r, y + r, 2.0),
        (x1 - r, y + r, 3.0),
        (x1 - r, y1 - r, 0.0),
        (x + r, y1 - r, 1.0),
    ] {
        d.arcs.push([cx, cy, r, from * FRAC_PI_2, FRAC_PI_2]);
    }
    let c = [x + 135.0, y + 75.0];
    hole(&mut d, 12.0, c);
    d.solid.extend(box_of(440.0, y, 464.0, y1));
    for off in [-18.0, 18.0] {
        d.dashed.push([440.0, c[1] + off, 464.0, c[1] + off]);
    }
    d.sizes.extend([
        across(90.0, x, x1, 340.0),
        down(50.0, y, y1, 50.0),
        across(8.0, 440.0, 464.0, 340.0),
        across(45.0, x, c[0], 325.0),
        down(25.0, y, c[1], 70.0),
        round("diameter", 12.0, c, 18.0, ALL),
        round("radius", 10.0, [x + r, y + r], r, [3.4, 3.9, 4.5]).times(4),
    ]);
    d
}

/// 80 x 40 with a hole and a window, from one side only.
fn one_view() -> Drawing {
    let mut d = window();
    d.solid.truncate(d.solid.len() - 4);
    d.dashed.clear();
    d.sizes.pop();
    d
}

pub fn all() -> Vec<Sheet> {
    let plate = include_str!("../../../../format/examples/plate-with-lines.pdf2sc.json");
    let plate = serde_json::from_str(plate).expect("JSON");
    let of = |name, file| Sheet {
        name,
        file,
        thick: None,
        small: false,
    };
    let mut out = vec![
        of("a plate with a window", window().file()),
        of("a plate with four holes", four(false).file()),
        of("a plate with 4X", four(true).file()),
        of("stairs", stairs(false).file()),
        of("stairs with a total", stairs(true).file()),
        of("a shaft", shaft(false).file()),
        of("a shaft with a total", shaft(true).file()),
        of("a bush", bush().file()),
        of("round corners", rounded().file()),
        of("an angle", angle(true, &[6.0], &[34.0]).file()),
        of("a clamp", clamp(12.0, true).file()),
        of("a ring", ring(Some("THRU")).file()),
        of("a pin", pin(Some("2 X 45\u{b0}")).file()),
        of("a thread", tapped_plate(10.0, "M3 THRU").file()),
        of("one view", one_view().file()),
        of("the shop sheet", shop()),
        of("the plate of the examples", plate),
    ];
    for sheet in &mut out {
        sheet.thick = (sheet.name == "one view").then_some(10.0);
        for size in sheet.file["dimensions"].as_array_mut().expect("sizes") {
            size["confirmed"] = true.into();
        }
    }
    let small = |s: &Sheet| {
        let mut file = s.file.clone();
        smaller(&mut file, SMALL);
        Sheet {
            file,
            small: true,
            ..*s
        }
    };
    let small: Vec<Sheet> = out.iter().map(small).collect();
    out.extend(small);
    out
}
