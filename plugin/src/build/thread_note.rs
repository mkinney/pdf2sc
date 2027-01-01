//! A note about a thread as the builder starts from it, and at which round it is: a note has one place on the page, that of its text, and
//! its leader leads from there to the hole.
//! Provenance: original code; plane geometry. The rules are docs/decisions/62-tap-drill.md.

use super::Depth;
use super::counts::counts;
use super::given::{Sizes, Turn};
use super::look_thread::shown_as;
use super::page::{Group, P, TOUCH, View, dist};
use super::side_walls::{Ctx, tips};
use super::tap_drill::Drilled;
use super::threads::{COUNTS, Thread, thread};
use crate::file::{Dimension, Unit};

pub const UNCLEAR: &str = "a thread with a depth that is not clear";

/// Points: two middles that are one, as of the drill and of the thread around it.
pub const SAME_ROUND: f64 = 1.0;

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
    /// The middles of the rounds of this thread that it stands at or that its leader leads to (`at_rounds`).
    pub rounds: Vec<P>,
    /// The one that the text of the note gives the hole.
    pub depth: Option<Depth>,
    /// How deep its drill goes and the angle of its point, when the note does not say them, and how a view shows it (tap_drill.rs).
    pub drill: Option<Depth>,
    pub point: Option<Depth>,
    pub drilled: Option<Drilled>,
}

/// `4X` in the text counts where the file has the note once, as when the text was typed. Other numbers are a question.
pub fn note(size: usize, d: &Dimension, text: &str, unit: Unit, turn: &Turn) -> Note {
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
        rounds: Vec::new(),
        depth: None,
        drill: None,
        point: None,
        drilled: None,
    }
}

/// Says of each note at which rounds of its thread it is, when there are two notes or more: only then somebody asks. `by`: how many mm of
/// the part a point of the page is.
pub fn at_rounds(all: &mut Sizes, views: &[View], groups: &[Group], by: f64) {
    if all.threads.len() < 2 {
        return;
    }
    let ctx = Ctx {
        views,
        loops: &[],
        groups,
        used: &all.used,
    };
    for note in &mut all.threads {
        let (Thread::Hole(tap) | Thread::NoDrill(tap)) = &note.thread else {
            continue;
        };
        let [low, high] = shown_as(tap).map(|r| r / by);
        let its = |r: f64| low - 0.1 < r && r < high + 0.1;
        let rounds = views.iter().flat_map(|v| &v.arcs);
        let rounds: Vec<_> = rounds.filter(|c| c.whole() && its(c.radius)).collect();
        for tip in tips(&ctx, &note.points) {
            for c in &rounds {
                let is_new = |p: &P| dist(*p, c.centre) >= SAME_ROUND;
                if dist(tip, c.centre) < c.radius + TOUCH && note.rounds.iter().all(is_new) {
                    note.rounds.push(c.centre);
                }
            }
        }
    }
}
