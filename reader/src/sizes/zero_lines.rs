//! Thin lines without arrows that end at a number and point at a place of the part, straight or with a step to the side, as in a row
//! of sizes from one zero edge (#370). Only where they are; which number belongs to which zero is said in zero_edge.rs.
//! Provenance: original code; plane geometry. The form of such a line is common practice, as the issue describes it.

use super::arrows::{Arrows, far_end};
use super::geometry::{along, around, box_of, cross, dot, minus, unit};
use super::ground::Ground;
use super::level::is_zero;
use super::pairs::drawn;
use super::run::Run;
use super::zero_slant::{Straight, slant};
use crate::shapes::{Point, distance};

/// In heights of the letters: how far a line ends from its number, how far beside its middle, and how long it is at least.
const GAP: f64 = 1.6;
const BESIDE: f64 = 0.4;
pub const LEAST: f64 = 0.8;
/// The same for the first dash of the centre line at a 0, and how far on its other dashes are looked for.
const DASH: f64 = 0.1;
const DASHES: f64 = 10.0;
/// The same for a line that counts only when its number fits.
const SHORT: f64 = 0.3;
/// Points: longer than any sheet.
const FAR: f64 = 4000.0;
/// Points: two ends that meet.
pub const MEET: f64 = 0.6;
/// A line steps aside at most so many times.
const STEPS: usize = 2;

/// The line of one number.
#[derive(Clone, Copy, Debug)]
pub struct Stub {
    /// The number of its run.
    pub id: usize,
    /// 0: it stands upright and shows a place from left to right; 1: it is level and shows one up and down.
    pub k: usize,
    /// That place on the page.
    pub at: f64,
    /// Its last piece, the one at the part, along the other way of the page.
    pub piece: [f64; 2],
    /// Where the number stands along that way, and on which side of the line.
    pub text: [f64; 2],
    pub out: f64,
    pub em: f64,
    /// All of it, from the number to its foot.
    pub long: f64,
    /// Too short to say by itself that it is such a line.
    pub short: bool,
    /// The line goes on from here aslant to another place at the part: this is only where it bends.
    pub bend: bool,
}

/// An end of a line that points at the middle of a text, the way from there on, and the gap.
struct End {
    at: Point,
    way: Point,
    gap: f64,
    /// Which side of the text: the lines at two opposite sides are one dimension line with a gap.
    side: usize,
}

fn ends_at(r: &Run, ground: &Ground, least: f64) -> Vec<End> {
    let em = r.size;
    let [u, v] = [(r.x0 + r.x1) / 2.0, (r.low + r.high) / 2.0];
    let mut out = Vec::new();
    for (_, line) in ground.lines_in(box_of(&r.corners(GAP * em))) {
        for [from, to] in [line, [line[1], line[0]]] {
            let long = distance(from, to);
            let way = unit(minus(to, from));
            if long < least * em || way[0].abs().min(way[1].abs()) > 0.005 {
                continue;
            }
            let (a, b) = (r.local(from), r.local(to));
            let level = (a[1] - v).abs() < BESIDE * em && (a[1] - b[1]).abs() < 0.3;
            let upright = (a[0] - u).abs() < BESIDE * em && (a[0] - b[0]).abs() < 0.3;
            let sides = [
                (level && b[0] > a[0], a[0] - r.x1),
                (level && b[0] < a[0], r.x0 - a[0]),
                (upright && b[1] > a[1], a[1] - r.high),
                (upright && b[1] < a[1], r.low - a[1]),
            ];
            let all = sides.into_iter().enumerate();
            out.extend(
                all.filter(|(_, (is, gap))| *is && (-0.35 * em..GAP * em).contains(gap))
                    .map(|(side, (_, gap))| End {
                        at: from,
                        way,
                        gap,
                        side,
                    }),
            );
        }
    }
    out
}

/// Does an arrow end here that lies on a line of this way?
pub fn has_arrow(arrows: &Arrows, at: Point, way: Point) -> bool {
    let tips = arrows.tips.within(around(at, 1.5)).into_iter();
    tips.map(|i| &arrows.all[i])
        .any(|a| cross(a.way, way).abs() < 0.1)
}

/// Where a line that ends here goes on after a step to the side: the end of that step, or that an arrow stands there.
fn step(ground: &Ground, arrows: &Arrows, at: Point, way: Point) -> Result<Option<Point>, ()> {
    let mut found = None;
    for l in arrows.ends.within(around(at, MEET)) {
        let end = far_end(ground.lines[l].ends, at);
        let on = unit(minus(end, at));
        if distance(end, at) < LEAST || cross(way, on).abs() < 0.05 || dot(way, on) < -0.05 {
            continue;
        }
        if has_arrow(arrows, end, on) {
            return Err(());
        }
        let goes_on = arrows.ends.within(around(end, MEET)).into_iter().any(|n| {
            let far = far_end(ground.lines[n].ends, end);
            distance(far, end) > LEAST && dot(way, unit(minus(far, end))) > 0.9999
        });
        if goes_on {
            found = Some(end);
        }
    }
    Ok(found)
}

/// The far end of the straight piece that begins here.
pub fn reach(ground: &Ground, at: Point, way: Point) -> Option<f64> {
    let parts = drawn(ground, at, way, -0.5, FAR);
    let mut parts = parts.into_iter().filter(|p| p[0] < 1.0 && p[1] > 0.3);
    parts.next().map(|p| p[1])
}

/// Does a line of dashes go on here?
fn is_dashed(ground: &Ground, at: Point, way: Point, em: f64) -> bool {
    let parts = drawn(ground, at, way, -0.5, DASHES * em);
    let rest: f64 = parts.iter().skip(1).map(|p| p[1] - p[0]).sum();
    rest >= LEAST * em
}

/// The lines of one text: the one with all its steps first, then what it is when a step is a line of the part.
pub fn stubs_at(id: usize, r: &Run, ground: &Ground, arrows: &Arrows) -> Vec<Stub> {
    let nil = is_zero(&r.text);
    let ends = ends_at(r, ground, if nil { DASH } else { SHORT });
    let has = |side: usize| ends.iter().any(|e| e.side == side);
    if (has(0) && has(1)) || (has(2) && has(3)) {
        return Vec::new();
    }
    let nearest = ends.iter().min_by(|a, b| a.gap.total_cmp(&b.gap));
    let Some(End { at, way, .. }) = nearest.filter(|e| !has_arrow(arrows, e.at, e.way)) else {
        return Vec::new();
    };
    let k = usize::from(way[0].abs() > 0.5);
    let area = box_of(&r.corners(0.0));
    let text = [area[1 - k], area[3 - k]];
    let (mut from, mut long) = (*at, 0.0);
    let mut out = Vec::new();
    // No step so far can be an edge of the part.
    let mut is_own = true;
    for _ in 0..=STEPS {
        let Some(far) = reach(ground, from, *way) else {
            break;
        };
        let foot = along(from, *way, far);
        if has_arrow(arrows, foot, *way) {
            return Vec::new();
        }
        long += far;
        let (a, b) = (from[1 - k], foot[1 - k]);
        out.push(Stub {
            id,
            k,
            at: foot[k],
            piece: [a.min(b), a.max(b)],
            text,
            out: -way[1 - k].signum(),
            em: r.size,
            long,
            short: long < LEAST * r.size,
            bend: false,
        });
        let (bend, way) = (foot, *way);
        let straight = Straight { from, bend, way };
        match step(ground, arrows, foot, way) {
            Err(()) => return Vec::new(),
            Ok(None) if !is_own => break,
            Ok(None) => {
                let Ok(found) = slant(ground, arrows, &straight, r.size) else {
                    return Vec::new();
                };
                let Some((end, last)) = found.zip(out.last().copied()) else {
                    break;
                };
                out.iter_mut().for_each(|s| s.bend = true);
                let (a, b) = (foot[1 - k], end.at[1 - k]);
                long += distance(foot, end.at);
                out.push(Stub {
                    at: end.at[k],
                    piece: [a.min(b), a.max(b)],
                    long,
                    short: long < LEAST * r.size,
                    bend: end.bend,
                    ..last
                });
                break;
            }
            Ok(Some(next)) => {
                is_own &= straight.steps_to(ground, next);
                long += distance(next, foot);
                from = next;
            }
        }
    }
    let is_line = |s: &Stub| !s.short || !nil || is_dashed(ground, *at, *way, r.size);
    out.retain(is_line);
    out.reverse();
    out
}
