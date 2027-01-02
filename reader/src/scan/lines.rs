//! Straight lines and circles from the thinned lines of a picture, each with how heavy it is drawn. Pieces in one line that are as
//! heavy are put together, and so are round pieces of one circle.
//! Provenance: port of `joined` in `web/page/scan-lines.js`, of this repository; how heavy a line is, is original code.

use super::closed::closed;
use super::crowd::{framed, longest};
use super::fit::{Circle, Sums, minus};
use super::grey::{Grey, Ink};
use super::heavy::by_weight;
use super::joined::{absorbed, flattened, joined};
use super::split::split;
use super::square::squared;
use super::thin::Chain;
use super::through::through;
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// Two weights are of one kind of line when they differ by less than this.
pub const ALIKE: f64 = 1.45;
/// What is not so dark, as a part of the paper, is a gap.
const FAINT: f64 = 0.12;
/// More pieces of lines than this are not put together: it would take minutes.
pub const MOST: usize = 6000;

#[derive(Clone, Debug)]
pub struct Stroke {
    pub a: Point,
    pub b: Point,
    /// How much ink lies across it: a black line of three pixels weighs 3. None: too short to say.
    pub weight: Option<f64>,
    pub sums: Sums,
}

#[derive(Clone, Debug)]
pub struct Bow {
    pub circle: Circle,
    pub from: f64,
    pub sweep: f64,
    pub weight: Option<f64>,
}

impl Stroke {
    pub fn long(&self) -> f64 {
        distance(self.a, self.b)
    }

    /// The place half way between its ends.
    pub fn half(&self) -> Point {
        [0, 1].map(|k| (self.a[k] + self.b[k]) / 2.0)
    }

    /// Its ends, the one that is nearer to this place last.
    pub fn towards(&self, p: Point) -> [Point; 2] {
        if distance(self.a, p) < distance(self.b, p) {
            [self.b, self.a]
        } else {
            [self.a, self.b]
        }
    }

    /// The middle of all its pixels.
    pub fn middle(&self) -> Point {
        self.sums.line().0
    }

    pub fn way(&self) -> Point {
        let long = self.long().max(1e-9);
        minus(self.b, self.a).map(|v| v / long)
    }
}

impl Bow {
    pub fn is_whole(&self) -> bool {
        self.sweep > TAU - 1e-6
    }

    pub fn at(&self, share: f64) -> Point {
        self.circle.at(self.from + share * self.sweep)
    }
}

/// Pixels: so far at most the middle of the ink of a level line is from its thinned pixels (`Sight::row_of`).
pub const MOVED: f64 = 1.0;

/// How dark the ink is and how far it reaches across a line at one place, up to `reach` pixels to each side; and how far its middle
/// is from that place, along `normal`.
fn ink_across(pic: &Grey, paper: f64, at: Point, normal: Point, reach: f64) -> [f64; 2] {
    let dark = |s: f64| {
        let g = pic.between(at[0] + normal[0] * s, at[1] + normal[1] * s);
        ((paper - g) / paper).max(0.0)
    };
    let (mut sum, mut moment) = (dark(0.0), 0.0);
    for side in [-1.0, 1.0] {
        let mut s = 0.5;
        while s <= reach {
            let v = dark(side * s);
            if v < 0.06 {
                break;
            }
            sum += v;
            moment += side * s * v;
            s += 0.5;
        }
    }
    [sum / 2.0, moment / sum.max(1e-9)]
}

fn across(pic: &Grey, paper: f64, at: Point, normal: Point, reach: f64) -> f64 {
    ink_across(pic, paper, at, normal, reach)[0]
}

fn median(mut all: Vec<f64>) -> Option<f64> {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}

/// `on`: places on the line with the way across it there.
fn weigh(pic: &Grey, paper: f64, reach: f64, on: &[(Point, Point)]) -> Option<f64> {
    if on.len() < 5 {
        return None;
    }
    let step = (on.len() / 40).max(1);
    // Its ends lie on other lines.
    let inner = &on[on.len() / 8..on.len() - on.len() / 8];
    let all = inner.iter().step_by(step);
    median(
        all.map(|(p, n)| across(pic, paper, *p, *n, reach))
            .collect(),
    )
}

pub fn alike(a: Option<f64>, b: Option<f64>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return true;
    };
    a.max(b) < ALIKE * a.min(b)
}

pub struct Sight<'a> {
    pub pic: &'a Grey,
    pub ink: &'a Ink,
    pub paper: f64,
    /// The height of the letters: everything is measured by it.
    pub cap: f64,
    /// The frame of the sheet, when it has one: left, top, right, bottom.
    pub frame: Option<[f64; 4]>,
}

pub struct Found {
    pub strokes: Vec<Stroke>,
    pub bows: Vec<Bow>,
    /// The middles of pieces that are too short for a line: a dot of a centre line is one (rhythm.rs).
    pub dots: Vec<Point>,
    /// So many pieces were left out, as there were too many.
    pub left: usize,
    /// Among them is all that lies outside of the frame of the sheet.
    pub margin: bool,
}

impl Sight<'_> {
    pub fn slip(&self) -> f64 {
        0.9 + 0.03 * self.cap
    }

    /// Is the picture dark all the way between two places? Where a line lies over another one, or its ink is lost beside a darker one, it is.
    pub fn is_dark(&self, [a, b]: [Point; 2]) -> bool {
        let n = distance(a, b).ceil().max(1.0);
        (0..=n as usize).all(|k| {
            let [x, y] = [0, 1].map(|i| a[i] + (b[i] - a[i]) * k as f64 / n);
            self.paper - self.pic.between(x, y) > FAINT * self.paper
        })
    }

    pub fn weigh_line(&self, a: Point, b: Point) -> Option<f64> {
        let long = distance(a, b);
        let way = minus(b, a).map(|v| v / long.max(1e-9));
        let n = long.floor() as usize;
        let on = (0..=n).map(|i| {
            let p = [0, 1].map(|k| a[k] + way[k] * i as f64);
            (p, [-way[1], way[0]])
        });
        let on: Vec<_> = on.collect();
        weigh(self.pic, self.paper, 0.6 * self.cap, &on)
    }

    /// Where a line that is nearly level runs, by the middle of its ink: its thinned pixels stand in whole rows, up to half a pixel
    /// beside it, and a length would be off by that at both ends. `k`: the axis across it.
    pub fn row_of(&self, s: &Stroke, k: usize) -> f64 {
        let (middle, way) = s.sums.line();
        // Its ends lie on other lines.
        let [from, to] = [s.a, s.b].map(|p| 0.75 * (p[1 - k] - middle[1 - k]));
        let n = ((to - from).abs() as usize).min(60);
        if n < 4 || way[1 - k] == 0.0 {
            return middle[k];
        }
        let normal = [0, 1].map(|i| if i == k { 1.0 } else { 0.0 });
        let one = |i: usize| {
            let along = (from + (to - from) * i as f64 / n as f64) / way[1 - k];
            let at = [0, 1].map(|j| middle[j] + way[j] * along);
            let [ink, off] = ink_across(self.pic, self.paper, at, normal, 0.6 * self.cap);
            (ink > 0.0).then_some(off)
        };
        let mut all: Vec<f64> = (0..=n).filter_map(one).collect();
        all.sort_by(f64::total_cmp);
        // Where other ink touches it the middle is somewhere else.
        let inner = &all[all.len() / 4..all.len() - all.len() / 4];
        let off = inner.iter().sum::<f64>() / inner.len().max(1) as f64;
        middle[k]
            + if inner.len() > 2 && off.abs() < MOVED {
                off
            } else {
                0.0
            }
    }

    /// The weight at each pixel from one place to another.
    pub fn weights(&self, a: Point, b: Point) -> Vec<f64> {
        let long = distance(a, b).max(1e-9);
        let way = minus(b, a).map(|v| v / long);
        let at = |i: usize| [0, 1].map(|k| a[k] + way[k] * i as f64);
        let one = |i| {
            across(
                self.pic,
                self.paper,
                at(i),
                [-way[1], way[0]],
                0.6 * self.cap,
            )
        };
        (0..=long as usize).map(one).collect()
    }

    pub fn weigh_bow(&self, c: &Circle, points: &[Point]) -> Option<f64> {
        let on = points.iter().map(|p| {
            let out = minus(*p, c.centre);
            let long = out[0].hypot(out[1]).max(1e-9);
            let way = out.map(|v| v / long);
            ([0, 1].map(|k| c.centre[k] + way[k] * c.radius), way)
        });
        let on: Vec<_> = on.collect();
        weigh(self.pic, self.paper, 0.6 * self.cap, &on)
    }

    /// All lines and circles. Of far too many pieces only the longest are taken, and `left` says how many are not.
    pub fn lines_of(&self, chains: Vec<Chain>) -> Found {
        let cap = self.cap;
        let near = 0.42 + 0.008 * cap;
        let chains = through(chains, self, near);
        let least = (0.45 * cap) as usize;
        let (mut straight, mut round) = (Vec::new(), Vec::new());
        for c in &chains {
            // A short run with a free end grows out of the corner of a thick line or of an arrow: it is no line of its own.
            let one_free = c.open[0] != c.open[1];
            if one_free && (c.points.len() as f64) < 0.28 * cap {
                continue;
            }
            for part in split(&c.points, near, least) {
                let points = &c.points[part.from..part.to];
                match part.round {
                    Some(circle) => round.push((circle, points.to_vec())),
                    None => straight.extend(by_weight(points, self)),
                }
            }
        }
        // A sheet full of notes, or one with dust, has more pieces than can be put together. What lies outside of the frame of
        // the sheet is the edge of a film or the shadow of a scanner; of the rest the longest are the drawing.
        let is_crowded = straight.len() > MOST || round.len() > MOST;
        let margin = self.frame.filter(|_| is_crowded);
        let outside = margin.map_or(0, |f| {
            framed(&mut straight, &f, 0.5 * cap) + framed(&mut round, &f, 0.5 * cap)
        });
        let left = outside + longest(&mut straight, MOST) + longest(&mut round, MOST);
        let mut bows = self.rounded(round);
        let slip = self.slip();
        let lies = |p: &[Point]| {
            let some = [p[0], p[p.len() / 2], p[p.len() - 1]];
            (p.len() as f64) < 1.2 * cap
                && bows
                    .iter()
                    .any(|c| c.is_whole() && c.circle.worst(&some) < slip)
        };
        let strokes = straight.into_iter().filter(|p| !lies(p)).map(|p| {
            let (a, b) = (p[0], p[p.len() - 1]);
            Stroke {
                a,
                b,
                weight: (distance(a, b) > 0.35 * cap)
                    .then(|| self.weigh_line(a, b))
                    .flatten(),
                sums: Sums::of(p),
            }
        });
        let mut strokes: Vec<Stroke> = strokes.collect();
        // A piece can come before what it touches has grown up to it, so it is done until nothing changes.
        for _ in 0..5 {
            let before = strokes.len();
            strokes = joined(strokes, slip, 0.24 * cap, self);
            if strokes.len() == before {
                break;
            }
        }
        flattened(&mut strokes, &mut bows, slip, self);
        absorbed(&mut strokes, &mut bows, slip);
        closed(&mut strokes, &mut bows, self.ink, slip);
        squared(&mut strokes, &mut bows, self);
        let is_line = |s: &Stroke| s.long() > 0.2 * cap;
        let short = strokes.iter().filter(|s| !is_line(s));
        let dots = short.map(Stroke::half).collect();
        strokes.retain(is_line);
        for s in &mut strokes {
            s.weight = self.weigh_line(s.a, s.b).or(s.weight);
        }
        Found {
            strokes,
            bows,
            dots,
            left,
            margin: margin.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level line of 3.4 pixels, in grey where it covers a pixel in part, with its middle between two rows. Another one crosses it.
    fn drawn(middle: f64) -> Grey {
        let (w, h) = (120, 40);
        let over = |at: usize, from: f64, to: f64| {
            let (low, high) = (at as f64 - 0.5, at as f64 + 0.5);
            (high.min(to) - low.max(from)).clamp(0.0, 1.0)
        };
        let dark = |i: usize| {
            let level = over(i / w, middle - 1.7, middle + 1.7);
            level.max(over(i % w, 39.0, 41.0))
        };
        let g = (0..w * h).map(|i| (255.0 * (1.0 - dark(i))).round() as u8);
        Grey {
            w,
            h,
            g: g.collect(),
        }
    }

    #[test]
    fn a_line_stands_where_its_ink_is_and_not_on_a_whole_row() {
        for middle in [20.0, 20.3, 20.5, 19.6] {
            let pic = drawn(middle);
            let ink = pic.ink(255, 10);
            let sight = Sight {
                pic: &pic,
                ink: &ink,
                paper: 255.0,
                cap: 20.0,
                frame: None,
            };
            // As the thinning leaves it: whole pixels.
            let row = middle.round();
            let points: Vec<Point> = (5..115).map(|x| [f64::from(x), row]).collect();
            let traced = Stroke {
                a: points[0],
                b: points[points.len() - 1],
                weight: None,
                sums: Sums::of(&points),
            };
            let its = sight.row_of(&traced, 1);
            assert!((its - middle).abs() < 0.06, "{its} is not {middle}");
        }
    }
}
