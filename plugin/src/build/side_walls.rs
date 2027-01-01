//! Dashed walls and leader points of holes seen only from the side (#105).
//! Provenance: original code; plane geometry.

use super::Given;
use super::outer::Loop;
use super::over::drawn_for;
use super::page::{Group, Line, P, TOUCH, View, dist, near};
use super::side_drill::SideWall;
use super::sides::{place_on, runs, toward};
use super::unplaced::ROUNDED;
use super::windows::{covered, crossings};
use super::work;
use std::cell::OnceCell;

/// Drawing views, loops, line groups, and used sizes passed together.
pub(super) struct Ctx<'a> {
    pub views: &'a [View],
    pub loops: &'a [Loop],
    groups: &'a [Group],
    used: &'a [Given],
    leaders: OnceCell<Vec<Line>>,
}

impl<'a> Ctx<'a> {
    pub fn new(
        views: &'a [View],
        loops: &'a [Loop],
        groups: &'a [Group],
        used: &'a [Given],
    ) -> Self {
        Ctx {
            views,
            loops,
            groups,
            used,
            leaders: OnceCell::new(),
        }
    }

    /// The full lines of no view and of no size. Each line is compared with each size, so they are looked for once, and not again for
    /// each note and each two dashed lines (#492).
    fn leaders(&self) -> &[Line] {
        self.leaders.get_or_init(|| {
            let all = self.groups.iter().filter(|g| !g.dash);
            all.flat_map(|g| &g.lines)
                .inspect(|_| work::compared(self.used.len()))
                .filter(|l| {
                    !self.views.iter().any(|vw| vw.lines.contains(l))
                        && !self.used.iter().any(|s| drawn_for(s, **l))
                })
                .copied()
                .collect()
        })
    }
}

fn walls_in(v: &View, of: &Loop, k: usize) -> Vec<f64> {
    let mut ats: Vec<f64> = v
        .dashed
        .iter()
        .filter(|(a, b)| near(a[k], b[k], 0.05) && dist(*a, *b) > 0.5)
        .map(|(a, b)| (a[k] + b[k]) / 2.0)
        .collect();
    ats.sort_by(f64::total_cmp);
    ats.dedup_by(|a, b| near(*a, *b, 0.1));
    ats.into_iter()
        .filter(|&at| {
            let on_solid = v
                .lines
                .iter()
                .any(|(a, b)| near(a[k], at, 0.3) && near(b[k], at, 0.3));
            let ends = crossings(of, k, at);
            !on_solid
                && !ends.is_empty()
                && ends.len().is_multiple_of(2)
                && ends
                    .chunks(2)
                    .all(|e| covered(&v.dashed, k, at, e[0], e[1]))
        })
        .collect()
}

pub(super) fn pairs_in(ctx: &Ctx, view: usize, k: usize) -> Vec<SideWall> {
    let walls = walls_in(&ctx.views[view], &ctx.loops[view], k);
    let trans_axis = runs(ctx.views[view].role)[k].0;
    let mut out = Vec::new();
    for (i, &low) in walls.iter().enumerate() {
        for &high in &walls[i + 1..] {
            let (middle, r) = ((low + high) / 2.0, (high - low) / 2.0);
            let faces = crossings(&ctx.loops[view], k, middle);
            if r > 0.5 && !faces.is_empty() && faces.len().is_multiple_of(2) {
                out.push(SideWall {
                    view,
                    across_k: k,
                    trans_axis,
                    middle,
                    r,
                    outer: r,
                    edge: faces[0],
                });
            }
        }
    }
    out
}

pub(super) fn along_axis(
    views: &[View],
    pairs: &[Vec<SideWall>],
    range: [f64; 2],
    scale: Option<f64>,
) -> Vec<Vec<SideWall>> {
    let fits = |r: f64| {
        scale.is_none_or(|by| {
            let slip = ROUNDED * by;
            range[0] - slip <= r * by && r * by <= range[1] + slip
        })
    };
    let mut per_view: Vec<Vec<SideWall>> = Vec::new();
    for list in pairs {
        let mut collapsed: Vec<(SideWall, Vec<f64>)> = Vec::new();
        for &p in list.iter().filter(|p| fits(p.r)) {
            if let Some((has, rs)) = collapsed
                .iter_mut()
                .find(|(c, _)| near(c.middle, p.middle, 0.3))
            {
                has.outer = has.outer.max(has.r).max(p.r);
                has.r = has.r.min(p.r);
                rs.push(p.r);
            } else {
                collapsed.push((p, vec![p.r]));
            }
        }
        // Discard asymmetric cross-pairs formed from inner/outer walls of concentric pairs at one middle.
        let conc_walls: Vec<f64> = collapsed
            .iter()
            .filter(|(_, rs)| rs.len() >= 2)
            .flat_map(|(c, rs)| rs.iter().flat_map(move |&r| [c.middle - r, c.middle + r]))
            .collect();
        per_view.push(
            collapsed
                .into_iter()
                .filter(|(p, rs)| {
                    rs.len() >= 2
                        || ![p.middle - p.r, p.middle + p.r]
                            .iter()
                            .all(|w| conc_walls.iter().any(|cw| near(*cw, *w, 0.3)))
                })
                .map(|(p, _)| p)
                .collect(),
        );
    }
    let Some(first) = per_view.first() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in first {
        let pos = place_on(&views[p.view], p.across_k, p.middle).1;
        let same = |o: &SideWall| {
            near(place_on(&views[o.view], o.across_k, o.middle).1, pos, 0.6) && near(o.r, p.r, 0.5)
        };
        let mut matched = vec![*p];
        if per_view[1..].iter().all(|l| {
            l.iter()
                .find(|o| same(o))
                .inspect(|o| matched.push(**o))
                .is_some()
        }) {
            out.push(matched);
        }
    }
    out
}

pub(super) fn resolve_pairs<'a>(list: &[&'a Vec<SideWall>]) -> Vec<&'a Vec<SideWall>> {
    let (mut active, mut kept) = (vec![true; list.len()], vec![false; list.len()]);
    let walls = |i: usize| {
        let p = &list[i][0];
        [p.middle - p.r, p.middle + p.r]
    };
    loop {
        let unique = |w: f64, idx: usize| {
            (0..list.len())
                .filter(|&j| active[j] && j != idx)
                .all(|j| walls(j).into_iter().all(|o| !near(o, w, 0.3)))
        };
        let forced: Vec<usize> = (0..list.len())
            .filter(|&i| active[i] && walls(i).into_iter().any(|w| unique(w, i)))
            .collect();
        if forced.is_empty() {
            break;
        }
        for &i in &forced {
            kept[i] = true;
            active[i] = false;
        }
        for (i, slot) in active.iter_mut().enumerate() {
            if *slot
                && walls(i).into_iter().all(|w| {
                    forced
                        .iter()
                        .any(|&f| walls(f).into_iter().any(|fw| near(fw, w, 0.3)))
                })
            {
                *slot = false;
            }
        }
    }
    (0..list.len())
        .filter(|&i| kept[i] || active[i])
        .map(|i| list[i])
        .collect()
}

/// Where a note stands, and where its leaders end: one line, or a level one and the next.
pub(super) fn tips(ctx: &Ctx, points: &[P]) -> Vec<P> {
    let &[pt] = points else { return Vec::new() };
    let leaders = ctx.leaders();
    let near_pt = |q: P| dist(q, pt) < 80.0;
    let others = |from: &dyn Fn(P) -> bool| -> Vec<P> {
        let both = leaders.iter().flat_map(|&(a, b)| [(a, b), (b, a)]);
        both.filter(|(a, _)| from(*a)).map(|(_, b)| b).collect()
    };
    let level = leaders.iter().filter(|(a, b)| near(a[1], b[1], 1.0));
    let bends = level.filter(|(a, b)| near_pt(*a) || near_pt(*b));
    let bends: Vec<P> = bends.flat_map(|&(a, b)| [a, b]).collect();
    let mut out = vec![pt];
    out.extend(others(&near_pt));
    out.extend(others(&|a| bends.iter().any(|bend| dist(a, *bend) < 1.0)));
    out
}

pub(super) fn side_pointed(ctx: &Ctx, points: &[P], p: &SideWall) -> bool {
    is_between(ctx, &tips(ctx, points), p)
}

/// Whether one of these tips is between the two walls.
fn is_between(ctx: &Ctx, tips: &[P], p: &SideWall) -> bool {
    let there = |q: &&P| (q[p.across_k] - p.middle).abs() < p.outer + TOUCH;
    let mut there = tips.iter().filter(there).peekable();
    if there.peek().is_none() {
        return false;
    }
    let faces = crossings(&ctx.loops[p.view], p.across_k, p.middle);
    there.any(|q| {
        faces.iter().any(|f| near(q[1 - p.across_k], *f, 2.0)) || ctx.views[p.view].holds(q)
    })
}

fn in_circle(views: &[View], q: P) -> bool {
    views
        .iter()
        .flat_map(|v| &v.arcs)
        .any(|c| c.whole() && dist(q, c.centre) < c.radius + TOUCH)
}

pub(super) fn near_circle(views: &[View], points: &[P]) -> bool {
    matches!(points, [pt] if in_circle(views, *pt))
}

/// The same, or its leader ends at a circle.
pub(super) fn leads_to_circle(ctx: &Ctx, points: &[P]) -> bool {
    tips(ctx, points).iter().any(|q| in_circle(ctx.views, *q))
}

/// Whether a note points between two dashed lines along which no view looks, and whether between two along which one does:
/// that view shows the hole as a circle.
pub(super) fn points_to_dashed(ctx: &Ctx, points: &[P]) -> [bool; 2] {
    let mut out = [false; 2];
    let tips = tips(ctx, points);
    for (i, v) in ctx.views.iter().enumerate() {
        for k in 0..2 {
            let along = runs(v.role)[1 - k].0;
            let looks = ctx.views.iter().any(|w| toward(w.role).0 == along);
            let mut ats: Vec<f64> = v
                .dashed
                .iter()
                .filter(|(a, b)| near(a[k], b[k], 0.05) && dist(*a, *b) > 0.5)
                .map(|(a, _)| a[k])
                .collect();
            ats.sort_by(f64::total_cmp);
            ats.dedup_by(|a, b| near(*a, *b, 0.1));
            out[usize::from(looks)] |= ats.windows(2).any(|w| {
                let wall = SideWall {
                    view: i,
                    across_k: k,
                    trans_axis: 0,
                    middle: (w[0] + w[1]) / 2.0,
                    r: (w[1] - w[0]) / 2.0,
                    outer: (w[1] - w[0]) / 2.0,
                    edge: 0.0,
                };
                is_between(ctx, &tips, &wall)
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::outer::outer_loop;
    use super::*;
    use crate::file::Kind;

    /// A plate with 39 dashed lines, a size, and a note whose leader ends between two of them.
    #[test]
    fn the_leaders_of_a_sheet_are_looked_for_once() {
        let sides = vec![
            ([0.0, 0.0], [400.0, 0.0]),
            ([400.0, 0.0], [400.0, 90.0]),
            ([400.0, 90.0], [0.0, 90.0]),
            ([0.0, 90.0], [0.0, 0.0]),
        ];
        let mut view = View::new(sides.clone(), &[]);
        let at = (1..40).map(|i| 10.0 * f64::from(i));
        view.dashed = at.map(|x| ([x, 0.0], [x, 90.0])).collect();
        let loops = [outer_loop(&view).expect("a loop")];
        let groups = [Group {
            lines: [sides, vec![([205.0, -90.0], [205.0, 45.0])]].concat(),
            ..Group::default()
        }];
        let (views, used) = ([view], [Given::new(1, Kind::Length)]);
        let ctx = Ctx::new(&views, &loops, &groups, &used);
        let before = work::done().compared;
        assert_eq!(points_to_dashed(&ctx, &[[205.0, -100.0]]), [true, false]);
        assert_eq!(points_to_dashed(&ctx, &[[205.0, -300.0]]), [false, false]);
        // Five lines and one size, for two notes and 38 places between two dashed lines.
        assert_eq!(work::done().compared - before, 5);
    }
}
