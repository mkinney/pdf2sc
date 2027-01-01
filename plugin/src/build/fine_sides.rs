//! Sides that the part has straight although the sheet draws them a little aslant, and steps that it does not have because they are drawn
//! so small (#78): each is named, whichever way the part was built. How exact a file is, its own lines say: what is level in it by
//! intent shows how far two ends of a line are off by rounding alone, and only what stands out from that is a side.
//! Provenance: original code; plane geometry. The limits are explained in docs/decisions/78-nothing-left-out.md.

use super::frame::place;
use super::given::{Turn, marks};
use super::heaps::Heap;
use super::in_rows::{Exact, Row, rows, step};
use super::lost::SEEN;
use super::page::{Line, P, TOUCH, dist};
use super::pictures::pictures;
use super::plan::Plan;
use super::plate_side::hidden;
use super::scale::on_part;
use super::small_sides::{EXACT, MANY, reach, words};
use super::views::Chosen;
use crate::file::File;

/// How the text of `assumed` about such sides begins. The importer makes a guess of it.
pub const STRAIGHT: &str = "a small side is drawn, and the part does not have it: ";
/// The same about a thin view in a file whose lines are not exact.
pub const LOOSE: &str =
    "the lines of this file are not exact, so a small slant of a thin view would not be seen: ";

/// Points: a side that goes further aside is built, or a question (lost.rs). In a loose file the corners that count there can be a little
/// nearer to each other than the ends of this one line.
const LOST: f64 = 2.0 * SEEN;
/// Points: what goes aside in pieces is lost up to here, because each of its joints gets the place of its ends (`known` in places.rs).
/// The joints can be off by chance besides.
const ONE: f64 = 0.5;
/// Points: less is nothing that a file with two or three digits after the point can say.
const FINE: f64 = 0.0125;
/// A share of a thin view: so much less wide is another part there, also when it is less than `FINE`.
const SHARE: f64 = 0.01;
/// The same for a view whose lines are not exact: twice what they are off by can be the slant of one side.
const LOOSE_SHARE: f64 = 0.005;
/// Times: when each end is off by chance, by at most the same, half of the lines are off by up to 0.59 of that, and none by more than
/// twice that. So this is the most, and what stands out from it is no chance.
const AT_MOST: f64 = 3.4;
const STANDS_OUT: f64 = 5.0;
/// Times: two ends that should be one are off in both ways of the paper.
const APART: f64 = 5.0;
/// A share of how far a side leans: an end that is no further from another line does not end in the open. Two ends of a file can be further
/// apart than its middle line lets expect, and a side that clearly leans is not lost for that.
const HELD: f64 = 0.5;
/// Points: no file is rounded to larger steps than one digit after the point says, also when its page is a little larger.
const STEP: f64 = 0.11;

/// How far a line is from level or upright.
fn off(l: &Line) -> f64 {
    let [x, y] = reach(l);
    x.min(y)
}

/// How far the middle one of the lines is off that are nearly level or upright. Up to half of them may lean by intent, as both sides of a
/// shaft do. None with too few to say it.
fn middle(lines: impl Iterator<Item = Line>, by: f64) -> Option<f64> {
    let long = |l: &Line| dist(l.0, l.1) >= 2.0 * TOUCH * by;
    let near = |off: &f64| *off < SEEN * by;
    let mut all: Vec<f64> = lines.filter(long).map(|l| off(&l)).filter(near).collect();
    all.sort_by(f64::total_cmp);
    (all.len() >= 3).then(|| all[(all.len() - 1) / 2])
}

/// The same of the views. Where the ends of a file meet exactly, a side in pieces counts once: many pieces that lean are one side.
fn noise(shapes: &[&Heap], by: f64) -> Option<f64> {
    let exact = Exact {
        near: EXACT * by,
        off: FINE * by,
        step: 0.0,
    };
    let sides = shapes.iter().flat_map(|s| rows(&s.lines, exact));
    let sides = sides.flat_map(|row| row.stretches).map(|s| s.line);
    let lines = shapes.iter().flat_map(|s| &s.lines).copied();
    middle(sides, by).or_else(|| middle(lines, by))
}

/// Whether a line that is none of the `own` has this place, or goes through it, or an open round ends there.
fn meets(p: P, own: &[usize], shape: &Heap, near: f64) -> bool {
    let mut rounds = shape.arcs.iter().filter(|c| !c.whole());
    let at_round = rounds.any(|c| c.ends().iter().any(|end| dist(p, *end) <= near));
    let mut lines = shape.lines.iter().enumerate();
    at_round
        || lines.any(|(i, (a, b))| {
            let way = [b[0] - a[0], b[1] - a[1]];
            let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
            let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
            let t = t.clamp(0.0, 1.0);
            dist(p, [a[0] + way[0] * t, a[1] + way[1] * t]) <= near && !own.contains(&i)
        })
}

/// A row that goes aside by so little from end to end that all of it is lost, also when it is a curve: from the place on the one side to
/// that on the other.
fn whole(row: &Row, from: f64, to: f64) -> Option<Line> {
    let of = |k: usize| {
        let least = |a: &&P, b: &&P| a[k].total_cmp(&b[k]);
        let ends = row.joints.iter().min_by(least);
        ends.zip(row.joints.iter().max_by(least))
            .map(|(a, b)| (*a, *b))
    };
    let far = |k: usize| of(k).map_or(0.0, |(a, b)| b[k] - a[k]);
    let k = (0..2).find(|k| (from..to).contains(&far(*k)) && far(1 - k) >= to)?;
    of(k)
}

/// The small sides of one view that are lost. `from`: less is rounding. `to`: a whole row that goes further aside is built, or a question.
fn sides_of(shape: &Heap, from: f64, to: f64, exact: Exact) -> Vec<Line> {
    let (b, all) = (shape.bounds, &shape.lines);
    let wide = [b[2] - b[0], b[3] - b[1]];
    // The end of a view that is as thin itself is no small side.
    let is_end = |l: &Line| {
        let by = reach(l);
        (0..2).any(|k| by[1 - k] <= exact.near && wide[k] - by[k] <= exact.near)
    };
    let is_lost = |l: &Line| reach(l).into_iter().any(|by| (from..LOST).contains(&by));
    let is_held = |ends: [P; 2], own: &[usize], line: &Line| {
        let near = exact.near.max(HELD * off(line));
        ends.iter().all(|p| meets(*p, own, shape, near))
    };
    let mut out = Vec::new();
    for row in rows(all, exact) {
        let its = row.stretches.iter().filter(|s| {
            is_lost(&s.line)
                && !s.is_curve
                && !is_end(&s.line)
                && is_held([s.line.0, s.line.1], &s.own, &s.line)
        });
        let before = out.len();
        out.extend(its.map(|s| s.line));
        if out.len() == before
            && let Some(line) = whole(&row, from, to)
            && let [first, .., last] = row.joints[..]
            && !is_end(&line)
            && is_held([first, last], &row.own(), &line)
        {
            out.push(line);
        }
    }
    out
}

/// What the part does not have of its small sides, for `assumed`. A picture has no places that are so exact.
pub fn told(file: &File, chosen: &Chosen) -> Vec<String> {
    if file.drawing.is_picture() {
        return Vec::new();
    }
    // On a sheet that is looked at larger the rounding of its file is larger too. What the builder takes as one place is not.
    let by = file.drawing.larger.unwrap_or(1.0);
    let sizes = Turn::new(file.drawing.turn).map(|turn| marks(file, &turn));
    let aslant = pictures(&chosen.shapes, &sizes.unwrap_or_default());
    let views = chosen.shapes.iter().enumerate();
    let views: Vec<&Heap> = views
        .filter(|(i, _)| !aslant.contains(i))
        .map(|(_, shape)| shape)
        .collect();
    let Some(noise) = noise(&views, by) else {
        return Vec::new();
    };
    let near = (APART * noise).max(EXACT * by);
    let up_to = AT_MOST * noise;
    let (mut sides, mut loose) = (Vec::new(), Vec::new());
    for shape in views {
        let b = shape.bounds;
        let thin = (b[2] - b[0]).min(b[3] - b[1]);
        let least = (SHARE * thin).clamp(EXACT * by, FINE * by);
        let from = least.max(STANDS_OUT * noise);
        let exact = Exact {
            near,
            off: least.max(up_to),
            step: step(&shape.lines, STEP * by),
        };
        let mut its = sides_of(shape, from, ONE + up_to, exact);
        // A dashed line ends in gaps, so nothing has to meet it.
        let (dashed, _) = hidden(shape, &chosen.groups);
        let is_side = |l: &Line| dist(l.0, l.1) > 4.0 * TOUCH && (from..LOST).contains(&off(l));
        its.extend(dashed.into_iter().filter(is_side));
        sides.extend(its.into_iter().map(|l| (l, b)));
        if up_to > LOOSE_SHARE * thin && up_to > FINE * by {
            loose.push(b);
        }
    }
    let mut out = Vec::new();
    if sides.len() > MANY {
        out.push(format!("{STRAIGHT}{} lines of its views", sides.len()));
    } else if !sides.is_empty() {
        out.push(format!("{STRAIGHT}{}", words(file, sides.iter())));
    }
    if !loose.is_empty() {
        let page = [0.0, 0.0, file.drawing.page.width, file.drawing.page.height];
        let mut all: Vec<String> = Vec::new();
        for b in loose {
            let text = on_part(&place(b, page), &file.drawing);
            let text = format!("the view {text}");
            if !all.contains(&text) {
                all.push(text);
            }
        }
        all.truncate(4);
        let up_to = up_to / by;
        out.push(format!(
            "{LOOSE}{}, up to {up_to:.2} points of the paper",
            all.join("; ")
        ));
    }
    out
}

/// The plan that names them as well.
pub fn with(mut plan: Plan, told: Vec<String>) -> Plan {
    plan.assumed.extend(told);
    plan
}
