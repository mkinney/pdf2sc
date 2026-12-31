//! A trial of #319, no decision: may the own line of a size speak for its number? Only where the scale of its view comes from two or
//! more other sizes that agree and that nobody doubts, where the line fits the number and is clearly off for each near reading of it,
//! and where neither the number was taken from the line nor the line picked by the number. It says nothing about any other doubt.
//! **It has failed**: README.md, "A trial", says where a wrong number passes.
//! Provenance: original code. The rule is that of the comment on #319 that asks for this trial; school arithmetic.

use crate::compare::Fine;
use crate::geo::P2;
use crate::given::{Cut, Given, Kind, Place, Size};
use crate::near::near;
use crate::verdict::Verdict;
use pdf2sc_sheet::Reason;

/// Points: as exact as a sheet counts at least, and where fewer than three others say how exact it is (exact.rs).
const GRAIN: f64 = 0.012;
const UNKNOWN: f64 = 0.2;
/// Points: two places closer than this are one, and two sizes at it are one witness.
const ONE: f64 = 0.5;
/// So many times farther off than the sheet is exact, a near reading is clearly another one.
const CLEARLY: f64 = 2.0;

/// What is known about the sizes beside the check, each by its number.
pub struct Known<'a> {
    /// Somebody asks something about it.
    pub is_doubted: &'a dyn Fn(usize) -> bool,
    /// Its number was taken from its line, or its line was picked because the number fits it.
    pub is_by_fit: &'a dyn Fn(usize) -> bool,
}

/// How long its line is, in points, and the two places that it measures.
fn line(size: &Size) -> Option<(f64, [P2; 2])> {
    match (size.place, size.kind) {
        (Place::Between { from, to, line }, _) => {
            let [dx, dy] = [0, 1].map(|k| (line[1][k] - line[0][k]).abs());
            let long = if dy <= 0.02 * dx {
                (to[0] - from[0]).abs()
            } else if dx <= 0.02 * dy {
                (to[1] - from[1]).abs()
            } else {
                (to[0] - from[0]).hypot(to[1] - from[1])
            };
            Some((long, [from, to]))
        }
        (Place::Round { middle, radius }, Kind::Diameter | Kind::Radius) => {
            let times = if size.kind == Kind::Diameter {
                2.0
            } else {
                1.0
            };
            Some((times * radius, [middle, [middle[0] + radius, middle[1]]]))
        }
        _ => None,
    }
}

/// Two sizes that measure one thing: along one way of the page they have the same ends.
fn is_same(a: &[P2; 2], b: &[P2; 2]) -> bool {
    let along = |p: &[P2; 2], k: usize| {
        let ends = [p[0][k], p[1][k]];
        [ends[0].min(ends[1]), ends[0].max(ends[1])]
    };
    let one = |k: usize| {
        let (a, b) = (along(a, k), along(b, k));
        a[1] - a[0] > ONE && (0..2).all(|i| (a[i] - b[i]).abs() < ONE)
    };
    one(0) || one(1)
}

fn middle_one(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// Why its own line proves the number of this size. None: it does not.
pub fn own_line(
    given: &Given,
    verdict: &Verdict,
    size: usize,
    known: &Known,
    fine: &Fine,
) -> Option<Reason> {
    let its = given.sizes.get(size)?;
    let look = given.views.get(its.view)?;
    if its.not_to_scale || (known.is_by_fit)(size) || matches!(look.cut, Cut::Broken { .. }) {
        return None;
    }
    let (value, (long, ends)) = (its.value?, line(its)?);
    let mut with: Vec<(usize, f64, f64, [P2; 2])> = Vec::new();
    for (n, other) in given.sizes.iter().enumerate() {
        let is_one = n != size && other.view == its.view && !other.not_to_scale;
        if !is_one || (known.is_doubted)(n) || (known.is_by_fit)(n) || verdict.marked_at(n) {
            continue;
        }
        let (Some(says), Some((far, at))) = (other.value.filter(|v| *v > 0.0), line(other)) else {
            continue;
        };
        if !is_same(&at, &ends) && with.iter().all(|w| !is_same(&w.3, &at)) {
            with.push((n, says, far, at));
        }
    }
    if with.len() < 2 {
        return None;
    }
    // The scale from the others alone, in points for one unit.
    let sum = |of: fn(f64, f64) -> f64| with.iter().map(|w| of(w.1, w.2)).sum::<f64>();
    let scale = sum(|says, far| says * far) / sum(|says, _| says * says);
    let off = |says: f64, far: f64| (far - says * scale).abs();
    let own = if with.len() < 3 {
        UNKNOWN
    } else {
        GRAIN.max(4.0 * middle_one(with.iter().map(|w| off(w.1, w.2)).collect()))
    };
    let exact = verdict.exact.max(own);
    let bulge = |size: &Size, far: f64| match size.place {
        Place::Round { .. } => fine.round * far,
        _ => 0.0,
    };
    // All of them agree, or none of them says the scale.
    if with
        .iter()
        .any(|w| off(w.1, w.2) > exact + bulge(&given.sizes[w.0], w.2))
    {
        return None;
    }
    // A short line says the scale less exactly than a long one needs it.
    let longest = with.iter().map(|w| w.2).fold(0.0, f64::max);
    let slack = exact * (1.0 + long / longest) + bulge(its, long);
    let is_clear = |other: &f64| off(*other, long) > CLEARLY * slack;
    if off(value, long) > slack || !near(value, its.step)?.iter().all(is_clear) {
        return None;
    }
    let others: Vec<&str> = with
        .iter()
        .map(|w| given.sizes[w.0].words.as_str())
        .collect();
    Reason::new(&format!(
        "its own line is as long as this number, and clearly not as long as a near one, at the scale of the sizes {}",
        others.join(", ")
    ))
}
