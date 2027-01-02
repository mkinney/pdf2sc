//! The views of a drawing from its lines alone: which lines are outlines, and which belong together. In
//! points of the page, y down.
//! Provenance: original code, the same rules as tools/roundtrip/linework.py of this repository.

use super::axes::axes;
use super::frame::without_frame;
use super::heaps::{heaps, no_other_view, views_among};
use super::left_lines::Left;
use super::too_full::not_too_full;
use super::{Given, Res, stop};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_2, TAU};

pub type P = [f64; 2];
pub type Line = (P, P);
/// [left, top, right, bottom]
pub type Bounds = [f64; 4];

/// Points: two places that are one.
pub const TOUCH: f64 = 0.6;
/// More lines or arcs than this in the outlines are no simple part.
pub const MOST: usize = 1500;
pub const TOO_MANY: &str = "more lines than a simple part has";

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Arc {
    pub centre: P,
    pub radius: f64,
    /// In radians, clockwise as the page is seen.
    pub from: f64,
    pub sweep: f64,
    /// Its number in the view that it was found in.
    pub id: usize,
    /// How wide its line is, when that is another width than the outline has (drawn_holes.rs).
    pub other: Option<f64>,
}

/// The lines of one kind.
#[derive(Clone, Default)]
pub struct Group {
    pub width: f64,
    pub dash: bool,
    pub chain: bool,
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
    /// How many lines the turns of its threads were, which are taken out (drawn_turns.rs).
    pub turns: usize,
    /// How wide each of these threads is drawn, across its axis.
    pub threads: Vec<f64>,
}

/// Where a view stands: in front, or on one side of the front view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Front,
    Above,
    Right,
    Left,
    Below,
}

#[derive(Clone)]
pub struct View {
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub dashed: Vec<Line>,
    /// The hidden rounds, such as a hole from behind.
    pub dashed_arcs: Vec<Arc>,
    pub middles: Vec<Line>,
    /// The two middle lines across all of it, which a sheet can measure from (axes.rs).
    pub axes: Vec<Line>,
    /// Whether the sheet has a length along the paper's x or y of it that could not be read (middle_line.rs).
    pub unread: [bool; 2],
    /// Whether the sheet has a length whose line was not found and that has room in it (middle_line.rs).
    pub lost: bool,
    /// The lengths for reference about it (heard.rs).
    pub heard: Vec<Heard>,
    pub role: Role,
    /// The bites at its rim are whole circles here, which cross it (rims.rs).
    pub bitten: bool,
    /// The hidden lines of such bites were taken out of it: it is no view that was drawn without any.
    pub had_hidden: bool,
    /// The rounds that were taken out of it before its places are looked for, such as the mouth of a chamfer (mouths.rs). A length can
    /// still be about one of them.
    pub taken_out: Vec<Arc>,
}

/// A length for reference with both ends at places of its view (heard.rs).
#[derive(Clone)]
pub struct Heard {
    pub size: usize,
    pub ends: [P; 2],
    /// The paper's way that it runs along. None: aslant.
    pub k: Option<usize>,
    pub mm: f64,
    /// How far it can be off, as it is rounded.
    pub slack: f64,
    /// It can be read as another number too, so the line does not prove it.
    pub unsure: bool,
}

pub fn near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() < by
}

/// Points: how far a mark in a good PDF may be from where it belongs (#301).
pub const MARK_OFF: f64 = 0.3;

/// Along which way of the paper a length runs, 0 for x: also when its two marks are not quite level.
pub fn way_of(p: P, q: P) -> usize {
    let level = near(p[1], q[1], MARK_OFF) && (p[0] - q[0]).abs() >= (p[1] - q[1]).abs();
    usize::from(!level)
}

/// Not `hypot`: in WebAssembly that is worked out in many steps, and a sheet asks for millions of distances (#492).
pub fn dist(a: P, b: P) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

impl Arc {
    pub fn whole(&self) -> bool {
        self.sweep > TAU - 0.02
    }

    /// The place on it, `along` radians from its start.
    pub fn at(&self, along: f64) -> P {
        self.toward(self.from + along)
    }

    pub fn toward(&self, angle: f64) -> P {
        [
            self.centre[0] + self.radius * angle.cos(),
            self.centre[1] + self.radius * angle.sin(),
        ]
    }

    /// Whether this mark lies on it, and not on the rest of its circle.
    pub fn carries(&self, p: P) -> bool {
        let turn = (p[1] - self.centre[1]).atan2(p[0] - self.centre[0]) - self.from;
        let (turn, more) = (turn.rem_euclid(TAU), MARK_OFF / self.radius);
        near(dist(p, self.centre), self.radius, MARK_OFF)
            && (turn < self.sweep + more || turn > TAU - more)
    }

    pub fn ends(&self) -> [P; 2] {
        [self.at(0.0), self.at(self.sweep)]
    }

    /// The same as straight pieces.
    pub fn pieces(&self) -> Vec<Line> {
        let at = |n: u32| self.at(self.sweep * f64::from(n) / 16.0);
        (0..16).map(|n| (at(n), at(n + 1))).collect()
    }

    /// Its ends, and its outermost places to the right, below, left and above.
    pub fn extremes(&self) -> Vec<P> {
        let mut out = self.ends().to_vec();
        for k in 0..4 {
            let angle = f64::from(k) * FRAC_PI_2;
            if (angle - self.from).rem_euclid(TAU) < self.sweep {
                out.push(self.toward(angle));
            }
        }
        out
    }
}

/// The circle through three points: its middle and radius.
pub fn circle(points: &[P]) -> Option<(P, f64)> {
    let &[p, q, r] = points else { return None };
    let d = 2.0 * (p[0] * (q[1] - r[1]) + q[0] * (r[1] - p[1]) + r[0] * (p[1] - q[1]));
    if d.abs() < 1e-9 {
        return None;
    }
    let s = [p, q, r].map(|a| a[0] * a[0] + a[1] * a[1]);
    let x = (s[0] * (q[1] - r[1]) + s[1] * (r[1] - p[1]) + s[2] * (p[1] - q[1])) / d;
    let y = (s[0] * (r[0] - q[0]) + s[1] * (p[0] - r[0]) + s[2] * (q[0] - p[0])) / d;
    Some(([x, y], dist([x, y], p)))
}

/// Points, and a share of the radius: two ends that are nearer to each other meet, or lie over each other by as much. The places of a
/// file are rounded, and on a small round that is some degrees.
const SEAM: f64 = 0.3;
const SEAM_SHARE: f64 = 0.2;

/// Arcs of one circle that follow each other are one arc: many programs cut a circle at its seam. One that comes back to where it began
/// is whole.
pub fn joined(arcs: &[Arc]) -> Vec<Arc> {
    let seam = |c: &Arc| (SEAM / c.radius).min(SEAM_SHARE);
    let closed = |c: &Arc, sweep: f64| if sweep > TAU - seam(c) { TAU } else { sweep };
    // The halves of a small oval nearly lie on one circle too, so arcs that close one have to fit better than those that go on.
    let fits = |c: &Arc, d: &Arc| {
        let off = 0.05 + 0.01 * c.radius;
        dist(c.centre, d.centre) <= off && near(c.radius, d.radius, off)
    };
    let mut out = arcs.to_vec();
    let follows = |c: &Arc, d: &Arc| {
        !c.whole()
            && !d.whole()
            && dist(c.centre, d.centre) <= 0.3
            && near(c.radius, d.radius, 0.1)
            && dist(c.at(c.sweep), d.at(0.0)) < 0.3
            && c.sweep + d.sweep < TAU + if fits(c, d) { seam(c).max(0.02) } else { 0.02 }
    };
    'again: loop {
        for i in 0..out.len() {
            for k in 0..out.len() {
                if i != k && follows(&out[i], &out[k]) {
                    let sweep = out[i].sweep + out[k].sweep;
                    let whole = fits(&out[i], &out[k]);
                    out[i].sweep = if whole { closed(&out[i], sweep) } else { sweep };
                    out.remove(k);
                    continue 'again;
                }
            }
        }
        break;
    }
    for (id, arc) in out.iter_mut().enumerate() {
        arc.id = id;
    }
    out
}

/// [left, top, right, bottom] of places.
pub fn bounds(spots: &[P]) -> [f64; 4] {
    let (low, high) = (f64::INFINITY, f64::NEG_INFINITY);
    spots.iter().fold([low, low, high, high], |b, p| {
        [
            b[0].min(p[0]),
            b[1].min(p[1]),
            b[2].max(p[0]),
            b[3].max(p[1]),
        ]
    })
}

impl View {
    pub fn new(lines: Vec<Line>, arcs: &[Arc]) -> Self {
        let arcs = joined(arcs);
        let mut spots: Vec<P> = lines.iter().flat_map(|(a, b)| [*a, *b]).collect();
        spots.extend(arcs.iter().flat_map(Arc::extremes));
        let [x0, y0, x1, y1] = bounds(&spots);
        View {
            lines,
            arcs,
            x0,
            x1,
            y0,
            y1,
            dashed: Vec::new(),
            dashed_arcs: Vec::new(),
            middles: Vec::new(),
            axes: Vec::new(),
            unread: [false; 2],
            lost: false,
            heard: Vec::new(),
            role: Role::Front,
            bitten: false,
            had_hidden: false,
            taken_out: Vec::new(),
        }
    }

    pub fn size(&self) -> [f64; 2] {
        [self.x1 - self.x0, self.y1 - self.y0]
    }

    /// Whether it shows hidden lines of its own. A view without any can lack them while the others have theirs (#188): then it is no
    /// proof that something is not there, unless that would have to be seen in full lines.
    pub fn shows_hidden(&self) -> bool {
        self.had_hidden || !self.dashed.is_empty() || !self.dashed_arcs.is_empty()
    }

    /// Three marks on a short arc say little about its circle when they are a little off: the only arc that carries them all.
    pub fn only_arc(&self, marks: &[P]) -> Option<&Arc> {
        let its = |a: &&Arc| !a.whole() && marks.iter().all(|p| a.carries(*p));
        let mut all = self.arcs.iter().filter(its);
        let first = all.next()?;
        all.next().is_none().then_some(first)
    }

    pub fn holds(&self, p: &P) -> bool {
        self.x0 - 1.0 < p[0] && p[0] < self.x1 + 1.0 && self.y0 - 1.0 < p[1] && p[1] < self.y1 + 1.0
    }

    pub fn called(&self) -> &'static str {
        match self.role {
            Role::Front => "the front view",
            Role::Above => "the view from above",
            Role::Below => "the view from below",
            Role::Left => "the view from the left",
            Role::Right => "the view from the right",
        }
    }
}

/// The kind of line that the sizes point at: that of the outlines. Thin lines (hidden, middle and
/// extension lines) lie at the same places, so the widest one with a fair share of the sizes is taken.
pub fn outlines<'a>(groups: &'a [Group], sizes: &[Given]) -> Res<&'a Group> {
    let mut found: Vec<(usize, &Group)> = Vec::new();
    for group in groups {
        if group.dash {
            continue;
        }
        let along = |k: usize| -> Vec<f64> {
            let straight = group.lines.iter().filter(|(a, b)| near(a[k], b[k], 0.05));
            straight.map(|(a, _)| a[k]).collect()
        };
        let places = [along(0), along(1)];
        let mut hits = 0;
        for s in sizes {
            if let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) {
                let k = way_of(p, q);
                let on = |e: P| places[k].iter().any(|at| near(*at, e[k], 0.3));
                hits += usize::from(on(p)) + usize::from(on(q));
            } else if let &[p, _, _] = s.points.as_slice() {
                let on = |c: &Arc| near(dist(p, c.centre), c.radius, 0.3);
                hits += usize::from(group.arcs.iter().any(on));
            }
        }
        found.push((hits, group));
    }
    let most = found.iter().map(|f| f.0).max().unwrap_or(0);
    let fair = found
        .iter()
        .filter(|f| most > 0 && f.0 as f64 >= 0.3 * most as f64);
    fair.max_by(|a, b| a.1.width.total_cmp(&b.1.width))
        .map(|f| f.1)
        .ok_or_else(|| stop("no outlines that the sizes belong to", ""))
}

/// The views as the outlines form them, each with the dashed lines inside of it, and how much belongs to none.
/// `aside`: the sizes that the builder does not go by. `page`: its left, upper, right and lower end.
pub fn views_of(
    groups: &[Group],
    [sizes, aside]: [&[Given]; 2],
    page: [f64; 4],
) -> Res<(Vec<View>, Left)> {
    let outline = outlines(groups, sizes)?;
    let (outline, gone) = without_frame(outline, groups, sizes, page);
    not_too_full(&outline, page)?;
    let mut left = Left {
        frame: gone.lines.len() + gone.arcs.len(),
        turns: groups.iter().map(|g| g.turns).sum(),
        ..Left::default()
    };
    let found = views_among(heaps(&outline), sizes, page, &mut left)?;
    let mut views: Vec<View> = found
        .into_iter()
        .map(|h| View::new(h.lines, &h.arcs))
        .collect();
    no_other_view(
        (groups, [sizes, aside]),
        &outline,
        &gone,
        &views,
        page,
        &mut left,
    )?;
    for view in &mut views {
        view.axes = axes(groups, view);
        for group in groups.iter().filter(|g| g.dash && g.width < outline.width) {
            let inside = |l: &&Line| view.holds(&l.0) && view.holds(&l.1);
            let mine: Vec<Line> = group.lines.iter().filter(inside).copied().collect();
            if group.chain {
                view.middles.extend(mine);
            } else {
                view.dashed.extend(mine);
                let inside = |c: &&Arc| view.holds(&c.centre);
                let rounds: Vec<Arc> = group.arcs.iter().filter(inside).copied().collect();
                view.dashed_arcs.extend(rounds);
            }
        }
    }
    if views.is_empty() {
        return Err(stop("no views found", ""));
    }
    Ok((views, left))
}

#[cfg(test)]
mod tests;
