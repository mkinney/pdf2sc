//! Small holes by chance, each with a round of its own about its middle, beside an edge, a step or another hole (#572): what comes out
//! with "Build it" and with "Stop and tell me" is never a hole at a wrong place without a mark.
//! Provenance: original code, on made-up sheets.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::model::Curve;
use crate::over_round_tests::with;
use crate::part::Built;
use crate::tried::Doubt;
use serde_json::Value;
use std::f64::consts::TAU;

const CASES: u64 = 300;
/// The view from above and the one from the front, in points.
const X: f64 = 100.0;
const Y: f64 = 60.0;
const TOP: f64 = 240.0;
const LOW: f64 = 300.0;
const WIDE: f64 = 180.0;
const HIGH: f64 = 120.0;

/// Numbers by chance, the same ones each time (splitmix64).
struct Luck(u64);

impl Luck {
    /// From 0 to 1.
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[((self.next() * all.len() as f64) as usize).min(all.len() - 1)]
    }
}

struct Case {
    file: Value,
    /// What it is, for a person who reads that the test is red.
    about: String,
    /// The diameter of the hole and how far from the left its middle is, in mm.
    hole: [f64; 2],
    /// So many mm are nothing on paper: 0.02 points.
    off: f64,
}

fn case(seed: u64) -> Case {
    let mut luck = Luck(seed * 7919 + 1);
    let own = ["chamfer", "countersink", "thread"][(seed % 3) as usize];
    let beside = ["edge", "step", "hole"][(seed / 3 % 3) as usize];
    // To its near edge, its middle or its far edge.
    let way = luck.one_of(&[-1.0, 0.0, 1.0, -1.0, 1.0]);
    // Every second one is so small that edge and middle are one place.
    let r = match seed % 2 {
        0 => luck.between(0.2, 0.8),
        _ => luck.between(0.8, 2.0),
    };
    // Points for a mm: the drill of M8 has 6.8 mm, however small it is drawn.
    let by = if own == "thread" { r / 3.4 } else { 3.0 };
    let mm = |points: f64| (points / by * 1e4).round() / 1e4;
    let on = |points: f64| mm(points) * by;
    let r = on(r);
    let c = [X + on(luck.between(60.0, 90.0)), Y + on(75.0)];
    let end = c[0] + way * r;
    let gap = luck.between(0.0, 1.0) * luck.one_of(&[-1.0, 1.0]);
    let there = X + on(end - X + gap);

    // On two of seven sheets nothing says how far from the left that is.
    let mut placed = vec![across(mm(there - X), X, there, 30.0)];

    let mut d = Drawing::new();
    let (right, under) = (X + WIDE, Y + HIGH);
    d.sizes.extend([
        across(mm(WIDE), X, right, 340.0),
        down(mm(LOW - TOP), TOP, LOW, 60.0),
        down(mm(HIGH), Y, under, 60.0),
    ]);
    d.solid.extend(box_of(X, TOP, right, LOW));
    let mut walls = Vec::new();
    if beside == "step" {
        let deep = Y + on(30.0);
        d.solid.extend([
            [X, Y, there, Y],
            [there, Y, there, deep],
            [there, deep, right, deep],
            [right, deep, right, under],
            [right, under, X, under],
            [X, under, X, Y],
        ]);
        d.sizes.push(down(mm(30.0), Y, deep, 300.0));
        walls.push(there);
    } else {
        d.solid.extend(box_of(X, Y, right, under));
    }
    if beside == "edge" {
        let [far, high, low] = [there + on(24.0), Y + on(15.0), Y + on(33.0)];
        d.solid.extend(box_of(there, high, far, low));
        d.sizes.extend([
            across(mm(far - there), there, far, 30.0),
            down(mm(high - Y), Y, high, 300.0),
            down(mm(low - high), high, low, 300.0),
        ]);
        walls.extend([there, far]);
    }
    if beside == "hole" {
        // Its middle or one of its edges is there.
        let (wide, part) = (on(9.0), luck.one_of(&[0.0, 1.0, -1.0]));
        let its = [there + part * wide, Y + on(20.0)];
        d.arcs.push([its[0], its[1], wide, 0.0, TAU]);
        d.sizes.extend([
            round("diameter", 2.0 * mm(9.0), its, wide, [0.3, 2.4, 4.5]).words("THRU"),
            down(mm(its[1] - Y), Y, its[1], 300.0),
        ]);
        placed = vec![across(mm(its[0] - X), X, its[0], 30.0)];
        walls.extend([its[0] - wide, its[0] + wide]);
    }
    if seed % 7 > 1 {
        d.sizes.extend(placed);
    }
    d.dashed.extend(walls.iter().map(|x| [*x, TOP, *x, LOW]));

    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    let size = round("diameter", 2.0 * mm(r), c, r, [0.3, 2.4, 4.5]);
    if own == "thread" {
        d.dashed_arcs
            .push([c[0], c[1], r * luck.between(1.12, 1.2), 0.0, TAU]);
        let walls = [-r, r].map(|off| [c[0] + off, TOP, c[0] + off, LOW]);
        d.dashed.extend(walls);
        d.notes
            .push(("M8 THRU", "thread", [c[0] + 8.0, c[1] - 8.0]));
    } else {
        let (leg, note) = match own {
            "chamfer" => (1.5, "0.5 X 45°"),
            _ => (6.0, "2 X 45°"),
        };
        d.arcs.push([c[0], c[1], r + leg, 0.0, TAU]);
        for side in [-1.0, 1.0] {
            let [wall, mouth] = [c[0] + side * r, c[0] + side * (r + leg)];
            d.solid
                .extend([[wall, LOW, wall, TOP + leg], [wall, TOP + leg, mouth, TOP]]);
        }
        d.solid.push([c[0] - r, TOP + leg, c[0] + r, TOP + leg]);
        let hatch = |i: f64| [X + 6.0 * i, LOW - 2.0, X + 6.0 * i + 8.0, LOW - 10.0];
        d.thin.extend((1..6).map(|i| hatch(f64::from(i))));
        d.notes
            .push((note, "other", [c[0] + r + leg / 2.0, TOP + leg / 2.0]));
        d.sizes.push(size.words("THRU"));
    }
    // The length to the hole stands over the view from above, or below the one from the front.
    let row = luck.one_of(&[40.0, 40.0, 320.0]);
    d.sizes.extend([
        across(mm(end - X), X, end, row),
        down(mm(c[1] - Y), Y, c[1], 80.0),
    ]);
    Case {
        file: d.file(),
        about: format!(
            "{seed}: {own}, radius {r:.3} points, to {way} of it, {beside} {gap:.3} beside, at {row}"
        ),
        hole: [2.0 * mm(r), mm(c[0] - X)],
        off: 0.02 / by,
    }
}

/// How far from the left the hole of this diameter is built.
fn place(built: &Built, diameter: f64) -> Option<f64> {
    let curves = built.features.iter().flat_map(|f| &f.curves);
    let mut its = curves.filter_map(|curve| match curve {
        Curve::Circle {
            centre,
            diameter: d,
        } if (d.value - diameter).abs() < 1e-3 => Some(centre[0].value),
        _ => None,
    });
    its.next()
}

/// Whether the report asks where this hole is.
fn marked(built: &Built) -> bool {
    let about = ["to the edge or the middle of the hole?", "measured"];
    let asks = built.params.checks.iter().map(|c| c.row());
    asks.into_iter()
        .any(|a| about.iter().any(|t| a.contains(t)))
}

fn outcome(case: &Case, doubt: Doubt) -> &'static str {
    let Ok(built) = with(case.file.clone(), doubt) else {
        return "question";
    };
    let [diameter, x] = case.hole;
    let right = place(&built, diameter).is_some_and(|at| (at - x).abs() < case.off);
    match (right, marked(&built)) {
        (true, false) => "right",
        (true, true) => "right, marked",
        (false, true) => "wrong, marked",
        (false, false) => "wrong without a mark",
    }
}

#[test]
fn no_small_hole_stands_at_a_wrong_place_without_a_mark() {
    let some = |first: u64| -> Vec<String> {
        let seeds = (first..CASES).step_by(4);
        let lines = seeds.map(|seed| {
            let case = case(seed);
            let [build, stop] = [Doubt::Build, Doubt::Stop].map(|d| outcome(&case, d));
            format!("{} | {build} | {stop}", case.about)
        });
        lines.collect()
    };
    let all: Vec<String> = std::thread::scope(|s| {
        let four: Vec<_> = (0..4).map(|i| s.spawn(move || some(i))).collect();
        let lines = four.into_iter().flat_map(|t| t.join().expect("no panic"));
        lines.collect()
    });
    // With --nocapture: to compare two states of the code.
    all.iter().for_each(|line| println!("CASE {line}"));
    let is = |what: &str| all.iter().filter(|l| l.contains(what)).count();
    let wrong: Vec<&String> = all.iter().filter(|l| l.contains("without")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Else the sheets would try nothing.
    assert!(is("| right") > 60, "{all:#?}");
}
