//! The middle lines of the drawing against the built part: each runs through a round, or between the sides of one, or around
//! through the middles of some holes. Its dashes and the middle that it goes through tell it from an edge, not its length (#301).
//! Provenance: original code; plane geometry. The rules of tools/roundtrip/looks.py, which still goes by the length.

use super::look::{Built, NEAR, steps};
use super::page::{Arc, Line, P, View, dist, near};
use super::places::AGREE;
use super::sheet::Lines;
use super::sides::{place_on, runs, toward};
use crate::file::Drawing;

/// Points that a middle line goes on past its round, where its length says something: 2 mm on a sheet.
const BEYOND: f64 = 7.0;
/// Radii of a round: a long cross in its middle goes no farther (#188).
const CROSS: f64 = 3.0;
/// The share of a view that its own axis runs along.
const WHOLE: f64 = 0.9;
/// Points of the longer side of a small sheet, 297 mm.
const SHEET: f64 = 842.0;

/// How far that is on this page. A picture is measured in pixels, and says no size of its paper: one with more pixels than
/// a small sheet has points shows the same sheet, only finer (#163).
pub fn beyond(drawing: &Drawing) -> f64 {
    let long = drawing.page.width.max(drawing.page.height);
    if drawing.is_picture() {
        BEYOND * (long / SHEET).max(1.0)
    } else {
        BEYOND
    }
}

/// The same for a record from before it was kept.
pub fn usual() -> f64 {
    BEYOND
}

/// Whether a line along the paper's 1 - k can be the axis of all that the view shows: it runs in the middle, along the whole of it.
/// Then a hole on it does not explain it: it can be that of a round part that was taken for a square one.
fn is_axis(line: &Line, v: &View, k: usize) -> bool {
    let ends = [[v.x0, v.x1], [v.y0, v.y1]];
    let middle = (ends[k][0] + ends[k][1]) / 2.0;
    let whole = ends[1 - k][1] - ends[1 - k][0];
    near(line.0[k], middle, 1.0) && dist(line.0, line.1) > WHOLE * whole
}

/// A round that one view shows as a circle has its middle in the other views too, where they have both of its sides: a size can end
/// there (#362).
pub fn from_the_side(built: &mut [Built]) {
    let mut found = Vec::new();
    for (i, part) in built.iter().enumerate() {
        let ways = runs(part.view.role);
        for other in built.iter().filter(|o| o.view.role != part.view.role) {
            for (j, (axis, _)) in runs(other.view.role).into_iter().enumerate() {
                let Some(k) = (0..2).find(|k| ways[*k].0 == axis) else {
                    continue;
                };
                for (c, r) in &other.rounds {
                    let along = |at: f64| place_on(&other.view, j, other.place([at; 2])[j]).1;
                    let here = |at: f64| {
                        let on = |p: &&f64| {
                            let there = part.place([**p; 2])[k];
                            near(place_on(&part.view, k, there).1, along(at), 0.05)
                        };
                        part.places[k].iter().find(on).copied()
                    };
                    if let (Some(a), Some(b)) = (here(c[j] - r), here(c[j] + r)) {
                        found.push((i, k, (a + b) / 2.0));
                    }
                }
            }
        }
    }
    for (i, k, middle) in found {
        built[i].places[k].push(middle);
    }
}

/// Does the middle line belong to a round of the built part? Either it goes through the middle of a circle, or it runs
/// between the two sides of a round that another view shows as a circle, or between the walls of one of `holes`, which are
/// seen only from the side (look.rs). How far it goes on says nothing, but for a line that can be the axis of the
/// whole view: it has to end `beyond` its round, or be one arm of a long cross that is even about it (#188).
/// `marks`: the middle lines of its view. `side`: the side view of a turned part. `thread`: how far the thread at a place of the page goes.
pub fn on_middle(
    line: &Line,
    marks: &Lines,
    part: &Built,
    all: &[Built],
    (side, holes): (bool, &[(usize, f64, f64)]),
    thread: impl Fn(P) -> f64,
    beyond: f64,
) -> bool {
    let (a, b) = *line;
    let long = dist(a, b);
    let across =
        |c: P| ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])).abs() / long;
    let v = &part.view;
    let level = (0..2).find(|k| near(a[*k], b[*k], 0.05));
    let whole = level.is_some_and(|k| is_axis(line, v, k));
    let through = |(c, r): &(P, f64)| {
        let c = part.place(*c);
        let far = thread(c).max(r * part.scale) + beyond;
        let reach = dist(a, c).max(dist(b, c));
        let between = (c[0] - a[0]) * (c[0] - b[0]) + (c[1] - a[1]) * (c[1] - b[1]) < 0.0;
        let there = |p: P| [2.0 * c[0] - p[0], 2.0 * c[1] - p[1]];
        let is_cross = || {
            let mirrored = Lines {
                lines: vec![(there(a), there(b))],
                arcs: Vec::new(),
            };
            reach < CROSS * r * part.scale + beyond && mirrored.all_on(&[marks])
        };
        across(c) < NEAR && (reach < far || between && !whole || is_cross())
    };
    let axis = side && near(a[1], b[1], 0.1) && near(a[1], (v.y0 + v.y1) / 2.0, 0.6);
    if axis || part.rounds.iter().any(through) {
        return true;
    }
    let Some(k) = level else {
        return false;
    };
    let (axis, at) = place_on(v, k, a[k]);
    let along = runs(v.role)[1 - k].0;
    let mut walls: Vec<f64> = Vec::new();
    for other in all.iter().filter(|o| toward(o.view.role).0 == along) {
        let j = usize::from(runs(other.view.role)[0].0 != axis);
        for (c, r) in &other.rounds {
            let wall = r * part.scale;
            let here = place_on(&other.view, j, other.place(*c)[j]).1;
            if near(here, at, 0.6) && walls.iter().all(|w| (w - wall).abs() > 0.01) {
                walls.push(wall);
            }
        }
    }
    let own = holes
        .iter()
        .filter(|(j, m, _)| *j == k && near(*m, a[k], 0.6));
    walls.extend(own.map(|h| h.2));
    let shift = |p: P, off: f64, on: f64| {
        if k == 0 {
            [p[0] + off, p[1] + on]
        } else {
            [p[0] + on, p[1] + off]
        }
    };
    let by_wall = |p: P, r: f64, beyond: i32| {
        (-beyond..=beyond).any(|on| {
            [r, -r]
                .iter()
                .any(|s| part.any(shift(p, *s, f64::from(on))))
        })
    };
    // A counterbored hole has one wall and then another.
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let beside = |t: f64, beyond: i32| walls.iter().any(|r| by_wall(at(t), *r, beyond));
    let mut places = steps(long).into_iter();
    if whole {
        places.all(|t| beside(t, beyond as i32))
    } else {
        places.any(|t| beside(t, 0))
    }
}

/// Do two holes or more of this view of an end have their middles so many mm from the axis? That is the middle of the widest
/// round: with bites at its rim (rims.rs) the view has its own middle elsewhere.
pub fn ring(part: &Built, radius: f64) -> bool {
    let Some((axis, _)) = part.rounds.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return false;
    };
    let is = |(c, _): &&(P, f64)| near(dist(*c, *axis), radius, 1.5 * AGREE);
    let mut on = part.rounds.iter().filter(is).map(|r| r.0);
    let first = on.next();
    first.is_some_and(|a| on.any(|b| dist(a, b) > 0.01))
}

/// Is this the middle line that runs through the middles of three holes or more?
pub fn pitch(part: &Built, c: &Arc) -> bool {
    let mut spots: Vec<P> = Vec::new();
    for (o, _) in &part.rounds {
        if spots.iter().all(|s| dist(*s, *o) > 0.01) {
            spots.push(*o);
        }
    }
    let on = |o: &&P| {
        near(
            dist(c.centre, part.place(**o)),
            c.radius,
            super::page::TOUCH,
        )
    };
    spots.iter().filter(on).count() >= 3
}
