//! Counts the work that a sheet takes, so that a test can hold it (#288). It counts and takes no time: the same sheet gives the same
//! numbers on each computer, however busy it is.
//! Provenance: original code.

use std::cell::Cell;

/// What was done on this thread since it began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How often a place of the sheet was compared with another one, where each could be compared with each.
    pub compared: u64,
    /// How often the lines of the sheet were put into their kinds.
    pub grouped: u64,
    /// How often a plan of the part was made.
    pub planned: u64,
    /// How often the hidden lines of a view were looked through for the mouths of its holes.
    pub mouths: u64,
    /// How many hidden lines were looked at for it, for each end of a wall all of them.
    pub mouth_lines: u64,
}

thread_local! {
    static DONE: Cell<Work> = const {
        Cell::new(Work {
            compared: 0,
            grouped: 0,
            planned: 0,
            mouths: 0,
            mouth_lines: 0,
        })
    };
}

fn add(change: impl FnOnce(&mut Work)) {
    let mut now = DONE.get();
    change(&mut now);
    DONE.set(now);
}

pub fn compared(many: usize) {
    add(|w| w.compared += many as u64);
}

pub fn grouped() {
    add(|w| w.grouped += 1);
}

pub fn planned() {
    add(|w| w.planned += 1);
}

pub fn mouths() {
    add(|w| w.mouths += 1);
}

pub fn mouth_lines(many: usize) {
    add(|w| w.mouth_lines += many as u64);
}

pub fn done() -> Work {
    DONE.get()
}
