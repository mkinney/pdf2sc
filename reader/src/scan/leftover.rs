//! Ink of a picture that nothing explains (#361): it lies on no line, round, arrow, dot or letter that was found. A hole of half a mm is
//! three pixels wide at 100 dots to the inch, and is no line for the tracer; a worn one falls into specks. Whoever builds a part from the
//! picture has to say that something is there.
//! Provenance: original code.

use super::dots::Dot;
use super::grey::{Grey, Ink};
use super::on_lines::on_lines;
use super::pens::Drawn;
use super::sheet::Trace;
use crate::shapes::{Point, distance};

/// Pixels of the picture as it came: so far beside a line its ink is its own.
pub const RIM: f64 = 1.1;
/// Pixels as they came: with fewer a speck is a grain of the paper, and at a line it is the knot where it meets another one.
const LONE: f64 = 2.0;
const AT_LINE: f64 = 2.0;
/// Pixels as they came: specks so near to each other are pieces of one mark.
const APART: f64 = 1.5;
/// More marks than this are dust.
const MOST: usize = 1000;
/// Added to a pixel for a while: it stands beside ink of what was found. A list of its own would need as much room as the picture.
const BESIDE: u8 = 4;

struct Rest {
    w: usize,
    h: usize,
    /// 0: paper. 1: ink that nothing explains. 2: ink of what was found.
    b: Vec<u8>,
}

impl Rest {
    /// The ink around this place belongs to something.
    fn explain(&mut self, [x, y]: Point, reach: f64) {
        let to = |v: f64, most: usize| (v.max(0.0) as usize).min(most);
        let (x0, x1) = (
            to((x - reach).ceil(), self.w),
            to((x + reach).floor() + 1.0, self.w),
        );
        let (y0, y1) = (
            to((y - reach).ceil(), self.h),
            to((y + reach).floor() + 1.0, self.h),
        );
        for j in y0..y1 {
            for i in x0..x1 {
                let place = &mut self.b[j * self.w + i];
                if *place == 1 && (i as f64 - x).hypot(j as f64 - y) <= reach {
                    *place = 2;
                }
            }
        }
    }

    fn line(&mut self, a: Point, b: Point, reach: f64) {
        let steps = distance(a, b).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            self.explain([0, 1].map(|k| a[k] + t * (b[k] - a[k])), reach);
        }
    }

    /// The boxes of what is left, each with the ink that hangs together or nearly so.
    fn marks(&mut self, k: f64) -> Vec<[f64; 4]> {
        let apart = (APART * k).ceil().max(2.0) as usize;
        let (mut out, mut todo) = (Vec::new(), Vec::new());
        for start in 0..self.b.len() {
            if self.b[start] != 1 {
                continue;
            }
            self.b[start] = 0;
            todo.push(start);
            let (mut n, mut at_line) = (0_usize, false);
            let mut b = [usize::MAX, usize::MAX, 0, 0];
            while let Some(i) = todo.pop() {
                let (x, y) = (i % self.w, i / self.w);
                n += 1;
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                for v in y.saturating_sub(apart)..=(y + apart).min(self.h - 1) {
                    for u in x.saturating_sub(apart)..=(x + apart).min(self.w - 1) {
                        let next = v * self.w + u;
                        at_line |= self.b[next] == 2 && u.abs_diff(x) < 2 && v.abs_diff(y) < 2;
                        if self.b[next] == 1 {
                            self.b[next] = 0;
                            todo.push(next);
                        }
                    }
                }
            }
            let long = (b[2] - b[0]).max(b[3] - b[1]) as f64 + 1.0;
            let is_mark = if at_line {
                n as f64 >= k * k && long >= AT_LINE * k
            } else {
                n as f64 >= LONE * k * k
            };
            if is_mark && out.len() < MOST {
                out.push(b.map(|v| v as f64));
            }
        }
        out
    }
}

/// Whether a dimension line ends in this dot, at a line that runs through it. A lump on an edge can be a small step or notch of it.
fn ends_a_size(dot: &Dot, lines: &[Drawn]) -> bool {
    let reach = dot.wide / 2.0 + 1.5;
    let to_ends = |l: &Drawn| l.ends.map(|e| distance(e, dot.centre));
    let ends = |l: &Drawn| to_ends(l).iter().any(|d| *d < reach);
    let runs_through = |l: &Drawn| {
        let [a, b] = to_ends(l);
        a >= reach && b >= reach && a + b < distance(l.ends[0], l.ends[1]) + 1.0
    };
    lines.iter().any(ends) && lines.iter().any(runs_through)
}

/// `pic`: the picture with its greys, and its paper. `ink`: with the number of its piece for each pixel, which is 0 where a letter was
/// read; the numbers are freed here. `k`: how much larger the traced picture is than the one that came.
pub fn leftover(
    (pic, paper): (&Grey, u8),
    (ink, pieces): (Ink, Vec<u16>),
    trace: &Trace,
    k: f64,
) -> Vec<[f64; 4]> {
    let Ink { w, h, mut b } = ink;
    let read = b
        .iter_mut()
        .zip(&pieces)
        .filter(|(b, id)| **b == 1 && **id == 0);
    read.for_each(|(b, _)| *b = 2);
    drop(pieces);
    let mut rest = Rest { w, h, b };
    let rim = RIM * k;
    for a in &trace.arrows {
        let steps = a.long.ceil().max(1.0) as usize;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let at = [0, 1].map(|n| a.tip[n] - a.way[n] * a.long * t);
            rest.explain(at, a.wide / 2.0 * t + rim);
        }
    }
    for d in trace.dots.iter().filter(|d| ends_a_size(d, &trace.lines)) {
        rest.explain(d.centre, d.wide / 2.0 + rim);
    }
    for r in &trace.slanted {
        let steps = r.long.ceil().max(1.0) as usize;
        for i in 0..=steps {
            let u = r.long * i as f64 / steps as f64;
            let [a, b] = r.along;
            let up = 0.5 * r.cap;
            let at = [r.at[0] + a * u + b * up, r.at[1] + b * u - a * up];
            rest.explain(at, 0.75 * r.cap);
        }
    }
    // Beside a letter, an arrow or a dot the ink is not that of a line alone.
    let by = rim as usize;
    for i in 0..rest.b.len() {
        if rest.b[i] & !BESIDE != 2 {
            continue;
        }
        let (x, y) = (i % rest.w, i / rest.w);
        for v in y.saturating_sub(by)..(y + by + 1).min(rest.h) {
            let row = v * rest.w;
            let near = row + x.saturating_sub(by)..row + (x + by + 1).min(rest.w);
            rest.b[near].iter_mut().for_each(|b| *b |= BESIDE);
        }
    }
    let on = on_lines(pic, paper, trace, |i| rest.b[i] & BESIDE == 0, k);
    rest.b.iter_mut().for_each(|b| *b &= !BESIDE);
    for l in &trace.lines {
        rest.line(l.ends[0], l.ends[1], l.width / 2.0 + rim);
    }
    for bow in &trace.bows {
        let steps = (bow.sweep * bow.circle.radius).ceil().max(1.0) as usize;
        let reach = trace.pens.width(bow.weight) / 2.0 + rim;
        for i in 0..=steps {
            rest.explain(bow.at(i as f64 / steps as f64), reach);
        }
    }
    let mut out = rest.marks(k);
    // One that reaches beyond the rim is found twice.
    let meets = |a: &[f64; 4], b: &[f64; 4]| {
        (0..2).all(|n| a[n] - rim <= b[n + 2] && b[n] - rim <= a[n + 2])
    };
    let is_new = |m: &[f64; 4]| !out.iter().any(|o| meets(m, o));
    let more: Vec<[f64; 4]> = on.into_iter().take(MOST).filter(is_new).collect();
    out.extend(more);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of 40 x 20 with this ink.
    fn rest(ink: &[(usize, usize)]) -> Rest {
        let mut b = vec![0; 800];
        ink.iter().for_each(|(x, y)| b[y * 40 + x] = 1);
        Rest { w: 40, h: 20, b }
    }

    #[test]
    fn a_line_explains_its_own_ink_and_not_what_stands_on_it() {
        let mut ink: Vec<(usize, usize)> = (5..35).map(|x| (x, 10)).collect();
        ink.extend((5..10).map(|y| (20, y)));
        let mut all = rest(&ink);
        all.line([5.0, 10.0], [34.0, 10.0], 1.5);
        assert_eq!(all.marks(1.0), [[20.0, 5.0, 20.0, 8.0]]);
        let mut all = rest(&ink[..30]);
        all.line([5.0, 10.0], [34.0, 10.0], 1.5);
        assert!(all.marks(1.0).is_empty());
    }

    #[test]
    fn a_speck_is_a_mark_and_a_single_pixel_is_none() {
        assert_eq!(rest(&[(8, 8), (9, 8)]).marks(1.0), [[8.0, 8.0, 9.0, 8.0]]);
        assert!(rest(&[(8, 8)]).marks(1.0).is_empty());
    }

    #[test]
    fn a_dot_ends_a_size_only_at_a_line_that_runs_through() {
        let line = |a: Point, b: Point| Drawn {
            ends: [a, b],
            width: 1.0,
            dash: "",
        };
        let dot = Dot {
            centre: [20.0, 10.0],
            wide: 4.0,
        };
        let across = || line([20.0, 0.0], [20.0, 19.0]);
        let to_it = || line([5.0, 10.0], [20.0, 10.0]);
        assert!(ends_a_size(&dot, &[across(), to_it()]));
        assert!(!ends_a_size(&dot, &[across()]), "a lump on an edge");
        assert!(!ends_a_size(&dot, &[to_it()]));
    }
}
