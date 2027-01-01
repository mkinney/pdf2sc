//! Whether a note of the sheet names the threads whose turns were taken out (#367). They are known by their form alone, and a coarse groove,
//! a worm or a spring has the same form. A note has no leader in the file, so it belongs to turns that are as wide as its thread.
//! Provenance: original code; the widths are those of threads.rs.

use super::page::Group;
use super::thread_note::Note;
use super::threads::Thread;

/// How far a drawing may be off, as a share. The root of a thread outside also lies a little deeper than the core of one inside, and its
/// turns can be drawn too.
const DEEPER: f64 = 0.06;
const WIDER: f64 = 0.02;

/// Whether some turns are as wide as no thread that a note names. `scale`: how many mm of the part a point of the page is; without it
/// nobody can say how wide they are.
pub fn strange(groups: &[Group], notes: &[Note], scale: Option<f64>) -> bool {
    let widths = |n: &Note| match &n.thread {
        Thread::Hole(tap) | Thread::NoDrill(tap) => Some([tap.core, tap.major]),
        Thread::Outside(widths) => Some(*widths),
        Thread::Open(..) => None,
    };
    let named: Vec<[f64; 2]> = notes.iter().filter_map(widths).collect();
    let is_named = |points: &f64| {
        let fits = |w: f64, [core, major]: [f64; 2]| {
            core * (1.0 - DEEPER) < w && w < major * (1.0 + WIDER)
        };
        scale.is_some_and(|by| named.iter().any(|n| fits(points * by, *n)))
    };
    !groups.iter().flat_map(|g| &g.threads).all(is_named)
}
