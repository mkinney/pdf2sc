//! The shapes of the barrage that are no circle: ovals, polygons, boxes with round corners, letters, spirals, clouds and rounds with flats.
//! Provenance: original code; plane geometry.

use super::draw::{By, Oval, P, Path, Rand};
use super::kinds::{Made, either, middle, outline, round};
use std::f64::consts::{PI, TAU};

/// Points: what stands out by less cannot be seen to be no circle.
pub const SEEN: f64 = 0.15;

/// So many percent flatter than round, and so much that it can be seen.
pub fn oval(r: &mut Rand, flat: [f64; 2]) -> Made {
    let flat = r.from(flat[0], flat[1]) / 100.0;
    let radius = r.radius((SEEN + 2.0 * r.grid()) / flat, 400.0);
    let o = Oval {
        half: [radius, radius * (1.0 - flat)],
        tilt: [r.angle(), 0.0, PI / 2.0][r.whole(0, 2)],
        ..round(r, radius)
    };
    let by = either(r, radius, TAU);
    let path = Path::round(&o, 0.0, TAU, by);
    (if r.coin() { path.apart(r) } else { vec![path] }, vec![])
}

pub fn polygon(r: &mut Rand, sides: usize, seen: f64) -> Made {
    let least = (seen + 2.0 * r.grid()) / (1.0 - (PI / sides as f64).cos());
    let radius = r.radius(least, 400.0);
    let path = Path::round(&round(r, radius), r.angle(), TAU, By::Strokes(sides));
    (if r.coin() { path.apart(r) } else { vec![path] }, vec![])
}

/// A box with round corners; they are its rounds. A letter O is a small one that is narrow.
pub fn soft_box(r: &mut Rand, side: f64, high: f64, corner: f64) -> Made {
    let (o, turned) = (middle(r), corner * side);
    let by = either(r, turned, PI / 2.0);
    let at = |k: usize| Oval {
        centre: [
            o[0] + [1.0, -1.0, -1.0, 1.0][k] * (side / 2.0 - turned),
            o[1] + [1.0, 1.0, -1.0, -1.0][k] * (side * high / 2.0 - turned),
        ],
        half: [turned; 2],
        tilt: 0.0,
    };
    let part = |k: usize| Path::round(&at(k), PI / 2.0 * k as f64, PI / 2.0, by);
    outline(r, &[0, 1, 2, 3].map(part), true, vec![])
}

pub fn letter(r: &mut Rand) -> Made {
    let (wide, high) = (r.from(1.5, 8.0), r.from(1.2, 1.7));
    let wide = wide.max(8.0 * r.grid());
    if r.coin() {
        return soft_box(r, wide, high, 0.5);
    }
    let o = Oval {
        half: [wide / 2.0, wide * high / 2.0],
        ..round(r, 1.0)
    };
    let by = either(r, wide / 2.0, TAU);
    (vec![Path::round(&o, r.angle(), TAU, by)], vec![])
}

pub fn spiral(r: &mut Rand) -> Made {
    let (o, turns) = (middle(r), r.from(1.0, 3.0));
    let (least, by) = (r.radius(2.0, 150.0), r.from(0.1, 0.6));
    let n = (turns * r.from(30.0, 90.0)) as usize;
    let at = |i: usize| {
        let t = TAU * turns * i as f64 / n as f64;
        let far = least * (1.0 + by * t / TAU);
        [o[0] + far * t.cos(), o[1] + far * t.sin()]
    };
    let points: Vec<P> = (0..=n).map(at).collect();
    (vec![Path::new(&points)], vec![])
}

pub fn cloud(r: &mut Rand) -> Made {
    let (radius, n) = (r.radius(8.0, 300.0), r.whole(6, 20));
    let o = round(r, radius);
    let bump = Oval {
        half: [1.1 * radius * (PI / n as f64).sin(); 2],
        ..o
    };
    let open = (1.0_f64 / 1.1).asin();
    let by = either(r, bump.half[0], TAU - 2.0 * open);
    let part = |i: usize| {
        let t = TAU / n as f64 * i as f64;
        let bump = Oval {
            centre: o.at(t, 1.0),
            ..bump
        };
        Path::round(&bump, t - PI + open, TAU - 2.0 * open, by)
    };
    let parts: Vec<Path> = (0..n).map(part).collect();
    outline(r, &parts, true, vec![])
}

/// A round with one flat or two: side by side, opposite each other, or anywhere. Its corners all lie on the circle.
pub fn flats(r: &mut Rand) -> Made {
    let deep = SEEN + 2.0 * r.grid() + r.from(0.0, 1.0);
    let radius = r.radius(10.0 * deep, 400.0);
    let (o, start) = (round(r, radius), r.angle());
    let flat = 2.0 * (1.0 - deep / radius).acos();
    let rest = TAU - 2.0 * flat;
    let first = rest * [0.0, 0.5, r.from(0.1, 0.9)][r.whole(0, 2)];
    let sweeps = match r.coin() {
        true => vec![flat, TAU - flat],
        false => vec![flat, first, flat, rest - first],
    };
    let (mut parts, mut at) = (Vec::new(), start);
    for (i, sweep) in sweeps.into_iter().enumerate().filter(|(_, s)| *s > 0.0) {
        let by = match i % 2 {
            0 => By::Strokes(1),
            // A flat that is as long as the strokes beside it is a step like them: nobody can tell.
            _ => match either(r, radius, sweep) {
                By::Strokes(n) => By::Strokes(n.max((2.0 * sweep / flat).ceil() as usize)),
                by => by,
            },
        };
        parts.push(Path::round(&o, at, sweep, by));
        at += sweep;
    }
    outline(r, &parts, true, vec![])
}
