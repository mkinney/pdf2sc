//! The small shapes of `small_shapes_tests` (#361): holes, slots, steps, notches and bosses of any size and pen, drawn whole, broken or with
//! dashes, and the same ones by chance. Original code.

use crate::both_tests::common::drawn::round;
use crate::small_plates_tests::Plate;

/// Points in a mm of the paper.
pub const MM: f64 = 72.0 / 25.4;

pub const COLORS: [&str; 4] = ["0 0 0", "0.6 0 0", "0 0 0.7", "0.4 0.4 0.4"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Square,
    Slot,
    Upright,
    Triangle,
    Hole,
    HalfRound,
    /// Three sides of a rectangle that stands on the lower edge: a key seat, or with its side down a boss.
    KeySeat,
    Boss,
    /// A slanted short edge across the lower left corner.
    Corner,
    /// One line across the side view.
    Step,
    /// A square in the side view only.
    InSide,
}

pub const SHAPES: [Shape; 11] = [
    Shape::Square,
    Shape::Slot,
    Shape::Upright,
    Shape::Triangle,
    Shape::Hole,
    Shape::HalfRound,
    Shape::KeySeat,
    Shape::Boss,
    Shape::Corner,
    Shape::Step,
    Shape::InSide,
];

/// The strokes of a shape of this size in points, each a run of places. A round comes as a path of its own.
fn strokes(shape: Shape, [x, y]: [f64; 2], s: f64, deep: f64) -> (Vec<Vec<[f64; 2]>>, String) {
    let h = s / 2.0;
    let square = |x: f64, y: f64| {
        let p = [
            [x - h, y - h],
            [x + h, y - h],
            [x + h, y + h],
            [x - h, y + h],
        ];
        (0..4).map(|i| vec![p[i], p[(i + 1) % 4]]).collect()
    };
    let bow = |x: f64, y: f64, r: f64, turn: usize| {
        let k = 0.552_284_75 * r;
        let to = |[a, b]: [f64; 2]| match turn {
            0 => format!("{} {}", x + a, y + b),
            1 => format!("{} {}", x - b, y + a),
            2 => format!("{} {}", x - a, y - b),
            _ => format!("{} {}", x + b, y - a),
        };
        let p = [
            [0.0, -r],
            [k, -r],
            [r, -k],
            [r, 0.0],
            [r, k],
            [k, r],
            [0.0, r],
        ]
        .map(to);
        let [a, b, c, d, e, f, g] = p;
        format!("{a} m {b} {c} {d} c {e} {f} {g} c S\n")
    };
    let none = String::new;
    match shape {
        Shape::Square => (square(x, y), none()),
        Shape::InSide => (square(380.0 + deep / 2.0, y), none()),
        Shape::Slot => {
            let sides = [-h, h].map(|v| vec![[x - s, y + v], [x + s, y + v]]);
            (sides.to_vec(), bow(x + s, y, h, 0) + &bow(x - s, y, h, 2))
        }
        Shape::Upright => {
            let sides = [-h, h].map(|v| vec![[x + v, y - s], [x + v, y + s]]);
            (sides.to_vec(), bow(x, y + s, h, 1) + &bow(x, y - s, h, 3))
        }
        Shape::Triangle => {
            let p = [[x - h, y - h], [x + h, y - h], [x, y + h]];
            let sides = (0..3).map(|i| vec![p[i], p[(i + 1) % 3]]);
            (sides.collect(), none())
        }
        Shape::Hole => (Vec::new(), round(x, y, h)),
        Shape::HalfRound => (vec![vec![[x, y - h], [x, y + h]]], bow(x, y, h, 0)),
        Shape::KeySeat | Shape::Boss => {
            let up = if shape == Shape::KeySeat { s } else { -s };
            let p = [
                [x - h, 150.0],
                [x - h, 150.0 + up],
                [x + h, 150.0 + up],
                [x + h, 150.0],
            ];
            ((0..3).map(|i| vec![p[i], p[i + 1]]).collect(), none())
        }
        Shape::Corner => (vec![vec![[100.0, 150.0 + s], [100.0 + s, 150.0]]], none()),
        Shape::Step => (vec![vec![[380.0, y], [380.0 + deep, y]]], none()),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drawn {
    Whole,
    /// Each line in two pieces with a gap between them, as a worn picture has it.
    Broken,
    /// With dashes.
    Dashed,
}

#[derive(Clone, Copy, Debug)]
pub struct Small {
    pub shape: Shape,
    pub at: [f64; 2],
    /// Points.
    pub size: f64,
    pub width: f64,
    pub color: &'static str,
    pub drawn: Drawn,
}

impl Small {
    /// Is it at an edge, and so small that these tests do not ask for it? Small shapes can be lost without a row on a picture (#606).
    pub fn is_in_an_edge(&self, dots: u32) -> bool {
        [Shape::Corner, Shape::KeySeat, Shape::Boss].contains(&self.shape)
            && self.size * f64::from(dots) / 72.0 < 2.0
    }

    pub fn painted(&self, deep: f64) -> String {
        let (runs, rounds) = strokes(self.shape, self.at, self.size, deep);
        let mut out = format!("q {} w {} RG ", self.width, self.color);
        if self.drawn == Drawn::Dashed {
            out += &format!("[{} {}] 0 d ", 0.3 * self.size, 0.15 * self.size);
        }
        for run in runs {
            let ([a, b], [c, d]) = (run[0], run[1]);
            let on = |t: f64| format!("{} {}", a + t * (c - a), b + t * (d - b));
            let pieces: &[[f64; 2]] = match self.drawn {
                Drawn::Broken => &[[0.0, 0.42], [0.58, 1.0]],
                _ => &[[0.0, 1.0]],
            };
            for [from, to] in pieces {
                out += &format!("{} m {} l S\n", on(*from), on(*to));
            }
        }
        out + &rounds + "Q\n"
    }
}

/// Numbers by chance, the same each time (splitmix64, public domain: https://prng.di.unimi.it/splitmix64.c).
pub struct Dice(pub u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[(self.next() % all.len() as u64) as usize]
    }

    fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `other`: in another pen than the edges.
    pub fn small(&mut self, plate: Plate, other: bool) -> Small {
        let shape = self.pick(&SHAPES);
        let size = self.between(0.5, 6.0) * MM;
        let far = if [Shape::Slot, Shape::Upright].contains(&shape) {
            1.5 * size + 1.0
        } else {
            0.5 * size + 1.0
        };
        let at = loop {
            let at = [self.between(100.0, 300.0), self.between(150.0, 250.0)];
            // A step on the hidden line of the hole is that line once more.
            if shape == Shape::Step && plate.hides(at[1]) {
                continue;
            }
            if plate.has(at, far) || size > 12.0 && plate.has(at, far.min(8.0)) {
                break at;
            }
        };
        let (width, color) = if other {
            (
                self.pick(&[0.1, 0.2, 0.3, 0.5, 0.7, 1.0, 1.4]),
                self.pick(&COLORS),
            )
        } else {
            (0.36, "0 0 0")
        };
        Small {
            shape,
            at,
            size,
            width,
            color,
            drawn: self.pick(&[Drawn::Whole, Drawn::Whole, Drawn::Broken, Drawn::Dashed]),
        }
    }
}
