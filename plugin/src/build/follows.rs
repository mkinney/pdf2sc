//! Places that have no size of their own and follow from what else the sheet says: a length with a count holds for the equal
//! one beside it (#91), CENTERED puts a slot about the middle of its view (#92), and a round at the outer end of the part
//! has its middle one radius from there (#93). Each is used only where a place lacks a size, and told. When the sheet does
//! not say it in one way, the place stays a question that names the word or the count. When the drawing contradicts a word or
//! a count, that is a question too, also where nothing lacks a size; what cannot be checked is told.
//! Provenance: original code; plane geometry. The lines of the page only say which places are meant, never how far apart.

use super::diagonal::aslant;
use super::equal::equal;
use super::heard;
use super::middle_line::from_middle_lines;
use super::num::Num;
use super::outer::Loop;
use super::page::{Arc, View, near};
use super::places::Solver;
use super::sides::runs;
use super::{Given, Res, Stop, stop};
use crate::assume::AS_DRAWN;
use crate::file::Kind;
use std::collections::BTreeMap;

pub const COUNT: &str = "a size that counts more or fewer equal places than the view shows";
/// The words of a place without a size stand in it, because that is what it is.
pub const WHICH: &str =
    "a place without a size, and a count that does not show which places it is for";
pub const EITHER: &str =
    "a count that fits the equal ribs or gaps, and also the equal straight sides of the outline";
pub const MIDDLE: &str =
    "a size that is CENTERED, and the drawing does not show about which middle";

/// Points: two lengths on the page that are equal, also when the places of the file are rounded.
pub const EQUAL: f64 = 0.3;
/// Points: how far the middle of something centered may be from that of its view.
const EVEN: f64 = 0.2;
/// Points: just beside a line.
pub const BESIDE: f64 = 0.5;
/// mm: what the numbers of a sheet are rounded.
const SLIP: f64 = 0.03;

/// The length, its view, the paper's way that it runs along, and its two ends there from low to high.
pub struct Long {
    pub view: usize,
    pub k: usize,
    pub ends: [f64; 2],
}

pub fn long(solver: &Solver, given: &Given) -> Option<Long> {
    let (Kind::Length, &[p, q]) = (given.kind, given.points.as_slice()) else {
        return None;
    };
    if aslant(given).is_some() {
        return None;
    }
    let k = usize::from(!near(p[1], q[1], EQUAL));
    Some(Long {
        view: solver.view_of(p, q, k)?,
        k,
        ends: [p[k].min(q[k]), p[k].max(q[k])],
    })
}

/// From where to where a view goes along the paper's k.
pub fn reach(v: &View, k: usize) -> [f64; 2] {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

/// The question about a count when the view shows `n` equal places.
pub fn miscounted(s: &Given, v: &View, n: usize) -> Stop {
    let about = format!("{}: {} times, and {n} in {}", s.name(), s.count, v.called());
    stop(COUNT, &about)
}

/// Leaves the reason at each of these places that has no size.
fn doubt(solver: &mut Solver, view: usize, k: usize, ends: [f64; 2], why: &Stop) {
    for e in ends {
        if solver.place(view, k, e).is_err() {
            let (axis, along) = solver.on(view, k, e);
            solver.doubts.push((axis, along, why.clone()));
        }
    }
}

/// Says it once, also when it is found again.
pub fn tell(told: &mut Vec<String>, text: String) {
    if !told.contains(&text) {
        told.push(text);
    }
}

/// So far from the low end of the page to the high one, with the sign of the axis.
pub fn step(solver: &mut Solver, view: usize, k: usize, [a, b]: [f64; 2], by: &Num) {
    let (axis, from) = solver.on(view, k, a);
    let (_, to) = solver.on(view, k, b);
    let sign = runs(solver.views[view].role)[k].1;
    for at in [from, to] {
        solver.join_round(axis, at);
    }
    solver.step(axis, from, to, by.times(sign));
}

fn off_middle(v: &View, s: &Given) -> Stop {
    let word = s.centered.as_deref().unwrap_or_default();
    let about = format!("\"{word}\" beside {} in {}", s.name(), v.called());
    stop(MIDDLE, &about)
}

/// The two ends of something that is CENTERED have to be drawn evenly about the middle of the view, whether or not the word
/// is needed for a place.
pub fn even(v: &View, s: &Given, k: usize, ends: [f64; 2]) -> Res<()> {
    let whole = reach(v, k);
    if near((ends[0] + ends[1]) / 2.0, (whole[0] + whole[1]) / 2.0, EVEN) {
        return Ok(());
    }
    Err(off_middle(v, s))
}

/// On a turned part no place follows from a word or a count. A word that the drawing contradicts is a question there too, and
/// how many times something is there is told, because nothing checks it.
pub fn on_a_turned_part(solver: &Solver) -> Res<Vec<String>> {
    for s in solver.sizes.iter().filter(|s| s.centered.is_some()) {
        if let Some(Long { view, k, ends }) = long(solver, s) {
            even(&solver.views[view], s, k, ends)?;
        }
    }
    let many = solver.sizes.iter().filter(|s| s.count > 1);
    let told = many.map(|s| {
        let what = "that is not checked on a turned part, which goes by the size at each place";
        format!("that {} is there {} times: {what}", s.name(), s.count)
    });
    Ok(told.collect())
}

fn centered(solver: &mut Solver, told: &mut Vec<String>) -> Res<()> {
    let sizes = solver.sizes;
    for s in sizes.iter().filter(|s| s.centered.is_some()) {
        let Some(Long { view, k, ends }) = long(solver, s) else {
            continue;
        };
        let v = &solver.views[view];
        let whole = reach(v, k);
        even(v, s, k, ends)?;
        let place = |at: f64| solver.place(view, k, at).map(|p| p.1);
        let total = place(whole[1]).and_then(|b| Ok(b.sub(&place(whole[0])?)));
        let Ok(total) = total else {
            let why = off_middle(v, s);
            doubt(solver, view, k, ends, &why);
            continue;
        };
        if let (Ok(a), Ok(b), Ok(low), Ok(high)) = (
            place(ends[0]),
            place(ends[1]),
            place(whole[0]),
            place(whole[1]),
        ) {
            // The word is not needed; but it must not say something else.
            let off = a.add(&b).sub(&low).sub(&high).times(0.5);
            if off.value.abs() > SLIP {
                return Err(super::apart::apart(&off));
            }
            continue;
        }
        let total = total.times(runs(v.role)[k].1);
        let beside = total.sub(&s.num()).times(0.5);
        let text = format!(
            "{} is CENTERED: it lies evenly about the middle of {}",
            s.name(),
            v.called()
        );
        tell(told, text);
        step(solver, view, k, [whole[0], ends[0]], &beside);
        solver.solve()?;
    }
    for (view, round) in solver.radii.clone() {
        let s = &sizes[round.given];
        if s.centered.is_some() {
            in_the_middle(solver, told, view, s, &round.arc)?;
        }
    }
    Ok(())
}

/// A hole that is CENTERED: its middle is that of its view, from left to right and up and down. A round that is no whole circle
/// stands at an edge: the word is for each way in which it is drawn in the middle, and there has to be one.
fn in_the_middle(
    solver: &mut Solver,
    told: &mut Vec<String>,
    view: usize,
    s: &Given,
    round: &Arc,
) -> Res<()> {
    let ways = (0..2).map(|k| even(&solver.views[view], s, k, [round.centre[k]; 2]));
    let ways: Vec<Res<()>> = ways.collect();
    if round.whole() || ways.iter().all(Result::is_err) {
        ways.iter().cloned().collect::<Res<()>>()?;
    }
    for (k, at) in round.centre.into_iter().enumerate() {
        if ways[k].is_err() {
            continue;
        }
        let v = &solver.views[view];
        let whole = reach(v, k);
        let place = |at: f64| solver.place(view, k, at).map(|p| p.1);
        let ends = place(whole[0]).and_then(|low| Ok([low, place(whole[1])?]));
        let [low, high] = match ends {
            Ok(ends) => ends,
            Err(lacks) => {
                // Without a word on the drawing nothing is unclear about the middle: a size for the whole view is missing.
                let taken = s.centered.as_deref() == Some(AS_DRAWN);
                let why = if taken { lacks } else { off_middle(v, s) };
                doubt(solver, view, k, [at; 2], &why);
                continue;
            }
        };
        let half = high.sub(&low).times(0.5);
        if let Ok(is) = place(at) {
            let off = is.sub(&low).sub(&half);
            if off.value.abs() > SLIP {
                return Err(super::apart::apart(&off));
            }
            continue;
        }
        let text = if round.whole() {
            told_middle(s, v)
        } else {
            let way = ["from left to right", "up and down"][k];
            let (name, view) = (s.name(), v.called());
            format!("{name} is CENTERED: its middle is that of {view}, {way}")
        };
        tell(told, text);
        let half = half.times(runs(v.role)[k].1);
        step(solver, view, k, [whole[0], at], &half);
        solver.solve()?;
    }
    Ok(())
}

/// What is told about a hole whose middle is that of its view.
fn told_middle(s: &Given, v: &View) -> String {
    let (name, view) = (s.name(), v.called());
    if s.centered.as_deref() == Some(AS_DRAWN) {
        return format!("{name} is drawn in the middle of {view}, and no text says where it is");
    }
    format!("{name} is CENTERED: its middle is that of {view}")
}

/// Comes back with the counts that say nothing to the builder.
fn counted(solver: &mut Solver, loops: &[Loop], told: &mut Vec<String>) -> Res<Vec<String>> {
    let sizes = solver.sizes;
    let mut unclear = Vec::new();
    // The counts that can mean any place of a view along the paper's k.
    let mut which: BTreeMap<(usize, usize), Vec<String>> = BTreeMap::new();
    for s in sizes.iter().filter(|s| s.count > 1) {
        let Some(Long { view, k, ends }) = long(solver, s) else {
            continue;
        };
        let v = &solver.views[view];
        let Some(equal) = equal(v, &loops[view], (k, ends), s.count as usize) else {
            let here: &mut Vec<String> = which.entry((view, k)).or_default();
            here.push(format!("{} {} times", s.name(), s.count));
            unclear.push(format!(
                "that {} is there {} times: {} does not show where, and each place goes by its own size",
                s.name(),
                s.count,
                v.called()
            ));
            continue;
        };
        let equal = equal.map_err(|n| miscounted(s, v, n))?;
        // With one end known the other one follows; with none it stays without a size.
        let mut open = Vec::new();
        for e in equal.places {
            match e.map(|at| solver.place(view, k, at)) {
                [Ok((_, a)), Ok((_, b))] => {
                    // It has its size already, which must not be another one.
                    let off = b.sub(&a).times(runs(v.role)[k].1).sub(&s.num());
                    if off.value.abs() > SLIP {
                        return Err(super::apart::apart(&off));
                    }
                }
                [Err(_), Err(_)] => {}
                _ => open.push(e),
            }
        }
        if open.is_empty() {
            continue;
        }
        if equal.either {
            let about = format!("{} {} times in {}", s.name(), s.count, v.called());
            return Err(stop(EITHER, &about));
        }
        let text = format!(
            "{} counts for {} equal {} of {}, because {}X stands beside it",
            s.name(),
            s.count,
            equal.what,
            v.called(),
            s.count
        );
        tell(told, text);
        for e in open {
            step(solver, view, k, e, &s.num());
        }
        solver.solve()?;
    }
    for ((view, k), counts) in which {
        let v = &solver.views[view];
        let about = format!("{} in {}", counts.join(", "), v.called());
        let mut places: Vec<f64> = v.lines.iter().flat_map(|l| [l.0[k], l.1[k]]).collect();
        places.sort_by(f64::total_cmp);
        places.dedup_by(|a, b| near(*a, *b, EQUAL));
        for at in places {
            doubt(solver, view, k, [at; 2], &stop(WHICH, &about));
        }
    }
    Ok(unclear)
}

/// A round whose outermost place is the outer end of the part.
fn at_the_end(solver: &mut Solver, told: &mut Vec<String>) -> Res<()> {
    for i in 0..solver.radii.len() {
        let (view, round) = solver.radii[i].clone();
        let (v, c) = (&solver.views[view], round.arc);
        if c.whole() {
            continue;
        }
        for (k, sign) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)] {
            let end = reach(v, k)[usize::from(sign > 0.0)];
            let top = c.centre[k] + sign * c.radius;
            let touches = near(top, end, EQUAL)
                && c.extremes()
                    .iter()
                    .any(|p| near(p[k], top, 0.01) && near(p[1 - k], c.centre[1 - k], 0.01));
            // With a flat place at the same height nobody knows which of the two the size is for.
            let flat = v.lines.iter().flat_map(|l| [l.0, l.1]);
            let alone = flat.into_iter().all(|p| !near(p[k], end, BESIDE));
            let (axis, middle) = solver.on(view, k, c.centre[k]);
            let (_, outer) = solver.on(view, k, end);
            if !touches
                || !alone
                || solver.known(axis, middle).is_some()
                || solver.known(axis, outer).is_none()
            {
                continue;
            }
            let text = format!(
                "the middle of the round in {} lies one radius, {}, from the outer end of the part that it touches",
                v.called(),
                round.radius.text()
            );
            tell(told, text);
            let way = if middle > outer { 1.0 } else { -1.0 };
            solver.step(axis, outer, middle, round.radius.times(way));
            solver.solve()?;
        }
    }
    Ok(())
}

/// Finds the places that follow. `cut`: a view is a section. In what comes back stands how, and which counts say nothing to the builder.
pub fn follow(solver: &mut Solver, loops: &[Loop], cut: bool) -> Res<(Vec<String>, Vec<String>)> {
    let mut told = std::mem::take(&mut solver.taken);
    let mut open = None;
    loop {
        // One of them can give the other what it needs. Each time a new place has to be reached, so this comes to an end.
        let before = solver.reached();
        solver.doubts.clear();
        centered(solver, &mut told)?;
        let unclear = counted(solver, loops, &mut told)?;
        at_the_end(solver, &mut told)?;
        if solver.reached() > before {
            continue;
        }
        // The numbers give no more places. What the middle lines add is compared with the lengths for reference.
        let open = open.get_or_insert_with(|| heard::open(solver));
        from_middle_lines(solver, cut, &mut told)?;
        if solver.reached() <= before {
            heard::agree(solver, std::mem::take(open))?;
            return Ok((told, unclear));
        }
    }
}
