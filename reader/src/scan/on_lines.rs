//! Small ink that stands on a line of a picture (#361): a corner that is cut off, a V in an edge, a hole on a leader. Not each one is
//! found (#606). No place of it is further from a line that was found than the soft rim of that line, so leftover.rs takes it for the line's own.
//! But a line is as dark across on all of its way, and here it is darker. So the lines are painted once more, each as it is on most of its
//! way here, and what the picture has beyond that is a mark.
//! Provenance: original code; the median as the usual value is textbook statistics.

use super::grey::Grey;
use super::leftover::RIM;
use super::sheet::Trace;
use crate::shapes::{Point, distance};

/// Pixels of the picture that is traced: a line is looked at in steps of this length, along and across.
const STEP: f64 = 0.5;
/// Pixels of the picture as it came: what "here" is, before and behind each place. A shape of five pixels takes less than half of it.
const HERE: f64 = 8.0;
/// Of the paper: less than this beside the middle of a line, and there is a gap in it.
const GAP: f64 = 0.1;
/// A line that is not level is unevenly dark by so much of itself.
const UNEVEN: f64 = 1.1;
/// Pixels of the picture that is traced: a round or a slanted line steps from one row of pixels to the next, so it lies aside by so much.
const ASIDE: f64 = 0.5;
/// The way of a line that steps so seldom is level or upright.
const LEVEL: f64 = 0.002;
/// Black pixels as they came, all greys summed up: with less it is the knot where two lines meet.
const LEAST: f64 = 0.5;
/// Of black, at its darkest place: the steps of a round are paler.
const PLAIN: f64 = 0.3;

/// What the lines explain, in shares of black. Below zero: no line is near. Row by row: in one piece it is four times as large as the
/// picture, and no gap of that size is left in the memory of a plugin, which then takes more.
struct Painted<'a> {
    pic: &'a Grey,
    paper: f64,
    b: Vec<Vec<f32>>,
}

fn middle_of(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

impl Painted<'_> {
    fn dark(&self, grey: f64) -> f64 {
        ((self.paper - grey) / self.paper).max(0.0)
    }

    /// Paints a line or a round. `at`: the place after so many steps, and the direction across. `reach`: how far to each side.
    fn paint(
        &mut self,
        (steps, is_straight): (usize, bool),
        at: impl Fn(f64) -> [Point; 2],
        reach: f64,
        k: f64,
    ) {
        let side = (reach / STEP).ceil() as usize;
        let off = |n: usize| (n as f64 - side as f64) * STEP;
        let across: Vec<Vec<f64>> = (0..=steps)
            .map(|i| {
                let [p, u] = at(i as f64);
                let one = |n| {
                    let grey = self.pic.between(p[0] + off(n) * u[0], p[1] + off(n) * u[1]);
                    self.dark(grey)
                };
                (0..=2 * side).map(one).collect()
            })
            .collect();
        let near = (k / STEP).ceil() as usize;
        let has_ink = |row: &&Vec<f64>| {
            let its = &row[side.saturating_sub(near)..=(side + near).min(2 * side)];
            its.iter().any(|v| *v > GAP)
        };
        let here = ((HERE * k / STEP) as usize).max(1);
        let hop = (here / 2).max(1);
        let mut own: Vec<(usize, f32)> = Vec::new();
        for first in (0..=steps).step_by(hop) {
            // Near an end the piece that is looked at goes further to the other side.
            let from = (first + hop / 2).saturating_sub(here);
            let from = from.min(steps.saturating_sub(2 * here));
            let its = across[from..=(from + 2 * here).min(steps)].iter();
            let its: Vec<&Vec<f64>> = its.filter(has_ink).collect();
            let usual: Vec<f64> = (0..=2 * side)
                .map(|n| middle_of(its.iter().map(|row| row[n]).collect()))
                .collect();
            let [_, [u, v]] = at(first as f64);
            let play = if u.abs().min(v.abs()) < LEVEL && is_straight {
                0
            } else {
                (ASIDE / STEP) as usize
            };
            let most = |n: usize| {
                let its = &usual[n.saturating_sub(play)..=(n + play).min(2 * side)];
                its.iter().fold(0.0_f64, |a, b| a.max(*b))
            };
            let usual: Vec<f64> = (0..=2 * side).map(most).collect();
            // Behind both ends too: a line has a width there, and nobody knows its end to the pixel.
            let before = if first == 0 { side } else { 0 };
            let last = if first + hop > steps {
                steps + side
            } else {
                first + hop
            };
            for i in 0..=last + before - first {
                let [p, u] = at((first + i) as f64 - before as f64);
                for n in 0..=2 * side {
                    let place = [0, 1].map(|c| (p[c] + off(n) * u[c]).round());
                    let Some(to) = self.index(place) else {
                        continue;
                    };
                    let d = (place[0] - p[0]) * u[0] + (place[1] - p[1]) * u[1];
                    let t = (d / STEP + side as f64).clamp(0.0, 2.0 * side as f64);
                    let (a, b) = (t.floor() as usize, t.ceil() as usize);
                    let is = usual[a] + (usual[b] - usual[a]) * t.fract();
                    own.push((to, is as f32));
                }
            }
        }
        // Each pixel once for each line, and as dark as it is anywhere.
        own.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        own.dedup_by_key(|a| a.0);
        for (i, is) in own {
            let place = &mut self.b[i / self.pic.w][i % self.pic.w];
            *place = place.max(0.0) + is;
        }
    }

    fn index(&self, [x, y]: Point) -> Option<usize> {
        let inside = x >= 0.0 && y >= 0.0 && x < self.pic.w as f64 && y < self.pic.h as f64;
        inside.then(|| y as usize * self.pic.w + x as usize)
    }

    /// The boxes of what is darker than its lines. `is_free`: is this pixel of nothing else that was found?
    /// What is left is written over what the lines explain: a second list of a large picture has no room in the memory of a plugin.
    fn marks(mut self, is_free: impl Fn(usize) -> bool, k: f64) -> Vec<[f64; 4]> {
        let (w, h) = (self.pic.w, self.pic.h);
        let least = f64::from(self.pic.least(self.paper as u8)) / self.paper;
        // Below zero now: no line is near, so no mark begins there.
        for i in 0..self.pic.g.len() {
            let own = self.b[i / w][i % w];
            let is = self.dark(f64::from(self.pic.g[i])) - UNEVEN * f64::from(own.max(0.0));
            self.b[i / w][i % w] = match is > least && is_free(i) {
                true if own < 0.0 => -is as f32,
                true => is as f32,
                false => 0.0,
            };
        }
        let mut rest = self.b;
        let (mut out, mut todo) = (Vec::new(), Vec::new());
        for start in 0..w * h {
            let first = &mut rest[start / w][start % w];
            if *first <= 0.0 {
                continue;
            }
            let mut sum = f64::from(std::mem::take(first));
            let mut darkest = sum;
            let mut b = [w, h, 0, 0];
            todo.push(start);
            while let Some(i) = todo.pop() {
                let (x, y) = (i % w, i / w);
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                for v in y.saturating_sub(1)..(y + 2).min(h) {
                    for u in x.saturating_sub(1)..(x + 2).min(w) {
                        let next = v * w + u;
                        let is = std::mem::take(&mut rest[next / w][next % w]).abs();
                        if is != 0.0 {
                            let is = f64::from(is);
                            (sum, darkest) = (sum + is, darkest.max(is));
                            todo.push(next);
                        }
                    }
                }
            }
            if sum >= LEAST * k * k && darkest >= PLAIN {
                out.push(b.map(|v| v as f64));
            }
        }
        out
    }
}

/// A level line lies at the middle of its ink, and so between two rows. The greys there are mixed, and it would explain more than it has:
/// it is looked at in whole pixels.
fn on_pixels([mut a, mut b]: [Point; 2]) -> [Point; 2] {
    for n in 0..2 {
        if a[n] == b[n] {
            (a[n], b[n]) = (a[n].round(), b[n].round());
        }
    }
    [a, b]
}

/// The boxes of the ink that stands on a line. `is_free`: is this pixel of no letter, arrow or dot? `k`: how much larger the traced
/// picture is than the one that came.
pub fn on_lines(
    pic: &Grey,
    paper: u8,
    trace: &Trace,
    is_free: impl Fn(usize) -> bool,
    k: f64,
) -> Vec<[f64; 4]> {
    let mut all = Painted {
        pic,
        paper: f64::from(paper.max(1)),
        b: vec![vec![-1.0; pic.w]; pic.h],
    };
    let rim = RIM * k;
    for l in &trace.lines {
        let [a, b] = on_pixels(l.ends);
        let long = distance(a, b);
        if long < STEP {
            continue;
        }
        let way = [0, 1].map(|n| (b[n] - a[n]) / long);
        let steps = (long / STEP).ceil() as usize;
        let at = |i: f64| {
            let far = i * long / steps as f64;
            [[0, 1].map(|n| a[n] + far * way[n]), [way[1], -way[0]]]
        };
        all.paint((steps, true), at, l.width / 2.0 + rim, k);
    }
    for bow in &trace.bows {
        let steps = (bow.sweep * bow.circle.radius / STEP).ceil().max(1.0) as usize;
        let (c, r) = (bow.circle.centre, bow.circle.radius.max(STEP));
        let at = |i: f64| {
            let p = bow.at(i / steps as f64);
            [p, [0, 1].map(|n| (p[n] - c[n]) / r)]
        };
        let reach = trace.pens.width(bow.weight) / 2.0 + rim;
        all.paint((steps, false), at, reach, k);
    }
    all.marks(is_free, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of 60 x 60 with a corner of two edges at [20, 40], and this more.
    fn left(more: &[(usize, usize, u8)]) -> Vec<[f64; 4]> {
        let mut g = vec![255; 3600];
        (20..56).for_each(|x| g[40 * 60 + x] = 0);
        (4..41).for_each(|y| g[y * 60 + 20] = 0);
        more.iter().for_each(|(x, y, v)| g[y * 60 + x] = *v);
        let pic = Grey { w: 60, h: 60, g };
        let mut all = Painted {
            pic: &pic,
            paper: 255.0,
            b: vec![vec![-1.0; 60]; 60],
        };
        all.paint(
            (70, true),
            |i| [[20.0 + i / 2.0, 40.0], [0.0, 1.0]],
            1.6,
            1.0,
        );
        all.paint(
            (72, true),
            |i| [[20.0, 40.0 - i / 2.0], [1.0, 0.0]],
            1.6,
            1.0,
        );
        all.marks(|_| true, 1.0)
    }

    #[test]
    fn a_level_line_is_looked_at_in_whole_pixels() {
        let ends = on_pixels([[332.82, 499.49], [332.82, 832.8]]);
        assert_eq!(ends, [[333.0, 499.49], [333.0, 832.8]]);
        let aslant = [[713.41, 619.37], [900.21, 432.9]];
        assert_eq!(on_pixels(aslant), aslant);
    }

    #[test]
    fn a_line_explains_only_what_it_has_everywhere() {
        assert!(left(&[]).is_empty());
        // Across the corner, three pixels long, in a thin and so a grey pen.
        let cut = [(21, 38, 120), (22, 39, 120)];
        assert_eq!(left(&cut), [[21.0, 38.0, 22.0, 39.0]]);
        assert!(left(&[(21, 38, 200)]).is_empty(), "a grain");
        let lump = [(35, 39, 0), (36, 39, 0), (36, 38, 0)];
        assert_eq!(left(&lump), [[35.0, 38.0, 36.0, 39.0]]);
        // The whole edge is as wide.
        let wide: Vec<_> = (20..56).map(|x| (x, 39, 90)).collect();
        assert!(left(&wide).is_empty());
    }
}
