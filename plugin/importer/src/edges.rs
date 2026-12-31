//! The edges of a part: the pieces of the lines and circles between its faces at which its skin has a corner, and the outlines
//! of its round faces.
//! Provenance: original code; plane geometry. A place is looked at by asking what is inside close around it.

use crate::meet::meet;
use crate::outlines::{outline, rulings};
use crate::path::{Path, SAME, dot, go, once, unit};
use crate::solid::{P3, Solid};
use crate::surfaces::{Surface, surfaces};
use std::cell::OnceCell;
use std::f64::consts::{FRAC_PI_2, GOLDEN_RATIO, TAU};

/// mm: how far around a place is looked.
const CLOSE: f64 = 1e-4;
/// mm: a piece that is shorter is none.
const SHORT: f64 = 1e-3;
/// A way that runs along a face this closely says nothing about it.
const ALONG: f64 = 0.04;

/// What a place of the part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Not on its skin.
    Off,
    /// On its skin, and the skin goes on without a corner.
    Smooth,
    Edge,
}

/// A piece of a line or a circle, from t to t.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub path: Path,
    pub from: f64,
    pub to: f64,
    /// Two faces go into each other here without a corner.
    pub smooth: bool,
}

impl Piece {
    pub fn long(&self) -> f64 {
        (self.to - self.from) * self.path.speed()
    }

    /// Its two ends, and where a circle goes farthest to a side.
    pub fn farthest(&self) -> Vec<P3> {
        let mut all = vec![self.from, self.to];
        if let Path::Circle { .. } = self.path {
            let first = (self.from / FRAC_PI_2).ceil() as i64;
            let last = (self.to / FRAC_PI_2).floor() as i64;
            all.extend((first..=last).map(|i| i as f64 * FRAC_PI_2));
        }
        all.into_iter().map(|t| self.path.at(t)).collect()
    }
}

/// Ways to all sides, none of them along an axis or in a plane of two axes (Fibonacci's lattice on a ball).
fn ways() -> Vec<P3> {
    const N: usize = 48;
    let golden = TAU * (1.0 - 1.0 / GOLDEN_RATIO);
    (0..N)
        .map(|i| {
            // Half of a ball: the other half are the same ways back.
            let z = (i as f64 + 0.31) / N as f64;
            let r = (1.0 - z * z).sqrt();
            let turn = golden * i as f64 + 0.2;
            [r * turn.cos(), r * turn.sin(), z]
        })
        .collect()
}

pub struct Skin<'a> {
    pub solid: &'a Solid,
    pub surfaces: Vec<Surface>,
    ways: Vec<P3>,
    size: f64,
    /// Found once: that takes long, and its box is asked for as well (#288).
    edges: OnceCell<Option<Vec<Piece>>>,
}

impl<'a> Skin<'a> {
    pub fn new(solid: &'a Solid) -> Self {
        let [low, high] = solid.ends;
        let all = go(high, low, -1.0);
        Skin {
            solid,
            surfaces: surfaces(solid),
            ways: ways(),
            size: dot(all, all).sqrt(),
            edges: OnceCell::new(),
        }
    }

    pub fn spot(&self, p: P3) -> Spot {
        let [low, high] = self.solid.ends;
        if (0..3).any(|k| p[k] < low[k] - CLOSE || p[k] > high[k] + CLOSE) {
            return Spot::Off;
        }
        let here = self.surfaces.iter().filter(|s| s.off(p) < 10.0 * SAME);
        let normals: Vec<P3> = here.map(|s| s.normal(p)).collect();
        let (mut full, mut empty, mut corner) = (false, false, false);
        for way in &self.ways {
            if normals.iter().any(|n| dot(*n, *way).abs() < ALONG) {
                continue;
            }
            let [one, other] = [CLOSE, -CLOSE].map(|far| self.solid.has(go(p, *way, far)));
            full |= one || other;
            empty |= !one || !other;
            corner |= one == other;
            if full && empty && corner {
                return Spot::Edge;
            }
        }
        if full && empty {
            Spot::Smooth
        } else {
            Spot::Off
        }
    }

    /// The pieces of a path between the places where a face runs through it, each with what `spot` says of it.
    fn pieces(&self, path: &Path, spot: &dyn Fn(P3) -> Spot) -> Vec<(f64, f64, Spot)> {
        let (first, last) = match path {
            Path::Line { from, .. } => {
                // From the middle of the part as far as it can be.
                let middle = go(*from, self.solid.ends[0], -1.0);
                let far = dot(middle, middle).sqrt() + 2.0 * self.size;
                (-far, far)
            }
            Path::Circle { .. } => (0.0, TAU),
        };
        let cuts = self.surfaces.iter().flat_map(|s| s.on(path));
        let mut at: Vec<f64> = match path {
            Path::Line { .. } => cuts.filter(|t| *t > first && *t < last).collect(),
            Path::Circle { .. } => cuts.map(once).collect(),
        };
        at.extend([first, last]);
        at.sort_by(f64::total_cmp);
        let short = SHORT / path.speed();
        at.dedup_by(|b, a| *b - *a < short);
        let mut out: Vec<(f64, f64, Spot)> = Vec::new();
        for two in at.windows(2) {
            // Not the very middle: there another line can run through by chance.
            let spot = spot(path.at(two[0] + (two[1] - two[0]) * 0.4871));
            match out.last_mut().filter(|l| l.2 == spot) {
                Some(last) => last.1 = two[1],
                None => out.push((two[0], two[1], spot)),
            }
        }
        // A circle has no first place: what goes on over it is one piece.
        if let (Path::Circle { .. }, [first, .., last]) = (path, out.as_slice())
            && first.2 == last.2
        {
            let whole = (last.0, first.1 + TAU, last.2);
            out.pop();
            out[0] = whole;
        }
        out
    }

    /// All edges, and the lines at which a round runs into a face without one. `None`: two rounds run across each other, or a
    /// round across a slanted face, and such an edge is neither a line nor a circle.
    pub fn edges(&self) -> Option<Vec<Piece>> {
        self.edges.get_or_init(|| self.find()).clone()
    }

    fn find(&self) -> Option<Vec<Piece>> {
        // With whether the two faces only touch there: else a face goes on over the line, and it is nothing on the part.
        let mut paths: Vec<(Path, bool)> = Vec::new();
        for (i, one) in self.surfaces.iter().enumerate() {
            for other in &self.surfaces[..i] {
                match meet(one, other) {
                    Some(all) => {
                        for path in all {
                            let p = path.at(0.0);
                            let touch = dot(one.normal(p), other.normal(p)).abs() > 1.0 - 1e-6;
                            match paths.iter_mut().find(|p| p.0.same(&path)) {
                                Some(known) => known.1 |= touch,
                                None => paths.push((path, touch)),
                            }
                        }
                    }
                    None if self.is_bent(one, other) => return None,
                    None => {}
                }
            }
        }
        let mut out = Vec::new();
        for (path, touch) in paths {
            for (from, to, spot) in self.pieces(&path, &|p| self.spot(p)) {
                if spot == Spot::Edge || spot == Spot::Smooth && touch {
                    let smooth = spot == Spot::Smooth;
                    out.push(Piece {
                        path,
                        from,
                        to,
                        smooth,
                    });
                }
            }
        }
        Some(out)
    }

    /// The least and the greatest place of the part.
    pub fn ends(&self) -> Option<[P3; 2]> {
        let mut out = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        let mut all = self.edges()?;
        // A ball or a round rim has no edge where it is farthest out.
        if self.surfaces.iter().any(|s| matches!(s, Surface::Ring(_))) {
            all.extend([1, 2].into_iter().flat_map(|way| self.outlines(way)));
        }
        for p in all.iter().flat_map(Piece::farthest) {
            for k in 0..3 {
                out[0][k] = out[0][k].min(p[k]);
                out[1][k] = out[1][k].max(p[k]);
            }
        }
        out[1].iter().all(|n| n.is_finite()).then_some(out)
    }

    /// Whether the part has an edge between these two faces, whose common line is no straight one and no circle.
    fn is_bent(&self, one: &Surface, other: &Surface) -> bool {
        // On a round edge the lines are circles: where any other face runs through a circle is known.
        let (round, other) = match (one, other) {
            (Surface::Plane { .. }, _) | (_, Surface::Ring(_)) => (other, one),
            _ => (one, other),
        };
        rulings(round).iter().any(|line| {
            let on = other.on(line).into_iter();
            on.map(|t| line.at(t)).any(|p| self.spot(p) == Spot::Edge)
        })
    }

    /// Whether this round face is the skin of the part beside a place on its outline, for an eye that looks along `way`.
    fn is_skin(&self, face: &Surface, p: P3, way: usize) -> bool {
        let out = face.normal(p);
        [-1.0, 1.0].into_iter().any(|side| {
            let beside = go(p, unit(way), side * 5.0 * CLOSE);
            let [one, other] = [CLOSE, -CLOSE].map(|far| self.solid.has(go(beside, out, far)));
            one != other
        })
    }

    /// The outlines of the round faces for an eye that looks along `way`. Where there is an edge as well, it is one.
    pub fn outlines(&self, way: usize) -> Vec<Piece> {
        let mut out = Vec::new();
        for face in &self.surfaces {
            let spot = |p: P3| match self.is_skin(face, p, way) {
                true => self.spot(p),
                false => Spot::Off,
            };
            for path in outline(face, way) {
                for (from, to, spot) in self.pieces(&path, &spot) {
                    if spot != Spot::Off {
                        out.push(Piece {
                            path,
                            from,
                            to,
                            smooth: false,
                        });
                    }
                }
            }
        }
        out
    }
}
