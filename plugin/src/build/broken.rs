//! A broken view (#301): a piece is taken out of a long part, and its two ends stand close to each other with a break line at each. They
//! are one view and not two. The piece is put in again, as long as the sizes that run across it say, so that all on the page has one
//! scale: what lies beyond the break moves away, and the lines that end at it go on. No size of the part comes from that.
//! Provenance: original code; plane geometry. The rule is docs/decisions/301-enlarged-and-broken.md.

use super::frame::place;
use super::given::Turn;
use super::heaps::Heap;
use super::page::{Arc, Bounds, P, bounds, circle, near, outlines};
use super::scale::on_part;
use super::views::{Chosen, marks};
use crate::file::{Dash, File, Kind, LineKind};

/// Points: so near are the two ends of a broken view, at most.
const NEAR: f64 = 30.0;
/// Points: two lines at one height, and a line that ends at the break.
const SAME: f64 = 0.3;
/// Points: a break line goes so far beyond the view and beside its end.
const BEYOND: f64 = 8.0;
/// Points: two sizes across the break may differ by this in how long the piece is.
const AGREE: f64 = 1.5;
/// A share: two sizes of one scale.
const SCALE: f64 = 0.01;

/// Between which places along the paper's k the views are broken.
struct Break {
    k: usize,
    ends: [f64; 2],
    /// Each broken view, both of its pieces together.
    views: Vec<Bounds>,
}

fn both(a: &Bounds, b: &Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// At which heights lines of a piece end at this place along k. None when a line runs along that end, so that it is closed.
fn open_at(piece: &Heap, k: usize, end: f64) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for (a, b) in &piece.lines {
        let at = [a, b].map(|p| near(p[k], end, SAME));
        if at == [true, true] {
            return None;
        }
        if at != [false, false] {
            if !near(a[1 - k], b[1 - k], SAME) {
                return None;
            }
            out.push(a[1 - k]);
        }
    }
    let round = piece.arcs.iter().flat_map(|c| c.extremes());
    if round.into_iter().any(|p| near(p[k], end, SAME)) {
        return None;
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| near(*a, *b, SAME));
    (out.len() > 1).then_some(out)
}

/// Whether lines that are no outline run across the view at one end of the break, from its one side to the other.
fn has_break_line(others: &[Bounds], k: usize, end: f64, [low, high]: [f64; 2]) -> bool {
    let is_here = |b: &&Bounds| {
        let beside = end - BEYOND < b[k] && b[k + 2] < end + BEYOND;
        beside && low - BEYOND < b[1 - k] && b[3 - k] < high + BEYOND
    };
    let mut mine: Vec<[f64; 2]> = others
        .iter()
        .filter(is_here)
        .map(|b| [b[1 - k], b[3 - k]])
        .collect();
    mine.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut at = low;
    for [from, to] in mine {
        if from > at + 1.0 {
            return false;
        }
        at = at.max(to);
    }
    at > high - 1.0
}

/// The two pieces as one broken view.
fn pair(a: &Heap, b: &Heap, k: usize, others: &[Bounds]) -> Option<Break> {
    let ends = [a.bounds[k + 2], b.bounds[k]];
    if !(SAME..NEAR).contains(&(ends[1] - ends[0])) {
        return None;
    }
    let (at, there) = (open_at(a, k, ends[0])?, open_at(b, k, ends[1])?);
    let same = at.len() == there.len() && at.iter().zip(&there).all(|(p, q)| near(*p, *q, SAME));
    let side = [*at.first()?, *at.last()?];
    let broken = ends.iter().all(|e| has_break_line(others, k, *e, side));
    (same && broken).then(|| Break {
        k,
        ends,
        views: vec![both(&a.bounds, &b.bounds)],
    })
}

/// The first place where views are broken. None also when a view goes on there and is not broken.
fn first_break(shapes: &[Heap], others: &[Bounds]) -> Option<Break> {
    let all = shapes
        .iter()
        .flat_map(|a| shapes.iter().map(move |b| (a, b)));
    let mut all = all.flat_map(|(a, b)| [0, 1].map(|k| pair(a, b, k, others)));
    let mut first = all.by_ref().flatten().next()?;
    for more in all.flatten() {
        let same = (0..2).all(|i| near(more.ends[i], first.ends[i], 1.0));
        if more.k == first.k && same {
            first.views.extend(more.views);
        }
    }
    let (k, [from, to]) = (first.k, first.ends);
    let goes_on = |h: &Heap| h.bounds[k] < from - SAME && h.bounds[k + 2] > to + SAME;
    (!shapes.iter().any(goes_on)).then_some(first)
}

impl Break {
    fn middle(&self) -> f64 {
        (self.ends[0] + self.ends[1]) / 2.0
    }

    /// How long the piece is on the paper that was taken out: each size that runs across it has to say the same, in the scale of
    /// those that do not.
    fn missing(&self, file: &File) -> Option<f64> {
        let (mut across, mut scales) = (Vec::new(), Vec::new());
        for d in &file.dimensions {
            let Some(value) = d.value.filter(|v| *v > 0.0) else {
                continue;
            };
            if let Some((_, r)) = circle(&d.points) {
                let by = [(Kind::Diameter, 2.0), (Kind::Radius, 1.0)];
                let by = by.iter().find(|b| b.0 == d.kind);
                scales.extend(by.map(|b| b.1 * r / value));
                continue;
            }
            let (Kind::Length | Kind::Diameter, &[p, q]) = (d.kind, d.points.as_slice()) else {
                continue;
            };
            let Some(k) = (0..2).find(|k| near(p[1 - k], q[1 - k], SAME)) else {
                continue;
            };
            let long = (p[k] - q[k]).abs();
            if k == self.k && (p[k] < self.middle()) != (q[k] < self.middle()) {
                across.push((value, long));
            } else {
                scales.push(long / value);
            }
        }
        scales.sort_by(f64::total_cmp);
        let scale = *scales.get(scales.len() / 2)?;
        let agree = scales
            .iter()
            .filter(|s| near(**s, scale, SCALE * scale))
            .count();
        if agree < 2 || across.is_empty() {
            return None;
        }
        let missing: Vec<f64> = across.iter().map(|(v, long)| v * scale - long).collect();
        let most = missing.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let least = missing.iter().copied().fold(f64::INFINITY, f64::min);
        (least > SAME && most - least < AGREE).then_some((most + least) / 2.0)
    }

    /// Joins the lines of one kind that end at both sides of the break at one height, once what lies beyond it has moved by `by`.
    fn join(&self, kind: &mut LineKind, by: f64) {
        let k = self.k;
        let (from, to) = (self.ends[0], self.ends[1] + by);
        // The last dash can end before the break.
        let off = if kind.dash == Dash::None {
            SAME
        } else {
            BEYOND
        };
        let is_level = |l: &[f64; 4]| near(l[1 - k], l[3 - k], SAME);
        let mut i = 0;
        while i < kind.lines.len() {
            let l = kind.lines[i];
            let (low, high) = (l[k].min(l[k + 2]), l[k].max(l[k + 2]));
            let goes_on = |o: &[f64; 4]| {
                let begins = near(o[k].min(o[k + 2]), to, off);
                is_level(o) && begins && near(o[1 - k], l[1 - k], SAME)
            };
            if is_level(&l)
                && near(high, from, off)
                && let Some(n) = kind.lines.iter().position(goes_on)
            {
                let end = kind.lines[n][k].max(kind.lines[n][k + 2]);
                (kind.lines[i][k], kind.lines[i][k + 2]) = (low, end);
                kind.lines.remove(n);
                i -= usize::from(n < i);
            }
            i += 1;
        }
    }

    /// Whether these are lines of the break itself.
    fn has(&self, b: &Bounds) -> bool {
        let k = self.k;
        let beside = self.ends[0] - BEYOND < b[k] && b[k + 2] < self.ends[1] + BEYOND;
        beside
            && self
                .views
                .iter()
                .any(|v| v[1 - k] - BEYOND < b[1 - k] && b[3 - k] < v[3 - k] + BEYOND)
    }
}

/// Puts the piece in again at one place. None when no view is broken, or when nobody knows how long the piece is.
fn close_one(file: &mut File, turn: &Turn) -> Option<String> {
    let chosen = Chosen::new(file, turn).ok()?;
    let width = outlines(&chosen.groups, &marks(file, turn)).ok()?.width;
    let line = |l: &[f64; 4]| bounds(&[[l[0], l[1]], [l[2], l[3]]]);
    // A wave is read as arcs.
    let arc = |c: &[f64; 5]| {
        let [x, y, radius, from, sweep] = *c;
        let arc = Arc {
            centre: [x, y],
            radius,
            from,
            sweep,
            id: 0,
            other: None,
        };
        bounds(&arc.extremes())
    };
    let is_other = |g: &LineKind| g.dash == Dash::None && g.width != width;
    let kinds = file.drawing.lines.iter().flatten();
    let others: Vec<Bounds> = kinds
        .filter(|g| is_other(g))
        .flat_map(|g| g.lines.iter().map(line).chain(g.arcs.iter().map(arc)))
        .collect();
    let it = first_break(&chosen.shapes, &others)?;
    let by = it.missing(file)?;
    let (k, middle) = (it.k, it.middle());
    let go = |v: &mut f64| *v += if *v > middle { by } else { 0.0 };
    for g in file.drawing.lines.iter_mut().flatten() {
        if is_other(g) {
            g.lines.retain(|l| !it.has(&line(l)));
            g.arcs.retain(|c| !it.has(&arc(c)));
        }
        for l in &mut g.lines {
            go(&mut l[k]);
            go(&mut l[k + 2]);
        }
        g.arcs.iter_mut().for_each(|c| go(&mut c[k]));
        it.join(g, by);
    }
    let points = |all: &mut Vec<P>| {
        // The marks of a round stay together.
        let mut middle = circle(all).map(|(c, _)| c[k]);
        if let Some(at) = &mut middle {
            let before = *at;
            go(at);
            let by = *at - before;
            all.iter_mut().for_each(|p| p[k] += by);
        } else {
            all.iter_mut().for_each(|p| go(&mut p[k]));
        }
    };
    file.dimensions
        .iter_mut()
        .for_each(|d| points(&mut d.points));
    for u in &mut file.unusable {
        points(&mut u.points);
        let corners = u.corners.iter_mut().flatten();
        corners.for_each(|p| go(&mut p[k]));
    }
    for ends in file.unread.iter_mut().flatten() {
        ends.iter_mut().for_each(|p| go(&mut p[k]));
    }
    let cells = file.in_cells.iter_mut().flatten();
    let signs = file.signs.iter_mut().flatten().chain(cells);
    (signs.chain(file.arrows.iter_mut().flatten())).for_each(|p| go(&mut p[k]));
    if let Some(s) = &mut file.drawing.scale {
        // Its number is that of the length on the page as it was.
        let before = s.from[k];
        go(&mut s.from[k]);
        s.to[k] += s.from[k] - before;
    }
    let page = &mut file.drawing.page;
    if k == 0 {
        page.width += by;
    } else {
        page.height += by;
    }
    let page = [0.0, 0.0, page.width, page.height];
    let names: Vec<String> = it.views.iter().map(|v| place(*v, page)).collect();
    let text = format!(
        "Broken is the view {}. The piece that is not drawn is about <{by:.2}> long",
        names.join(", and the one ")
    );
    Some(on_part(&text, &file.drawing))
}

/// Puts the piece that is not drawn into each broken view, and says which ones there were.
pub fn close_up(file: &mut File) -> Vec<String> {
    let by_person = !file.picked.is_empty() || file.plate.is_some();
    // A page that the person has turned stays as it is.
    let turn = Turn::new(file.drawing.turn).ok();
    let Some(turn) = turn.filter(|t| t.by == 0.0 && !by_person && !file.drawing.is_picture())
    else {
        return Vec::new();
    };
    // More breaks than this are something else.
    (0..4).map_while(|_| close_one(file, &turn)).collect()
}
