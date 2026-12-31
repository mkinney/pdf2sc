//! A made-up drawing from its lines and sizes, in points of the page.
//! Provenance: original code.

use super::{draw, plate_with_lines, set, size};
use serde_json::{Value, json};

pub type P = [f64; 2];
pub type L = [f64; 4];

/// One size: kind, value, marks, what stands beside it, how many times.
#[derive(Clone)]
pub struct Said {
    pub kind: &'static str,
    pub value: f64,
    pub points: Vec<P>,
    pub words: Option<&'static str>,
    pub count: u32,
}

fn length(value: f64, points: Vec<P>) -> Said {
    Said {
        kind: "length",
        value,
        points,
        words: None,
        count: 1,
    }
}

/// A length along the paper's x, its line at this height.
pub fn across(value: f64, x0: f64, x1: f64, y: f64) -> Said {
    length(value, vec![[x0, y], [x1, y]])
}

pub fn down(value: f64, y0: f64, y1: f64, x: f64) -> Said {
    length(value, vec![[x, y0], [x, y1]])
}

/// A diameter or a radius, marked at three places of its round; `r` in points.
pub fn round(kind: &'static str, value: f64, c: P, r: f64, at: [f64; 3]) -> Said {
    let points = at.map(|a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()]);
    Said {
        kind,
        points: points.to_vec(),
        ..length(value, Vec::new())
    }
}

impl Said {
    pub fn words(mut self, words: &'static str) -> Self {
        self.words = Some(words);
        self
    }

    pub fn times(mut self, count: u32) -> Self {
        self.count = count;
        self
    }
}

pub fn box_of(x0: f64, y0: f64, x1: f64, y1: f64) -> [L; 4] {
    [
        [x0, y0, x1, y0],
        [x1, y0, x1, y1],
        [x1, y1, x0, y1],
        [x0, y1, x0, y0],
    ]
}

/// The first size gives the scale.
#[derive(Default, Clone)]
pub struct Drawing {
    pub solid: Vec<L>,
    pub arcs: Vec<[f64; 5]>,
    pub dashed: Vec<L>,
    pub dashed_arcs: Vec<[f64; 5]>,
    pub chain: Vec<L>,
    pub chain_arcs: Vec<[f64; 5]>,
    pub thin: Vec<L>,
    pub thin_arcs: Vec<[f64; 5]>,
    pub sizes: Vec<Said>,
    /// What a note says, and what it is about.
    pub notes: Vec<(&'static str, &'static str, P)>,
}

impl Drawing {
    pub fn new() -> Self {
        Drawing::default()
    }

    pub fn file(&self) -> Value {
        let mut file = plate_with_lines();
        let first = &self.sizes[0];
        file["drawing"]["lines"] = json!([]);
        file["drawing"]["scale"] = json!({"from": first.points[0], "to": first.points[1],
            "distance": first.value, "text": first.value.to_string()});
        file["drawing"]["title_block"]["scale"] = json!(null);
        file["dimensions"] = json!([]);
        draw(&mut file, 1.4, "none", &self.solid, &self.arcs);
        if !self.dashed.is_empty() || !self.dashed_arcs.is_empty() {
            draw(&mut file, 0.7, "dash", &self.dashed, &self.dashed_arcs);
        }
        if !self.chain.is_empty() || !self.chain_arcs.is_empty() {
            draw(&mut file, 0.5, "chain", &self.chain, &self.chain_arcs);
        }
        if !self.thin.is_empty() || !self.thin_arcs.is_empty() {
            draw(&mut file, 0.5, "none", &self.thin, &self.thin_arcs);
        }
        for s in &self.sizes {
            let n = size(&mut file, s.kind, s.value, &s.points, s.words);
            let mut more = json!({"count": s.count});
            if s.kind == "angle" {
                more["unit"] = json!("degree");
            }
            set(&mut file["dimensions"][n], more);
        }
        for (text, about, at) in &self.notes {
            let n = size(&mut file, "note", 0.0, &[*at], None);
            let more = json!({"text": text, "about": about, "value": null, "unit": null, "tolerance": null});
            set(&mut file["dimensions"][n], more);
        }
        file
    }
}

/// A pin of 30 x 40 mm with a chamfer of 2 mm at its right end, 3 points for a mm.
pub fn pin(note: Option<&'static str>) -> Drawing {
    let m = 210.0;
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, m - 45.0, 214.0, m - 45.0],
        [214.0, m - 45.0, 220.0, m - 39.0],
        [220.0, m - 39.0, 220.0, m + 39.0],
        [220.0, m + 39.0, 214.0, m + 45.0],
        [214.0, m + 45.0, 100.0, m + 45.0],
        [100.0, m + 45.0, 100.0, m - 45.0],
        [214.0, m - 45.0, 214.0, m + 45.0],
    ]);
    d.arcs
        .extend([45.0, 39.0].map(|r| [440.0, m, r, 0.0, std::f64::consts::TAU]));
    d.sizes.push(across(40.0, 100.0, 220.0, 300.0));
    d.sizes
        .push(round("diameter", 30.0, [90.0, m], 45.0, [0.3, 2.4, 4.5]));
    let at = [217.0, m - 42.0];
    d.notes.extend(note.map(|text| (text, "other", at)));
    d
}

/// A plate of 100 x 60 with a hole of 10, 4 points for a mm, and no other view: nothing says how thick it is, nor where the
/// hole is. `x`: its middle on the page, 300 for the middle of the plate.
pub fn one_view(x: f64) -> Value {
    let mut file = super::sheet();
    let outline = super::rectangle(100.0, 100.0, 500.0, 340.0);
    let hole = [x, 220.0, 20.0, 0.0, 360.0];
    draw(&mut file, 1.4, "none", &outline, &[hole]);
    let middle = [[x - 26.0, 220.0, x + 26.0, 220.0]];
    draw(&mut file, 0.5, "chain", &middle, &[]);
    let wide = [[100.0, 380.0], [500.0, 380.0]];
    size(&mut file, "length", 100.0, &wide, None);
    let high = [[60.0, 100.0], [60.0, 340.0]];
    size(&mut file, "length", 60.0, &high, None);
    let round = [[x + 20.0, 220.0], [x, 240.0], [x - 20.0, 220.0]];
    size(&mut file, "diameter", 10.0, &round, None);
    file
}

/// A ring of 60 x 8 mm with a bore of 40 mm, 3 points for a mm. The sheet has no hidden lines, and both diameters have their
/// dimension lines beside the view of the end: one above it, one at its right. `words`: what stands beside the bore.
pub fn ring(words: Option<&'static str>) -> Drawing {
    let (middle, at) = ([440.0, 210.0], [0.3, 2.4, 4.5]);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 120.0, 124.0, 300.0));
    let whole = std::f64::consts::TAU;
    d.arcs
        .extend([90.0, 60.0].map(|r| [middle[0], middle[1], r, 0.0, whole]));
    d.sizes.push(across(8.0, 100.0, 124.0, 330.0));
    d.sizes
        .push(round("diameter", 60.0, [middle[0], 100.0], 90.0, at));
    d.sizes.push(Said {
        words,
        ..round("diameter", 40.0, [560.0, middle[1]], 60.0, at)
    });
    d
}

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 and a window of 20 x 12. A third view has a line inside that is
/// thinner than an edge, and a size to it, so that the views are not those of one part. No view shows a step in the pen of the edges.
pub fn plate_among_views() -> Drawing {
    let (x, y) = (100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid
        .extend(box_of(x + 120.0, y + 42.0, x + 180.0, y + 78.0));
    let hole = [x + 60.0, y + 60.0];
    d.arcs
        .push([hole[0], hole[1], 9.0, 0.0, std::f64::consts::TAU]);
    d.solid.extend(box_of(440.0, y, 470.0, y + 120.0));
    for at in [42.0, 51.0, 69.0, 78.0] {
        d.dashed.push([440.0, y + at, 470.0, y + at]);
    }
    d.solid.extend(box_of(520.0, y, 550.0, y + 120.0));
    d.thin.push([532.0, y, 532.0, y + 120.0]);
    d.sizes.extend([
        across(80.0, x, x + 240.0, 300.0),
        down(40.0, y, y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, x, x + 60.0, 130.0),
        down(20.0, y, y + 60.0, 70.0),
        across(40.0, x, x + 120.0, 120.0),
        across(20.0, x + 120.0, x + 180.0, 120.0),
        down(14.0, y, y + 42.0, 80.0),
        down(12.0, y + 42.0, y + 78.0, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
        across(4.0, 520.0, 532.0, 300.0),
    ]);
    d
}

/// 60 x 40 x 30 mm, 6 mm thick, its leg at the left. `up`: the leg goes up, and the third view is the one from the right. Else it
/// is the one from the left. `above`, `beside`: how far from the left the view from above has a line, and how far from the top the
/// third one, in mm.
pub fn angle(up: bool, above: &[f64], beside: &[f64]) -> Drawing {
    // The top of the front view and of the view from above it, in points: 3 for a mm.
    let (x0, front, top) = (200.0, 250.0, 100.0);
    let mut d = Drawing::new();
    let y = |mm: f64| front + 3.0 * if up { mm } else { 40.0 - mm };
    let at = [
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 34.0),
        (60.0, 34.0),
        (60.0, 40.0),
        (0.0, 40.0),
    ];
    for (i, (a, b)) in at.iter().enumerate() {
        let (c, e) = at[(i + 1) % at.len()];
        d.solid.push([x0 + 3.0 * a, y(*b), x0 + 3.0 * c, y(e)]);
    }
    d.solid.extend(box_of(x0, top, x0 + 180.0, top + 90.0));
    for mm in above {
        d.solid
            .push([x0 + 3.0 * mm, top, x0 + 3.0 * mm, top + 90.0]);
    }
    let side = if up { x0 + 230.0 } else { x0 - 140.0 };
    d.solid
        .extend(box_of(side, front, side + 90.0, front + 120.0));
    for mm in beside {
        let at = front + 3.0 * mm;
        d.solid.push([side, at, side + 90.0, at]);
    }
    let (low, high) = (y(34.0).min(y(40.0)), y(34.0).max(y(40.0)));
    let leg = if up { front - 20.0 } else { front + 140.0 };
    d.sizes.extend([
        across(60.0, x0, x0 + 180.0, 410.0),
        down(40.0, front, front + 120.0, x0 - 20.0),
        across(6.0, x0, x0 + 18.0, leg),
        down(6.0, low, high, x0 + 200.0),
        down(30.0, top, top + 90.0, x0 - 20.0),
    ]);
    d
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with a hole of 6 in its front view that goes through. The view from the right
/// stands at the right.
fn block() -> Drawing {
    let (x, y) = (200.0, 250.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    let hole = [x + 60.0, y + 60.0];
    d.arcs
        .push([hole[0], hole[1], 9.0, 0.0, std::f64::consts::TAU]);
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]).words("THRU"),
        across(20.0, x, x + 60.0, 390.0),
        down(20.0, y, y + 60.0, 180.0),
        across(30.0, 500.0, 590.0, 400.0),
    ]);
    d
}

/// That block with a step that the views from above and from the right show only as a line. The front view alone would make a plate.
pub fn step_in_lines() -> Drawing {
    let mut d = block();
    d.solid.extend(box_of(500.0, 250.0, 590.0, 370.0));
    d.solid.push([530.0, 250.0, 530.0, 370.0]);
    d.solid.extend(box_of(200.0, 100.0, 440.0, 190.0));
    d.solid.push([200.0, 160.0, 440.0, 160.0]);
    d.sizes.push(across(10.0, 500.0, 530.0, 235.0));
    d
}

/// That block with a round corner of 8 mm in the view from the right, and no text gives its radius.
pub fn round_corner() -> Drawing {
    let mut d = block();
    d.solid.extend([
        [500.0, 250.0, 566.0, 250.0],
        [590.0, 274.0, 590.0, 370.0],
        [590.0, 370.0, 500.0, 370.0],
        [500.0, 370.0, 500.0, 250.0],
    ]);
    let turn = std::f64::consts::TAU;
    d.arcs.push([566.0, 274.0, 24.0, 0.75 * turn, 0.25 * turn]);
    d
}

/// A plate of 80 x 40 x 10 mm in three views, 3 points for a mm, with a hole for M3 in its middle. In the two other views its walls
/// are hidden lines, so many mm from the front, with a floor when they end inside.
pub fn tapped_plate(deep: f64, note: &'static str) -> Drawing {
    let (r, x, y) = (3.75, 100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(440.0, y, 470.0, y + 120.0));
    d.solid.extend(box_of(x, 60.0, x + 240.0, 90.0));
    let c = [x + 90.0, y + 60.0];
    d.arcs.push([c[0], c[1], r, 0.0, std::f64::consts::TAU]);
    let (right, up) = (440.0 + 3.0 * deep, 90.0 - 3.0 * deep);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, right, c[1] + off]);
        d.dashed.push([c[0] + off, 90.0, c[0] + off, up]);
    }
    if deep < 10.0 {
        d.dashed.push([right, c[1] - r, right, c[1] + r]);
        d.dashed.push([c[0] - r, up, c[0] + r, up]);
    }
    d.sizes.extend([
        across(80.0, x, x + 240.0, 300.0),
        down(40.0, y, y + 120.0, 60.0),
        across(30.0, x, c[0], 130.0),
        down(20.0, y, c[1], 370.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    let at = [c[0] + 10.0, c[1] - 10.0];
    d.notes.push((note, "thread", at));
    d
}

/// 100 x 50 x 60 mm, 3 points for a mm, with a slot from the right: a post at the left with a lip of 10 mm on top, which goes 40 mm
/// to the right. A round of `r` is cut into the edge of the lip. The sheet has no hidden lines. `placed`: with the size from the
/// front to its middle. The size of the round is the last one.
pub fn clamp(r: f64, placed: bool) -> Drawing {
    let (x0, top, front) = (100.0, 100.0, 400.0);
    let corners = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 10.0],
        [25.0, 10.0],
        [25.0, 38.0],
        [100.0, 38.0],
        [100.0, 50.0],
        [0.0, 50.0],
        [0.0, 0.0],
    ];
    let at = corners.map(|[x, y]| [x0 + 3.0 * x, front + 3.0 * y]);
    let mut d = Drawing::new();
    let steps = at.windows(2);
    d.solid
        .extend(steps.map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]));
    d.solid.extend(box_of(x0, top, x0 + 300.0, top + 180.0));
    let (edge, middle, by) = (x0 + 120.0, top + 90.0, 3.0 * r);
    d.solid.extend([
        [edge, top, edge, middle - by],
        [edge, middle + by, edge, top + 180.0],
    ]);
    let quarter = std::f64::consts::FRAC_PI_2;
    d.arcs.push([edge, middle, by, quarter, 2.0 * quarter]);
    if r > 15.0 {
        let half = 3.0 * (r * r - 225.0).sqrt();
        d.solid
            .push([edge - 45.0, middle - half, edge - 45.0, middle + half]);
    }
    d.sizes.extend([
        across(100.0, x0, x0 + 300.0, 580.0),
        down(50.0, front, front + 150.0, 60.0),
        across(40.0, x0, edge, 390.0),
        across(25.0, x0, x0 + 75.0, 570.0),
        down(10.0, front, front + 30.0, 420.0),
        down(38.0, front, front + 114.0, 430.0),
        down(60.0, top, top + 180.0, 60.0),
    ]);
    if placed {
        d.sizes.push(down(30.0, middle, top + 180.0, 70.0));
    }
    d.sizes
        .push(round("radius", r, [edge, middle], by, [2.2, 3.1, 4.0]));
    d
}
