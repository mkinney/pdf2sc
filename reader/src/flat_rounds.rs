//! A closed ring that is drawn a little flatter or narrower than round (#598): short strokes, or curves. An SVG with rounded places has
//! such holes: each half of the circle is an arc of the right radius, and a little less than a half. It is taken as a circle that is as
//! wide as its longer way, which is also the true one of a circle that is seen aslant, and it keeps its strokes. `against.rs` gives them
//! back where the lines of the page say that it is none, and sizes/drawn_flat.rs where two sizes do, and marks it when no number confirms it.
//! Provenance: original code; plane geometry, and the second harmonic of the distance from the middle (Fourier).

mod against;

use crate::shapes::{Arc, Point, Run, arc_on, best_circle, distance};
use std::f64::consts::{FRAC_PI_4, TAU};

/// Of its longer way: what is flatter is meant as an oval. The places of a ring that is 4 % flatter are rounded too.
const FLATTEST: f64 = 0.042;
/// Points: so far a place may be off, as in `ring_of` (shapes.rs).
const SLIP: f64 = 0.11;
/// Of half of what it is flatter: two arcs that meet in a corner leave the even form by so much.
const CORNERED: f64 = 0.6;
/// How much longer than the middle one a stroke may be, and how much shorter: a slot has two others between its ends.
const EVEN: f64 = 1.35;
/// Strokes, with the first place once more.
const LEAST: usize = 13;
/// Points.
const CLOSED: f64 = 0.05;

/// How such a ring is drawn.
#[derive(Clone, Debug)]
pub struct Flat {
    /// Its places, the first one again at the end.
    pub(crate) ring: Vec<Point>,
    /// Across its middle, in points.
    pub long: f64,
    pub short: f64,
}

impl Flat {
    /// How much flatter than round it is, in percent: 1 at least.
    pub fn percent(&self) -> u32 {
        (100.0 * (1.0 - self.short / self.long)).round().max(1.0) as u32
    }

    /// Does its longer way run up and down?
    pub fn is_narrow(&self) -> bool {
        self.way()
            .is_some_and(|way| (way.sin().abs() - way.cos().abs()) > 0.0)
    }

    /// The angle of its longer way.
    pub(crate) fn way(&self) -> Option<f64> {
        let ring = self.ring.get(1..)?;
        let (centre, _) = best_circle(ring)?;
        Some(harmonic(ring, centre).1)
    }
}

/// The mean distance from the middle, the angle at which it is longest, and by how much it goes up and down twice in a round.
fn harmonic(ring: &[Point], centre: Point) -> (f64, f64, f64) {
    let (mut mean, mut cos, mut sin) = (0.0, 0.0, 0.0);
    for p in ring {
        let twice = 2.0 * (p[1] - centre[1]).atan2(p[0] - centre[0]);
        let far = distance(*p, centre);
        mean += far;
        cos += far * twice.cos();
        sin += far * twice.sin();
    }
    let n = ring.len() as f64;
    let (cos, sin) = (2.0 * cos / n, 2.0 * sin / n);
    (mean / n, sin.atan2(cos) / 2.0, cos.hypot(sin))
}

/// Are all strokes about equally long?
fn is_even(points: &[Point]) -> bool {
    let mut long: Vec<f64> = points.windows(2).map(|w| distance(w[0], w[1])).collect();
    long.sort_by(f64::total_cmp);
    let (least, middle, most) = (long[0], long[long.len() / 2], long[long.len() - 1]);
    // Two ends of a stroke are off, each by a little.
    most <= EVEN * middle + SLIP && least >= middle / EVEN - SLIP
}

/// The circle that such a ring is meant as. Only for a whole run that is no circle by the closer rules.
pub(crate) fn flat_round(run: &Run) -> Option<Arc> {
    let Run { points, bent } = run;
    let curves = bent.iter().filter(|b| **b).count();
    if points.len() < LEAST || (curves != 0 && curves != bent.len()) {
        return None;
    }
    if distance(points[0], points[points.len() - 1]) > CLOSED || !is_even(points) {
        return None;
    }
    let ring = &points[1..];
    let (centre, _) = best_circle(ring)?;
    let far = ring.iter().map(|p| distance(*p, centre));
    let half = far.clone().fold(0.0, f64::max);
    let least = far.fold(f64::MAX, f64::min);
    if half - least > FLATTEST * half + SLIP / 2.0 {
        return None;
    }
    // It is flat one way only. A shape with more sides than two is none.
    let (mean, way, by) = harmonic(ring, centre);
    let is_on = |p: &Point| {
        let angle = (p[1] - centre[1]).atan2(p[0] - centre[0]);
        let even = mean + by * (2.0 * (angle - way)).cos();
        (distance(*p, centre) - even).abs() <= SLIP + CORNERED * by
    };
    if !ring.iter().all(is_on) {
        return None;
    }
    let arc = arc_on(points, (centre, half), half - least + 1e-6)?;
    (arc.sweep > TAU - 0.05).then(|| Arc {
        sweep: TAU,
        flat: Some(Box::new(Flat {
            ring: points.clone(),
            long: 2.0 * half,
            short: 2.0 * least,
        })),
        ..arc
    })
}

/// The way along which it is longest, when that is level (0) or upright (1); none when it lies aslant.
fn axis_of(flat: &Flat) -> Option<usize> {
    let way = flat.way()?;
    let (sin, cos) = (way.sin().abs(), way.cos().abs());
    (sin.min(cos) < (FRAC_PI_4 / 4.0).sin()).then_some(usize::from(sin > cos))
}
