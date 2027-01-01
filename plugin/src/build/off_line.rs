//! On a sheet where a place goes by a middle line (#383), a length whose number is not as long as its line says "check this". The
//! second check of the importer (slices/11-check/src/exact.rs) names such a number on every sheet. The web page and the panel do not
//! run it, and the slack of `sane.rs` is wider, so for these sheets the builder itself says it. The scale that judges a length is
//! worked out without that length (#443, #621): else a wrong number, most of all the longest, pulls the scale to itself. The part is
//! not changed.
//! Provenance: original code; plane geometry and least squares. The margins are those of `exact.rs`.

use super::not_to_scale::{no_witness, sizes};
use super::open_notes::CHECK_THESE;
use super::page::{MARK_OFF, near};
use super::plan::Plan;
use super::sane::rounded;
use super::sheet::{Length, Sheet};
use crate::assume::is_measured;
use crate::file::{File, Unit};
use crate::measure::tidy;

/// Behind the name of the size.
pub const OFF_ITS_LINE: &str = "does not fit its line, which is";
pub const NO_OTHER: &str = "has no other length beside it that says the scale";
/// Points: what the places of a file are off by as they are written, and the slack where only one other length says the scale.
const GRAIN: f64 = 0.012;
const UNKNOWN: f64 = 0.2;
/// Share by which sizes that agree on a scale may differ in it, as after rounding.
const AS_ROUNDED: f64 = 0.02;
/// Share by which the scale of the file may differ from theirs.
const THE_SAME: f64 = 0.002;

/// What the most of some lengths say, each with its mm for a point and how many points long it is.
struct Most {
    /// The middle one, a long one counting for more: rounding shows least there, and one wrong size does not move it.
    middle: f64,
    /// All that agree with it say it more exactly than one that is rounded.
    mean: f64,
    /// How many of them agree.
    agree: usize,
}

fn most(mut long: Vec<(f64, f64)>) -> Option<Most> {
    long.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = long.iter().map(|l| l.1).sum::<f64>() / 2.0;
    let mut sum = 0.0;
    let middle = long.iter().find(|l| {
        sum += l.1;
        sum >= half
    });
    let middle = middle?.0;
    let agree = long.iter().filter(|l| fits(l.0, middle, AS_ROUNDED));
    let agree: Vec<_> = agree.collect();
    let squares = |of: fn(f64) -> f64| agree.iter().map(|(k, p)| of(*k) * p * p).sum::<f64>();
    Some(Most {
        middle,
        mean: squares(|k| k) / squares(|_| 1.0),
        agree: agree.len(),
    })
}

fn fits(k: f64, middle: f64, share: f64) -> bool {
    (k / middle - 1.0).abs() < share
}

/// How many mm of the part a point of the page is. The file has it from one size, and that one can have been corrected since: where
/// most lengths agree on another one, that one counts. None of it comes from the part. The lengths are those of the drawing: two from
/// one middle line are compared as one, and a wrong number would count twice there.
pub fn agreed(sheet: &Sheet, by: f64) -> f64 {
    let long = sheet
        .lengths()
        .map(|(_, mm, _, [a, b])| ((a - b).abs(), mm));
    let long = long.filter(|(points, _)| *points > 1.0);
    let long: Vec<(f64, f64)> = long.map(|(points, mm)| (mm / points, points)).collect();
    let all = long.len();
    match most(long) {
        Some(m) if !fits(by, m.middle, THE_SAME) && m.agree > 1 && 2 * m.agree > all => m.mean,
        _ => by,
    }
}

/// Where the lines of this view end and its rounds have their middles, along the paper's k.
fn places(sheet: &Sheet, view: usize, k: usize) -> Vec<f64> {
    let shown = &sheet.views[view];
    let parts = [&shown.seen, &shown.hidden];
    let ends = parts.iter().flat_map(|all| &all.lines);
    let ends = ends.flat_map(|l| [l.0[k], l.1[k]]);
    let middles = parts.iter().flat_map(|all| &all.arcs).map(|c| c.centre[k]);
    ends.chain(middles).collect()
}

/// Whether a length ends at a middle line of the outline where the part has nothing (middle_line.rs).
pub fn from_the_middle(sheet: &Sheet, view: usize, k: usize, ends: [f64; 2]) -> bool {
    let bounds = sheet.views[view].bounds;
    let middle = (bounds[k] + bounds[k + 2]) / 2.0;
    let at = |e: f64| near(e, middle, MARK_OFF);
    let is_empty = || !places(sheet, view, k).into_iter().any(at);
    sheet.evens.contains(&(view, k)) && ends.into_iter().any(at) && is_empty()
}

/// How long the line of a length is, in points. A mark names a line or the middle of a round, and that one is more exact.
fn line_of(sheet: &Sheet, (_, _, k, ends): &Length) -> f64 {
    let views = 0..sheet.views.len();
    let all: Vec<f64> = views.flat_map(|v| places(sheet, v, *k)).collect();
    let [a, b] = ends.map(|e| {
        let here = all.iter().copied().filter(|at| near(*at, e, MARK_OFF));
        let nearest = here.min_by(|p, q| (p - e).abs().total_cmp(&(q - e).abs()));
        nearest.unwrap_or(e)
    });
    (a - b).abs()
}

/// mm: half of the last digit that stands there, as `last_digit` of the check has it.
fn half(file: &File, i: usize) -> f64 {
    let decimals = rounded(file, i);
    if decimals > 0.0 {
        return decimals;
    }
    let text = file.dimensions[i].text.as_deref().unwrap_or_default();
    let under = text.split_once('/').and_then(|(_, under)| {
        let digits = under.split(|c: char| !c.is_ascii_digit()).next()?;
        digits.parse::<f64>().ok().filter(|n| *n > 0.0)
    });
    0.5 * file.drawing.unit.map_or(1.0, Unit::factor) / under.unwrap_or(1.0)
}

/// A length with how long its line is, in points.
type Held = (Length, f64);

/// How far a length is from its line by the scale of the others alone, as a share of what it may be off, and how long its line is then
/// in mm. None: there is no other.
fn judged(file: &File, all: &[Held], (one, long): &Held) -> Option<(f64, f64)> {
    let others: Vec<&Held> = all.iter().filter(|o| o.0.0 != one.0 && o.1 > 1.0).collect();
    let by = most(others.iter().map(|(l, p)| (l.1 / p, *p)).collect())?.mean;
    let far = |l: &Length, long: f64| (long - l.1 / by).abs();
    let mut off: Vec<f64> = others.iter().map(|(l, p)| far(l, *p)).collect();
    off.sort_by(f64::total_cmp);
    let larger = file.drawing.larger.unwrap_or(1.0);
    let exact = match off.len() {
        0..2 => UNKNOWN * larger,
        n => (GRAIN * larger).max(4.0 * off[n / 2]),
    };
    // The others are as little exact themselves, and a length that is longer than all of them has more of that.
    let reach = others.iter().map(|o| o.1 * o.1).sum::<f64>().sqrt();
    let digit = half(file, one.0) / by + GRAIN * larger;
    let may = (exact * (1.0 + long / reach)).max(digit);
    Some((far(one, *long) / may, long * by))
}

/// The lengths whose number their line does not say, each with how long the line is in mm; None: nothing else on the sheet says it.
fn off(file: &File, plan: &Plan) -> Vec<(usize, Option<f64>)> {
    let sheet = &plan.sheet;
    if sheet.evens.is_empty() || no_witness(file).is_some() {
        return Vec::new();
    }
    let by_the_line = |(size, _, k, ends): Length| {
        let at_line = |v: usize| from_the_middle(sheet, v, k, ends);
        plan.even.contains(&size) || (0..sheet.views.len()).any(at_line)
    };
    if !sheet.lengths().any(by_the_line) {
        return Vec::new();
    }
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let not_to_scale = sizes(file);
    // Only the number that stands there: one that shares what its chain lacks is another one.
    let is_written = |l: &Length| {
        let its = file.dimensions.get(l.0).filter(|d| !is_measured(d));
        let value = its.and_then(|d| d.value);
        value.is_some_and(|v| near(v * factor, l.1, 1e-6)) && !not_to_scale.contains(&l.0)
    };
    let all = sheet.lengths().filter(is_written);
    let mut all: Vec<Held> = all.map(|l| (l, line_of(sheet, &l))).collect();
    let mut out = Vec::new();
    // The worst one first. It says nothing about the others any more, so that no right number is blamed for it.
    loop {
        let each = all.iter().map(|one| (one.0.0, judged(file, &all, one)));
        let share = |j: &Option<(f64, f64)>| j.map_or(f64::INFINITY, |j| j.0);
        let worst = each.max_by(|a, b| share(&a.1).total_cmp(&share(&b.1)));
        let Some((size, its)) = worst.filter(|w| share(&w.1) > 1.0) else {
            return out;
        };
        out.push((size, its.map(|j| j.1)));
        all.retain(|one| one.0.0 != size);
    }
}

/// The plan, and "check this" at each of these sizes: in the importer and on the page by `rounded`, in the panel by `assumed`.
pub fn held_to_its_line(file: &File, mut plan: Plan) -> Plan {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    for (i, mm) in off(file, &plan) {
        let why = mm.map_or(NO_OTHER.to_string(), |mm| {
            let digit = 2.0 * half(file, i);
            let long = tidy((mm / digit).round() * digit / unit.factor(), 4);
            format!("{OFF_ITS_LINE} {long} {} long", unit.sign())
        });
        plan.assumed
            .push(format!("{CHECK_THESE}{{{i}}}, because it {why}"));
        plan.rounded
            .push((i, format!("{{{i}}} {why}: check the number")));
    }
    plan
}
