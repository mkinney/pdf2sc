//! An enlarged detail (#301): a small place of a view stands in a thin circle, and beside the views the same place stands once more in
//! a larger circle, with the sizes that have no room in the view. It is no view of its own: its sizes go back to the place that it
//! shows, and its lines go. Only when all outlines and hidden lines in both circles are the same, as many times larger as the circle
//! is: no word on the sheet is needed for that, and none is believed.
//! Provenance: original code; plane geometry. The rule is docs/decisions/301-enlarged-and-broken.md.

use super::Given;
use super::by_kind::groups;
use super::frame::place;
use super::given::Turn;
use super::no_round::away;
use super::page::{Arc, Bounds, Group, Line, P, bounds, dist, near, outlines};
use super::scale::on_part;
use super::views::{gap, marks};
use crate::file::{Dash, File, Kind};

/// Points: a line in the larger circle is so near to the one that it shows.
const SAME: f64 = 0.8;
/// Points: how far the lines of a size go beyond its marks.
const ROOM: f64 = 12.0;
/// It is larger by at least so much.
const LARGER: f64 = 1.05;
/// More thin circles than this are something else.
const MOST: usize = 60;

/// The larger circle, and the place that it shows.
struct Detail {
    large: Arc,
    small: Arc,
}

/// What the views are drawn in: the outlines, and the hidden lines. The slanted ends of dimension lines can have a width of their own.
fn drawn(groups: &[Group], sizes: &[Given]) -> Option<Vec<Group>> {
    let outline = outlines(groups, sizes).ok()?.width;
    let shows = |g: &&Group| !g.chain && (g.dash || g.width == outline);
    Some(groups.iter().filter(shows).cloned().collect())
}

/// What of a line is in a circle.
fn clipped((a, b): &Line, c: &Arc) -> Option<Line> {
    let (d, from) = (
        [b[0] - a[0], b[1] - a[1]],
        [a[0] - c.centre[0], a[1] - c.centre[1]],
    );
    let long = d[0] * d[0] + d[1] * d[1];
    let half = from[0] * d[0] + from[1] * d[1];
    let rest = from[0] * from[0] + from[1] * from[1] - c.radius * c.radius;
    let root = half * half - long * rest;
    if long < 1e-9 || root <= 0.0 {
        return None;
    }
    let share = |sign: f64| ((sign * root.sqrt() - half) / long).clamp(0.0, 1.0);
    let at = |s: f64| [a[0] + s * d[0], a[1] + s * d[1]];
    let (s, t) = (share(-1.0), share(1.0));
    (s < t).then(|| (at(s), at(t)))
}

/// Whether each place of a line is at one of the others.
fn is_among(l: &Line, others: &[Line]) -> bool {
    let at = |n: u32| {
        let s = f64::from(n) / 16.0;
        [0, 1].map(|k| l.0[k] + s * (l.1[k] - l.0[k]))
    };
    (0..=16).all(|n| others.iter().any(|o| away(at(n), o) < SAME))
}

impl Detail {
    fn times(&self) -> f64 {
        self.large.radius / self.small.radius
    }

    fn up(&self, p: P) -> P {
        [0, 1].map(|k| self.large.centre[k] + (p[k] - self.small.centre[k]) * self.times())
    }

    fn down(&self, p: P) -> P {
        [0, 1].map(|k| self.small.centre[k] + (p[k] - self.large.centre[k]) / self.times())
    }

    /// Whether a line is in the larger circle, up to the circle.
    fn has(&self, l: &Line) -> bool {
        let is_in = |p: P| dist(p, self.large.centre) < self.large.radius + SAME;
        is_in(l.0) && is_in(l.1)
    }

    /// Whether both circles show the same, and the lines of the view go on beyond the smaller one.
    fn is_one(&self, drawn: &[Group]) -> bool {
        let (mut many, mut goes_on) = (0, false);
        for g in drawn {
            let meets = |c: &Arc, of: &Arc| near(dist(c.centre, of.centre), c.radius, of.radius);
            let around = [&self.small, &self.large];
            if g.arcs.iter().any(|c| around.iter().any(|of| meets(c, of))) {
                return false;
            }
            let shown = |l: &Line| {
                let (a, b) = clipped(l, &self.small)?;
                Some((self.up(a), self.up(b)))
            };
            let small: Vec<Line> = g.lines.iter().filter_map(shown).collect();
            let large = g.lines.iter().filter(|l| clipped(l, &self.large).is_some());
            let large: Vec<Line> = large.copied().collect();
            let long = |l: &&Line| dist(l.0, l.1) > 2.0 * SAME;
            let same = large.iter().all(|l| self.has(l))
                && large.iter().all(|l| is_among(l, &small))
                && small.iter().filter(long).all(|l| is_among(l, &large));
            if !same {
                return false;
            }
            if !g.dash {
                many += large.len();
                let beyond = |p: P| dist(p, self.small.centre) > self.small.radius + SAME;
                let crosses =
                    |l: &Line| clipped(l, &self.small).is_some() && (beyond(l.0) || beyond(l.1));
                goes_on |= g.lines.iter().any(crosses);
            }
        }
        many > 1 && goes_on
    }

    /// Which marks are nearer: those of the detail, or those of the outlines that are not in it. None when that is not clear.
    fn is_nearer(&self, points: &[P], drawn: &[Group]) -> Option<bool> {
        let its = bounds(points);
        let others = drawn.iter().filter(|g| !g.dash).flat_map(|g| {
            let lines = g.lines.iter().filter(|l| !self.has(l));
            let lines = lines.map(|l| bounds(&[l.0, l.1]));
            lines.chain(g.arcs.iter().map(|c| bounds(&c.extremes())))
        });
        let far = others.map(|b| gap(&its, &b));
        let other = far.fold(f64::INFINITY, f64::min);
        let mine = gap(&its, &round(&self.large));
        let nearer = |a: f64, b: f64| 1.25 * a + 1.0 < b;
        (nearer(mine, other) || nearer(other, mine)).then_some(mine < other)
    }

    /// Whether marks are those of the detail. None when that is not clear. A length goes by where its two ends are first.
    fn owns(&self, points: &[P], drawn: &[Group]) -> Option<bool> {
        let nearer = self.is_nearer(points, drawn);
        let &[p, q] = points else { return nearer };
        let level = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3));
        let [here, elsewhere] = [true, false].map(|mine| {
            level.is_some_and(|k| {
                let lines = drawn.iter().flat_map(|g| &g.lines);
                let ends = lines.filter(|l| self.has(l) == mine);
                let mut at: Vec<f64> = ends.flat_map(|l| [l.0[k], l.1[k]]).collect();
                if !mine {
                    let arcs = drawn.iter().flat_map(|g| &g.arcs);
                    at.extend(arcs.flat_map(|c| {
                        std::iter::once(c.centre[k])
                            .chain(c.extremes().into_iter().map(move |e| e[k]))
                    }));
                }
                [p, q]
                    .iter()
                    .all(|e| at.iter().any(|v| near(*v, e[k], 0.5)))
            })
        });
        match (here, elsewhere) {
            (true, true) => nearer,
            (true, false) => nearer.filter(|n| *n),
            (false, true) => Some(false),
            (false, false) => nearer.filter(|n| !n),
        }
    }
}

fn round(c: &Arc) -> Bounds {
    let ([x, y], r) = (c.centre, c.radius);
    [x - r, y - r, x + r, y + r]
}

/// The first detail of the sheet.
fn detail(groups: &[Group], drawn: &[Group]) -> Option<Detail> {
    let plain = groups.iter().filter(|g| !g.dash);
    for g in plain {
        let circles: Vec<&Arc> = g.arcs.iter().filter(|a| a.whole()).collect();
        if circles.len() > MOST {
            continue;
        }
        for large in &circles {
            let is = |small: &&&Arc| {
                let apart = dist(small.centre, large.centre) > small.radius + large.radius;
                let one = Detail {
                    large: **large,
                    small: ***small,
                };
                apart && one.times() > LARGER && one.is_one(drawn)
            };
            let mut all = circles.iter().filter(is);
            // Two places that look the same: nobody knows which one it is.
            if let (Some(small), None) = (all.next(), all.next()) {
                let (large, small) = (**large, **small);
                return Some(Detail { large, small });
            }
        }
    }
    None
}

/// Puts the sizes of one detail back and takes its lines away. None when there is no detail, or when it is not clear which sizes are
/// its own.
fn set_one_back(file: &mut File, turn: &Turn) -> Option<String> {
    let all = groups(&file.drawing, turn);
    let drawn = drawn(&all, &marks(file, turn))?;
    let it = detail(&all, &drawn)?;
    let turned = |points: &[P]| -> Vec<P> { points.iter().map(|p| turn.at(*p)).collect() };
    let mut mine = Vec::new();
    let mut reach = round(&it.large).to_vec();
    for (i, d) in file.dimensions.iter().enumerate() {
        if d.points.is_empty() {
            continue;
        }
        let points = turned(&d.points);
        let is_size = d.kind != Kind::Note;
        match it.owns(&points, &drawn) {
            None if is_size => return None,
            Some(true) => {
                mine.push(i);
                let [x0, y0, x1, y1] = bounds(&points);
                reach = vec![
                    reach[0].min(x0),
                    reach[1].min(y0),
                    reach[2].max(x1),
                    reach[3].max(y1),
                ];
            }
            _ => {}
        }
    }
    let go = |p: &mut P| *p = turn.back(it.down(turn.at(*p)));
    let is_its = |points: &[P]| it.owns(&turned(points), &drawn) == Some(true);
    for i in mine {
        file.dimensions[i].points.iter_mut().for_each(go);
    }
    // A line whose number nobody could read, and a size that no part can go by, speak against the place that they are at.
    for ends in file.unread.iter_mut().flatten().filter(|e| is_its(*e)) {
        ends.iter_mut().for_each(go);
    }
    for u in &mut file.unusable {
        // Without a line nobody knows if it stands at the detail, so it can be at any place.
        u.corners = None;
        if !u.points.is_empty() && is_its(&u.points) {
            u.points.iter_mut().for_each(go);
        }
    }
    let within = |b: &Bounds, of: &[f64], by: f64| {
        (0..2).all(|k| of[k] - by < b[k] && b[k + 2] < of[k + 2] + by)
    };
    let is_circle = |c: &Arc| {
        let same = |o: &Arc| dist(o.centre, c.centre) < 0.3 && near(o.radius, c.radius, 0.3);
        same(&it.large) || same(&it.small)
    };
    for kind in file.drawing.lines.iter_mut().flatten() {
        let plain = kind.dash == Dash::None;
        let is_other = plain && drawn.iter().all(|g| g.dash || g.width != kind.width);
        // The outlines go only when they are in the circle, and the lines of its sizes also beside it.
        let goes =
            |b: Bounds| within(&b, &round(&it.large), 1.0) || is_other && within(&b, &reach, ROOM);
        kind.lines
            .retain(|l| !goes(bounds(&[turn.at([l[0], l[1]]), turn.at([l[2], l[3]])])));
        kind.arcs.retain(|c| {
            let arc = Arc {
                centre: turn.at([c[0], c[1]]),
                radius: c[2],
                from: c[3] + turn.by,
                sweep: c[4],
                id: 0,
                other: None,
            };
            !(is_circle(&arc) || goes(bounds(&arc.extremes())))
        });
    }
    let page = &file.drawing.page;
    let page = bounds(&[[0.0, 0.0], turn.at([page.width, page.height])]);
    let text = format!(
        "The view in a circle {}, shows the place in the smaller circle, {:.1} times as large",
        place(round(&it.large), page),
        it.times(),
    );
    Some(on_part(&text, &file.drawing))
}

/// Puts the sizes of each enlarged detail back to its place, and says which ones there were.
pub fn set_back(file: &mut File) -> Vec<String> {
    let by_person = !file.picked.is_empty() || file.plate.is_some();
    let Some(turn) = Turn::new(file.drawing.turn)
        .ok()
        .filter(|_| !by_person && !file.drawing.is_picture())
    else {
        return Vec::new();
    };
    // Each one takes its circles away, so this ends.
    std::iter::from_fn(|| set_one_back(file, &turn)).collect()
}
