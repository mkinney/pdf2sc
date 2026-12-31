//! Which holes can end in a curve (#373): those that meet a slanted edge or another round, as some view shows, and where a line of
//! the sheet lies between the walls of one.
//! Provenance: original code; plane geometry.

use super::page::{Line, P, near};
use super::sheet::Shown;
use super::sides::{place_on, runs, toward};

/// Points: so far a line may go beyond the walls that it lies between.
const BESIDE: f64 = 1.0;

/// From where to where something goes along an axis of the part, in points.
#[derive(Clone, Copy)]
struct Span {
    axis: usize,
    low: f64,
    high: f64,
}

impl Span {
    fn new(shown: &Shown, k: usize, ends: [f64; 2]) -> Self {
        let v = shown.view();
        let [(axis, a), (_, b)] = ends.map(|at| place_on(&v, k, at));
        Span {
            axis,
            low: a.min(b),
            high: a.max(b),
        }
    }

    fn meets(&self, other: &Span) -> bool {
        self.axis == other.axis && self.low < other.high && other.low < self.high
    }
}

/// A round of a view: the axis along which it goes, and how wide it is along the two others.
pub struct Hole {
    way: usize,
    wide: [Span; 2],
}

/// Whether this view holds all of these places.
pub fn holds(shown: &Shown, spots: &[P]) -> bool {
    let b = shown.bounds;
    let inside = |p: &P| (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0);
    spots.iter().all(inside)
}

fn rounds(shown: &Shown) -> Vec<Hole> {
    let all = shown.seen.arcs.iter().chain(&shown.hidden.arcs);
    let hole = |c: &super::page::Arc| Hole {
        way: toward(shown.view().role).0,
        wide: [0, 1].map(|k| Span::new(shown, k, [c.centre[k] - c.radius, c.centre[k] + c.radius])),
    };
    all.filter(|c| c.whole()).map(hole).collect()
}

/// The holes that meet a slanted edge or a round across them, in a view that shows how deep they go.
pub fn bent_ends(views: &[Shown]) -> Vec<Hole> {
    let slanted = |l: &&Line| !(0..2).any(|k| near(l.0[k], l.1[k], 0.05));
    let is_met = |h: &Hole| {
        views.iter().any(|v| {
            // Along which way of the paper this view shows the hole's width; the other one is its depth.
            let ways = runs(v.view().role);
            let Some(k) = (0..2).find(|k| ways[1 - k].0 == h.way) else {
                return false;
            };
            let edges = v.seen.lines.iter().chain(&v.hidden.lines).filter(slanted);
            let edges = edges.map(|l| Span::new(v, k, [l.0[k], l.1[k]]));
            let others = rounds(v).into_iter().map(|o| o.wide[k]);
            let mut all = edges.chain(others);
            all.any(|s| h.wide.iter().any(|w| w.meets(&s)))
        })
    };
    views.iter().flat_map(rounds).filter(is_met).collect()
}

/// Whether these places of a view lie between the walls of one of the holes.
pub fn ends_there(views: &[Shown], holes: &[Hole], spots: &[P]) -> bool {
    let Some(shown) = views.iter().find(|v| holds(v, spots)) else {
        return false;
    };
    let ways = runs(shown.view().role);
    (0..2).any(|k| {
        let ends = spots.iter().map(|p| p[k]);
        let ends = ends.fold([f64::INFINITY, f64::NEG_INFINITY], |e, at| {
            [e[0].min(at), e[1].max(at)]
        });
        let mine = Span::new(shown, k, ends);
        let between = |w: &Span| {
            w.axis == mine.axis && w.low - BESIDE < mine.low && mine.high < w.high + BESIDE
        };
        let mut holes = holes.iter().filter(|h| h.way == ways[1 - k].0);
        holes.any(|h| h.wide.iter().any(between))
    })
}
