//! How high the drawn letters of a page are, and which shapes go with the letters of one height: a sheet has small letters in its title
//! block and larger ones at its sizes, and one look with one height would tear the others apart.
//! Provenance: original code.

use super::ink::Patch;
use crate::scan::heights::heights;

/// Pixels for a point while the heights are looked for: letters of 1 to 30 points are 8 to 240 high.
pub const FINE: f64 = 8.0;
/// A sheet has few heights of letters: sizes, tolerances, the title block.
const HEIGHTS: usize = 6;
/// Heights that fewer than three letters have, as the 0 and the 0.1 of one tolerance.
const MORE: usize = 6;
/// Points: what is lower is no letter. Of a letter: how wide it is.
const LOW: f64 = 1.5;
const SLIM: [f64; 2] = [0.3, 0.85];
/// Of its box: more ink than this has no letter but a plain stroke. A round point has 0.79.
const FULL: f64 = 0.7;
/// Of a height: two letters that differ less are as high.
const SAME: f64 = 0.07;
/// Heights: so near stands the next letter of a word, and so exactly on the same line.
const BESIDE: f64 = 0.6;
const ON_LINE: f64 = 0.06;
/// The same for a sign as Ø or a point, which can stand alone between two words.
const IN_ROW: f64 = 0.95;
/// Of a height: a round letter is a little higher than the others.
const SLACK: f64 = 0.1;
/// So many shapes beside each other are as high as no letter of their row.
const STEPS: usize = 12;
/// Shapes around one that are asked which of its two sides is its height.
const MATES: usize = 60;

/// Left, top, right, bottom.
pub type Area = [f64; 4];

fn is_near(a: f64, b: f64) -> bool {
    (a - b).abs() < SAME * a.max(b)
}

/// The heights of these shapes, the largest first, and for each shape the side of it that is its height.
pub struct Heights {
    pub caps: Vec<f64>,
    of: Vec<f64>,
    /// Full of ink and not slim: a point, of letters of any height.
    is_point: Vec<bool>,
}

impl Heights {
    /// `patch`: the picture of a shape in `FINE` pixels for a point.
    pub fn of(areas: &[Area], among: &[usize], patch: impl Fn(usize) -> Patch) -> Self {
        let mut pieces = Vec::new();
        let mut is_point = vec![false; areas.len()];
        for i in among {
            let p = patch(*i).piece(1, areas[*i], [FINE; 2]);
            let (w, h) = (p.wide() as f64, p.high() as f64);
            is_point[*i] = p.n as f64 > FULL * w * h && w.min(h) > SLIM[0] * w.max(h);
            if !is_point[*i] {
                pieces.push(p);
            }
        }
        let mut caps: Vec<f64> = Vec::new();
        while caps.len() < HEIGHTS
            && let Some(cap) = heights(&pieces).first().copied()
        {
            caps.push(cap / FINE);
            pieces.retain(|p| {
                let long = p.wide().max(p.high()) as f64;
                !(0.88..1.12).contains(&(long / cap))
            });
        }
        // By their left side, so that those around one are soon found.
        let mut order = among.to_vec();
        order.sort_by(|a, b| areas[*a][0].total_cmp(&areas[*b][0]));
        let mut of = vec![0.0; areas.len()];
        for (at, i) in order.iter().enumerate() {
            let a = areas[*i];
            let sides = [a[3] - a[1], a[2] - a[0]];
            let room = 2.0 * sides[0].max(sides[1]);
            let (low, high) = (at.saturating_sub(MATES), (at + MATES).min(order.len()));
            let near = order[low..high].iter().map(|j| areas[*j]).filter(|b| {
                *b != a && (0..2).all(|k| a[k] - room < b[k + 2] && b[k] - room < a[k + 2])
            });
            let mut votes = [0, 0];
            for b in near {
                // On one line with it: 11 and 41 above each other are as wide, and that says nothing.
                let foot = |n: usize| (a[n] - b[n]).abs() < ON_LINE * sides[0].max(sides[1]);
                votes[0] += usize::from(is_near(sides[0], b[3] - b[1]) && foot(3));
                let on_side = foot(0) || foot(2);
                votes[1] += usize::from(is_near(sides[1], b[2] - b[0]) && on_side);
            }
            of[*i] = match votes[0].cmp(&votes[1]) {
                std::cmp::Ordering::Greater => sides[0],
                std::cmp::Ordering::Less => sides[1],
                std::cmp::Ordering::Equal => sides[0].max(sides[1]),
            };
        }
        let mut out = Self { caps, of, is_point };
        out.add_rare(areas, among);
        out.caps.sort_by(|a, b| b.total_cmp(a));
        out.larger(areas, &order);
        out
    }

    /// What has the form of a digit has a height of letters, also when it is the only one.
    fn add_rare(&mut self, areas: &[Area], among: &[usize]) {
        for i in among {
            let a = areas[*i];
            let high = self.of[*i];
            let wide = (a[2] - a[0]) * (a[3] - a[1]) / high.max(1e-9);
            let is_digit =
                !self.is_point[*i] && high > LOW && (SLIM[0]..SLIM[1]).contains(&(wide / high));
            if is_digit && self.cap_of(*i).is_none() && self.caps.len() < HEIGHTS + MORE {
                self.caps.push(high);
            }
        }
    }

    /// The stroke of an Ø goes over the row: it can be as high as the letters of another one. With no letter of its own height beside
    /// it, it goes with the lower one that stands there. A capital stands on the same line as the small letters behind it. A lower sign never goes with a higher one: 25 with a small 0 is no 250.
    fn larger(&mut self, areas: &[Area], order: &[usize]) {
        let mut next = self.of.clone();
        for (at, i) in order.iter().enumerate() {
            let Some(own) = self.cap_of(*i) else { continue };
            let (low, high) = (at.saturating_sub(MATES), (at + MATES).min(order.len()));
            let beside = order[low..high]
                .iter()
                .filter(|j| *j != i && is_in_row(&areas[**j], &areas[*i], own))
                .filter(|j| !(0..2).any(|k| has_foot(&areas[**j], &areas[*i], k, own)));
            let caps: Vec<f64> = beside.filter_map(|j| self.cap_of(*j)).collect();
            let most = caps.iter().copied().fold(0.0, f64::max);
            if most > 0.6 * own && most < own {
                next[*i] = most;
            }
        }
        self.of = next;
    }

    /// The height that this shape has, when it is one of those of letters.
    fn cap_of(&self, i: usize) -> Option<f64> {
        if self.is_point[i] {
            return None;
        }
        let off = |c: &f64| (c - self.of[i]).abs() / c;
        let nearest = (self.caps.iter().copied()).min_by(|a, b| off(a).total_cmp(&off(b)));
        nearest.filter(|c| off(c) < SLACK)
    }

    /// Those of `left` that can stand in a row of this height: letters as high, and what goes on from them to the next: signs that are
    /// as high as no letter, and what stands on the same line right beside one, as the small letters of a word do.
    pub fn at(&self, cap: f64, left: &[usize], areas: &[Area]) -> Vec<usize> {
        let (mut some, mut rest): (Vec<usize>, Vec<usize>) =
            (left.iter().copied()).partition(|i| self.cap_of(*i) == Some(cap));
        let mut ends = some.clone();
        for _ in 0..STEPS {
            let mut by_left: Vec<Area> = ends.iter().map(|i| areas[*i]).collect();
            by_left.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let is_beside = |i: &usize| {
                let b = areas[*i];
                let is_sign = self.cap_of(*i).is_none();
                // None of them is wider than this.
                let from = by_left.partition_point(|a| a[0] < b[0] - 3.0 * cap);
                let near = by_left[from..].iter().take_while(|a| a[0] < b[2] + cap);
                near.into_iter()
                    .any(|a| is_on_line(a, &b, cap) || is_sign && is_in_row(a, &b, cap))
            };
            let (next, other): (Vec<usize>, Vec<usize>) = rest.iter().partition(|i| is_beside(i));
            if next.is_empty() {
                break;
            }
            rest = other;
            some.extend(&next);
            ends = next;
        }
        some
    }
}

/// The room between two boxes along one side, and less than 0 where they overlap.
fn gap(a: &Area, b: &Area, k: usize) -> f64 {
    a[k].max(b[k]) - a[k + 2].min(b[k + 2])
}

/// Does a sign stand in the row of this letter, a little away from it?
fn is_in_row(a: &Area, b: &Area, cap: f64) -> bool {
    (0..2).any(|k| gap(a, b, k) < IN_ROW * cap && gap(a, b, 1 - k) < 0.0)
}

/// Do these two stand right beside each other on one line, level or on its side?
fn is_on_line(a: &Area, b: &Area, cap: f64) -> bool {
    (0..2).any(|k| gap(a, b, k) < BESIDE * cap && has_foot(a, b, k, cap))
}

/// Do these two stand on one line that goes along side `k`? A level row stands on its lower side, and one on its side on its right or on
/// its left one.
fn has_foot(a: &Area, b: &Area, k: usize, cap: f64) -> bool {
    let foot = |n: usize| (a[n] - b[n]).abs() < ON_LINE * cap;
    foot(3 - k) || k == 1 && foot(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters as frames, which fill a little of their box.
    fn patch(a: Area) -> Patch {
        let [w, h] = [(a[2] - a[0]) * FINE, (a[3] - a[1]) * FINE];
        let ring = |t: f64| vec![[t, t], [w - t, t], [w - t, h - t], [t, h - t]];
        Patch::of(&[ring(0.0), ring(8.0)], true)
    }

    fn row(x: f64, foot: f64, sizes: &[[f64; 2]]) -> Vec<Area> {
        let mut x = x;
        let on = |[w, h]: &[f64; 2]| {
            x += w + 1.0;
            [x - w - 1.0, foot - h, x - 1.0, foot]
        };
        sizes.iter().map(on).collect()
    }

    #[test]
    fn small_letters_of_the_title_do_not_go_with_the_sizes() {
        let sizes = row(0.0, 100.0, &[[5.0, 9.0]; 6]);
        // A wide letter of the small ones is as wide as the large ones are high.
        let title = row(
            0.0,
            120.0,
            &[[4.0, 6.0], [4.0, 6.0], [9.0, 6.0], [4.0, 6.0]],
        );
        let all = [sizes, title].concat();
        let among: Vec<usize> = (0..all.len()).collect();
        let found = Heights::of(&all, &among, |i| patch(all[i]));
        assert_eq!(found.caps.len(), 2, "{:?}", found.caps);
        assert_eq!(found.at(found.caps[0], &among, &all), [0, 1, 2, 3, 4, 5]);
        assert_eq!(found.at(found.caps[1], &among, &all), [6, 7, 8, 9]);
    }

    #[test]
    fn small_letters_of_a_word_go_with_its_capital() {
        let word = row(
            0.0,
            100.0,
            &[[5.0, 9.0], [4.0, 6.0], [4.0, 6.0], [4.0, 6.0]],
        );
        let more = row(0.0, 150.0, &[[5.0, 9.0]; 3]);
        let all = [word, more].concat();
        let among: Vec<usize> = (0..all.len()).collect();
        let found = Heights::of(&all, &among, |i| patch(all[i]));
        let mut of = found.at(found.caps[0], &among, &all);
        of.sort_unstable();
        assert_eq!(of, among);
    }
}
