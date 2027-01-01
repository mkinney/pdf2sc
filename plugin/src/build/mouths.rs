//! A chamfer around the mouth of a hole (#201). A section shows it as two slanted edges that go apart towards the face, and the
//! view of the hole as a second circle around the first: on the part it is one edge. The hole is built as if it had none, and
//! the chamfer is cut from it last. The look at the built part compares all lines of the drawing, these too.
//! Provenance: original code; plane geometry.

use super::num::Num;
use super::page::{Arc, Line, P, View, dist, near};
use super::windows::covered;

/// Points: two places that are one.
const SLIP: f64 = 0.3;

/// A slanted edge: its view, its ends, and the length of a leg in points.
pub type Slant = (usize, Line, f64);

/// Two slanted edges of one hole in a section, across the paper's k.
#[derive(Clone)]
struct Pair {
    view: usize,
    k: usize,
    slants: [usize; 2],
    middle: f64,
    /// Half as wide as the hole and as its mouth.
    half: [f64; 2],
    /// Where the hole's walls end, and the face.
    level: [f64; 2],
}

/// Equal holes of a view that all have such a chamfer.
#[derive(Clone)]
pub struct Rims {
    pub view: usize,
    pub centres: Vec<P>,
    /// Of the hole and of its mouth, in points.
    radii: [f64; 2],
    pairs: Vec<Pair>,
}

/// One that a note gives the size of.
#[derive(Clone)]
pub struct Mouth {
    pub view: usize,
    pub centre: P,
    pub radius: f64,
    pub leg: Num,
}

impl Rims {
    pub fn has(&self, slant: usize) -> bool {
        self.pairs.iter().any(|p| p.slants.contains(&slant))
    }

    fn is_wide(&self, a: &Arc) -> bool {
        let around = |c: &P| dist(*c, a.centre) < SLIP;
        a.whole() && near(a.radius, self.radii[1], SLIP) && self.centres.iter().any(around)
    }

    pub fn mouths(&self, leg: &Num) -> Vec<Mouth> {
        let one = |c: &P| Mouth {
            view: self.view,
            centre: *c,
            radius: self.radii[0],
            leg: leg.clone(),
        };
        self.centres.iter().map(one).collect()
    }
}

/// An upright line of the paper from a place on to the side of `sign`, when k is across.
fn wall(v: &View, k: usize, at: P, sign: f64) -> bool {
    v.lines.iter().any(|(a, b)| {
        let from = |p: &P, q: &P| dist(*p, at) < SLIP && (q[1 - k] - p[1 - k]) * sign > SLIP;
        near(a[k], b[k], 0.05) && (from(a, b) || from(b, a))
    })
}

fn pair(views: &[View], all: &[Slant], [i, j]: [usize; 2], k: usize) -> Option<Pair> {
    let (one, other) = (all[i], all[j]);
    let v = &views[one.0];
    // Both from the wall to the face: the ends that are nearer to each other are those at the walls.
    let up = |(a, b): Line| if a[1 - k] < b[1 - k] { [a, b] } else { [b, a] };
    let (a, b) = (up(one.1), up(other.1));
    let half = [0, 1].map(|n| (a[n][k] - b[n][k]).abs() / 2.0);
    let order = if half[0] < half[1] { [0, 1] } else { [1, 0] };
    let middles = [0, 1].map(|n| (a[n][k] + b[n][k]) / 2.0);
    let level = order.map(|n| (a[n][1 - k] + b[n][1 - k]) / 2.0);
    let half = order.map(|n| half[n]);
    let fits = one.0 == other.0
        && (0..2).all(|n| near(a[n][1 - k], b[n][1 - k], SLIP))
        && near(middles[0], middles[1], SLIP)
        && near(half[1] - half[0], one.2, SLIP);
    let away = (level[0] - level[1]).signum();
    let lines = |n: usize| {
        let (low, high) = (middles[0] - half[n], middles[0] + half[n]);
        covered(&v.lines, 1 - k, level[n], low, high)
    };
    let walls = || [a, b].iter().all(|s| wall(v, k, s[order[0]], away));
    (fits && lines(0) && lines(1) && walls()).then(|| Pair {
        view: one.0,
        k,
        slants: [i, j],
        middle: middles[0],
        half,
        level,
    })
}

/// The whole circles of these two radii around one middle.
fn double(v: &View, radii: [f64; 2]) -> Vec<P> {
    let whole = |r: f64| {
        let is = move |c: &&Arc| c.whole() && near(c.radius, r, SLIP);
        v.arcs.iter().filter(is)
    };
    let inner = whole(radii[0]).filter(|c| {
        whole(radii[1]).any(|w| w.radius > c.radius + SLIP && dist(w.centre, c.centre) < SLIP)
    });
    inner.map(|c| c.centre).collect()
}

/// All chamfers around a mouth that the views show.
pub fn rims(views: &[View], slanted: &[Slant]) -> Vec<Rims> {
    let mut out: Vec<Rims> = Vec::new();
    let mut vague = Vec::new();
    let two = (0..slanted.len()).flat_map(|i| (i + 1..slanted.len()).map(move |j| [i, j]));
    for found in two.flat_map(|two| [0, 1].map(|k| pair(views, slanted, two, k))) {
        let Some(found) = found else { continue };
        let on = |c: &P| near(c[found.k], found.middle, SLIP);
        let mut shown = Vec::new();
        for (i, v) in views.iter().enumerate().filter(|(i, _)| *i != found.view) {
            let centres = double(v, found.half);
            if centres.iter().any(on) {
                shown.push((i, centres));
            }
        }
        // Seen from both ends, nobody knows which one it is at.
        let [(view, centres)] = shown.as_slice() else {
            continue;
        };
        let same = |r: &&mut Rims| {
            r.view == *view && (0..2).all(|n| near(r.radii[n], found.half[n], SLIP))
        };
        match out.iter_mut().find(same) {
            Some(known) => {
                let first = &known.pairs[0];
                let level = first.view == found.view && near(first.level[1], found.level[1], SLIP);
                if !level {
                    vague.push((known.view, known.radii));
                }
                known.pairs.push(found);
            }
            None => out.push(Rims {
                view: *view,
                centres: centres.clone(),
                radii: found.half,
                pairs: vec![found],
            }),
        }
    }
    // A chamfer at both ends of a hole: the circles are those of one of them.
    out.retain(|r| !vague.contains(&(r.view, r.radii)));
    out
}

/// Takes the lines of these chamfers out of the views, as if the holes had none.
pub fn plain(views: &mut [View], rims: &[Rims], slanted: &[Slant]) {
    for pair in rims.iter().flat_map(|r| &r.pairs) {
        let slants = pair.slants.map(|i| slanted[i].1);
        let (k, [end, face]) = (pair.k, pair.level);
        let inside = |p: &P| (p[k] - pair.middle).abs() < pair.half[0] + SLIP;
        let level = |p: &P| near(p[1 - k], end, SLIP);
        let lines = &mut views[pair.view].lines;
        lines.retain(|l| !slants.contains(l) && ![l.0, l.1].iter().all(|p| level(p) && inside(p)));
        let at_wall = |p: &P| level(p) && near((p[k] - pair.middle).abs(), pair.half[0], SLIP);
        for (a, b) in lines.iter_mut().filter(|(a, b)| near(a[k], b[k], 0.05)) {
            for p in [a, b] {
                if at_wall(p) {
                    p[1 - k] = face;
                }
            }
        }
    }
    for r in rims {
        let v = &mut views[r.view];
        let wide = v.arcs.iter().filter(|a| r.is_wide(a));
        v.taken_out.extend(wide.copied());
        v.arcs.retain(|a| !r.is_wide(a));
        numbered(&mut v.arcs);
    }
}

fn numbered(arcs: &mut [Arc]) {
    for (id, arc) in arcs.iter_mut().enumerate() {
        arc.id = id;
    }
}

/// Puts the lines back that `plain` took. What else has changed in the views stays.
pub fn restored(views: &mut [View], before: &[View], rims: &[Rims]) {
    for pair in rims.iter().flat_map(|r| &r.pairs) {
        views[pair.view].lines.clone_from(&before[pair.view].lines);
    }
    for r in rims {
        let arcs = &mut views[r.view].arcs;
        arcs.extend(before[r.view].arcs.iter().filter(|a| r.is_wide(a)));
        numbered(arcs);
    }
}
