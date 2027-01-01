//! Holes seen only from the side (#105): two dashed lines in each of two views, evenly about one middle,
//! without any view showing its circle. A thread note at the edge between them, or a diameter there, belongs to it;
//! its place comes from sizes, or is a question.
//! Provenance: original code; plane geometry.

use super::alike::by_typ;
use super::given::Sizes;
use super::look_thread::{EITHER, shown_as, with_size};
use super::outer::outer_loop;
use super::page::{Group, P, View, circle, near};
use super::round_sizes::ONE_OF_MORE;
pub use super::side_drill::{SIDE_ONLY, SideHole, SideWall};
use super::side_walls::{
    Ctx, along_axis, leads_to_circle, near_circle, pairs_in, points_to_dashed, resolve_pairs,
    side_pointed,
};
use super::sides::{roles, runs, toward};
use super::thread_note::UNCLEAR;
use super::threads::{Thread, drill_told};
use super::unplaced::{OFF, WHICH_ROUND, Wanted, fitting, open_rounds, own, tapped};
use super::{Given, Res, stop};
use crate::file::Kind;
use std::collections::BTreeSet;

/// Matched holes seen only from the side and the note/diameter sizes consumed by them.
#[derive(Default)]
pub struct Found {
    pub holes: Vec<SideHole>,
    pub added: Vec<Given>,
    pub used_notes: BTreeSet<usize>,
    pub used_diameters: BTreeSet<usize>,
    pub told: Vec<String>,
}

struct GroupMatch {
    holes: Vec<SideHole>,
    pointed: bool,
    ambiguous: bool,
    own: Option<SideHole>,
}

fn groups_for(
    ctx: &Ctx,
    range: [f64; 2],
    scale: Option<f64>,
    (size, count, typical): (usize, u32, bool),
    points: &[P],
) -> Vec<GroupMatch> {
    let mut matches = Vec::new();
    for axis in 0..3 {
        if ctx.views.iter().any(|v| toward(v.role).0 == axis) {
            continue;
        }
        let ax = [(axis + 1) % 3, (axis + 2) % 3];
        let of_ax = |target: usize| -> Vec<Vec<SideWall>> {
            ctx.views
                .iter()
                .enumerate()
                .filter_map(|(i, v)| {
                    let ways = runs(v.role);
                    let k = (0..2).find(|k| ways[*k].0 == target && ways[1 - *k].0 == axis)?;
                    Some(pairs_in(ctx, i, k))
                })
                .collect()
        };
        let (v0, v1) = (of_ax(ax[0]), of_ax(ax[1]));
        if v0.is_empty() || v1.is_empty() {
            continue;
        }
        let (g0, g1) = (
            along_axis(ctx.views, &v0, range, scale),
            along_axis(ctx.views, &v1, range, scale),
        );
        let mut by_r = Vec::new();
        for p in g0.iter().chain(&g1) {
            if by_r.iter().all(|&known| !near(known, p[0].r, 0.5)) {
                by_r.push(p[0].r);
            }
        }
        for r in by_r {
            let raw0: Vec<_> = g0.iter().filter(|p| near(p[0].r, r, 0.5)).collect();
            let raw1: Vec<_> = g1.iter().filter(|p| near(p[0].r, r, 0.5)).collect();
            let (c0, c1) = (resolve_pairs(&raw0), resolve_pairs(&raw1));
            if c0.is_empty() || c1.is_empty() {
                continue;
            }
            let hit = |list: &&Vec<SideWall>| list.iter().any(|p| side_pointed(ctx, points, p));
            let (h0, h1) = (
                c0.iter().filter(|l| hit(l)).count(),
                c1.iter().filter(|l| hit(l)).count(),
            );
            let ambiguous =
                c0.len() > 1 && c1.len() > 1 && (typical || c0.len() * c1.len() != count as usize);
            let (mut holes, mut own) = (Vec::new(), None);
            for p0 in &c0 {
                for p1 in &c1 {
                    let one = SideHole {
                        axis,
                        size,
                        drawn: p0[0].r.min(p1[0].r),
                        outer: p0[0].outer.max(p1[0].outer),
                        sides: p0.iter().chain(p1.iter()).copied().collect(),
                    };
                    if (c0.len() == 1 && h1 == 1 && hit(p1))
                        || (c1.len() == 1 && h0 == 1 && hit(p0))
                    {
                        own = Some(one.clone());
                    }
                    holes.push(one);
                }
            }
            matches.push(GroupMatch {
                holes,
                pointed: h0 > 0 || h1 > 0,
                ambiguous,
                own,
            });
        }
    }
    matches
}

fn check_match(
    views: &[View],
    m: &GroupMatch,
    size: usize,
    count: u32,
    typical: bool,
    none: &str,
) -> Res<()> {
    if m.ambiguous {
        return Err(stop(WHICH_ROUND, &format!("{{{size}}}")));
    }
    let total = m.holes.len();
    if (typical && count == 1) || total == count as usize {
        return Ok(());
    }
    if count == 1 && total > 1 {
        let about = format!(
            "{{{size}}}, {total} equal holes in {}",
            views[m.holes[0].sides[0].view].called()
        );
        return Err(stop(ONE_OF_MORE, &about));
    }
    Err(stop(none, &format!("{{{size}}}, {count} times")))
}

/// What is said when nothing but its size gives a note or a diameter to these holes.
fn only_fit(name: &str, holes: usize) -> String {
    let what = if holes > 1 { "holes" } else { "hole" };
    format!(
        "{name} belongs to the only {what} without a size that it fits, seen only from the side: the drawing does not say which one it is for"
    )
}

fn has_circle(
    views: &[View],
    used: &[Given],
    range: [f64; 2],
    count: u32,
    typical: bool,
    scale: Option<f64>,
) -> bool {
    let want = Wanted {
        whole: true,
        count,
        typical,
        radius: range,
    };
    !fitting(&open_rounds(views, used), &want, scale).is_empty()
}

/// Finds holes seen only from the side and matches their thread notes and diameters, then places remaining rounds.
pub fn place(
    views: &mut [View],
    groups: &[Group],
    sizes: &Sizes,
    first: bool,
    scale: Option<f64>,
    assumed: &mut Vec<String>,
) -> Res<(Found, Vec<Given>)> {
    let found = if views.len() >= 2 && roles(views, first).is_ok() {
        find(views, groups, sizes, scale)?
    } else {
        Found::default()
    };
    let rest = Sizes {
        used: sizes
            .used
            .iter()
            .filter(|s| !found.used_diameters.contains(&s.size))
            .cloned()
            .collect(),
        threads: sizes
            .threads
            .iter()
            .filter(|n| !found.used_notes.contains(&n.size))
            .cloned()
            .collect(),
        ..sizes.clone()
    };
    let (mut out, told) = super::unplaced::placed(views, &rest, scale)?;
    out.extend(
        sizes
            .used
            .iter()
            .filter(|s| found.used_diameters.contains(&s.size))
            .cloned(),
    );
    out.extend(found.added.iter().cloned());
    assumed.extend(told);
    assumed.extend(found.told.iter().cloned());
    Ok((found, out))
}

fn find(views: &[View], groups: &[Group], sizes: &Sizes, scale: Option<f64>) -> Res<Found> {
    let Ok(loops) = views.iter().map(outer_loop).collect::<Res<Vec<_>>>() else {
        return Ok(Found::default());
    };
    let ctx = Ctx {
        views,
        loops: &loops,
        groups,
        used: &sizes.used,
    };
    let mut out = Found::default();
    for s in sizes
        .used
        .iter()
        .filter(|s| s.kind == Kind::Diameter && views.iter().all(|v| own(v, s).is_none()))
    {
        let range = [1.0 - OFF, 1.0 + OFF].map(|k| k * 0.5 * s.value);
        let matches = groups_for(&ctx, range, scale, (s.size, s.count, s.typical), &[]);
        if matches.is_empty() {
            continue;
        }
        let at_c = circle(&s.points).and_then(|(c, r)| {
            matches.iter().position(|m| {
                m.holes.iter().any(|h| {
                    h.sides.iter().any(|sw| {
                        views[sw.view].holds(&c)
                            && near(c[sw.across_k], sw.middle, 0.5)
                            && near(r, h.drawn, 0.5)
                    })
                })
            })
        });
        let has_c = has_circle(views, &sizes.used, range, s.count, s.typical, scale);
        let chosen = match (at_c, s.points.is_empty() && !has_c) {
            (Some(i), _) => &matches[i],
            (None, true) if matches.len() == 1 => &matches[0],
            (None, true) => return Err(stop(WHICH_ROUND, &s.name())),
            (None, false) => continue,
        };
        check_match(
            views,
            chosen,
            s.size,
            s.count,
            s.typical,
            "a size without a place on the drawing",
        )?;
        if at_c.is_none() {
            out.told.push(only_fit(&s.name(), chosen.holes.len()));
        }
        if chosen.holes.len() > s.count as usize {
            out.told.push(by_typ(&s.name(), chosen.holes.len()));
        }
        out.used_diameters.insert(s.size);
        out.holes.extend(chosen.holes.iter().cloned());
    }
    for note in &sizes.threads {
        let (name, on_circle) = (
            format!("{{{}}}", note.size),
            near_circle(views, &note.points),
        );
        // Where a view looks along the dashed lines, the hole is the one of its circle.
        let [unseen, shown] = points_to_dashed(&ctx, &note.points);
        let side_only = unseen && !shown && !on_circle;
        let tap = match &note.thread {
            Thread::Outside(_) => continue,
            Thread::Open(rule, word) if side_only => {
                return Err(stop(rule, &format!("{word}, {name}")));
            }
            Thread::Open(..) | Thread::NoDrill(..) => continue,
            Thread::Hole(tap) => tap,
        };
        let range = shown_as(tap);
        let matches = if on_circle {
            Vec::new()
        } else {
            groups_for(
                &ctx,
                range,
                scale,
                (note.size, note.count, tap.typical),
                &note.points,
            )
        };
        let pointed: Vec<_> = matches.iter().filter(|m| m.pointed).collect();
        let has_c = has_circle(views, &sizes.used, range, note.count, tap.typical, scale);
        let chosen = match pointed.as_slice() {
            [one] => *one,
            [_, ..] => return Err(stop(WHICH_ROUND, &name)),
            [] if !matches.is_empty() && !has_c && matches.len() > 1 => {
                return Err(stop(WHICH_ROUND, &name));
            }
            [] if !matches.is_empty() && !has_c => &matches[0],
            [] if side_only => return Err(stop(SIDE_ONLY, &name)),
            [] => continue,
        };
        // A note that points at a circle or its walls too, or at nothing, can be the one of a hole that has its size.
        let to_circle = leads_to_circle(&ctx, &note.points);
        let sure = !pointed.is_empty() && !shown && !to_circle;
        let sized = with_size(&sizes.used, note, tap).filter(|_| !sure);
        if pointed.is_empty() && (to_circle || shown) && sized.is_none() {
            continue;
        }
        if !note.confirmed {
            return Err(stop("a size that nobody has confirmed", &name));
        }
        if note.depth.is_some() {
            let about = format!("{name}, and the views show its walls from face to face");
            return Err(stop(UNCLEAR, &about));
        }
        let all_pointed = chosen.own.is_some()
            && note.count == 1
            && !tap.typical
            && chosen.holes.iter().all(|h| {
                sizes.threads.iter().any(|n| {
                    n.count == 1 && h.sides.iter().any(|sw| side_pointed(&ctx, &n.points, sw))
                })
            });
        let taken = if all_pointed {
            chosen.own.iter().cloned().collect()
        } else {
            check_match(
                views,
                chosen,
                note.size,
                note.count,
                tap.typical,
                "a thread that fits no group of equal holes",
            )?;
            chosen.holes.clone()
        };
        if same_hole(&out.holes, &taken) {
            out.used_notes.insert(note.size);
            continue;
        }
        if let Some(s) = sized {
            return Err(stop(EITHER, &format!("{name}, {}", s.name())));
        }
        let mut hole = tapped(note, tap);
        hole.noted = sizes.noted;
        hole.count = taken.len() as u32;
        if note.counted {
            out.told.push(format!(
                "{} counts for {} holes, because the text of its note says so",
                hole.name(),
                note.count
            ));
        }
        if !sure {
            out.told.push(only_fit(&hole.name(), taken.len()));
        }
        if hole.count > note.count {
            out.told.push(by_typ(&hole.name(), taken.len()));
        }
        out.told.extend(drill_told(tap, &hole));
        out.used_notes.insert(note.size);
        out.added.push(hole);
        out.holes.extend(taken);
    }
    Ok(out)
}

fn same_hole(existing: &[SideHole], candidate: &[SideHole]) -> bool {
    candidate.iter().all(|c| {
        existing.iter().any(|e| {
            e.axis == c.axis
                && e.sides.iter().all(|sw| {
                    c.sides.iter().any(|cw| {
                        cw.view == sw.view
                            && cw.across_k == sw.across_k
                            && near(cw.middle, sw.middle, 0.5)
                    })
                })
        })
    })
}
