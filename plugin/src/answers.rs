//! What a person says about a drawing that does not say it itself: how thick the part is, and that what is drawn in the middle is
//! meant to be there. Which of the two is missing, and what the answer changes in the file of dimensions (#148, #188).
//! Provenance: original code. Whether a part can be built, only build/ says; the search for what stands in the middle is that of
//! the web page's question about it (#189).

use crate::assume::{is_measured, take_all, undo};
use crate::build::Stop;
use crate::build::deep::depth_of;
use crate::build::flat::{THICKNESS, says_thickness};
use crate::build::places::NO_SIZE;
use crate::build::plan::{Which, plan_with};
use crate::fields::{New, nothing};
use crate::file::{Dimension, File, Kind, ReadBy, Unit, Who};
use crate::general::Role;
use crate::measure::tidy;

pub const ONE_VIEW: &str = "only one view";
/// The word on a drawing for it (docs/decisions/90-what-follows.md).
pub const MIDDLE: &str = "CENTERED";
/// More sizes than this are not tried for what stands in the middle.
const TRIED: usize = 24;

/// What a person has to say before there is a part.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Missing {
    pub thickness: bool,
    /// The sizes that have to stand in the middle of their view, by their numbers in the file: as few as do.
    pub middle: Vec<usize>,
}

fn stops(file: &File) -> Option<Stop> {
    plan_with(file, Which::None).err()
}

/// Whether a size says how thick the part is.
pub fn has_thickness(file: &File) -> bool {
    file.dimensions.iter().any(says_thickness)
}

/// How thick the part is, as a size that no view shows. `mm`: what the person typed.
pub fn thick(file: &mut File, mm: f64) {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let text = tidy(mm / unit.factor(), 6);
    add(file, Kind::Length, &text.to_string()).name = Some(THICKNESS.into());
}

/// A new size with this number, in the unit of the drawing, that is confirmed and has no place yet.
pub fn add<'a>(file: &'a mut File, kind: Kind, text: &str) -> &'a mut Dimension {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let taken = |n: &usize| {
        let (id, key) = (format!("d{n}"), format!("{n:016x}"));
        let mut all = file.dimensions.iter();
        all.any(|d| d.id == id || d.key.as_ref() == Some(&key))
    };
    // A file from which the person deleted a size has gaps in its numbers.
    let n = file.dimensions.len() + 1;
    let n = (n..).find(|n| !taken(n)).unwrap_or(n);
    let new = Dimension {
        id: format!("d{n}"),
        key: Some(format!("{n:016x}")),
        kind,
        about: None,
        name: None,
        value: text.parse().ok(),
        text: Some(text.into()),
        words: nothing(),
        belongs_to: nothing(),
        unit: Some(unit),
        tolerance: None,
        role: None,
        count: 1.0,
        points: Vec::new(),
        view: None,
        read_by: ReadBy {
            who: Who::Person,
            name: None,
        },
        confidence: None,
        doubtful: false,
        other_readings: Vec::new(),
        corrected_from: None,
        confirmed: true,
        in_the_middle: false,
        of_thread: false,
    };
    let last = file.dimensions.len();
    file.dimensions.push(new);
    &mut file.dimensions[last]
}

/// These sizes stand in the middle of their view.
pub fn centered(file: &mut File, sizes: &[usize]) {
    for i in sizes {
        let d = &mut file.dimensions[*i];
        let before = d.words.as_deref().filter(|w| !w.is_empty());
        let words = before.map_or_else(|| MIDDLE.into(), |w| format!("{w}, {MIDDLE}"));
        d.words = New::says(words);
    }
}

/// The sizes with which there is a part once somebody says that they stand in the middle. None when that does not help. The
/// builder itself refuses the word where the drawing shows something else.
fn in_the_middle(file: &mut File) -> Option<Vec<usize>> {
    let can = |d: &Dimension| {
        let round = matches!(d.kind, Kind::Diameter | Kind::Radius);
        let kind = d.kind == Kind::Length || round && d.count <= 1.0;
        let said = d.words.as_deref().unwrap_or("").contains(MIDDLE);
        let place = !d.points.is_empty() && !is_measured(d);
        // An exact size says a place as a plain one does: a note can call all of them basic (#430).
        let counts = d.role != Some(Role::Reference);
        kind && !said && !d.in_the_middle && place && counts
    };
    let all = file.dimensions.iter().enumerate();
    let (rounded, mut all): (Vec<usize>, Vec<usize>) = all
        .filter(|(_, d)| can(d))
        .map(|(i, _)| i)
        .partition(|i| file.dimensions[*i].kind == Kind::Radius);
    if all.len() > TRIED {
        return None;
    }
    // The part of a circle at an edge comes last, and only where there is room for it.
    if all.len() + rounded.len() <= TRIED {
        all.extend(rounded);
    }
    let mut with = |sizes: &[usize]| {
        let before: Vec<New<String>> = sizes
            .iter()
            .map(|i| std::mem::replace(&mut file.dimensions[*i].words, nothing()))
            .collect();
        for (i, words) in sizes.iter().zip(&before) {
            file.dimensions[*i].words = words.clone();
        }
        centered(file, sizes);
        let stop = stops(file);
        for (i, words) in sizes.iter().zip(before) {
            file.dimensions[*i].words = words;
        }
        stop.map(|s| s.rule)
    };
    let mut taken = Vec::new();
    for i in all {
        taken.push(i);
        // As long as only a place is missing, the word is no contradiction.
        if with(&taken).is_some_and(|rule| rule != NO_SIZE) {
            taken.pop();
        }
    }
    if with(&taken).is_some() {
        return None;
    }
    for i in taken.clone() {
        let fewer: Vec<usize> = taken.iter().copied().filter(|t| *t != i).collect();
        if with(&fewer).is_none() {
            taken = fewer;
        }
    }
    Some(taken)
}

/// What is missing when an answer of the person is all that is: nothing when there is a part. Else why there is none, also when
/// an answer alone would not help.
pub fn missing(file: &mut File) -> Result<Missing, Stop> {
    let (taken, stop) = take_all(file, true);
    let Some(stop) = stop else {
        undo(file, taken);
        return Ok(Missing::default());
    };
    let thickness = stop.rule == ONE_VIEW && !has_thickness(file);
    if !thickness {
        let middle = rest(file, Some(stop));
        undo(file, taken);
        return middle.map(|middle| Missing { thickness, middle });
    }
    undo(file, taken);
    {
        // Only to see what else is missing: as thick as its largest size or depth, so that every depth fits into it.
        let unit = file.drawing.unit.unwrap_or(Unit::Mm);
        let factor = unit.factor();
        let lengths = file.dimensions.iter().filter(|d| d.kind != Kind::Angle);
        let long = |d: &Dimension| d.value.or_else(|| Some(depth_of(d, unit)?.value));
        let largest = lengths.filter_map(long).fold(1.0, f64::max);
        thick(file, largest * factor);
    }
    let (taken, then) = take_all(file, true);
    let middle = rest(file, then);
    undo(file, taken);
    file.dimensions.pop();
    Ok(Missing {
        thickness,
        middle: middle?,
    })
}

/// What has to stand in the middle, or why that is not the reason.
fn rest(file: &mut File, stop: Option<Stop>) -> Result<Vec<usize>, Stop> {
    match stop {
        None => Ok(Vec::new()),
        Some(stop) if stop.rule == NO_SIZE => in_the_middle(file).ok_or(stop),
        Some(stop) => Err(stop),
    }
}
