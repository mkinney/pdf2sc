//! Finds the arrow heads on the lines of a picture: along each line it is measured how far the ink reaches to both sides; where that
//! grows evenly and then ends at once, there is an arrow, filled or open.
//! Provenance: port of `web/page/scan-arrows.js`, of this repository. Common practice of measuring a profile.

use super::blunt::{Blunt, blunt};
use super::fit::{dot, minus};
use super::grey::Ink;
pub use super::head::Arrow;
use super::lines::{Bow, Sight, Stroke};
use super::profile::{Profile, Ramp, profile, ramp};
use super::slim::Weighed;
use crate::shapes::{Point, distance};

/// The shortest head, in parts of how wide it is.
const SHORTEST: f64 = 0.45;
/// How much wider a head gets with each step: 2 is one of 90 degrees. From the first value on it counts only at a line that crosses
/// at its tip.
const WIDE: f64 = 1.6;
const WIDEST: f64 = 2.4;

/// The part of a heap of thicknesses that only grows, or only falls: without the edge of a line that crosses there, and without the
/// rounded back of the arrow. `back`: so many times longer than its back an arrow is at least.
fn growing(list: &[f64], heap: [usize; 2], tall: f64, back: f64) -> [usize; 2] {
    let at = |k: usize| list.get(k).map_or(0.0, |v| v.abs());
    let [mut i, mut j] = heap;
    if i > 0 && at(i - 1) >= tall {
        while i < j && at(i) > at(i + 1) {
            i += 1;
        }
    }
    if at(j + 1) >= tall {
        while j > i && at(j) > at(j - 1) {
            j -= 1;
        }
    }
    let mut top = i;
    for k in i..=j {
        if at(k) > at(top) {
            top = k;
        }
    }
    let (left, right) = ((top - i) as f64, (j - top) as f64);
    if left > back * right {
        [i, top]
    } else if right > back * left {
        [top, j]
    } else {
        [i, j]
    }
}

struct Look<'a> {
    p: &'a Profile,
    cap: f64,
    /// How thick the line is where no arrow is.
    plain: f64,
    /// The middles of the lines that cross it.
    crossings: Vec<f64>,
    found: Vec<Arrow>,
}

impl Look<'_> {
    /// `front`: where the tip is, for a filled one.
    fn keep(&mut self, r: &Ramp, back: usize, front: Option<usize>, most: f64) {
        let (cap, back) = (self.cap, back as f64);
        let mut zero = r.zero;
        if let Some(front) = front {
            let at = front as f64;
            // A blunt tip ends where its ink does, or at the line that it touches.
            let touched = self.crossings.iter().copied().find(|c| {
                front as f64 != back && (c - at).abs() < cap && (c - at) * (r.zero - at) > 0.0
            });
            let blunt = (r.zero - at).abs() > 0.3 * cap
                && self.p.out[front].abs() > self.plain + 0.16 * cap;
            if let Some(c) = touched {
                zero = c;
            } else if blunt {
                zero = at + (r.zero - at).signum() * 0.1 * cap;
            }
        }
        // The tip stands at the middle of the line that it touches.
        let near = self.crossings.iter().copied();
        // One of 90 degrees is short. The corner where two lines meet looks like it, but it has no line that crosses at its tip: one
        // that crosses nearer to its back is none.
        let is_wide = r.slope.abs() >= WIDE;
        let is_at_tip = |c: &f64| !is_wide || (c - zero).abs() < (c - back).abs();
        let near = near.filter(|c| (c - zero).abs() < 0.36 * cap && is_at_tip(c));
        let stop = near.min_by(|a, b| (a - zero).abs().total_cmp(&(b - zero).abs()));
        if is_wide && (stop.is_none() || r.fit < 0.9) {
            return;
        }
        let size = (back - zero).abs();
        let least = if is_wide { 0.2 } else { 0.35 };
        // A large head that is as wide as long or wider can be a corner of the part: it has to touch a line.
        let share = if stop.is_some() { SHORTEST } else { 0.75 };
        if size < least * cap || size > 3.4 * cap || (most > 1.02 * cap && size < share * most) {
            return;
        }
        let s = stop.unwrap_or(zero) - self.p.over;
        let way = self.p.way;
        self.found.push(Arrow {
            tip: [0, 1].map(|k| self.p.a[k] + way[k] * s),
            way: if r.slope > 0.0 { way.map(|v| -v) } else { way },
            long: size,
            wide: most,
            line: self.plain,
            stop: stop.is_some(),
            fit: r.fit,
            s,
            weighed: false,
        });
    }

    fn grows(&mut self, heap: [usize; 2], tall: f64, back: f64) -> bool {
        let cap = self.cap;
        let [i, j] = growing(&self.p.out, heap, tall, back);
        let n = (j - i + 1) as f64;
        if n < 0.22 * cap || n > 3.2 * cap {
            return false;
        }
        let most = self.p.out[i..=j]
            .iter()
            .fold(0.0_f64, |m, v| m.max(v.abs()));
        if most < (self.plain + 2.0).max(0.16 * cap) || most > 1.5 * cap {
            return false;
        }
        let before = self.found.len();
        // It must rise or fall, and lie near to a straight line.
        if let Some(r) = ramp(&self.p.out, i, j)
            && r.fit > 0.6
            && (0.1..WIDEST).contains(&r.slope.abs())
        {
            let (back, front) = if r.slope > 0.0 { (j, i) } else { (i, j) };
            self.keep(&r, back, Some(front), most);
        }
        self.found.len() > before
    }

    /// From a place on the line two strokes go apart evenly, and end together.
    fn open(&mut self) {
        let (cap, plain) = (self.cap, self.plain);
        let wide = &self.p.wide;
        let mut i = 0;
        while i < wide.len() {
            if wide[i] <= plain + 1.5 {
                i += 1;
                continue;
            }
            let more = wide[i..].iter().take_while(|v| **v > plain + 1.5).count();
            let j = i + more - 1;
            let n = more as f64;
            if n > 0.3 * cap
                && n < 2.0 * cap
                && let Some(r) = ramp(wide, i, j)
            {
                let most = wide[i..=j].iter().copied().fold(0.0, f64::max);
                if r.fit > 0.93 && most > 0.24 * cap && (0.15..1.3).contains(&r.slope.abs()) {
                    self.keep(&r, if r.slope > 0.0 { j } else { i }, None, most);
                }
            }
            i = j + 1;
        }
    }
}

fn of_blunt(p: &Profile, b: &Blunt, line: f64) -> Arrow {
    let tip = (b.at[0] + b.at[1]) as f64 / 2.0;
    let s = tip - p.over;
    let sign = if (b.back as f64) < tip { 1.0 } else { -1.0 };
    Arrow {
        tip: [0, 1].map(|k| p.a[k] + p.way[k] * s),
        way: p.way.map(|v| v * sign),
        long: (tip - b.back as f64).abs(),
        wide: b.wide,
        line,
        stop: true,
        fit: 0.0,
        s,
        weighed: false,
    }
}

/// The picture with the ink that arrows are looked for in, and the lines of the part, when those have a tone of their own.
#[derive(Clone, Copy)]
pub struct Layers<'a> {
    pub sight: &'a Sight<'a>,
    pub edges: Option<&'a Ink>,
}

/// The arrows of one line.
pub(super) fn on_line(Layers { sight, edges }: Layers, ends: [Point; 2]) -> Vec<Arrow> {
    let (ink, cap) = (sight.ink, sight.cap);
    let p = profile(ink, ends, (0.3 * cap).round(), 1.65 * cap);
    let mut thin: Vec<f64> = p.out.iter().map(|v| v.abs()).collect();
    thin.retain(|v| *v > 0.0 && *v < 0.5 * cap);
    thin.sort_by(f64::total_cmp);
    let plain = thin.get(thin.len() / 5).copied().unwrap_or(1.0);
    let tall = 1.6 * cap;
    let (mut crossings, mut heaps) = (Vec::new(), Vec::new());
    let (mut run, mut high): (Option<usize>, Option<usize>) = (None, None);
    for i in 0..=p.out.len() {
        let own = p.out.get(i).copied().unwrap_or(0.0);
        let v = own.abs();
        if v >= tall {
            high.get_or_insert(i);
        } else if let Some(from) = high.take() {
            crossings.push((from + i - 1) as f64 / 2.0);
        }
        let one_side = own < 0.0 && v >= plain + 0.25 * cap;
        if v > plain + (0.06 * cap).max(1.5) && v < tall && !one_side {
            run.get_or_insert(i);
        } else if let Some(from) = run.take() {
            heaps.push([from, i - 1]);
        }
    }
    if let Some(edges) = edges {
        let mut from = None;
        for i in 0..=p.out.len() {
            let [x, y] = [0, 1].map(|k| p.a[k] + p.way[k] * (i as f64 - p.over));
            if i < p.out.len() && edges.is(x, y) {
                from.get_or_insert(i);
            } else if let Some(from) = from.take() {
                crossings.push((from + i - 1) as f64 / 2.0);
            }
        }
    }
    let mut look = Look {
        p: &p,
        cap,
        plain,
        crossings,
        found: Vec::new(),
    };
    // A small print makes the rounded back nearly half as long as the arrow: that is tried when nothing else is found.
    for heap in heaps {
        if !look.grows(heap, tall, 2.5) {
            look.grows(heap, tall, 1.9);
        }
    }
    look.found.retain(|a| a.ends(ink, cap));
    // Where the two strokes of an open one meet there is as much ink as in a small filled one.
    let filled = look.found.len();
    look.open();
    look.found.retain(|a| a.ends(ink, cap));
    let of_open = look.found.split_off(filled);
    let mut all = std::mem::take(&mut look.found);
    let is_new = |o: &Arrow| all.iter().all(|a| (a.s - o.s).abs() > 0.5 * cap);
    let new: Vec<Arrow> = of_open.into_iter().filter(is_new).collect();
    all.extend(new);
    let blunt = blunt(&p.out, plain, tall, cap).into_iter();
    let blunt: Vec<Arrow> = blunt
        .map(|b| of_blunt(&p, &b, plain))
        .filter(|a| all.iter().all(|o| (o.s - a.s).abs() > 0.5 * cap) && a.ends(ink, cap))
        .collect();
    all.extend(blunt);
    // Of two at one tip the better one stays.
    let better = |a: &Arrow, o: &Arrow| {
        (o.s - a.s).abs() < 0.2 * cap
            && dot(o.way, a.way) > 0.0
            && (o.fit > a.fit || (o.fit == a.fit && o.s < a.s))
    };
    let best = all.iter().filter(|a| !all.iter().any(|o| better(a, o)));
    let mut best: Vec<Arrow> = best.cloned().collect();
    // What the ink alone does not show: slim, small and blurred heads.
    let weighed = Weighed {
        pic: sight.pic,
        paper: sight.paper,
        cap,
        p: &p,
        crossings: &look.crossings,
    };
    let slim = weighed.heads(&best);
    best.extend(slim);
    best
}

/// The arrows of all lines. A tip near to a circle is put on it; a line that ends short of its tip is drawn up to it.
pub fn arrows_on(layers: Layers, lines: &mut [Stroke], bows: &[Bow]) -> Vec<Arrow> {
    let cap = layers.sight.cap;
    let mut out: Vec<Arrow> = Vec::new();
    for line in lines {
        if line.long() < 0.6 * cap {
            continue;
        }
        for mut a in on_line(layers, [line.a, line.b]) {
            let off = |c: &Bow| distance(a.tip, c.circle.centre) - c.circle.radius;
            let near = bows.iter().filter(|c| off(c).abs() < 0.4 * cap && !a.stop);
            if let Some(c) = near.min_by(|p, q| off(p).abs().total_cmp(&off(q).abs())) {
                let out = minus(a.tip, c.circle.centre);
                let along = dot(out, a.way) / out[0].hypot(out[1]).max(1e-9);
                let by = off(c) / along;
                if along.abs() > 0.6 {
                    a.tip = [0, 1].map(|k| a.tip[k] - a.way[k] * by);
                }
            }
            let twin = |o: &Arrow| distance(o.tip, a.tip) < 0.25 * cap && dot(o.way, a.way) > 0.9;
            if out.iter().any(twin) {
                continue;
            }
            let long = line.long();
            if distance(line.a, a.tip) < 0.7 * cap && distance(line.b, a.tip) > long - 0.7 * cap {
                line.a = a.tip;
            } else if distance(line.b, a.tip) < 0.7 * cap
                && distance(line.a, a.tip) > long - 0.7 * cap
            {
                line.b = a.tip;
            }
            out.push(a);
        }
    }
    out
}
