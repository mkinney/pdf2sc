//! A part that is made by rounded numbers is a little other than its drawing, whose lines are as long as the numbers were before they were
//! rounded (#641): 1.57 in for 40 mm. Before the built part is laid over the drawing, each place on it that a size says goes to where
//! the drawing marks this size, as far as rounding explains the way there, and what lies between two such places goes along. So every limit
//! of the look stays as tight as it is, and a part that is off by more than its numbers are rounded is still unlike.
//! Provenance: original code; a straight line between two known places. The rule is that of issue #641 and one_scale.rs.

use super::Given;
use super::look::{Built, NEAR};
use super::one_scale::{Held, by_rounding};
use super::page::{circle, dist, near};
use super::places::AGREE;
use super::sheet::{Marked, Sheet};
use super::sides::{runs, upward};
use super::true_scale::LIMIT;
use crate::file::Kind;

/// Points: what is rounded by less than this is not seen on the page.
const SEEN: f64 = 0.1;
/// So many numbers say how far a place is from the next one that is sure, each rounded: the whole and a part of it.
const NUMBERS: f64 = 2.0;

/// The places of a view along one way of the paper: in mm on the part, and in points on the page.
pub type Knots = Vec<[f64; 2]>;

/// How far each size of this drawing can be off by its rounding, in mm, by its number in the file. Nothing when no line shows it.
pub fn prints(sizes: &[Given]) -> Vec<(usize, f64)> {
    let drawn = |s: &&Given| !s.measured && s.value > 0.0;
    let held = |s: &Given| {
        let points = match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => dist(p, q),
            (Kind::Diameter, points) => 2.0 * circle(points)?.1,
            _ => return None,
        };
        Some(Held::new(s, points, LIMIT))
    };
    let lengths: Vec<Held> = sizes.iter().filter(drawn).filter_map(held).collect();
    let Some((scale, whole)) = by_rounding(&lengths) else {
        return Vec::new();
    };
    let half = |s: &Given| if whole { s.half.most } else { s.half.sure };
    let all = sizes.iter().filter(drawn).map(|s| (s.size, half(s)));
    let all: Vec<_> = all.filter(|(_, half)| *half > 0.0).collect();
    if all.iter().any(|(_, half)| half / scale > SEEN) {
        all
    } else {
        Vec::new()
    }
}

/// Points: how far a place can be from its line because numbers are rounded.
pub fn slack(sheet: &Sheet, scale: f64) -> f64 {
    let most = sheet.prints.iter().map(|p| p.1).fold(0.0, f64::max);
    NUMBERS * most * scale
}

/// A place on the part that a size says: the axis, how far along it in mm, and by how many points its line is farther along it.
type Sure = (usize, f64, f64);

/// For each view, and each way of the paper, the places that are sure: its two ends, and the ends of the sizes along the same axis of
/// the part, also those of another view: the walls of a hole stand in one view, and the size of its place in another one.
pub fn knots(sheet: &Sheet, parts: &[Built]) -> Vec<[Knots; 2]> {
    let own: Vec<[Vec<Sure>; 2]> = parts.iter().map(|p| own(sheet, p)).collect();
    let of = |i: usize, part: &Built, k: usize| {
        let role = part.view.role;
        let (axis, down) = runs(role)[k];
        let up = upward(role, k);
        let ends = |p: &Built, k: usize| {
            let [a, b] = p.ends(k).map(|e| e * upward(p.view.role, k));
            [a.min(b), a.max(b)]
        };
        // Another view may be a section, or show a piece of the part only.
        let as_long = |w: &Built| {
            let same = (0..2).find(|k| runs(w.view.role)[*k].0 == axis);
            let both = same.map(|other| (ends(w, other), ends(part, k)));
            both.is_some_and(|(a, b)| near(a[0], b[0], AGREE) && near(a[1], b[1], AGREE))
        };
        let others = (0..parts.len()).filter(|w| *w != i && as_long(&parts[*w]));
        let all = [i].into_iter().chain(others);
        let sure = all.flat_map(|w| own[w].iter().flatten());
        let here = sure.filter(|s| s.0 == axis).map(|(_, mm, off)| {
            let at = mm * up;
            [at, part.place([at; 2])[k] + off * down]
        });
        let [low, high] = part.ends(k);
        let v = &part.view;
        let [from, to] = [[v.x0, v.x1], [v.y1, v.y0]][k];
        let slack = slack(sheet, part.scale);
        in_order(
            [[low, from], [high, to]],
            here.collect(),
            part.scale,
            k,
            slack,
        )
    };
    let each = parts.iter().enumerate();
    each.map(|(i, part)| [0, 1].map(|k| of(i, part, k)))
        .collect()
}

/// The places that the sizes of this view say.
fn own(sheet: &Sheet, part: &Built) -> [Vec<Sure>; 2] {
    let slack = slack(sheet, part.scale);
    [0, 1].map(|k| {
        let (axis, down) = runs(part.view.role)[k];
        let up = upward(part.view.role, k);
        let mut all = Vec::new();
        for size in &sheet.sizes {
            let Marked::Length(size, value, way, marks) = size else {
                continue;
            };
            let Some((_, half)) = sheet.prints.iter().find(|p| p.0 == *size) else {
                continue;
            };
            // A number whose line is longer or shorter than rounding explains moves nothing.
            let long = (marks[0] - marks[1]).abs();
            let limit = NEAR + 2.0 * half * part.scale;
            if *way == k && near(long, value * part.scale, limit) {
                let two = pair(part, k, *marks, *value, 0.9 + slack);
                let sure = |[mm, points]: [f64; 2]| {
                    let off = points - part.place([mm; 2])[k];
                    (axis, mm * up, off * down)
                };
                all.extend(two.into_iter().flatten().map(sure));
            }
        }
        all
    })
}

/// The two places of the part, not farther than `limit` from the marks, that are as far apart as the size says.
fn pair(part: &Built, k: usize, marks: [f64; 2], mm: f64, limit: f64) -> Option<[[f64; 2]; 2]> {
    let off = |at: f64, mark: f64| (part.place([at; 2])[k] - mark).abs();
    let at = |mark: f64| -> Vec<f64> {
        let all = part.places[k].iter().copied();
        all.filter(|v| off(*v, mark) < limit).collect()
    };
    let (from, to) = (at(marks[0]), at(marks[1]));
    let pairs = from.iter().flat_map(|a| to.iter().map(move |b| [*a, *b]));
    let exact = pairs.filter(|[a, b]| near((a - b).abs(), mm, 1.5 * AGREE));
    let far = |[a, b]: &[f64; 2]| off(*a, marks[0]) + off(*b, marks[1]);
    let best = exact.min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some([[best[0], marks[0]], [best[1], marks[1]]])
}

/// The ends of a view, which are as far apart as look.rs allows, and between them those places that are no farther from the last one and
/// from the end than rounding explains.
fn in_order([low, high]: [[f64; 2]; 2], mut all: Knots, scale: f64, k: usize, slack: f64) -> Knots {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let sign = if k == 0 { 1.0 } else { -1.0 };
    let fits = |from: &[f64; 2], to: &[f64; 2]| {
        let (mm, points) = (to[0] - from[0], (to[1] - from[1]) * sign);
        mm > AGREE && points > 0.0 && near(points, mm * scale, NEAR + slack)
    };
    let mut out: Knots = vec![low];
    for knot in all {
        if out.last().is_some_and(|last| fits(last, &knot)) && fits(&knot, &high) {
            out.push(knot);
        }
    }
    out.push(high);
    out
}

/// Where a place of the part is on the page. None without a place that is sure.
pub fn between(knots: &Knots, at: f64, scale: f64) -> Option<f64> {
    let (first, last) = (knots.first()?, knots.last()?);
    let sign = if last[1] < first[1] { -scale } else { scale };
    if at <= first[0] || at >= last[0] {
        let end = if at <= first[0] { first } else { last };
        return Some(end[1] + (at - end[0]) * sign);
    }
    let two = knots.windows(2).find(|w| at <= w[1][0])?;
    let share = (at - two[0][0]) / (two[1][0] - two[0][0]);
    Some(two[0][1] + (two[1][1] - two[0][1]) * share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_between_two_sure_ones_goes_along_with_them() {
        let knots = vec![[0.0, 100.0], [10.0, 121.0], [20.0, 140.0]];
        let places = [
            (0.0, 100.0),
            (5.0, 110.5),
            (15.0, 130.5),
            (-1.0, 98.0),
            (21.0, 142.0),
        ];
        for (mm, points) in places {
            assert!(
                near(between(&knots, mm, 2.0).unwrap(), points, 1e-9),
                "{mm}"
            );
        }
        // The page's y goes down.
        let down = vec![[0.0, 140.0], [20.0, 100.0]];
        assert_eq!(between(&down, 5.0, 2.0), Some(130.0));
        assert_eq!(between(&down, 21.0, 2.0), Some(98.0));
        assert_eq!(between(&Vec::new(), 1.0, 2.0), None);
    }

    #[test]
    fn a_mark_farther_than_rounding_explains_moves_nothing() {
        let (ends, one) = ([[0.0, 100.0], [20.0, 140.0]], vec![[10.0, 123.0]]);
        assert_eq!(in_order(ends, one.clone(), 2.0, 0, 0.5), ends);
        assert_eq!(in_order(ends, one, 2.0, 0, 3.0).len(), 3);
    }
}
