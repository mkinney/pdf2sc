//! What on the sheet is sure to be no view: a mark that is too small for one (#188), and a picture of a part, seen aslant (#103), of a
//! block here, of a round part in ovals.rs (#201). What only looks a little like one, such as the end of a bar with six sides and a
//! socket in it, is a view until the person says something else.
//! Provenance: original code; plane geometry.

use super::Given;
use super::frame::{from_line, place};
use super::heaps::{Heap, line_up};
use super::in_pieces::NearLines;
use super::outer::{Loop, outer_loop};
use super::ovals::seen_aslant;
use super::page::{Arc, Line, P, TOUCH, View, bounds, dist, near, way_of};
use super::scale::on_part;
use super::views::{Chosen, at_places, gap, owners, parts};
use crate::file::{File, Kind};

pub const PICTURE: &str = "a picture of the part, seen aslant";
pub const MARK: &str = "a mark that is too small for a view";
/// Points, about 1 mm on paper: nobody draws a view so small beside one that is so many times as large.
const SPECK: f64 = 3.0;
const TIMES: f64 = 20.0;

impl Chosen {
    /// Leaves out what is sure to be a picture of the part or too small for a view, and names it.
    pub(super) fn no_views(&mut self, file: &File, sizes: &[Given]) {
        let all = [
            (pictures(&self.shapes, sizes), PICTURE),
            (specks(&self.shapes, sizes), MARK),
        ];
        let mut gone = Vec::new();
        for (these, what) in all {
            for i in these {
                let text = format!("{what}, {}", place(self.shapes[i].bounds, self.page));
                self.told.push(on_part(&text, &file.drawing));
                gone.push(i);
            }
        }
        if !gone.is_empty() {
            self.leave(&gone);
        }
    }
}

/// The shapes, by their numbers from 0, that are sure to be pictures of the part: each stands alone, and no size is at it. When all
/// shapes look like pictures, none is one. The builder and the sketches of a drawing without a part both go by it.
pub fn pictures(shapes: &[Heap], sizes: &[Given]) -> Vec<usize> {
    let alone = parts(shapes).into_iter().filter(|p| p.len() == 1);
    let alone: Vec<usize> = alone.flatten().collect();
    let in_line = |i: usize| {
        let beside = |k: usize| k != i && line_up(&shapes[i].bounds, &shapes[k].bounds);
        (0..shapes.len()).any(beside)
    };
    let (mut round, mut out) = (Vec::new(), Vec::new());
    for (i, shape) in shapes.iter().enumerate() {
        // With the same middle as a round view, and another width, it is in line by chance: a view would be as wide (#637).
        if !in_line(i) && is_round_picture(shape) {
            round.push(i);
        } else if alone.contains(&i) && is_block_picture(shape) {
            out.push(i);
        }
    }
    if round.len() + out.len() == shapes.len() {
        return Vec::new();
    }
    // A curve in many steps has an end at nearly each place, so a size that fits a view too is none of a round picture (#637).
    let is_view = |k: &usize| !round.contains(k) && !out.contains(k);
    let views: Vec<usize> = (0..shapes.len()).filter(is_view).collect();
    let of_a_view = |s: &Given| views.iter().any(|k| may_be_at(s, &shapes[*k]));
    let rest: Vec<Given> = sizes.iter().filter(|s| !of_a_view(s)).cloned().collect();
    out = without_a_size(out, shapes, sizes);
    out.extend(without_a_size(round, shapes, &rest));
    out.sort_unstable();
    out
}

/// Whether a size can be one of this view: it is at its places, or beside it and no longer than it. It can go to a hidden line.
fn may_be_at(s: &Given, shape: &Heap) -> bool {
    let b = &shape.bounds;
    let beside = match s.points.as_slice() {
        &[p, q] => {
            let k = way_of(p, q);
            let within = |e: P| (b[k] - 0.5..b[k + 2] + 0.5).contains(&e[k]);
            within(p) && within(q) && gap(&bounds(&s.points), b) < shape.size()
        }
        _ => false,
    };
    beside || at_places(s, shape)
}

/// Those of these shapes at which no size stands.
fn without_a_size(mut these: Vec<usize>, shapes: &[Heap], sizes: &[Given]) -> Vec<usize> {
    for s in sizes.iter().filter(|s| s.kind != Kind::Note) {
        if these.is_empty() {
            break;
        }
        let its = owners(s, shapes);
        these.retain(|i| !its.contains(i));
    }
    these
}

/// The shapes, by their numbers from 0, that are too small to be a view: a dot of ink, or what is left of a shaded picture. The end of
/// a thin pin is as wide as the pin is from its side, so a shape that is as wide or as high as a side of a larger one is none of them.
/// Neither is one in line with a view, or with a size at it, or a circle: a bent wire is much wider than its round end.
pub fn specks(shapes: &[Heap], sizes: &[Given]) -> Vec<usize> {
    let most = shapes.iter().map(Heap::size).fold(0.0, f64::max);
    let sides = |h: &Heap| [0, 1].map(|k| h.bounds[k + 2] - h.bounds[k]);
    let is_speck = |i: &usize| {
        let h = &shapes[*i];
        let fits = |o: &Heap| {
            let same = |a: &f64| sides(o).iter().any(|b| near(*a, *b, 1.0));
            line_up(&o.bounds, &h.bounds) || sides(h).iter().any(same)
        };
        let mut large = shapes.iter().filter(|o| o.is_large());
        let is_round = h.arcs.iter().any(Arc::whole);
        h.size() < SPECK && h.size() * TIMES < most && !is_round && !large.any(fits)
    };
    let all = (0..shapes.len()).filter(is_speck).collect();
    without_a_size(all, shapes, sizes)
}

/// The edges run aslant, and the corner of the block that is nearest to the eye is there.
fn is_block_picture(shape: &Heap) -> bool {
    aslant(shape) && front_corner(shape)
}

/// Its circles are ellipses.
fn is_round_picture(shape: &Heap) -> bool {
    !has_square_edges(shape) && seen_aslant(shape)
}

/// Whether some edges run level and others upright, as in a view with two holes in a slanted face. In a picture of a round part at most
/// one of the two ways is seen so. The steps of a curve are shorter, or a little aslant.
fn has_square_edges(shape: &Heap) -> bool {
    let runs = |k: usize| {
        let long = |(a, b): &Line| (a[k] - b[k]).abs() < 0.02 && dist(*a, *b) > 10.0;
        shape.lines.iter().any(long)
    };
    runs(0) && runs(1)
}

fn way(a: P, b: P) -> P {
    let long = dist(a, b).max(1e-9);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

fn dot(a: &P, b: &P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Whether the edges run in two directions aslant that are not square to each other, three or more in each. A section has only
/// one direction.
fn aslant(shape: &Heap) -> bool {
    let mut ways: Vec<(P, usize)> = Vec::new();
    for (a, b) in &shape.lines {
        let way = way(*a, *b);
        if dist(*a, *b) < 2.0 || way[0].abs() < 0.05 || way[1].abs() < 0.05 {
            continue;
        }
        let same = |w: &P| (w[0] * way[1] - w[1] * way[0]).abs() < 0.01;
        match ways.iter_mut().find(|w| same(&w.0)) {
            Some(w) => w.1 += 1,
            None => ways.push((way, 1)),
        }
    }
    ways.retain(|w| w.1 >= 3);
    let pair = |i: usize| (0..i).any(|k| dot(&ways[i].0, &ways[k].0).abs() >= 0.05);
    (0..ways.len()).any(pair)
}

fn rim_of(shape: &Heap) -> Option<Vec<Line>> {
    let Ok(Loop::Corners(all)) = outer_loop(&View::new(shape.lines.clone(), &shape.arcs)) else {
        return None;
    };
    let mut rim: Vec<Line> = Vec::new();
    for (i, c) in all.iter().enumerate() {
        match &c.arc {
            Some(arc) => rim.extend(Arc::pieces(arc)),
            None => rim.push((c.at, all[(i + 1) % all.len()].at)),
        }
    }
    Some(rim)
}

fn front_corner_on_rim(shape: &Heap, rim: &[Line]) -> bool {
    let rim_near = NearLines::new(rim, TOUCH, 0.0);
    let lines_near = NearLines::new(&shape.lines, TOUCH, 0.0);
    let on_rim = |p: P| rim_near.at(p).any(|i| from_line(p, rim[i]) < TOUCH);
    let is_front = |p: P| {
        let mut far: Vec<P> = Vec::new();
        for i in lines_near.at(p) {
            let l = shape.lines[i];
            if from_line(p, l) >= TOUCH {
                continue;
            }
            let other = match (dist(p, l.0) < TOUCH, dist(p, l.1) < TOUCH) {
                (true, true) => continue,
                (true, false) => l.1,
                (false, true) => l.0,
                (false, false) => return false, // it goes on through the corner
            };
            // The same edge once more is no other one.
            if !far.iter().any(|q| dist(*q, other) < TOUCH) {
                if far.len() == 3 {
                    return false;
                }
                far.push(other);
            }
        }
        let ways: Vec<P> = far.iter().map(|q| way(p, *q)).collect();
        let apart = |a: &P, b: &P| (-0.99..0.05).contains(&dot(a, b));
        ways.len() == 3
            && (0..3).all(|i| apart(&ways[i], &ways[(i + 1) % 3]))
            && far.iter().filter(|q| on_rim(**q)).count() >= 2
    };
    let mut ends = shape.lines.iter().flat_map(|l| [l.0, l.1]);
    ends.any(|p| !on_rim(p) && is_front(p))
}

/// Whether three edges, and no more, meet inside of the outline, none of them less than square to another one, and two or more run
/// from there to the outline; the third one can end at a step. At the end of a bar each corner of an inner shape has one such
/// edge or none, because the others lead on around that shape, and in a point six edges meet.
fn front_corner(shape: &Heap) -> bool {
    rim_of(shape).is_some_and(|rim| front_corner_on_rim(shape, &rim))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_front_corner_on_rim(shape: &Heap, rim: &[Line]) -> bool {
        let on_rim = |p: P| rim.iter().any(|l| from_line(p, *l) < TOUCH);
        let is_front = |p: P| {
            let mut far: Vec<P> = Vec::new();
            for l in shape.lines.iter().filter(|l| from_line(p, **l) < TOUCH) {
                let other = match (dist(p, l.0) < TOUCH, dist(p, l.1) < TOUCH) {
                    (true, true) => continue,
                    (true, false) => l.1,
                    (false, true) => l.0,
                    (false, false) => return false,
                };
                if !far.iter().any(|q| dist(*q, other) < TOUCH) {
                    far.push(other);
                }
            }
            let ways: Vec<P> = far.iter().map(|q| way(p, *q)).collect();
            let apart = |a: &P, b: &P| (-0.99..0.05).contains(&dot(a, b));
            ways.len() == 3
                && (0..3).all(|i| apart(&ways[i], &ways[(i + 1) % 3]))
                && far.iter().filter(|q| on_rim(**q)).count() >= 2
        };
        let mut ends = shape.lines.iter().flat_map(|l| [l.0, l.1]);
        ends.any(|p| !on_rim(p) && is_front(p))
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn f(&mut self, lo: f64, hi: f64) -> f64 {
            let u = (self.next() >> 11) as f64 / ((1u64 << 53) as f64);
            lo + (hi - lo) * u
        }
        fn n(&mut self, bound: usize) -> usize {
            (self.next() as usize) % bound
        }
    }

    fn random_heap(rng: &mut Rng, kind: usize) -> Heap {
        let mut lines = Vec::new();
        let (cx, cy, r) = (200.0, 200.0, rng.f(40.0, 120.0));
        let hex: Vec<P> = (0..6)
            .map(|k| {
                let a = std::f64::consts::TAU * (k as f64) / 6.0 + rng.f(-0.08, 0.08);
                [cx + r * a.cos(), cy + r * a.sin()]
            })
            .collect();
        for k in 0..6 {
            let (p, q) = (hex[k], hex[(k + 1) % 6]);
            if kind == 0 {
                let pieces = 6 + rng.n(6);
                for s in 0..pieces {
                    let t0 = s as f64 / pieces as f64;
                    let t1 = (s + 1) as f64 / pieces as f64;
                    lines.push((
                        [p[0] + (q[0] - p[0]) * t0, p[1] + (q[1] - p[1]) * t0],
                        [p[0] + (q[0] - p[0]) * t1, p[1] + (q[1] - p[1]) * t1],
                    ));
                }
            } else {
                lines.push((p, q));
            }
        }
        let mid = [cx + rng.f(-8.0, 8.0), cy + rng.f(-8.0, 8.0)];
        for idx in [0usize, 2, 4] {
            if rng.n(4) != 0 {
                lines.push((mid, hex[idx]));
            }
        }
        let extra = 26 + rng.n(18);
        for k in 0..extra {
            if kind == 1 {
                let a = [
                    rng.f(cx - r * 0.4, cx + r * 0.4),
                    rng.f(cy - r * 0.4, cy + r * 0.4),
                ];
                let ang = rng.f(0.0, std::f64::consts::TAU);
                lines.push((a, [a[0] + 12.0 * ang.cos(), a[1] + 12.0 * ang.sin()]));
            } else if kind == 2 && k % 3 == 0 {
                let p = [
                    rng.f(cx - r * 0.5, cx + r * 0.5),
                    rng.f(cy - r * 0.5, cy + r * 0.5),
                ];
                lines.push((p, p));
            } else if kind == 3 && k < 4 {
                lines.push(([rng.f(-1e5, 1e5), rng.f(-1e5, 1e5)], hex[k % 6]));
            } else {
                let a = hex[rng.n(6)];
                let b = [
                    rng.f(cx + 15.0, cx + r * 0.7),
                    rng.f(cy + 15.0, cy + r * 0.7),
                ];
                lines.push(if rng.n(2) == 0 { (a, b) } else { (b, a) });
            }
        }
        let spots: Vec<P> = lines.iter().flat_map(|(a, b)| [*a, *b]).collect();
        Heap {
            bounds: bounds(&spots),
            lines,
            arcs: Vec::new(),
        }
    }

    #[test]
    fn cell_front_corner_matches_old_on_random_pictures() {
        let mut rng = Rng(0xface_b00c_9876_5432);
        let mut hits = 0usize;
        for case in 0..2200 {
            let shape = random_heap(&mut rng, case % 5);
            let rim = rim_of(&shape);
            let old = rim
                .as_deref()
                .is_some_and(|r| old_front_corner_on_rim(&shape, r));
            let new = rim
                .as_deref()
                .is_some_and(|r| front_corner_on_rim(&shape, r));
            assert_eq!(new, old, "case {case} (n={})", shape.lines.len());
            if case < 100 {
                assert_eq!(front_corner(&shape), new, "end-to-end case {case}");
            }
            hits += usize::from(new);
        }
        assert!(hits > 100, "too few front-corner hits: {hits}");
    }
}
