//! On a sheet where a place goes by a middle line (#383), a length whose number is not as long as its line says "check this". The
//! second check of the importer (slices/11-check/src/exact.rs) names such a number on every sheet. The web page and the panel do not
//! run it, and the slack of `sane.rs` is wider, so for these sheets the builder itself says it. The scale that judges a length is
//! worked out without that length (#443, #621): else a wrong number, most of all the longest, pulls the scale to itself. The part is
//! not changed. And where whole numbers count as rounded (#641), the size that lies farthest off its line says so, on every sheet.
//! Provenance: original code; plane geometry and least squares. The margins are those of `exact.rs`.

use super::not_to_scale::{no_witness, sizes};
use super::one_scale::{self, whole_too};
use super::open_notes::CHECK_THESE;
use super::page::{MARK_OFF, near};
use super::plan::Plan;
use super::sane::{by_whole, rounded};
use super::sheet::{Length, Marked, Sheet};
use super::true_scale::LIMIT;
use crate::assume::is_measured;
use crate::file::{File, Kind, Unit};
use crate::measure::tidy;

/// Behind the name of the size.
pub const OFF_ITS_LINE: &str = "does not fit its line, which is";
pub const AS_ROUNDED_ONES: &str = "fit one scale only when whole numbers count as rounded";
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

/// A size with its mm and how long its line is in points.
type Drawn = (usize, f64, f64);

/// The sizes of the part as they are written, each with its line.
fn drawn(file: &File, sheet: &Sheet) -> Vec<Drawn> {
    let lengths = sheet.lengths().map(|l| (l.0, l.1, line_of(sheet, &l)));
    let rounds = sheet.sizes.iter().filter_map(|m| match m {
        Marked::Round(size, mm, _, points) => {
            // There each round has its radius, and the drawing says most of them by their diameter.
            let is_radius = file.dimensions.get(*size)?.kind == Kind::Radius;
            let by = if is_radius { 1.0 } else { 2.0 };
            Some((*size, by * mm, by * points))
        }
        _ => None,
    });
    let not_to_scale = sizes(file);
    let is_written = |i: usize| file.dimensions.get(i).is_some_and(|d| !is_measured(d));
    let counts = |s: &Drawn| is_written(s.0) && s.2 > 1.0 && !not_to_scale.contains(&s.0);
    lengths.chain(rounds).filter(counts).collect()
}

/// The size that is farthest from its line by the scale of the others, and how long its line is in mm by that. The same number with a
/// line as long is no other one: a mistake that stands there twice would speak for itself.
fn farthest(all: &[Drawn]) -> Option<(usize, f64)> {
    let long = |(size, mm, points): &Drawn| {
        let same = |o: &Drawn| near(o.1, *mm, 1e-6) && near(o.2, *points, 2.0 * UNKNOWN);
        let others = || all.iter().filter(|o| o.0 != *size && !same(o));
        let squares = others().map(|o| o.2 * o.2).sum::<f64>();
        let by = others().map(|o| o.1 * o.2).sum::<f64>() / squares;
        (squares > 0.0).then(|| (*size, points * by, (points * by - mm).abs()))
    };
    let far = all.iter().filter_map(long);
    far.max_by(|a, b| a.2.total_cmp(&b.2)).map(|f| (f.0, f.1))
}

/// Whether the sizes of the part do not fit one scale as they are written. That is known without another look at the whole sheet.
fn need_rounding(file: &File, all: &[Drawn]) -> bool {
    let held = |&(size, mm, points): &Drawn| one_scale::Held {
        points,
        off: LIMIT,
        mm,
        half: one_scale::half(file, size),
        way: None,
    };
    whole_too(&all.iter().map(held).collect::<Vec<_>>())
}

/// The plan, and "check this" at one size when whole numbers count as rounded only because the sizes do not fit otherwise (#641): for the
/// look at the part (look_rounded.rs), or for what names a size that is off (sane.rs). The short sizes let the scale move there, so a long
/// number can be off by more than its rounding.
pub fn by_whole_numbers(file: &File, mut plan: Plan) -> Plan {
    let is_whole = |(i, half): &(usize, f64)| *half > 0.0 && rounded(file, *i) == 0.0;
    let all = drawn(file, &plan.sheet);
    let in_the_look = plan.sheet.prints.iter().any(is_whole);
    if !in_the_look && !(need_rounding(file, &all) && by_whole(file)) {
        return plan;
    }
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let far = farthest(&all);
    let Some(i) = far.map(|f| f.0).or(plan.sizes.first().copied()) else {
        return plan;
    };
    let line = far.map_or(String::new(), |(_, mm)| {
        let long = tidy(mm / unit.factor(), 1);
        let sign = unit.sign();
        format!(". {{{i}}} is the farthest off: by the others its line is {long} {sign} long")
    });
    let why = format!("sizes {AS_ROUNDED_ONES}, and one of them can be wrong{line}");
    plan.assumed
        .push(format!("{CHECK_THESE}{{{i}}}, because the {why}"));
    plan.rounded.push((i, format!("The {why}")));
    plan
}
