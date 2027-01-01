//! Thins the lines of a picture to one pixel and follows them from crossing to crossing. The thinning takes away border pixels in
//! two passes until a line of one pixel is left, a textbook method.
//! Provenance: port of `web/page/scan-thin.js`, of this repository.

use super::grey::Ink;
use crate::shapes::Point;
use std::collections::HashSet;

/// More rounds than this are for a line that is wider than any line of a drawing.
const ROUNDS: usize = 200;

/// The middle lines, one pixel wide, and where they are.
pub struct Thin {
    w: usize,
    b: Vec<u8>,
    list: Vec<u32>,
}

/// A run of pixels between crossings and ends. `open`: this end is free.
pub struct Chain {
    pub points: Vec<Point>,
    pub open: [bool; 2],
}

/// The neighbours of a pixel, clockwise from the one above it.
fn around(w: usize) -> [isize; 8] {
    let w = w as isize;
    [-w, -w + 1, 1, w + 1, w, w - 1, -1, -w - 1]
}

/// Which of the 256 neighbourhoods may go, in the first and in the second half of a round.
fn may_go(half: usize) -> [bool; 256] {
    std::array::from_fn(|n| {
        let p = |k: usize| (n >> (k % 8)) & 1;
        let all: usize = (0..8).map(p).sum();
        let turns = (0..8).filter(|k| p(*k) == 0 && p(k + 1) == 1).count();
        let [up, right, down, left] = [p(0), p(2), p(4), p(6)];
        let sides = if half == 0 {
            up * right * down + right * down * left
        } else {
            up * right * left + up * down * left
        };
        (2..=6).contains(&all) && turns == 1 && sides == 0
    })
}

/// `on`: is this pixel ink of a line?
pub fn thinned(ink: &Ink, on: impl Fn(usize) -> bool) -> Thin {
    let mut t = vec![0_u8; ink.b.len()];
    let mut list: Vec<u32> = Vec::new();
    for (i, b) in ink.b.iter().enumerate() {
        if *b == 1 && on(i) {
            t[i] = 1;
            list.push(i as u32);
        }
    }
    let around = around(ink.w);
    let beside = |i: u32, d: isize| (i as isize + d) as usize;
    let goes = [may_go(0), may_go(1)];
    let mut gone: Vec<u32> = Vec::new();
    for _ in 0..ROUNDS {
        let before = list.len();
        for half in &goes {
            gone.clear();
            gone.extend(list.iter().copied().filter(|i| {
                let code = around
                    .iter()
                    .enumerate()
                    .fold(0, |n, (k, d)| n | usize::from(t[beside(*i, *d)]) << k);
                half[code]
            }));
            for i in &gone {
                t[*i as usize] = 0;
            }
            if !gone.is_empty() {
                list.retain(|i| t[*i as usize] == 1);
            }
        }
        if list.len() == before {
            break;
        }
    }
    // Steps of a stair are two wide: a pixel goes when its neighbours hang together without it.
    for i in &list {
        let p = |k: usize| t[beside(*i, around[k % 8])] == 1;
        let corner = |a: usize| p(a) && p(a + 2) && !p(a + 5) && !p(a + 4) && !p(a + 6);
        if (0..8).step_by(2).any(corner) {
            t[*i as usize] = 0;
        }
    }
    list.retain(|i| t[*i as usize] == 1);
    Thin {
        w: ink.w,
        b: t,
        list,
    }
}

impl Thin {
    /// First those beside it, then those over a corner.
    fn next(&self, i: u32) -> impl Iterator<Item = u32> + '_ {
        let around = around(self.w);
        let all = [0, 2, 4, 6, 1, 3, 5, 7].map(|k| (i as isize + around[k]) as u32);
        all.into_iter().filter(|k| self.b[*k as usize] == 1)
    }

    fn is_node(&self, i: u32) -> bool {
        self.next(i).count() != 2
    }

    fn follow(&self, from: u32, first: u32, seen: &mut HashSet<u32>) -> Vec<u32> {
        let mut path = vec![from, first];
        seen.insert(first);
        let (mut last, mut at) = (from, first);
        while !self.is_node(at) {
            let on = |k: &u32| *k != last && !path.iter().rev().take(3).any(|p| p == k);
            let on: Vec<u32> = self.next(at).filter(on).collect();
            // An end at a crossing comes before a pixel that is only on the way.
            let go = on.iter().find(|k| self.is_node(**k));
            let Some(go) = go.or_else(|| on.iter().find(|k| !seen.contains(k))) else {
                break;
            };
            path.push(*go);
            if self.is_node(*go) {
                break;
            }
            seen.insert(*go);
            (last, at) = (at, *go);
        }
        path
    }

    /// The pixels that stand alone. No chain has them: a dot of a centre line is thinned to one.
    pub fn alone(&self) -> Vec<Point> {
        let alone = self.list.iter().filter(|i| self.next(**i).count() == 0);
        alone.map(|i| self.place(*i)).collect()
    }

    fn place(&self, i: u32) -> Point {
        [i as usize % self.w, i as usize / self.w].map(|n| n as f64)
    }

    pub fn chains(&self) -> Vec<Chain> {
        let mut seen = HashSet::new();
        let mut pairs = HashSet::new();
        let mut out = Vec::new();
        for i in self.list.iter().copied().filter(|i| self.is_node(*i)) {
            for k in self.next(i) {
                if self.is_node(k) {
                    if pairs.insert((i.min(k), i.max(k))) {
                        out.push(vec![i, k]);
                    }
                } else if !seen.contains(&k) {
                    out.push(self.follow(i, k, &mut seen));
                }
            }
        }
        // What is left are rings without a crossing.
        for i in &self.list {
            if !self.is_node(*i) && !seen.contains(i) {
                seen.insert(*i);
                if let Some(first) = self.next(*i).next() {
                    let mut path = self.follow(*i, first, &mut seen);
                    path.push(*i);
                    out.push(path);
                }
            }
        }
        let open = |i: Option<&u32>| i.is_some_and(|i| self.next(*i).count() == 1);
        out.into_iter()
            .map(|path| Chain {
                open: [open(path.first()), open(path.last())],
                points: path.iter().map(|i| self.place(*i)).collect(),
            })
            .collect()
    }
}
