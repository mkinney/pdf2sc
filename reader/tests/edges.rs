//! Edges of a part that lie in a row are no dashed line and no centre line, however even they are (#565): lands between slots, fins,
//! grooves, and the two halves of a parting line beside the circles of a collar. Where other lines begin at a gap, it is a gap of the
//! part. Each sheet is one of faulty.rs with the edges in its free lower part. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/lower.rs"]
mod lower;
#[path = "common/worn.rs"]
mod worn;

use lower::{LOOKS, Line, lines};
use worn::Lot;

/// Points of a mm on the sheet, where the letters are 3.5 mm high.
const MM: f64 = 2.05;
/// The pen of the other lines on the sheet, so that there is one pen only in the free part, and a heavy one as of outlines.
const PENS: [f64; 2] = [0.6, 1.4];

/// A plate whose upper edge is cut by slots: how long each land is, how wide the slot behind it, and how deep. In points.
struct Comb {
    at: [f64; 2],
    high: f64,
    lands: Vec<[f64; 3]>,
    /// It stands upright: x and y change places.
    turned: bool,
}

impl Comb {
    /// In mm.
    fn of(high: f64, lands: &[[f64; 3]]) -> Self {
        Self {
            at: [60.0, 12.0],
            high: high * MM,
            lands: lands.iter().map(|l| l.map(|v| v * MM)).collect(),
            turned: false,
        }
    }

    fn place(&self, x: f64, y: f64) -> [f64; 2] {
        let [u, v] = if self.turned { [y, x] } else { [x, y] };
        [self.at[0] + u, self.at[1] + v]
    }

    /// The ends of each land.
    fn tops(&self) -> Vec<[[f64; 2]; 2]> {
        let mut x = 0.0;
        let one = |[land, slot, _]: &[f64; 3]| {
            let ends = [x, x + land].map(|x| self.place(x, self.high));
            x += land + slot;
            ends
        };
        self.lands.iter().map(one).collect()
    }

    /// Behind the last land there is no slot.
    fn draw(&self, pen: f64) -> String {
        let mut spots = vec![[0.0, 0.0], [0.0, self.high]];
        let mut x = 0.0;
        for (k, [land, slot, deep]) in self.lands.iter().enumerate() {
            x += land;
            spots.push([x, self.high]);
            if k + 1 < self.lands.len() {
                let floor = self.high - deep;
                spots.extend([[x, floor], [x + slot, floor], [x + slot, self.high]]);
                x += slot;
            }
        }
        spots.push([x, 0.0]);
        let mut path = format!("{pen} w\n");
        for (k, [x, y]) in spots.iter().enumerate() {
            let [x, y] = self.place(*x, *y);
            let how = if k == 0 { "m" } else { "l" };
            path += &format!("{x} {y} {how}\n");
        }
        path + "s\n0.6 w\n"
    }

    /// What is wrong: an edge with dashes, or one that runs on over a slot.
    fn faults(&self, got: &[Line]) -> Vec<String> {
        let along = usize::from(self.turned);
        // Is this place on the line, and not at its end?
        let on = |l: &Line, p: [f64; 2]| {
            let [a, b] = l.0.map(|e| e[along] - p[along]);
            l.0.iter()
                .all(|e| (e[1 - along] - p[1 - along]).abs() < 2.0)
                && a * b < -1.0
        };
        let dashed = got.iter().filter(|l| l.1 != "none");
        let dashed = dashed.map(|l| format!("dashes: {l:.0?}"));
        let tops = self.tops();
        let slots = tops.windows(2).map(|two| {
            let (a, b) = (two[0][1], two[1][0]);
            [0, 1].map(|k| (a[k] + b[k]) / 2.0)
        });
        let closed = slots.filter(|p| got.iter().any(|l| on(l, *p)));
        dashed
            .chain(closed.map(|p| format!("closed at {p:.0?}")))
            .collect()
    }
}

/// In each pen and look, level and upright, nothing has dashes and no slot is closed.
fn stays(high: f64, lands: &[[f64; 3]]) {
    let mut wrong = Vec::new();
    for (pen, look) in PENS.iter().flat_map(|p| LOOKS.map(|l| (*p, l))) {
        for turned in [false, true] {
            let comb = Comb {
                turned,
                ..Comb::of(high, lands)
            };
            let faults = comb.faults(&lines(&comb.draw(pen), look));
            if !faults.is_empty() {
                wrong.push(format!("{pen} {look} {turned}: {faults:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn circle([x, y]: [f64; 2], r: f64) -> String {
    let k = 0.5523 * r;
    let at = |[a, b]: [f64; 2]| format!("{} {} ", x + a, y + b);
    let mut out = at([r, 0.0]) + "m ";
    for quarter in [
        [[r, k], [k, r], [0.0, r]],
        [[-k, r], [-r, k], [-r, 0.0]],
        [[-r, -k], [-k, -r], [0.0, -r]],
        [[k, -r], [r, -k], [r, 0.0]],
    ] {
        out += &(quarter.map(at).concat() + "c ");
    }
    out + "s\n"
}

/// The end of a collar in two halves: its parting line goes from the bore to the outside, across the circles of the chamfers.
fn parting(radii: &[f64]) {
    let at = [200.0, 90.0];
    let radii: Vec<f64> = radii.iter().map(|r| r * MM).collect();
    let (from, to) = (radii[0], radii[radii.len() - 1]);
    let mut wrong = Vec::new();
    for (pen, look) in PENS.iter().flat_map(|p| LOOKS.map(|l| (*p, l))) {
        for way in [[1.0, 0.0], [0.0, 1.0]] {
            let mut all = format!("{pen} w\n");
            radii.iter().for_each(|r| all += &circle(at, *r));
            let on = |s: f64| [0, 1].map(|k| at[k] + way[k] * s);
            for side in [-1.0, 1.0] {
                let [[a, b], [c, d]] = [on(side * from), on(side * to)];
                all += &format!("{a} {b} m {c} {d} l S\n");
            }
            let got = lines(&(all + "0.6 w\n"), look);
            // One at each side, and none goes through the bore.
            let sides = [-1.0, 1.0].map(|side| {
                let on = |p: &[f64; 2]| {
                    let s: f64 = (0..2).map(|k| side * (p[k] - at[k]) * way[k]).sum();
                    (from - 2.0..to + 2.0).contains(&s)
                };
                got.iter().filter(|l| l.0.iter().all(on)).count()
            });
            if sides != [1, 1] || got.iter().any(|l| l.1 != "none") {
                wrong.push(format!("{pen} {look} {way:?}: {got:.0?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{radii:?}: {wrong:#?}");
}

#[test]
fn the_parting_line_of_a_collar_stays_two_edges_beside_two_circles() {
    parting(&[10.0, 20.0]);
    parting(&[10.0, 16.0]);
}

#[test]
fn the_parting_line_of_a_collar_stays_two_edges_beside_three_circles() {
    parting(&[10.0, 12.0, 20.0]);
    parting(&[10.0, 18.0, 20.0]);
}

#[test]
fn equal_lands_with_equal_slots_stay_edges() {
    stays(25.0, &[[10.0, 4.0, 8.0]; 3]);
    stays(25.0, &[[6.0, 4.0, 5.0]; 6]);
}

#[test]
fn narrow_slots_are_not_closed() {
    stays(25.0, &[[22.0, 2.0, 5.0]; 3]);
    stays(20.0, &[[18.0, 1.6, 10.0]; 3]);
}

#[test]
fn fins_are_no_dashes() {
    stays(30.0, &[[3.0, 3.0, 22.0]; 9]);
    stays(30.0, &[[2.5, 5.0, 20.0]; 7]);
}

#[test]
fn grooves_are_no_gaps() {
    stays(20.0, &[[8.0, 3.0, 2.0]; 5]);
    stays(20.0, &[[12.0, 2.5, 1.5]; 4]);
}

/// Lands and slots by chance, half of them with one slot width and one land, as many a real part has them.
fn by_chance(lot: &mut Lot, turned: bool) -> Comb {
    let mut from = |low: f64, high: f64| low + (high - low) * lot.next();
    let high = from(14.0, 30.0);
    let even = from(0.0, 1.0) < 0.5;
    let mut one = || [from(2.5, 24.0), from(1.6, 7.0), from(1.5, high - 4.0)];
    let first = one();
    let long = if turned { 65.0 } else { 110.0 };
    let (mut lands, mut x) = (Vec::new(), 0.0);
    while lands.len() < 12 {
        let land = if even { first } else { one() };
        x += land[0];
        if x > long {
            break;
        }
        x += land[1];
        lands.push(land);
    }
    Comb {
        turned,
        ..Comb::of(high, &lands)
    }
}

/// None of their edges is a dash, and no land runs on over a slot.
#[test]
fn no_edge_of_200_outlines_by_chance_gets_dashes() {
    let one = |k: usize| {
        let mut lot = Lot::new(1 + k as u64);
        // The first numbers of two seeds are near each other.
        (0..8).for_each(|_| {
            lot.next();
        });
        let comb = by_chance(&mut lot, k % 4 == 3);
        let (pen, look) = (PENS[k / 4 % 2], LOOKS[k % LOOKS.len()]);
        let faults = comb.faults(&lines(&comb.draw(pen), look));
        (!faults.is_empty()).then(|| format!("{k} {pen} {look}: {faults:?}"))
    };
    let some = |t: usize| (t..200).step_by(4).filter_map(one).collect::<Vec<_>>();
    let wrong: Vec<String> = std::thread::scope(|s| {
        let all = [0, 1, 2, 3].map(|t| s.spawn(move || some(t)));
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{} of 200: {wrong:#?}", wrong.len());
}
