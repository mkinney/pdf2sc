//! Parts whose edges lie in a row: outlines with slots and grooves, and the ends of collars in two halves. What is right is known: each
//! line is an edge, so none has dashes, and none runs across a gap. Original code.
#![allow(dead_code)] // the tests and examples/edges each use a part of it

use crate::lower::Line;
use crate::worn::Lot;

/// Points of a mm on the sheet, where the letters are 3.5 mm high.
const MM: f64 = 2.05;
/// The pen of the other lines on the sheet, so that there is one pen only in the free part, and a heavy one as of outlines.
pub const PENS: [f64; 2] = [0.6, 1.4];

type Faults = Box<dyn Fn(&[Line]) -> Vec<String> + Send + Sync>;

/// One drawing for the free lower part of a sheet, and what is wrong with the lines that were found there.
pub struct Case {
    pub name: String,
    pub content: String,
    pub faults: Faults,
}

/// How a slot goes down from the edge.
#[derive(Clone, Copy, Debug)]
pub enum Side {
    Upright,
    /// Each side takes this part of half its width: 1 is a V.
    Slanted(f64),
    /// One half of an ellipse.
    Round,
    /// Upright, and the lands have round corners: each takes this part of half the slot.
    Soft(f64),
}

/// A plate whose upper edge is cut by slots: how long each land is, how wide the slot behind it, and how deep. In points.
#[derive(Clone, Debug)]
pub struct Comb {
    high: f64,
    lands: Vec<[f64; 3]>,
    side: Side,
    /// It stands upright: x and y change places.
    turned: bool,
}

impl Comb {
    /// In mm.
    pub fn of(high: f64, lands: &[[f64; 3]], side: Side) -> Self {
        Self {
            high: high * MM,
            lands: lands.iter().map(|l| l.map(|v| v * MM)).collect(),
            side,
            turned: false,
        }
    }

    fn place(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [u, v] = if self.turned { [y, x] } else { [x, y] };
        [60.0 + u, 12.0 + v]
    }

    /// Where the slots begin and end, and how deep they are. Behind the last land there is none.
    fn slots(&self) -> Vec<[f64; 3]> {
        let mut x = 0.0;
        let one = |[land, slot, deep]: &[f64; 3]| {
            let from = x + land;
            x = from + slot;
            [from, x, *deep]
        };
        let all: Vec<[f64; 3]> = self.lands.iter().map(one).collect();
        all[..all.len() - 1].to_vec()
    }

    fn draw(&self, pen: f64) -> String {
        let to = |x: f64, y: f64| {
            let [x, y] = self.place([x, y]);
            format!("{x} {y} ")
        };
        let high = self.high;
        let mut path = format!("{pen} w\n{}m {}l\n", to(0.0, 0.0), to(0.0, high));
        for [a, b, deep] in self.slots() {
            let (floor, half) = (high - deep, (b - a) / 2.0);
            path += &(to(a, high) + "l\n");
            match self.side {
                Side::Upright => path += &(to(a, floor) + "l " + &to(b, floor) + "l\n"),
                Side::Slanted(part) => {
                    let [c, d] = [a + part * half, b - part * half];
                    path += &(to(c, floor) + "l " + &to(d, floor) + "l\n");
                }
                Side::Round => {
                    let (m, k) = (a + half, 0.5523);
                    path += &(to(a, high - k * deep) + &to(m - k * half, floor));
                    path += &(to(m, floor) + "c " + &to(m + k * half, floor));
                    path += &(to(b, high - k * deep) + &to(b, high) + "c\n");
                }
                Side::Soft(part) => {
                    let (r, k) = (part * half, 0.5523);
                    let (c, d, low) = (a + r, b - r, high - (1.0 - k) * r);
                    path += &(to(a + k * r, high) + &to(c, low) + &to(c, high - r) + "c\n");
                    path += &(to(c, floor) + "l " + &to(d, floor) + "l\n");
                    path += &(to(d, high - r) + "l " + &to(d, low));
                    path += &(to(b - k * r, high) + &to(b, high) + "c\n");
                }
            }
            path += &(to(b, high) + "l\n");
        }
        let long: f64 = self.lands.iter().map(|l| l[0] + l[1]).sum();
        let long = long - self.lands.last().map_or(0.0, |l| l[1]);
        path + &to(long, high) + "l " + &to(long, 0.0) + "l s\n0.6 w\n"
    }

    /// An edge with dashes, or one that runs on over a slot.
    fn faults(&self, got: &[Line]) -> Vec<String> {
        let along = usize::from(self.turned);
        let dashed = got.iter().filter(|l| l.1 != "none");
        let dashed = dashed.map(|l| format!("dashes: {l:.0?}"));
        let closed = self.slots().into_iter().filter_map(|[a, b, deep]| {
            let p = self.place([(a + b) / 2.0, self.high]);
            // The floor of a shallow groove is near to the edge.
            let near = (0.5 * deep).min(2.0);
            let is_over = |l: &Line| {
                let [s, t] = l.0.map(|e| e[along] - p[along]);
                let is_on = |e: &[f64; 2]| (e[1 - along] - p[1 - along]).abs() < near;
                l.0.iter().all(is_on) && s * t < -1.0
            };
            let is = got.iter().any(is_over);
            is.then(|| format!("closed at {p:.0?}"))
        });
        dashed.chain(closed).collect()
    }

    fn case(self, name: String, pen: f64) -> Case {
        Case {
            name,
            content: self.draw(pen),
            faults: Box::new(move |got| self.faults(got)),
        }
    }

    /// In both pens, level and upright.
    pub fn cases(&self) -> Vec<Case> {
        let all = PENS.iter().flat_map(|p| [(*p, false), (*p, true)]);
        let one = |(pen, turned): (f64, bool)| {
            let way = if turned { "upright" } else { "level" };
            let [land, slot, deep] = self.lands[0].map(|v| v / MM);
            let name = format!(
                "{land:.1} {slot:.1} {deep:.1} {:?}, {way}, pen {pen}",
                self.side
            );
            Self {
                turned,
                ..self.clone()
            }
            .case(name, pen)
        };
        all.map(one).collect()
    }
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

/// The end of a collar in two halves, in both pens, its parting line level and upright: it goes from the bore to the outside, across the
/// circles between them. `off`: so far the bore is from the middle, along the parting line and across it. In mm.
pub fn parting(radii: &[f64], off: [f64; 2]) -> Vec<Case> {
    let at = [200.0, 90.0];
    let all = PENS.iter().flat_map(|p| [(*p, 0), (*p, 1)]);
    let one = |(pen, along): (f64, usize)| {
        let radii: Vec<f64> = radii.iter().map(|r| r * MM).collect();
        let [s, t] = off.map(|v| v * MM);
        let on = move |s: f64, t: f64| {
            let mut p = at;
            p[along] += s;
            p[1 - along] += t;
            p
        };
        let (bore, out) = (radii[0], radii[radii.len() - 1]);
        let half = (bore * bore - t * t).sqrt();
        let edges = [[-out, s - half], [s + half, out]];
        let mut content = format!("{pen} w\n") + &circle(on(s, t), bore);
        radii[1..].iter().for_each(|r| content += &circle(at, *r));
        for [from, to] in edges {
            let [[a, b], [c, d]] = [on(from, 0.0), on(to, 0.0)];
            content += &format!("{a} {b} m {c} {d} l S\n");
        }
        // One line is at each side, and none goes through the bore.
        let faults = move |got: &[Line]| {
            let is = |[from, to]: [f64; 2]| {
                let on = |p: &[f64; 2]| (from - 2.0..to + 2.0).contains(&(p[along] - at[along]));
                got.iter().filter(|l| l.0.iter().all(on)).count() == 1
            };
            let right = edges.into_iter().all(is) && got.iter().all(|l| l.1 == "none");
            (!right).then(|| format!("{got:.0?}")).into_iter().collect()
        };
        let way = ["level", "upright"][along];
        Case {
            name: format!("collar {radii:.0?}, bore off {off:?}, {way}, pen {pen}"),
            content: content + "0.6 w\n",
            faults: Box::new(faults),
        }
    };
    all.map(one).collect()
}

/// A collar with its bore off the middle, by so many mm along its parting line and across it.
pub fn eccentric() -> Vec<Case> {
    let offs = [0.6, 1.0, 2.0, 4.0].into_iter();
    offs.flat_map(|off| [[off, 0.0], [0.0, off]])
        .flat_map(|off| parting(&[10.0, 20.0], off))
        .collect()
}

pub fn vees() -> Vec<Case> {
    Comb::of(25.0, &[[8.0, 4.0, 4.0]; 5], Side::Slanted(1.0)).cases()
}

/// Grooves 0.5 to 1.1 mm deep.
pub fn shallow() -> Vec<Case> {
    let deep = [0.5, 0.7, 0.9, 1.1].into_iter();
    deep.flat_map(|d| Comb::of(20.0, &[[10.0, 4.0, d]; 4], Side::Upright).cases())
        .collect()
}

/// Lands whose corners are round: the line runs on there, and leaves its row only slowly.
pub fn soft() -> Vec<Case> {
    let of =
        |slot: f64, part: f64| Comb::of(20.0, &[[9.0, slot, 6.0]; 4], Side::Soft(part)).cases();
    let all = [[4.4, 0.7], [4.8, 0.9], [5.2, 1.0]].into_iter();
    all.flat_map(|[slot, part]| of(slot, part)).collect()
}

/// Outlines by chance: most of them have one slot width and one land, as many a real part has them, and half of them have shallow slots.
pub fn by_chance(k: usize) -> Case {
    let mut lot = Lot::new(1 + k as u64);
    // The first numbers of two seeds are near each other.
    (0..8).for_each(|_| {
        lot.next();
    });
    let mut from = |low: f64, high: f64| low + (high - low) * lot.next();
    let high = from(14.0, 30.0);
    let (even, flat) = (from(0.0, 1.0) < 0.75, from(0.0, 1.0) < 0.5);
    let deepest = if flat { 2.0 } else { high - 4.0 };
    let side = match k % 3 {
        0 => Side::Upright,
        1 => Side::Slanted(from(0.2, 1.0)),
        _ => Side::Round,
    };
    // Slots as wide as the gaps of dashes are, where the lands are even.
    let first = [from(4.0, 14.0), from(3.2, 5.0), from(0.5, deepest)];
    let mut one = || [from(2.5, 24.0), from(1.6, 7.0), from(0.5, deepest)];
    let turned = k % 4 == 3;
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
    let comb = Comb {
        turned,
        ..Comb::of(high, &lands, side)
    };
    comb.case(format!("by chance {k}"), PENS[k / 4 % 2])
}
