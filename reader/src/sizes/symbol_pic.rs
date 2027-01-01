//! Picture-traced helpers for the projection symbol (#360): quality-scaled limits, inner circles split into chords or partial
//! arcs, acute cone corners trimmed by thinning, and tiny narrow ends split by a centre line or rounded into an arc.
//! Provenance: original code; plane geometry.

use super::symbol::{CROWD, Circle, ENDS, FAR, MOST, RADII, SLENDER, WIDE, cross, dot, sub};
use crate::Page;
use crate::shapes::{Arc, Point, distance};
use std::f64::consts::{PI, TAU};

/// A circle with so many gaps is in dashes, or not whole: both are no symbol.
const GAPS: usize = 1;

/// Geometric limits derived from how sure the lines of the page are: exact PDF constants when `traced` is false,
/// or scaled from `Page::quality` on a traced picture.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub traced: bool,
    pub pos: f64,
    pub circle: f64,
    pub corner: f64,
    pub skew: f64,
    pub turn: f64,
    pub pixel: f64,
}

impl Limits {
    pub fn of(page: &Page) -> Self {
        let Some(q) = page.quality else {
            return Self {
                traced: false,
                pos: 0.3,
                circle: 0.1,
                corner: 0.3,
                skew: 0.0,
                turn: 0.0,
                pixel: 0.0,
            };
        };
        let unc = q.pixel.max(q.blur) + q.fit;
        let skew = q.skew.clamp(-0.06, 0.06);
        Self {
            traced: true,
            pos: (0.3 + 0.9 * unc).min(1.5),
            circle: (0.1 + 0.8 * unc).min(1.1),
            corner: (0.3 + 3.6 * unc).min(3.2),
            skew,
            turn: skew.abs() + (0.016 * unc).min(0.015),
            pixel: q.pixel,
        }
    }

    /// Two circles, or two of their middles, are one when they are nearer than this.
    pub fn slip(self, radius: f64) -> f64 {
        self.circle + 0.03 * radius
    }

    /// Unit vectors `(along, across)` for sheet axis `k` (0 = horizontal, 1 = vertical), rotated by `skew`.
    pub fn frame(self, k: usize) -> (Point, Point) {
        let (s, c) = self.skew.sin_cos();
        if k == 0 {
            ([c, s], [-s, c])
        } else {
            ([-s, c], [c, s])
        }
    }
}

/// Angular union (in radians) of intervals `[a, b]` on `[0, TAU)`.
pub(super) fn covered(intervals: &[(f64, f64)]) -> f64 {
    let mut parts: Vec<(f64, f64)> = Vec::new();
    for &(from, to) in intervals {
        let a = from.rem_euclid(TAU);
        let span = (to - from).clamp(0.0, TAU);
        if a + span <= TAU {
            parts.push((a, a + span));
        } else {
            parts.push((a, TAU));
            parts.push((0.0, a + span - TAU));
        }
    }
    parts.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut total = 0.0;
    let mut cur: Option<(f64, f64)> = None;
    for (a, b) in parts {
        match cur {
            Some((s, e)) if a <= e => cur = Some((s, e.max(b))),
            Some((s, e)) => {
                total += e - s;
                cur = Some((a, b));
            }
            None => cur = Some((a, b)),
        }
    }
    if let Some((s, e)) = cur {
        total += e - s;
    }
    total
}

/// One traced piece of an inner circle: either a straight chord or a partial arc around `large.centre`.
enum Piece {
    Chord(f64, Point, Point),
    Arc(f64, f64, f64),
}

impl Piece {
    fn radius(&self) -> f64 {
        match *self {
            Self::Chord(r, _, _) | Self::Arc(r, _, _) => r,
        }
    }
}

/// Is this circle of a picture in dashes? Its pieces come joined and all of them as seen, so only the picture still says it. A
/// hidden small circle is that of a cone seen from its wide end, and read as a seen one it says the wrong way. On a picture that is
/// too soft to tell, it counts as dashed.
pub(super) fn is_dashed(page: &Page, c: &Circle, limits: Limits) -> bool {
    let slip = 1.5 * limits.pixel + 0.04 * c.radius;
    let Some(light) = &page.light else {
        return false;
    };
    light
        .gaps(c.centre, c.radius, slip)
        .is_none_or(|n| n >= GAPS)
}

/// On a picture, a small inner circle cut by dash-dot centre lines often traces as short chords, sometimes alongside partial arcs.
pub(super) fn chord_circle(page: &Page, large: &Circle, limits: Limits) -> Option<Circle> {
    let big = large.radius;
    let mut pieces: Vec<Piece> = Vec::new();
    for &([p, q], ref pen) in &page.lines {
        if pen.as_ref().is_some_and(|p| p.dash != "none") {
            continue;
        }
        let (dp, dq) = (distance(p, large.centre), distance(q, large.centre));
        let r = (dp + dq) / 2.0;
        let len = distance(p, q);
        if !(0.2 * big..0.88 * big).contains(&r)
            || r < 0.2 * RADII[0]
            || (dp - dq).abs() > limits.pos + 0.08 * big
            || len >= 1.55 * r
        {
            continue;
        }
        let mid = [0, 1].map(|k| (p[k] + q[k]) / 2.0);
        if distance(mid, large.centre) < 0.55 * r {
            continue;
        }
        pieces.push(Piece::Chord(r, p, q));
    }
    for (a, pen) in &page.arcs {
        if pen.dash != "none" || a.sweep > MOST {
            continue;
        }
        if (0.2 * big..0.88 * big).contains(&a.radius)
            && a.radius >= 0.2 * RADII[0]
            && distance(a.centre, large.centre) < limits.pos + 0.08 * big
        {
            pieces.push(Piece::Arc(a.radius, a.from, a.from + a.sweep));
        }
    }
    if !(3..=CROWD).contains(&pieces.len()) {
        return None;
    }
    let mut best: Option<(f64, f64)> = None;
    for seed_p in &pieces {
        let seed = seed_p.radius();
        let tol = limits.pos + 0.08 * seed;
        let own: Vec<&Piece> = pieces
            .iter()
            .filter(|p| (p.radius() - seed).abs() < tol)
            .collect();
        let chords = own.iter().filter(|p| matches!(p, Piece::Chord(..))).count();
        if own.len() < 3 || (chords < 4 && own.len() == chords) {
            continue;
        }
        let mean_r = own.iter().map(|p| p.radius()).sum::<f64>() / own.len() as f64;
        let mut arcs: Vec<(f64, f64)> = Vec::new();
        let mut ok = true;
        for p in &own {
            match **p {
                Piece::Arc(_, from, to) => arcs.push((from, to)),
                Piece::Chord(_, p, q) => {
                    let a = (p[1] - large.centre[1]).atan2(p[0] - large.centre[0]);
                    let b = (q[1] - large.centre[1]).atan2(q[0] - large.centre[0]);
                    let d = (b - a + PI).rem_euclid(TAU) - PI;
                    let mid = [0, 1].map(|k| (p[k] + q[k]) / 2.0);
                    let want_mid = mean_r * (d / 2.0).cos();
                    if (distance(mid, large.centre) - want_mid).abs() > limits.pos + 0.05 * mean_r {
                        ok = false;
                        break;
                    }
                    arcs.push(if d >= 0.0 { (a, a + d) } else { (b, b - d) });
                }
            }
        }
        if !ok {
            continue;
        }
        let sweep = covered(&arcs);
        if sweep > MOST && best.is_none_or(|b| sweep > b.1) {
            best = Some((mean_r, sweep));
        }
    }
    best.map(|(radius, sweep)| Circle {
        centre: large.centre,
        radius,
        sweep,
    })
}

/// Checks a cone side from `a` (narrow) to `b` (wide) on a traced picture, returning the possibly extrapolated wide corner
/// when an acute corner was trimmed back on both the slant and the wide end.
pub(super) fn traced_side(
    page: &Page,
    a: Point,
    b: Point,
    wide: [Point; 2],
    limits: Limits,
) -> Option<Point> {
    let len = distance(a, b);
    if len < 1e-6 {
        return None;
    }
    let dir = sub(b, a).map(|v| v / len);
    let direct = page.lines.iter().any(|([p, q], pen)| {
        if pen.as_ref().is_some_and(|p| p.dash != "none") {
            return false;
        }
        let (pa, qa) = (sub(*p, a), sub(*q, a));
        if cross(pa, dir).abs() >= limits.pos || cross(qa, dir).abs() >= limits.pos {
            return false;
        }
        let (ta, tb) = (dot(pa, dir), dot(qa, dir));
        let (t0, t1) = (ta.min(tb), ta.max(tb));
        t0 > -limits.pos
            && t1 < len + limits.pos
            && t0 < limits.corner
            && len - t1 < limits.corner
            && (t1 - t0) > 0.65 * len
    });
    if direct {
        return Some(b);
    }
    // Acute corner trimmed on both the wide end and the slant: intersect the slant with the wide-end line.
    let end_way = sub(wide[1], wide[0]);
    let end_len = distance(wide[0], wide[1]);
    if end_len < 1e-6 {
        return None;
    }
    for ([p, q], pen) in &page.lines {
        if pen.as_ref().is_some_and(|p| p.dash != "none") {
            continue;
        }
        let s_len = distance(*p, *q);
        if s_len < 0.65 * len || s_len > len + limits.corner {
            continue;
        }
        let (near, far) = if distance(*p, a) < distance(*q, a) {
            (*p, *q)
        } else {
            (*q, *p)
        };
        if distance(near, a) > limits.corner {
            continue;
        }
        let sw = sub(far, near);
        let det = cross(sw, end_way);
        if det.abs() < 0.1 * s_len * end_len {
            continue;
        }
        let t = cross(sub(wide[0], near), end_way) / det;
        let hit = [near[0] + t * sw[0], near[1] + t * sw[1]];
        let full = distance(a, hit);
        if full > 1e-6
            && distance(hit, b) < limits.corner
            && distance(far, hit) < limits.corner
            && t > 0.65
            && t < 1.35
            && cross(sub(a, near), sw).abs() < limits.pos * s_len
        {
            return Some(hit);
        }
    }
    None
}

/// When a small symbol's narrow end was partly cut by a centre line or rounded into an arc on a picture,
/// checks whether both slanted sides converge to `±r` and there is real ink (a line piece or arc) across that narrow end.
pub(super) fn tiny_narrow(
    page: &Page,
    centre: Point,
    radii: [f64; 2],
    wide: [Point; 2],
    (along, across): (Point, Point),
    limits: Limits,
) -> Option<[Point; 2]> {
    if !limits.traced || radii[0] > 12.0 * limits.pixel.max(0.4) {
        return None;
    }
    let u = |p: Point| dot(sub(p, centre), along);
    let v = |p: Point| dot(sub(p, centre), across);
    let uw = (u(wide[0]) + u(wide[1])) / 2.0;
    let side_from = |corner: Point, want_sign: f64| -> Vec<Point> {
        page.lines
            .iter()
            .filter_map(|([p, q], pen)| {
                if pen.as_ref().is_some_and(|p| p.dash != "none") {
                    return None;
                }
                let (near, far) = if distance(*p, corner) < distance(*q, corner) {
                    (*p, *q)
                } else {
                    (*q, *p)
                };
                if distance(near, corner) > limits.corner {
                    return None;
                }
                let du = (u(far) - uw).abs();
                let dv = (v(far) - v(near)) * want_sign;
                (du > 1.0 && dv < 0.0 && u(far) * uw > 0.0).then_some(far)
            })
            .collect()
    };
    let (lows, highs) = (side_from(wide[0], -1.0), side_from(wide[1], 1.0));
    if lows.len().max(highs.len()) > ENDS {
        return None;
    }
    let span_w = (v(wide[1]) - v(wide[0])).abs();
    for &lo in &lows {
        for &hi in &highs {
            if (u(lo) - u(hi)).abs() > limits.corner {
                continue;
            }
            let un = (u(lo) + u(hi)) / 2.0;
            let len = (un - uw).abs();
            let span_n = (v(hi) - v(lo)).abs();
            let mid = (v(lo) + v(hi)) / 2.0;
            if mid.abs() >= limits.pos + 0.05 * radii[1]
                || (span_n - 2.0 * radii[0]).abs() >= limits.pos + WIDE * 2.0 * radii[0]
                || !(radii[1]..FAR * radii[1]).contains(&un.abs())
                || span_n >= 0.95 * span_w
                || len <= SLENDER * (span_w - span_n) / 2.0
            {
                continue;
            }
            let has_piece = page.lines.iter().any(|([p, q], pen)| {
                if pen.as_ref().is_some_and(|p| p.dash != "none") {
                    return false;
                }
                let across_dir =
                    (u(*p) - u(*q)).abs() < limits.pos + limits.turn * distance(*p, *q);
                let at_u = ((u(*p) + u(*q)) / 2.0 - un).abs() < limits.pos;
                let within_v = [p, q]
                    .into_iter()
                    .all(|pt| v(*pt) >= v(lo) - limits.pos && v(*pt) <= v(hi) + limits.pos);
                across_dir && at_u && within_v && (v(*p) - v(*q)).abs() > 0.3 * radii[0]
            });
            let has_arc = page.arcs.iter().any(|(a, pen)| {
                pen.dash == "none" && is_narrow_arc(a, [lo, hi], centre, (along, across), limits)
            });
            if has_piece || has_arc {
                let pt = |v_at: f64| [0, 1].map(|j| centre[j] + un * along[j] + v_at * across[j]);
                return Some([pt(v(lo)), pt(v(hi))]);
            }
        }
    }
    None
}

/// Is this arc a small rounded narrow end (whole or half cut by a centre line) spanning `[lo, hi]`?
pub(crate) fn is_narrow_arc(
    a: &Arc,
    [lo, hi]: [Point; 2],
    centre: Point,
    (along, across): (Point, Point),
    limits: Limits,
) -> bool {
    let span = distance(lo, hi);
    if a.sweep > 4.5 || a.radius > 1.6 * span {
        return false;
    }
    let u = |p: Point| dot(sub(p, centre), along);
    let v = |p: Point| dot(sub(p, centre), across);
    let un = (u(lo) + u(hi)) / 2.0;
    let mid = [0, 1].map(|j| (lo[j] + hi[j]) / 2.0);
    let [p, q] = [a.from, a.from + a.sweep].map(|ang| {
        [
            a.centre[0] + a.radius * ang.cos(),
            a.centre[1] + a.radius * ang.sin(),
        ]
    });
    let pair = |x: Point, y: Point| {
        (distance(p, x) < limits.corner && distance(q, y) < limits.corner)
            || (distance(p, y) < limits.corner && distance(q, x) < limits.corner)
    };
    let ends_match = pair(lo, hi) || pair(lo, mid) || pair(mid, hi);
    ends_match && (u(a.centre) - un).abs() < 1.5 * span && v(a.centre).abs() < limits.pos + span
}
