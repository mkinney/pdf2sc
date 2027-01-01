//! A made-up block of 80 x 40 mm with holes from its front, on a sheet and as SolidCraft shows it, for the tests of its middle lines.
//! Provenance: original code.

use super::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::build::look::unlike;
use pdf2sc_plugin::build::look_chain::{Stray, strays};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A hole from the front of a block of 80 x 40 x 30 mm, in mm: its middle from the left and from the top, how wide, how deep.
#[derive(Clone, Copy)]
pub struct Hole {
    pub at: [f64; 2],
    pub wide: f64,
    pub deep: f64,
}

pub const fn hole(x: f64, y: f64, wide: f64, deep: f64) -> Hole {
    Hole {
        at: [x, y],
        wide,
        deep,
    }
}

/// SolidCraft's answer for one view of the block: its box and what is in it, in mm.
fn shot(wide: f64, more: Vec<(&str, Value)>) -> Value {
    let line = |a: [f64; 2], b: [f64; 2]| json!({"type": "line", "a": a, "b": b});
    let at = [[0.0, 0.0], [wide, 0.0], [wide, 40.0], [0.0, 40.0]];
    let sides = (0..4).map(|i| ("visible", line(at[i], at[(i + 1) % 4])));
    let one = |(seen, step): (&str, Value)| json!({"source": {"tangent": false}, "pieces": [{"visibility": seen, "path": [step]}]});
    let lines: Vec<Value> = sides.chain(more).map(one).collect();
    json!({"boundary_mm": {"min": [0, 0], "max": [wide, 40]}, "lines": lines})
}

/// Whether the finished block is what its drawing shows, and what is said about its middle lines then. It is `thick` mm from front to
/// back.
pub fn looks(file: &Value, holes: &[Hole], thick: f64) -> Result<Vec<Stray>, String> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).unwrap_or_else(|why| panic!("{why:?}"));
    let wall = |a: [f64; 2], b: [f64; 2]| ("hidden", json!({"type": "line", "a": a, "b": b}));
    let (mut rounds, mut walls) = (Vec::new(), Vec::new());
    for h in holes {
        let (r, up) = (h.wide / 2.0, 40.0 - h.at[1]);
        let arc =
            json!({"type": "arc", "center": [h.at[0], up], "radius": r, "start": 0, "sweep": TAU});
        rounds.push(("visible", arc));
        walls.extend([up - r, up + r].map(|y| wall([0.0, y], [h.deep, y])));
        if h.deep < thick {
            walls.push(wall([h.deep, up - r], [h.deep, up + r]));
        }
    }
    // The sheet has the view from the side first.
    let shots = [shot(thick, walls), shot(80.0, rounds)];
    unlike(&plan.sheet, &shots)?;
    Ok(strays(&plan.sheet, &shots, (1.0, "mm")))
}

/// The block, 3 points for a mm, seen from the front and from the right, with these middle lines.
pub fn block(holes: &[Hole], middles: &[L], thick: f64) -> Drawing {
    let (x, y, back) = (200.0, 250.0, 500.0 + 3.0 * thick);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(500.0, y, back, y + 120.0));
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        across(thick, 500.0, back, 400.0),
    ]);
    for h in holes {
        let (at, r) = ([x + 3.0 * h.at[0], y + 3.0 * h.at[1]], 1.5 * h.wide);
        d.arcs.push([at[0], at[1], r, 0.0, TAU]);
        let floor = 500.0 + 3.0 * h.deep;
        for off in [-r, r] {
            d.dashed.push([500.0, at[1] + off, floor, at[1] + off]);
        }
        if h.deep < thick {
            d.dashed.push([floor, at[1] - r, floor, at[1] + r]);
        }
        d.sizes.extend([
            round("diameter", h.wide, at, r, [0.3, 2.4, 4.5]),
            across(h.at[0], x, at[0], 390.0),
            down(h.at[1], y, at[1], 180.0),
        ]);
    }
    d.chain.extend(middles);
    d
}
