//! What the planner starts from: the page as it is turned, and the sizes that a part may be built from.
//! Provenance: original code; the fields are those of docs/format.md.

use super::all_through::{Note as AllThrough, is_meant, note as all_through};
use super::angles::Angles;
use super::counts::counts;
use super::deep::depth_of;
use super::flat::{is_thickness, slack};
use super::not_to_scale::without_it;
use super::num::plain;
use super::own::{Own, fit};
use super::page::{P, dist};
use super::speaks::says_not_through;
use super::thread_depth::with_depth;
use super::threads::{COUNTS, Thread, thread};
use super::{Depth, Given, Res, stop};
use crate::assume::{AS_DRAWN, is_measured};
use crate::file::{About, Dimension, Drawing, File, Kind, Unit};
use crate::general::Role;
use crate::holds::{Whole, its_fit, role, whole};
use crate::measure::tidy;
use std::collections::BTreeSet;

/// What the page writes beside a size that the drawing has only for reference.
const REFERENCE: &str = "for reference";

/// Behind how many places a size in a row from a zero is for, as the reader writes it (`as_places` in reader/src/sizes/zero_edge.rs).
const FROM_ZERO: &str = " places from the zero";

/// The words beside a length without how many places are that far from its zero: that says nothing about its line or about a hole.
fn without_places(words: &str) -> String {
    let Some((before, behind)) = words.split_once(FROM_ZERO) else {
        return words.into();
    };
    let before = before.trim_end_matches(|c: char| c.is_ascii_digit());
    format!("{before} {behind}")
}

/// Whether the words beside a size say that it is only for reference.
pub fn is_reference(words: &str) -> bool {
    let short = |w: &str| w.trim_matches(['(', ')', '.']).eq_ignore_ascii_case("ref");
    words.contains(REFERENCE) || pieces(words).any(short)
}

/// The tolerance of the size, and whether it is the general one of the drawing. Its own numbers go before a fit: they
/// are the ones that somebody measures by.
fn own(d: &Dimension, drawing: &Drawing, factor: f64) -> (Option<Own>, bool) {
    let own = match (role(d), d.tolerance) {
        (Some(Role::Reference), _) => Some(Own::Reference),
        (Some(Role::Basic), _) => Some(Own::Basic),
        (None, Some(t)) => Own::new(t, factor),
        (None, None) => its_fit(d.kind, d.words.as_deref().unwrap_or("")).map(Own::Fit),
    };
    match whole(d, drawing) {
        Some(Whole::Gives { tolerance, .. }) if own.is_none() => {
            (Own::new(tolerance, factor), true)
        }
        _ => (own, false),
    }
}

/// The one fit among the words beside a hole.
pub fn fit_beside(words: &str) -> Option<String> {
    let mut all = pieces(words).filter_map(fit);
    all.next().filter(|_| all.next().is_none())
}

pub fn pieces(words: &str) -> impl Iterator<Item = &str> {
    words.split(|c: char| c.is_whitespace() || ",;".contains(c))
}

/// What stands beside a number.
#[derive(Default)]
struct Beside {
    through: bool,
    typical: bool,
    wider: bool,
    centered: Option<String>,
    /// What the builder does not know.
    other: Option<String>,
}

/// THRU, TYP and counterbore, in any way of writing them, and what else. Only at a round the last two say something.
fn beside(words: &str, kind: Kind) -> Beside {
    let round = matches!(kind, Kind::Diameter | Kind::Radius);
    let (mut out, mut other) = (Beside::default(), Vec::new());
    let mut before = String::new();
    // Whether a size is for reference only is asked in its own place.
    let words = without_places(&words.replace(REFERENCE, " "));
    // How long its line is says nothing about the size (not_to_scale.rs).
    let words = without_it(&words).unwrap_or(words);
    let its = its_fit(kind, &words);
    let blind = says_not_through(&words, true);
    for word in pieces(&words) {
        let upper = word.trim_end_matches('.').to_uppercase();
        match upper.as_str() {
            "" | "REF" => continue,
            "THRU" | "THROUGH" if !blind => out.through = true,
            "TYP" | "TYPICAL" if round => out.typical = true,
            "COUNTERBORE" | "CBORE" | "C'BORE" | "C-BORE" if round => out.wider = true,
            "ALL" | "HOLE" | "HOLES" if matches!(before.as_str(), "THRU" | "THROUGH" | "ALL") => {}
            // How a round hole is made, or that it is one, says nothing about its shape (#301).
            "DRILL" | "DRILLED" | "REAM" | "REAMED" | "BORE" | "BORED" | "HOLE" if round => {}
            // What the role of the size says already.
            "BSC" | "BASIC" => {}
            // A fit says how far the hole may be off, and changes nothing about its shape.
            _ if its.as_deref() == Some(word) => {}
            _ => other.push(word),
        }
        before = upper;
    }
    let words = plain(&other.join(" "));
    let said = words.to_uppercase();
    let centered = matches!(
        said.as_str(),
        "CENTERED"
            | "CENTRED"
            | "CENTERED AS SHOWN"
            | "CENTRED AS SHOWN"
            | "CENTERED AS DRAWN"
            | "CENTRED AS DRAWN"
    );
    if matches!(kind, Kind::Length | Kind::Diameter | Kind::Radius) && centered {
        out.centered = Some(words);
    } else {
        out.other = (!other.is_empty()).then_some(words);
    }
    out
}

/// What stands beside a size and is not known. MAX and MIN are about the size alone.
pub fn unknown_beside(words: &str, kind: Kind) -> Option<String> {
    let known = |w: &str| ["MAX", "MIN"].contains(&w.trim_end_matches('.'));
    beside(words, kind)
        .other
        .filter(|o| !known(&o.to_uppercase()))
}

/// Turns places of the page as the person turned the drawing.
pub struct Turn {
    pub cos: f64,
    pub sin: f64,
    pub by: f64,
}

impl Turn {
    pub fn new(degrees: f64) -> Res<Self> {
        let quarter = (degrees / 90.0).round() * 90.0;
        if (degrees - quarter).abs() > 0.05 {
            let about = format!("it is turned by {} degrees", tidy(degrees, 2));
            return Err(stop("a drawing that does not lie straight", &about));
        }
        let by = quarter.to_radians();
        let (sin, cos) = (by.sin().round(), by.cos().round());
        Ok(Turn { cos, sin, by })
    }

    pub fn at(&self, p: P) -> P {
        [
            p[0] * self.cos - p[1] * self.sin,
            p[0] * self.sin + p[1] * self.cos,
        ]
    }

    /// The place of the page in the file, for one of the page as it is turned.
    pub fn back(&self, p: P) -> P {
        [
            p[0] * self.cos + p[1] * self.sin,
            p[1] * self.cos - p[0] * self.sin,
        ]
    }
}

impl Given {
    pub(super) fn what(&self) -> &'static str {
        if self.kind == Kind::Radius {
            "radius"
        } else {
            "diameter"
        }
    }
}

/// A note about a thread, before it is known whether it is one of a hole that the builder needs.
#[derive(Clone)]
pub struct Note {
    pub size: usize,
    pub count: u32,
    /// The text of the note says how many, and the file only one.
    pub counted: bool,
    pub confirmed: bool,
    pub thread: Thread,
    pub points: Vec<P>,
    /// The one that the text of the note gives the hole.
    pub depth: Option<Depth>,
}

/// `4X` in the text counts where the file has the note once, as when the text was typed. Other numbers are a question.
fn note(size: usize, d: &Dimension, text: &str, unit: Unit, turn: &Turn) -> Note {
    let field = d.count as u32;
    let said = counts(text);
    let count = match said.as_slice() {
        [] => Some(field),
        &[n] if n > 0 && (field == 1 || field == n) => Some(n),
        _ => None,
    };
    let thread = if count.is_some() {
        thread(text, unit)
    } else {
        let said: Vec<String> = said.iter().map(u32::to_string).collect();
        let about = format!("{} in its text, {field} beside it", said.join(" and "));
        Thread::Open(COUNTS, about)
    };
    Note {
        size,
        count: count.unwrap_or(field),
        counted: count.is_some_and(|n| n != field),
        confirmed: d.confirmed,
        thread,
        points: d.points.iter().map(|p| turn.at(*p)).collect(),
        depth: None,
    }
}

#[derive(Clone, Default)]
pub struct Sizes {
    /// What the builder may use: all of them are confirmed and have a number. Only a round may have no place.
    pub used: Vec<Given>,
    /// Those that the drawing has for reference only: they follow from the others. And whether they could be used.
    pub aside: Vec<(Given, bool)>,
    pub threads: Vec<Note>,
    /// No part goes by them, and they have to be true in it. Those of a flat part are in `used`.
    pub angles: Angles,
    /// How thick the part is, when no view shows it and the person has said it.
    pub thick: Option<Given>,
    /// The sheet says ALL HOLES THROUGH.
    pub noted: bool,
    /// The part is tried as a turned one with holes beside its axis (axis_holes.rs).
    pub beside_axis: bool,
}

impl Sizes {
    /// How many mm of the part a point of the page is, by the longest size, for a sheet that does not say its scale.
    pub fn scale(&self) -> Option<f64> {
        let long = |s: &Given| match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => Some((dist(p, q), s.value)),
            _ => None,
        };
        let longest = self.used.iter().filter_map(long);
        let longest = longest.max_by(|a, b| a.0.total_cmp(&b.0));
        longest
            .filter(|l| l.0 > 0.0)
            .map(|(points, mm)| mm / points)
    }
}

/// `skip`: the sizes of what is not built (views.rs). `flat`: a part from one outline (flat.rs), which goes by angles too,
/// and whose thickness has no place.
pub fn sizes_of(file: &File, turn: &Turn, skip: &BTreeSet<usize>, flat: bool) -> Res<Sizes> {
    let Some(unit) = file.drawing.unit else {
        return Err(stop("a drawing without a unit", ""));
    };
    let factor = unit.factor();
    let mut out = Sizes {
        noted: matches!(all_through(file), AllThrough::Counts(_)),
        ..Sizes::default()
    };
    out.angles.slack = slack(file, false);
    let whose = |d: &Dimension| {
        let id = d.belongs_to.as_deref();
        file.dimensions
            .iter()
            .position(|h| Some(h.id.as_str()) == id)
    };
    let depths = |size: usize| {
        let all = file.dimensions.iter().enumerate();
        let its = all.filter(move |(_, d)| whose(d) == Some(size));
        its.filter_map(move |(size, d)| {
            let value = depth_of(d, unit)?.value * factor;
            Some(Depth { size, value })
        })
    };
    for (size, d) in file.dimensions.iter().enumerate() {
        // The depth of a thread counts only where its note does.
        if skip.contains(&size) || d.of_thread && d.kind == Kind::Note {
            continue;
        }
        let name = format!("{{{size}}}");
        let refuse = |rule: &str| Err(stop(rule, &name));
        if d.kind == Kind::Note {
            // A depth that can be read is a size; what cannot be read is one that nobody knows.
            if d.about == Some(About::Depth) {
                let hole = whose(d).map(|i| (i, file.dimensions[i].count));
                match (d.confirmed, depth_of(d, unit)) {
                    (false, _) => return refuse("a size that nobody has confirmed"),
                    (_, None) if d.belongs_to.is_some() => {
                        return refuse("a depth that is no plain number");
                    }
                    (_, None) => return refuse("a depth that belongs to no hole"),
                    (_, Some(_)) if d.count > 1.0 && hole.is_some_and(|h| h.1 != d.count) => {
                        let (i, n) = hole.unwrap_or_default();
                        let about = format!("{name} {} times, {{{i}}} {n} times", d.count);
                        return Err(stop(
                            "a depth and a hole that differ in how many times",
                            &about,
                        ));
                    }
                    _ => {}
                }
            }
            if let (Some(About::Thread), Some(text)) = (d.about, d.text.as_deref()) {
                let one = note(size, d, text, unit, turn);
                out.threads.push(with_depth(one, depths(size).next()));
            }
            continue;
        }
        let round = matches!(d.kind, Kind::Diameter | Kind::Radius);
        let Beside {
            through,
            typical,
            wider,
            centered,
            other,
        } = beside(d.words.as_deref().unwrap_or(""), d.kind);
        let centered = centered.or_else(|| d.in_the_middle.then(|| AS_DRAWN.into()));
        let (own, general) = own(d, &file.drawing, factor);
        let mut one = Given {
            value: d.value.unwrap_or(0.0) * if d.kind == Kind::Angle { 1.0 } else { factor },
            through,
            count: d.count as u32,
            points: d.points.iter().map(|p| turn.at(*p)).collect(),
            typical,
            // On a flat part (flat.rs) and at more than one hole nobody knows what the word is about.
            other: other.or_else(|| {
                centered
                    .clone()
                    .filter(|_| round && (flat || d.count > 1.0))
            }),
            centered: centered.filter(|_| !round || !flat && d.count <= 1.0),
            wider,
            own,
            general,
            measured: is_measured(d),
            one_reading: d.other_readings.is_empty(),
            ..Given::new(size, d.kind)
        };
        let mut depths = depths(size);
        one.depth = depths.next();
        let two = depths.next().is_some();
        one.noted = out.noted && is_meant(&one);
        if matches!(role(d), Some(Role::Reference)) {
            out.aside.push((one, d.confirmed && d.value.is_some()));
            continue;
        }
        if d.value.is_none() {
            return refuse("a size without a number");
        }
        if !d.confirmed {
            return refuse("a size that nobody has confirmed");
        }
        if !flat && is_thickness(d) && out.thick.is_none() {
            // The person has said that all of a flat plate is cut right through.
            one.through = file.plate.is_some();
            out.thick = Some(one);
            continue;
        }
        if d.points.is_empty() && !round && !(flat && is_thickness(d)) {
            return refuse("a size without a place on the drawing");
        }
        if d.kind == Kind::Angle && !flat {
            out.angles.add(one, d.text.as_deref().unwrap_or(""));
            continue;
        }
        if two {
            return refuse("two depths for one hole");
        }
        out.used.push(one);
    }
    super::bolt_circle::by_words(&mut out.used);
    Ok(out)
}

/// Where the sizes and the notes about threads are marked, before it is asked whether they can be used.
pub fn marks(file: &File, turn: &Turn) -> Vec<Given> {
    let says = |d: &Dimension| {
        d.kind != Kind::Note
            || d.about == Some(About::Thread)
            || super::chamfer_note::note(d).is_some()
    };
    let all = file.dimensions.iter().enumerate();
    let one = |(size, d): (usize, &Dimension)| Given {
        points: d.points.iter().map(|p| turn.at(*p)).collect(),
        ..Given::new(size, d.kind)
    };
    all.filter(|(_, d)| says(d)).map(one).collect()
}
