//! Which holes a note about a thread can be for, when that is not plain: they are drawn in pieces, or it stands at one of several
//! equal ones without a word about how many (#201).
//! Provenance: original code. The rules are docs/decisions/62-tap-drill.md and 201-assumed.md.

use super::alike::in_two_widths;
use super::lack;
use super::look_thread::{shown_as, with_size};
use super::no_drill::is_its_drill;
use super::page::View;
use super::round_sizes::ONE_OF_MORE;
use super::thread_note::Note;
use super::threads::{Tap, Thread};
use super::unplaced::{Open, ROUNDED, Wanted, equal, fitting, open_rounds, own, wanted};
use super::{Given, Res, Stop, stop};

pub const PIECES: &str = "a thread whose hole is not drawn as a whole circle";

/// The question about a thread whose hole is drawn with a gap, or in pieces that do not go on from one to the next: no size on
/// the sheet would help there.
pub(super) fn in_pieces(
    views: &[View],
    open: &[Open],
    note: &Note,
    sizes: &[Given],
    scale: Option<f64>,
) -> Res<()> {
    let Thread::Hole(tap) = &note.thread else {
        return Ok(());
    };
    let fits = |whole: bool| Wanted {
        whole,
        count: 1,
        typical: true,
        radius: shown_as(tap),
    };
    if with_size(sizes, note, tap).is_some() || !fitting(open, &fits(true), scale).is_empty() {
        return Ok(());
    }
    match fitting(open, &fits(false), scale).first() {
        Some(i) if scale.is_some() => {
            let about = format!("{{{}}}, in {}", note.size, views[open[*i].view].called());
            Err(stop(PIECES, &about))
        }
        _ => Ok(()),
    }
}

fn tap_of(note: &Note) -> Option<&Tap> {
    match &note.thread {
        Thread::Hole(tap) | Thread::NoDrill(tap) => Some(tap),
        Thread::Outside(_) | Thread::Open(..) => None,
    }
}

/// Whether another note about a thread can be for these equal holes too: then nobody knows which note is for which hole. It
/// cannot when there are holes, as many as it says, that fit it and no other note. What it says of how many does not help here.
fn another(views: &[View], note: &Note, all: &[Note], radius: f64, scale: Option<f64>) -> bool {
    // Also the holes that have their size by now.
    let holes = open_rounds(views, &[]);
    let fits = |n: &Note, radius: f64| {
        let slip = scale.map_or(0.0, |by| ROUNDED * by);
        let mm = radius * scale.unwrap_or(1.0);
        let [low, high] = tap_of(n).map_or([1.0, 0.0], shown_as);
        low - slip <= mm && mm <= high + slip
    };
    let only = |n: &Note, radius: f64| all.iter().all(|o| o.size == n.size || !fits(o, radius));
    let elsewhere = |n: &Note, tap: &Tap| {
        let its = fitting(&holes, &wanted(n, tap), scale);
        its.iter().any(|i| only(n, holes[*i].radius))
    };
    let mut others = all.iter().filter(|n| n.size != note.size);
    others.any(|n| fits(n, radius) && tap_of(n).is_some_and(|tap| !elsewhere(n, tap)))
}

/// The question about a note without a count when the only holes that it fits are several equal ones. It is the same as for a size at
/// one of several equal rounds, so the thread can be taken for all of them, and marked (lack.rs). Not when another note of `all`
/// can be for them too.
pub(super) fn no_count(
    views: &[View],
    open: &[Open],
    note: &Note,
    all: &[Note],
    sizes: &[Given],
    scale: Option<f64>,
) -> Res<()> {
    let Some(tap) = tap_of(note) else {
        return Ok(());
    };
    if note.count != 1 || tap.typical || !note.confirmed || scale.is_none() {
        return Ok(());
    }
    // Its drawn hole may be measured already (no_drill.rs).
    let at = |s: &Given| {
        let mut views = views.iter().enumerate();
        let (view, v, arc) = views.find_map(|(i, v)| Some((i, v, own(v, s)?)))?;
        let many = equal(v, arc, |_| true).len();
        (!in_two_widths(v, arc)).then_some((view, many, arc.radius))
    };
    let measured = sizes.iter().find(|s| is_its_drill(tap, s));
    let found = match (measured, with_size(sizes, note, tap)) {
        (Some(s), _) => at(s).filter(|(_, many, _)| *many > 1),
        (None, Some(_)) => None,
        (None, None) => {
            let one = wanted(note, tap);
            let alone = !fitting(open, &one, scale).is_empty();
            let all = Wanted {
                typical: true,
                ..one
            };
            match fitting(open, &all, scale)[..] {
                [i] if !alone => Some((open[i].view, open[i].middles.len(), open[i].radius)),
                _ => None,
            }
        }
    };
    let Some((view, many, radius)) = found else {
        return Ok(());
    };
    if another(views, note, all, radius, scale) {
        return Ok(());
    }
    let size = note.size;
    let about = format!(
        "{{{size}}}, {many} equal rounds in {}",
        views[view].called()
    );
    let rounds = lack::Open::Rounds {
        view,
        size,
        many,
        radius,
    };
    Err(Stop {
        open: Some(rounds.into()),
        ..stop(ONE_OF_MORE, &about)
    })
}
