//! Is a line of the sheet among what was found on its picture? Each true shape is looked at in places along it.
//! Provenance: original code; the limits are those of the count in #551.

use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::Point;
use std::f64::consts::TAU;

pub const KINDS: [&str; 6] = ["outline", "thin", "dashed", "slanted", "circle", "arc"];
const OUTLINE: usize = 0;
const THIN: usize = 1;
pub const DASHED: usize = 2;
const SLANTED: usize = 3;
const CIRCLE: usize = 4;
const ARC: usize = 5;

/// "runs on": one found line covers it and goes on past its end.
pub const STATES: [&str; 4] = ["whole", "pieces", "runs on", "missed"];

/// Points: what is shorter is not counted. The full sheets have letters whose strokes are lines, up to 6 points long.
const SHORTEST: f64 = 7.0;
/// So much of a line has to lie under one found line, and under all of them for "pieces" (of a dashed line less is ink).
const WHOLE: f64 = 0.85;
const PIECES: f64 = 0.5;
const PIECES_DASHED: f64 = 0.25;

#[derive(Clone, Copy, Debug)]
pub enum Form {
    Line([Point; 2]),
    /// Its middle, radius, where it begins and how far it turns.
    Round(Point, f64, f64, f64),
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub form: Form,
    pub kind: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Judged {
    pub state: usize,
    /// It is whole, and the reader says that it has dashes.
    pub dashed: bool,
}

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Form {
    fn long(&self) -> f64 {
        match self {
            Form::Line([a, b]) => distance(*a, *b),
            Form::Round(_, radius, _, sweep) => radius * sweep,
        }
    }

    fn at(&self, share: f64) -> Point {
        match self {
            Form::Line([a, b]) => [0, 1].map(|k| a[k] + share * (b[k] - a[k])),
            Form::Round(c, radius, from, sweep) => {
                let (sin, cos) = (from + share * sweep).sin_cos();
                [c[0] + radius * cos, c[1] + radius * sin]
            }
        }
    }

    /// Does this place lie on it, give or take `near`?
    fn holds(&self, p: Point, near: f64) -> bool {
        match self {
            Form::Line([a, b]) => {
                let long = distance(*a, *b).max(1e-9);
                let way = [0, 1].map(|k| (b[k] - a[k]) / long);
                let to = [p[0] - a[0], p[1] - a[1]];
                let along = to[0] * way[0] + to[1] * way[1];
                let off = (to[0] * way[1] - to[1] * way[0]).abs();
                off < near && along > -near && along < long + near
            }
            Form::Round(c, radius, from, sweep) => {
                let turn = ((p[1] - c[1]).atan2(p[0] - c[0]) - from).rem_euclid(TAU);
                let over = near / radius.max(near);
                (distance(p, *c) - radius).abs() < near
                    && (turn < sweep + over || turn > TAU - over)
            }
        }
    }

    /// The same form, and a line that lies the same way.
    fn is_like(&self, other: &Form) -> bool {
        match (self, other) {
            (Form::Line([a, b]), Form::Line([c, d])) => {
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
                let by = u[0].hypot(u[1]) * v[0].hypot(v[1]);
                (u[0] * v[1] - u[1] * v[0]).abs() < 0.17 * by
            }
            (Form::Round(..), Form::Round(..)) => true,
            _ => false,
        }
    }
}

impl Shape {
    pub fn ends(&self) -> [Point; 2] {
        [self.form.at(0.0), self.form.at(1.0)]
    }
}

/// All that the PDF draws. `turn`: in radians, about the middle of the page, as the picture of it was turned.
pub fn true_shapes(page: &Page, turn: f64) -> Vec<Shape> {
    let (sin, cos) = turn.sin_cos();
    let middle = [page.width / 2.0, page.height / 2.0];
    let to = |p: Point| {
        let [u, v] = [p[0] - middle[0], p[1] - middle[1]];
        [middle[0] + cos * u - sin * v, middle[1] + sin * u + cos * v]
    };
    let widths = || {
        page.lines
            .iter()
            .filter_map(|(_, pen)| Some(pen.as_ref()?.width))
    };
    let (low, high) = widths().fold((f64::MAX, 0.0_f64), |(l, h), w| (l.min(w), h.max(w)));
    let heavy = (low * high).sqrt();
    let mut out = Vec::new();
    for (ends, pen) in &page.lines {
        let way = [0, 1].map(|k| (ends[1][k] - ends[0][k]).abs());
        let kind = match pen {
            Some(pen) if pen.dash != "none" => DASHED,
            _ if way[0].min(way[1]) > 0.01 * way[0].max(way[1]) => SLANTED,
            Some(pen) if pen.width > heavy => OUTLINE,
            _ => THIN,
        };
        let form = Form::Line(ends.map(to));
        out.push(Shape { form, kind });
    }
    for (arc, pen) in &page.arcs {
        let whole = arc.sweep > TAU - 0.01;
        let kind = match (pen.dash != "none", whole) {
            // Rounds with dashes are no case for the reader of pictures yet.
            (true, _) => continue,
            (_, true) => CIRCLE,
            _ => ARC,
        };
        let form = Form::Round(to(arc.centre), arc.radius, arc.from + turn, arc.sweep);
        out.push(Shape { form, kind });
    }
    out.retain(|s| s.form.long() > SHORTEST);
    out
}

/// What the reader found, and whether it says that it has dashes. `times`: how many points of the sheet one of its points is.
pub fn found_shapes(page: &Page, times: f64) -> Vec<(Form, bool)> {
    let to = |p: Point| p.map(|v| v * times);
    let lines = page.lines.iter().map(|(ends, pen)| {
        let dashed = pen.as_ref().is_some_and(|p| p.dash != "none");
        (Form::Line(ends.map(to)), dashed)
    });
    let arcs = page.arcs.iter().map(|(a, _)| {
        let form = Form::Round(to(a.centre), a.radius * times, a.from, a.sweep);
        (form, false)
    });
    lines.chain(arcs).collect()
}

/// `pixel`: how many points a dot of the picture is.
pub fn judged(truth: &Shape, found: &[(Form, bool)], pixel: f64) -> Judged {
    let near = (1.5 * pixel).max(0.6);
    let long = truth.form.long();
    let n = (long.ceil() as usize).clamp(20, 400);
    let places: Vec<Point> = (0..=n)
        .map(|i| truth.form.at(i as f64 / n as f64))
        .collect();
    let mut covered = vec![false; places.len()];
    let mut state = None;
    let mut dashed = false;
    for (form, has_dashes) in found.iter().filter(|f| f.0.is_like(&truth.form)) {
        let on: Vec<bool> = places.iter().map(|p| form.holds(*p, near)).collect();
        let share = on.iter().filter(|o| **o).count() as f64 / places.len() as f64;
        on.iter().zip(&mut covered).for_each(|(o, c)| *c |= o);
        if share < WHOLE {
            continue;
        }
        let past = form.long() - share * long;
        let runs_on = past > 0.15 * long && past > 3.0;
        if !runs_on {
            dashed = *has_dashes;
            state = Some(0);
            break;
        }
        state = Some(2);
    }
    let share = covered.iter().filter(|c| **c).count() as f64 / places.len() as f64;
    let enough = if truth.kind == DASHED {
        PIECES_DASHED
    } else {
        PIECES
    };
    let state = state.unwrap_or(if share >= enough { 1 } else { 3 });
    Judged { state, dashed }
}
