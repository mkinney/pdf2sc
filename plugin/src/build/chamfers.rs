//! A note about a chamfer, `2 X 45°`, `C2` or `2 X 2` (#104): it gives both lengths of the slanted edges that are drawn that
//! large. How many it is for has to fit what the views show; another angle and other words stay a note.
//! Provenance: original code; plane geometry.

use super::chamfer_note::{Said, note};
use super::lack::Open;
use super::mouths::{Mouth, Rims, Slant, plain, rims};
use super::num::Num;
use super::page::{Line, View, near};
use super::places::Solver;
use super::sinks::Sink;
use super::{Given, Res, stop};
use crate::file::{File, Kind};
use std::collections::BTreeSet;

pub const OTHER_COUNT: &str =
    "a note about a chamfer that counts more or fewer edges than the views show";

pub const LONG_OR_MANY: &str =
    "a note about a chamfer that says how long it is or how many there are";

/// Points: how much longer or shorter than its size a leg may be drawn.
const OFF: f64 = 0.3;
/// Points: a shorter leg is too small to tell its two ends apart.
const SMALL: f64 = 1.0;

/// A slanted edge that is one of the chamfer of this size.
#[derive(Clone)]
pub struct Edge {
    pub view: usize,
    pub line: Line,
    pub leg: Num,
}

#[derive(Default)]
pub struct Chamfers {
    pub sizes: Vec<Given>,
    pub said: Vec<(usize, Said)>,
    pub edges: Vec<Edge>,
    /// Those around the mouth of a hole. The views are without them now.
    pub rims: Vec<Rims>,
    pub mouths: Vec<Mouth>,
    pub told: Vec<String>,
    /// The countersinks, which the views are without as well.
    pub sinks: Vec<Sink>,
}

/// The edges at half a right angle, with the length of a leg in points. `side`: the side view of a turned part, whose lower
/// half shows each edge once more.
fn slanted(views: &[View], side: Option<usize>) -> Vec<Slant> {
    let mut out = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let middle = (v.y0 + v.y1) / 2.0;
        for (a, b) in &v.lines {
            let legs = [0, 1].map(|k| (a[k] - b[k]).abs());
            let half = side.is_none_or(|s| s == i && a[1].max(b[1]) < middle);
            if half && legs[0] > SMALL && near(legs[0], legs[1], OFF) {
                out.push((i, (*a, *b), (legs[0] + legs[1]) / 2.0));
            }
        }
    }
    out
}

/// What the notes about chamfers give. `scale`: how many mm of the part a point of the page is; it only says which edges are
/// meant.
pub fn chamfers(
    file: &File,
    skip: &BTreeSet<usize>,
    views: &mut [View],
    side: Option<usize>,
    scale: Option<f64>,
) -> Res<Chamfers> {
    let mut out = Chamfers::default();
    let (Some(scale), Some(unit)) = (scale, file.drawing.unit) else {
        return Ok(out);
    };
    let slanted = slanted(views, side);
    let around = match side {
        Some(_) => Vec::new(),
        None => rims(views, &slanted),
    };
    let mut taken: Vec<(usize, usize)> = Vec::new();
    let all = file.dimensions.iter().enumerate();
    let all = all.filter(|(size, _)| !skip.contains(size));
    let mut notes: Vec<_> = all
        .filter_map(|(size, d)| Some((size, d, note(d)?)))
        .collect();
    // What can be something else comes last: it gives only what no other note gives.
    notes.sort_by_key(|(_, _, note)| note.pair);
    let alike = |note: &Said| notes.iter().filter(|n| n.2.is_same(note)).count();
    let alike: Vec<usize> = notes.iter().map(|n| alike(&n.2)).collect();
    for ((size, d, note), alike) in notes.into_iter().zip(alike) {
        let leg = note.value * unit.factor();
        let mine = |i: &usize| near(slanted[*i].2, leg / scale, OFF);
        let mine: Vec<usize> = (0..slanted.len()).filter(mine).collect();
        if mine.is_empty() {
            continue; // It stays a note, and an edge without a size stays a question.
        }
        // Two slanted edges of a section are one around the mouth of a hole, and the view of the holes says how many.
        let (round, mine): (Vec<usize>, Vec<usize>) =
            (mine.into_iter()).partition(|i| around.iter().any(|r| r.has(*i)));
        let own = around.iter().filter(|r| round.iter().any(|i| r.has(*i)));
        let own: Vec<Rims> = own.cloned().collect();
        let holes: usize = own.iter().map(|r| r.centres.len()).sum();
        let many = mine.len() + holes;
        let field = d.count as u32;
        // So many notes say this size, each for one edge as far as anybody knows.
        let notes = if field == 1 { alike } else { 0 };
        let count = note.count.unwrap_or(field);
        let clear = field == 1 || field == count;
        let fits = clear && (note.typical && count == 1 || count as usize == many || notes == many);
        let is = |i: &usize| mine.contains(i) || round.contains(i);
        let other = taken.iter().find(|t| is(&t.0));
        if note.pair && (other.is_some() || !fits && !note.either) {
            continue;
        }
        let name = format!("{{{size}}}");
        if !d.confirmed {
            return Err(stop("a size that nobody has confirmed", &name));
        }
        if note.either {
            return Err(stop(LONG_OR_MANY, &name));
        }
        let first = other.and_then(|o| out.said.iter().find(|s| s.0 == o.1));
        if let Some((other, _)) = first.filter(|s| notes > 0 && s.1.is_same(&note)) {
            out.told
                .push(format!("{name} says the same as {{{other}}}"));
            out.sizes.push(Given {
                value: leg,
                ..Given::new(size, Kind::Length)
            });
            out.said.push((size, note));
            continue;
        }
        if let Some((_, other)) = other {
            let both = format!("{{{other}}} and {name}");
            return Err(stop("two notes about one chamfer", &both));
        }
        if !fits {
            let count = notes.max(count as usize);
            let about = format!("{name}: {count}, and the views show {many}");
            let mut why = stop(OTHER_COUNT, &about);
            if (1..many).contains(&notes) {
                let its = mine.iter().chain(&round).map(|i| slanted[*i].0);
                let views: BTreeSet<usize> = its.collect();
                let views = views.into_iter().collect();
                why.open = Some(Box::new(Open::Chamfers { size, many, views }));
            }
            return Err(why);
        }
        match mine.len() {
            0 => {}
            1 => out.told.push(format!(
                "{name} is both lengths of the one slanted edge that is drawn this large"
            )),
            n => out.told.push(format!(
                "{name} counts for the {n} slanted edges that are drawn this large"
            )),
        }
        if holes > 0 {
            let what = match holes {
                1 => "the mouth of the one hole".to_string(),
                n => format!("the mouths of the {n} holes"),
            };
            out.told.push(format!(
                "{name} is both lengths of the chamfer around {what} that is drawn with one this large"
            ));
        }
        let leg = Num::size(size, leg);
        out.mouths.extend(own.iter().flat_map(|r| r.mouths(&leg)));
        out.rims.extend(own);
        taken.extend(round.into_iter().map(|i| (i, size)));
        for i in mine {
            taken.push((i, size));
            out.edges.push(Edge {
                view: slanted[i].0,
                line: slanted[i].1,
                leg: leg.clone(),
            });
        }
        out.sizes.push(Given {
            value: leg.value,
            ..Given::new(size, Kind::Length)
        });
        out.said.push((size, note));
    }
    plain(views, &out.rims, &slanted);
    Ok(out)
}

impl Edge {
    /// Tells the solver how far the two ends are apart along these of the paper's ways.
    pub fn step(&self, solver: &mut Solver, ways: &[usize]) {
        let (a, b) = self.line;
        for &k in ways {
            let (axis, from) = solver.on(self.view, k, a[k]);
            let (_, to) = solver.on(self.view, k, b[k]);
            let sign = if to > from { 1.0 } else { -1.0 };
            solver.step(axis, from, to, self.leg.times(sign));
        }
    }
}
