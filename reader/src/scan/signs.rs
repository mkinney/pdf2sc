//! Cuts one sign out of a picture and makes it as large as the net wants it, with where it stands in its row.
//! Provenance: original code.

use super::grey::{Grey, Piece};
use super::net::{EXTRA, INPUT, SIDE};
use std::collections::{HashMap, HashSet};

/// Where a row goes on in the picture, y down.
pub type Way = [isize; 2];
pub const LEVEL: Way = [1, 0];
/// On its side, read from below.
pub const UP: Way = [0, -1];
/// On its side, read from above.
pub const DOWN: Way = [0, 1];
pub const HEAD: Way = [-1, 0];

/// A row as it is read, from left to right: `u` along it and `v` down, from its first corner.
#[derive(Clone, Copy)]
pub struct Frame {
    pub way: Way,
    pub x: usize,
    pub y: usize,
}

/// A box in a frame, its last places counted in.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub u0: usize,
    pub u1: usize,
    pub v0: usize,
    pub v1: usize,
}

impl Span {
    pub fn wide(&self) -> usize {
        self.u1 - self.u0 + 1
    }

    pub fn high(&self) -> usize {
        self.v1 - self.v0 + 1
    }

    pub fn and(&self, o: &Span) -> Span {
        Span {
            u0: self.u0.min(o.u0),
            u1: self.u1.max(o.u1),
            v0: self.v0.min(o.v0),
            v1: self.v1.max(o.v1),
        }
    }
}

impl Frame {
    /// From the corner of this box at which the row begins and has its top.
    pub fn new(way: Way, [x0, x1]: [usize; 2], [y0, y1]: [usize; 2]) -> Self {
        let [a, b] = way;
        Self {
            way,
            x: if a - b > 0 { x0 } else { x1 },
            y: if a + b > 0 { y0 } else { y1 },
        }
    }

    /// The box of a piece that lies in the row.
    pub fn span(&self, p: &Piece) -> Span {
        let [a, b] = self.way;
        let on = |x: usize, y: usize| {
            let (x, y) = (x as isize - self.x as isize, y as isize - self.y as isize);
            [a * x + b * y, a * y - b * x]
        };
        let (p, q) = (on(p.x0, p.y0), on(p.x1, p.y1));
        let low = |k: usize| p[k].min(q[k]).max(0) as usize;
        let high = |k: usize| p[k].max(q[k]).max(0) as usize;
        Span {
            u0: low(0),
            u1: high(0),
            v0: low(1),
            v1: high(1),
        }
    }

    fn at(&self, u: isize, v: isize) -> [isize; 2] {
        let [a, b] = self.way;
        let (x, y) = (self.x as isize, self.y as isize);
        [x + a * u - b * v, y + b * u + a * v]
    }
}

/// What is known of pieces that are no ink of a picture but shapes of a file (drawn.rs).
#[derive(Default)]
pub struct Known {
    /// The sign that the form of a piece is, without the net.
    pub signs: HashMap<u16, char>,
    /// The pieces that have more corners than a line that is drawn as a box: none of them is a stroke or a hole of the part.
    pub letters: HashSet<u16>,
}

/// The picture and the number of its piece for each pixel.
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub pic: &'a Grey,
    pub id: &'a [u16],
    pub paper: u8,
    /// None: it is a picture, and nothing is known.
    pub known: Option<&'a Known>,
    /// The picture had specks, so a point is never sure.
    pub specked: bool,
}

impl Sheet<'_> {
    /// How dark one place is, when it belongs to these pieces or lies right beside them.
    fn dark(&self, [x, y]: [isize; 2], ids: &[u16]) -> f32 {
        let (w, h) = (self.pic.w as isize, self.pic.h as isize);
        if x < 1 || y < 1 || x >= w - 1 || y >= h - 1 {
            return 0.0;
        }
        let i = (y * w + x) as usize;
        let mine = |k: usize| self.id[k] != 0 && ids.contains(&self.id[k]);
        let w = w as usize;
        if !(mine(i) || mine(i - 1) || mine(i + 1) || mine(i - w) || mine(i + w)) {
            return 0.0;
        }
        f32::from(self.paper.saturating_sub(self.pic.g[i]))
    }

    /// How much ink stands at each place along the row.
    pub fn columns(&self, frame: Frame, b: Span, ids: &[u16]) -> Vec<f32> {
        let of = |u: usize| {
            let down = (b.v0..=b.v1).map(|v| self.dark(frame.at(u as isize, v as isize), ids));
            down.sum::<f32>()
        };
        (b.u0..=b.u1).map(of).collect()
    }

    /// The box without the paper at its sides. None: there is no ink.
    pub fn tight(&self, frame: Frame, b: Span, ids: &[u16]) -> Option<Span> {
        let ink = |u: usize, v: usize| {
            let [x, y] = frame.at(u as isize, v as isize);
            let own = self.id.get(y as usize * self.pic.w + x as usize);
            own.is_some_and(|n| *n != 0 && ids.contains(n))
        };
        let across = |u: &usize| (b.v0..=b.v1).any(|v| ink(*u, v));
        let along = |v: &usize| (b.u0..=b.u1).any(|u| ink(u, *v));
        Some(Span {
            u0: (b.u0..=b.u1).find(across)?,
            u1: (b.u0..=b.u1).rev().find(across)?,
            v0: (b.v0..=b.v1).find(along)?,
            v1: (b.v0..=b.v1).rev().find(along)?,
        })
    }

    /// The input of the net for the ink of `ids` in `b`. `head` and `foot`: where the letters of the row end and stand.
    pub fn input(
        &self,
        frame: Frame,
        b: Span,
        ids: &[u16],
        [head, foot]: [f64; 2],
    ) -> [f32; INPUT] {
        let mut out = [0.0; INPUT];
        let (w, h) = (b.wide() + 2, b.high() + 2);
        // One pixel around it, as the edge of ink is half as dark.
        let mut dark = vec![0.0_f32; w * h];
        for v in 0..h {
            for u in 0..w {
                let at = frame.at((b.u0 + u) as isize - 1, (b.v0 + v) as isize - 1);
                dark[v * w + u] = self.dark(at, ids);
            }
        }
        let most = dark.iter().copied().fold(1.0, f32::max);
        let step = w.max(h) as f64 / SIDE as f64;
        let from = [w, h].map(|n| (n as f64 - step * SIDE as f64) / 2.0);
        // So many looks in each place, in both ways.
        let looks = (step.ceil() as usize + 1).min(8);
        let on = |place: usize, k: usize, from: f64| {
            from + step * (place as f64 + (k as f64 + 0.5) / looks as f64)
        };
        for (at, to) in out[..SIDE * SIDE].iter_mut().enumerate() {
            let mut sum = 0.0;
            for k in 0..looks * looks {
                let u = on(at % SIDE, k % looks, from[0]);
                let v = on(at / SIDE, k / looks, from[1]);
                if u >= 0.0 && v >= 0.0 && u < w as f64 && v < h as f64 {
                    sum += dark[v as usize * w + u as usize];
                }
            }
            *to = sum / (most * (looks * looks) as f32);
        }
        let cap = (foot - head).max(1.0);
        let extra: [f64; EXTRA] = [
            b.high() as f64 / cap,
            b.wide() as f64 / cap,
            (foot - (b.v1 + 1) as f64) / cap,
            (b.v0 as f64 - head) / cap,
        ];
        for (to, v) in out[SIDE * SIDE..].iter_mut().zip(extra) {
            *to = v.clamp(-1.5, 2.5) as f32;
        }
        out
    }
}
