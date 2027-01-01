//! How large a sketch of a design is, and whether its outline is closed, by its own lines. Original code; school geometry.

use serde_json::Value;

type P = [f64; 2];

/// mm: a place that lies on a line.
const ON: f64 = 0.3;

#[derive(Debug)]
pub struct Shown {
    /// mm: wide and high.
    pub size: P,
    /// Each end of a line or an arc lies on another one.
    pub is_closed: bool,
}

fn off(p: P, [a, b]: [P; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / long;
    let t = t.clamp(0.0, 1.0);
    (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
}

/// What is for construction does not count. An arc counts as the line between its ends.
pub fn shown(feature: &Value) -> Shown {
    let sketch = &feature["sketch"];
    let number = |v: &Value| v.as_f64().expect("a number");
    let spot = |v: &Value| {
        let at = &sketch["points"][v.as_u64().expect("a place") as usize]["pos"];
        [number(&at[0]), number(&at[1])]
    };
    let curves = sketch["curves"].as_array().expect("curves").iter();
    let (mut all, mut lines): (Vec<P>, Vec<[P; 2]>) = (Vec::new(), Vec::new());
    for c in curves.filter(|c| c["construction"] != true) {
        if c["type"] == "circle" {
            let ([x, y], r) = (spot(&c["c"]), number(&c["r"]));
            all.extend([[x - r, y - r], [x + r, y + r]]);
        } else {
            lines.push([spot(&c["a"]), spot(&c["b"])]);
        }
    }
    all.extend(lines.iter().flatten());
    let long = |k: usize| {
        let its = || all.iter().map(|p| p[k]);
        its().fold(f64::MIN, f64::max) - its().fold(f64::MAX, f64::min)
    };
    let met = |i: usize, p: P| {
        let mut others = lines.iter().enumerate().filter(|(k, _)| *k != i);
        others.any(|(_, l)| off(p, *l) < ON)
    };
    let mut each = lines.iter().enumerate();
    Shown {
        size: [long(0), long(1)],
        is_closed: each.all(|(i, l)| l.iter().all(|p| met(i, *p))),
    }
}
