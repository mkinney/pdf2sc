//! The kinds of shapes of the barrage, each with its truth: which rounds it has, by how it was made. README.md says what each limit is.
//! Provenance: original code; plane geometry.

use super::draw::{By, Oval, P, Path, Pen, Rand, SHEET};
use std::f64::consts::{PI, TAU};

/// A true round; one that is whole goes on for a full turn.
#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub centre: P,
    pub radius: f64,
    pub sweep: f64,
}

/// What a kind makes: what is drawn, and its rounds. None: no part of it is a whole circle.
pub type Made = (Vec<Path>, Vec<Round>);
type Maker = fn(&mut Rand) -> Made;

/// Points: what stands out by less cannot be seen to be no circle.
const SEEN: f64 = 0.15;

fn middle(r: &mut Rand) -> P {
    [0, 1].map(|_| SHEET / 2.0 + r.from(-5.0, 5.0))
}

fn round(r: &mut Rand, radius: f64) -> Oval {
    Oval {
        centre: middle(r),
        half: [radius; 2],
        tilt: 0.0,
    }
}

fn any(r: &mut Rand) -> Oval {
    let radius = r.radius(0.3, 400.0);
    round(r, radius)
}

fn truth(o: &Oval, sweep: f64) -> Round {
    Round {
        centre: o.centre,
        radius: o.half[0],
        sweep,
    }
}

/// So many strokes for a whole turn that none is shorter than half a step of the file.
fn many(r: &mut Rand, radius: f64) -> usize {
    let most = (TAU * radius / (0.5 * r.grid())).min(360.0) as usize;
    r.whole(24, most.max(24))
}

/// Curves or strokes for this much of a round.
fn either(r: &mut Rand, radius: f64, sweep: f64) -> By {
    let share = sweep.abs() / TAU;
    if r.coin() {
        By::Curves((4.0 * share).ceil() as usize)
    } else {
        By::Strokes((many(r, radius) as f64 * share).ceil() as usize)
    }
}

fn whole(r: &mut Rand, by: fn(&mut Rand, f64) -> By) -> (Oval, Path) {
    let o = any(r);
    let (by, from) = (by(r, o.half[0]), r.angle());
    (o, Path::round(&o, from, TAU, by))
}

fn drawn(r: &mut Rand) -> (Oval, Path) {
    whole(r, |r, radius| either(r, radius, TAU))
}

fn curves<const N: usize>(r: &mut Rand) -> Made {
    let (o, path) = whole(r, |_, _| By::Curves(N));
    (vec![path], vec![truth(&o, TAU)])
}

fn strokes(r: &mut Rand) -> (Oval, Path) {
    whole(r, |r, radius| By::Strokes(many(r, radius)))
}

/// Strokes that are so few that they can only be seen as round because it is small, or as it is hardly flat.
fn few(r: &mut Rand, [least, most]: [usize; 2], off: f64) -> Made {
    let n = r.whole(least, most);
    let largest = off / (1.0 - (PI / n as f64).cos());
    let radius = r.radius(0.3, largest);
    let (o, from) = (round(r, radius), r.angle());
    let path = Path::round(&o, from, TAU, By::Strokes(n));
    let all = if r.coin() {
        path.apart(r)
    } else {
        vec![path]
    };
    (all, vec![truth(&o, TAU)])
}

/// Quarters, each in curves or in strokes.
fn mixed(r: &mut Rand) -> (Oval, Path) {
    let (o, from) = (any(r), r.angle());
    let n = many(r, o.half[0]).div_ceil(4);
    let part = |i: usize| {
        let by = [By::Curves(1), By::Strokes(n)][i % 2];
        Path::round(&o, from + TAU / 4.0 * i as f64, TAU / 4.0, by)
    };
    let all = (1..4).fold(part(0), |all, i| all.then(&part(i)));
    (o, all)
}

/// Parts of one circle whose ends miss each other by up to one point.
fn missing(r: &mut Rand) -> Made {
    let (o, from, n) = (any(r), r.angle(), r.whole(1, 4));
    let gap = r.from(0.0, 1_f64.min(0.05 * o.half[0])) / o.half[0];
    let sweep = TAU / n as f64;
    let by = either(r, o.half[0], sweep);
    let part = |i: usize| Path::round(&o, from + sweep * i as f64, sweep - gap, by);
    ((0..n).map(part).collect(), vec![truth(&o, TAU)])
}

fn gap(r: &mut Rand) -> Made {
    let (o, from) = (any(r), r.angle());
    let sweep = TAU - r.from(1.0, 60.0).to_radians().max(1.5 / o.half[0]).min(PI / 3.0);
    let by = either(r, o.half[0], sweep);
    let path = Path::round(&o, from, sweep, by);
    let all = if r.coin() {
        path.apart(r)
    } else {
        vec![path]
    };
    (all, vec![truth(&o, sweep)])
}

/// Each dash by itself, as a curve or as one stroke; the pen draws nothing else.
fn dashes(r: &mut Rand, curved: bool) -> Made {
    let radius = r.radius(4.0, 400.0);
    let (o, from) = (round(r, radius), r.angle());
    let n = (TAU * radius / r.from(3.0, 6.0)).ceil().max(8.0);
    let by = [By::Strokes(1), By::Curves(1)][usize::from(curved)];
    let sweep = TAU / n * r.from(0.5, 0.75);
    let dash = |i: usize| Path::round(&o, from + TAU / n * i as f64, sweep, by).pen(Pen::Thin);
    ((0..n as usize).map(dash).collect(), vec![truth(&o, TAU)])
}

fn with_pen(r: &mut Rand, pen: Pen) -> Made {
    let (o, path) = drawn(r);
    (vec![path.pen(pen)], vec![truth(&o, TAU)])
}

fn centre_mark(r: &mut Rand) -> Made {
    let ((o, path), k) = (drawn(r), r.from(0.3, 1.4));
    let pen = [Pen::Edge, Pen::Thin, Pen::Chain][r.whole(0, 2)];
    let line = |t: f64| Path::new(&[o.at(t, k), o.at(t + PI, k)]).pen(pen);
    (
        vec![path, line(0.0), line(PI / 2.0)],
        vec![truth(&o, TAU)],
    )
}

/// One line, or many, that end on the circle where a stroke of it may end too. It is drawn in single strokes or curves.
fn touched(r: &mut Rand, lines: [usize; 2]) -> Made {
    let (o, path) = drawn(r);
    let mut all = path.apart(r);
    for _ in 0..r.whole(lines[0], lines[1]) {
        let t = match r.coin() {
            true => all[r.whole(0, path.steps.len() - 1)].start,
            false => o.at(r.angle(), 1.0),
        };
        let out = o.at(r.angle(), r.from(1.5, 2.0));
        let to = [0, 1].map(|k| t[k] + (out[k] - o.centre[k]));
        all.push(Path::new(&[t, to]));
    }
    (all, vec![truth(&o, TAU)])
}

fn thread(r: &mut Rand) -> Made {
    let ((o, path), by) = (drawn(r), r.from(1.1, 1.3));
    let outer = Oval {
        half: o.half.map(|h| h * by),
        ..o
    };
    let how = either(r, outer.half[0], 0.75 * TAU);
    let arc = Path::round(&outer, r.angle(), 0.75 * TAU, how).pen(Pen::Thin);
    (vec![path, arc], vec![truth(&o, TAU), truth(&outer, 0.75 * TAU)])
}

fn around_one_middle(r: &mut Rand) -> Made {
    let first = any(r);
    let (mut all, mut rounds, mut half) = (Vec::new(), Vec::new(), first.half[0]);
    for _ in 0..r.whole(2, 3) {
        let o = Oval {
            half: [half; 2],
            ..first
        };
        let by = either(r, half, TAU);
        all.extend(Path::round(&o, r.angle(), TAU, by).apart(r));
        rounds.push(truth(&o, TAU));
        half = half * r.from(0.5, 0.9) - 0.1;
        if half < 0.3_f64.max(8.0 * r.grid()) {
            break;
        }
    }
    r.shuffle(&mut all);
    (all, rounds)
}

/// Sides and rounds in turn, as one path or each piece by itself.
fn outline(r: &mut Rand, parts: &[Path], closed: bool, rounds: Vec<Round>) -> Made {
    let all = parts[1..].iter().fold(parts[0].clone(), |a, p| a.then(p));
    let all = if closed { all.closed() } else { all };
    (if r.coin() { all.apart(r) } else { vec![all] }, rounds)
}

fn slot(r: &mut Rand) -> Made {
    let (a, tilt) = (any(r), r.angle());
    let long = (a.half[0] * r.from(0.3, 2.0)).max(0.5 + 2.0 * r.grid());
    let a = Oval { tilt, ..a };
    let b = Oval {
        centre: a.at(0.0, long / a.half[0]),
        ..a
    };
    let by = either(r, a.half[0], PI);
    let parts = [
        Path::round(&a, PI / 2.0, PI, by),
        Path::round(&b, -PI / 2.0, PI, by),
    ];
    outline(r, &parts, true, vec![truth(&a, PI), truth(&b, PI)])
}

fn fillet(r: &mut Rand) -> Made {
    let (o, from, sweep) = (any(r), r.angle(), r.from(PI / 4.0, PI * 0.75));
    let long = o.half[0] * r.from(1.0, 3.0) + 9.0;
    let side = |t: f64, way: f64| {
        let (p, q) = (o.at(t, 1.0), o.at(t + PI / 2.0, 1.0));
        [0, 1].map(|k| p[k] + way * long * (q[k] - o.centre[k]) / o.half[0])
    };
    let by = either(r, o.half[0], sweep);
    let parts = [
        Path::new(&[side(from, -1.0)]),
        Path::round(&o, from, sweep, by),
        Path::new(&[side(from + sweep, 1.0)]),
    ];
    outline(r, &parts, false, vec![truth(&o, sweep)])
}

fn keyhole(r: &mut Rand) -> Made {
    let (o, half) = (any(r), r.from(0.15, 0.6));
    let o = Oval { tilt: r.angle(), ..o };
    let by = either(r, o.half[0], TAU - 2.0 * half);
    let foot = |t: f64| {
        let [p, q] = [o.at(t, 1.0), o.at(0.0, 2.0)];
        [0, 1].map(|k| p[k] + q[k] - o.centre[k])
    };
    let parts = [
        Path::round(&o, half, TAU - 2.0 * half, by),
        Path::new(&[foot(-half), foot(half)]),
    ];
    outline(r, &parts, true, vec![truth(&o, TAU - 2.0 * half)])
}

/// So many percent flatter than round, and so much that it can be seen.
fn oval(r: &mut Rand, flat: [f64; 2]) -> Made {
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

fn polygon(r: &mut Rand, sides: usize, seen: f64) -> Made {
    let least = (seen + 2.0 * r.grid()) / (1.0 - (PI / sides as f64).cos());
    let radius = r.radius(least, 400.0);
    let path = Path::round(&round(r, radius), r.angle(), TAU, By::Strokes(sides));
    (if r.coin() { path.apart(r) } else { vec![path] }, vec![])
}

/// A box with round corners; they are its rounds. A letter O is a small one that is narrow.
fn soft_box(r: &mut Rand, side: f64, high: f64, corner: f64) -> Made {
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

fn letter(r: &mut Rand) -> Made {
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

fn spiral(r: &mut Rand) -> Made {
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

fn cloud(r: &mut Rand) -> Made {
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

/// Whole circles and parts of one first, then what is none.
pub const KINDS: [(&str, Maker); 36] = [
    ("circle, 4 curves", curves::<4>),
    ("circle, 8 curves", curves::<8>),
    ("circle, 2 curves", curves::<2>),
    ("circle, 4 curves, each by itself", |r| {
        let (o, path) = whole(r, |_, _| By::Curves(4));
        (path.apart(r), vec![truth(&o, TAU)])
    }),
    ("circle, two half arcs", |r| {
        let (o, from) = (any(r), r.angle());
        let half = |from| Path::round(&o, from, PI, By::Curves(2));
        (vec![half(from), half(from + PI)], vec![truth(&o, TAU)])
    }),
    ("circle, 24 to 360 strokes", |r| {
        let (o, path) = strokes(r);
        (vec![path], vec![truth(&o, TAU)])
    }),
    ("circle, 24 to 360 single strokes", |r| {
        let (o, path) = strokes(r);
        (path.apart(r), vec![truth(&o, TAU)])
    }),
    ("circle, 13 to 23 strokes", |r| few(r, [13, 23], 0.3)),
    ("small circle, 7 to 12 strokes", |r| few(r, [7, 12], 0.06)),
    ("circle, strokes and curves", |r| {
        let (o, path) = mixed(r);
        (vec![path], vec![truth(&o, TAU)])
    }),
    ("circle, single strokes and curves", |r| {
        let (o, path) = mixed(r);
        (path.apart(r), vec![truth(&o, TAU)])
    }),
    ("circle, its ends miss each other", missing),
    ("circle, drawn twice", |r| {
        let (o, path) = drawn(r);
        (vec![path.clone(), path], vec![truth(&o, TAU)])
    }),
    ("circle, a dashed pen", |r| with_pen(r, Pen::Dashed)),
    ("circle, a dash-dotted pen", |r| with_pen(r, Pen::Chain)),
    ("circle, each dash a curve", |r| dashes(r, true)),
    ("circle, each dash a stroke", |r| dashes(r, false)),
    ("circle with a gap", gap),
    ("circle with a centre mark", centre_mark),
    ("circle that a leader touches", |r| touched(r, [1, 1])),
    ("circle that a hatch touches", |r| touched(r, [4, 20])),
    ("hole with its thread", thread),
    ("circles around one middle", around_one_middle),
    ("slot", slot),
    ("fillet", fillet),
    ("keyhole", keyhole),
    ("none: oval, 1 to 4 % flat", |r| oval(r, [1.0, 4.0])),
    ("none: oval, 5 to 30 % flat", |r| oval(r, [5.0, 30.0])),
    ("none: hexagon", |r| polygon(r, 6, 0.04)),
    ("none: 3 to 5 sides", |r| {
        let n = r.whole(3, 5);
        polygon(r, n, SEEN)
    }),
    ("none: 7 to 12 sides", |r| {
        let n = r.whole(7, 12);
        polygon(r, n, SEEN)
    }),
    ("none: square with round corners", |r| {
        let (side, corner) = (r.radius(3.0, 500.0), r.from(0.1, 0.45));
        soft_box(r, side, 1.0, corner)
    }),
    ("none: letter O or 0", letter),
    ("none: short slot", |r| {
        let (side, high) = (r.radius(3.0, 300.0), r.from(1.1, 1.3));
        soft_box(r, side, high, 0.5)
    }),
    ("none: spiral", spiral),
    ("none: cloud", cloud),
];
