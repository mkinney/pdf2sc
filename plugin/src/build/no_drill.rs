//! The hole of a thread whose drill stands neither on the drawing nor in our table (#201). The drawing shows how large it is, so it can be
//! measured like any other round, after the same yes of the person (measured.rs). The part never gets the outside of the thread for it.
//! Provenance: original code. The rules are docs/decisions/62-tap-drill.md and 201-assumed.md.

use super::lack::Open;
use super::page::{Arc, P, View, near};
use super::thread_depth::{deep_told, fits_in};
use super::thread_note::Note;
use super::threads::{NOT_LISTED, Tap};
use super::unplaced::{EQUAL, OFF, equal, own};
use super::{Given, Res, Stop, stop};
use crate::file::{Kind, Unit};
use crate::measure::tidy;

/// Whether a hole of so many mm can be the drilled one of this thread: a drawing also shows it at its core, but its outside is no drill.
fn is_drilled(tap: &Tap, wide: f64) -> bool {
    (1.0 - OFF) * tap.core <= wide && wide < (1.0 - OFF) * tap.major
}

/// Whether this is a hole without a thread that was measured, and can be the drilled one of this thread.
pub fn is_its_drill(tap: &Tap, s: &Given) -> bool {
    let free = s.measured && s.kind == Kind::Diameter && s.tap.is_none();
    free && is_drilled(tap, s.value)
}

/// Gives the measured size at the holes of this note its thread, and says so. None when nothing was measured there.
pub fn measured_drill(
    views: &[View],
    note: &Note,
    tap: &Tap,
    sizes: &mut [Given],
) -> Res<Option<Vec<String>>> {
    let its = |s: &&mut Given| {
        let at = views.iter().find_map(|v| Some((v, own(v, s)?)));
        is_its_drill(tap, s)
            && at.is_some_and(|(v, arc)| {
                tap.typical || equal(v, arc, |_| true).len() == note.count as usize
            })
    };
    let Some(hole) = sizes.iter_mut().find(its) else {
        return Ok(None);
    };
    hole.through |= tap.through;
    fits_in(note, hole)?;
    if hole.depth.is_none() {
        hole.depth.clone_from(&note.depth);
    }
    hole.drilled.clone_from(&note.drilled);
    hole.noted &= hole.depth.is_none();
    hole.tap = Some(Tap {
        text: tidy(hole.value, 4),
        drill: hole.value,
        unit: Unit::Mm,
        ..tap.clone()
    });
    let drill = format!(
        "the drill of the thread {}, {}: neither the drawing nor a table of ours says it, and the hole is as large as the lines show it",
        tap.name,
        hole.name()
    );
    let told = [Some(drill), deep_told(note, hole)];
    Ok(Some(told.into_iter().flatten().collect()))
}

/// The question about this thread, and which round would answer it. `found`: the only holes that fit the thread, as their view, the
/// middle of one and their radius. `by`: how many mm of the part a point of the page is.
pub fn without_drill(
    views: &[View],
    note: &Note,
    tap: &Tap,
    found: Option<(usize, P, f64)>,
    by: Option<f64>,
) -> Stop {
    let about = format!("\"{}\", {{{}}}", tap.name, note.size);
    let plain = stop(NOT_LISTED, &about);
    let (Some((view, middle, radius)), Some(by)) = (found.filter(|_| note.confirmed), by) else {
        return plain;
    };
    if !is_drilled(tap, 2.0 * radius * by) {
        let about = format!("{about}, whose hole is drawn as wide as the outside of the thread");
        return stop(NOT_LISTED, &about);
    }
    let is = |a: &&Arc| a.whole() && a.centre == middle && near(a.radius, radius, EQUAL);
    let arc = views[view].arcs.iter().find(is).copied();
    Stop {
        open: arc.map(|arc| Open::Bare { view, arc }.into()),
        ..plain
    }
}
