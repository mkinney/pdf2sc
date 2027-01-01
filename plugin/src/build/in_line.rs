//! A view that somebody moved a little on the sheet (#188): it is as wide or as high as the view beside it, and stands beside it
//! only nearly in line. It is set in line, with its marks, and the person is told. Two views of one part that a program made stand
//! in line, but on a sheet they can be moved by hand.
//! Provenance: original code; plane geometry.

use super::Given;
use super::frame::place;
use super::given::Turn;
use super::heaps::Heap;
use super::page::{Arc, Bounds, P, bounds, near};
use super::scale::on_part;
use super::views::{Chosen, gap, marks, owners, parts, shapes};
use crate::file::{File, Kind};

/// It is moved by less than this share of the side that both views have.
const SHARE: f64 = 0.125;
/// More views than a part has sides are several parts.
const VIEWS: usize = 5;
/// Points: the middle lines and hidden lines of a view go so far beyond it.
const BEYOND: f64 = 25.0;

/// A view that has to move along the paper's x (`k` 0) or y (1) by so much.
struct Move {
    view: usize,
    k: usize,
    by: f64,
}

/// How far `one` stands out of line with the view `other` beside it that has a side as long: along which axis, and how far.
fn off(one: &Bounds, other: &Bounds) -> Option<(usize, f64)> {
    let mut all = (0..2).filter_map(|k| {
        let long = |b: &Bounds| b[k + 2] - b[k];
        let by = other[k] - one[k];
        let beside = one[3 - k] < other[1 - k] || other[3 - k] < one[1 - k];
        let is_near = by.abs() < SHARE * long(one);
        (beside && near(long(one), long(other), 1.0) && is_near).then_some((k, by))
    });
    // One that could move both ways says nothing.
    all.next().filter(|_| all.next().is_none())
}

/// The moves after which all views are one part. None when they are one already, when one is in line with no other, or when it is
/// not clear which one has moved where.
fn moves(all: &[Heap]) -> Option<Vec<Move>> {
    if !(2..=VIEWS).contains(&all.len()) || !all.iter().all(Heap::is_large) {
        return None;
    }
    let mut groups = parts(all);
    // The views in line with each other stay, and with none of them the first one does.
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    let (stay, alone) = groups.split_first()?;
    let one = |group: &Vec<usize>| {
        let &[view] = group.as_slice() else {
            return None;
        };
        let its = |i: &usize| off(&all[view].bounds, &all[*i].bounds);
        let mut ways = stay.iter().filter_map(its);
        let (k, by) = ways.next()?;
        let same = ways.all(|(other, far)| other == k && near(by, far, 1.0));
        same.then_some(Move { view, k, by })
    };
    let out: Option<Vec<Move>> = alone.iter().map(one).collect();
    out.filter(|out| !out.is_empty())
}

/// All views as they are drawn, with the numbers that the person can choose them by.
pub fn numbered(file: &File) -> Option<String> {
    let chosen = Turn::new(file.drawing.turn).and_then(|t| Chosen::new(file, &t));
    chosen.ok().map(|c| c.list())
}

/// Sets the views in line and says which ones it moved. The file stays as it is when that does not make one part of them.
pub fn set_in_line(file: &mut File) -> Vec<String> {
    let chosen = Turn::new(file.drawing.turn).and_then(|t| Ok((Chosen::new(file, &t)?, t)));
    let Ok((chosen, turn)) = chosen else {
        return Vec::new();
    };
    if chosen.by_person || file.drawing.is_picture() {
        return Vec::new();
    }
    let sizes = marks(file, &turn);
    let all = shapes(&chosen.groups, &sizes, chosen.page);
    let Some(moves) = moves(&all) else {
        return Vec::new();
    };
    let mut told = Vec::new();
    for one in &moves {
        let its = &all[one.view];
        let mut by = [0.0, 0.0];
        by[one.k] = one.by;
        let by = turn.back(by);
        let has = |b: &Bounds| {
            let within = (0..2)
                .all(|k| its.bounds[k] - BEYOND < b[k] && b[k + 2] < its.bounds[k + 2] + BEYOND);
            let others = || all.iter().enumerate().filter(|(i, _)| *i != one.view);
            let touches = |h: &Heap| gap(b, &h.bounds) < 1.0;
            within && touches(its) && !others().any(|(_, h)| touches(h))
        };
        let go = |p: &mut P| *p = [p[0] + by[0], p[1] + by[1]];
        for kind in file.drawing.lines.iter_mut().flatten() {
            for l in &mut kind.lines {
                let (mut a, mut b) = ([l[0], l[1]], [l[2], l[3]]);
                if has(&bounds(&[turn.at(a), turn.at(b)])) {
                    go(&mut a);
                    go(&mut b);
                    *l = [a[0], a[1], b[0], b[1]];
                }
            }
            for c in &mut kind.arcs {
                let arc = Arc {
                    centre: turn.at([c[0], c[1]]),
                    radius: c[2],
                    from: c[3] + turn.by,
                    sweep: c[4],
                    id: 0,
                    other: None,
                };
                if has(&bounds(&arc.extremes())) {
                    (c[0], c[1]) = (c[0] + by[0], c[1] + by[1]);
                }
            }
        }
        for s in sizes.iter().filter(|s| owners(s, &all) == [one.view]) {
            file.dimensions[s.size].points.iter_mut().for_each(go);
        }
        // A line whose number nobody could read, and a size that no part can go by, speak against the view that they are at.
        let is_its = |points: &[P], kind: Kind| {
            let its = Given {
                points: points.iter().map(|p| turn.at(*p)).collect(),
                ..Given::new(0, kind)
            };
            owners(&its, &all) == [one.view]
        };
        for ends in file.unread.iter_mut().flatten() {
            if is_its(ends, Kind::Length) {
                ends.iter_mut().for_each(go);
            }
        }
        for u in &mut file.unusable {
            // Without a line nobody knows at which view it stands, so it can be at any place.
            u.corners = None;
            if is_its(&u.points, u.kind) {
                u.points.iter_mut().for_each(go);
            }
        }
        let text = format!(
            "The view {}, was drawn {:.1} mm on paper out of line with the one beside it",
            place(its.bounds, chosen.page),
            one.by.abs() / 72.0 * 25.4,
        );
        told.push(on_part(&text, &file.drawing));
    }
    told
}
