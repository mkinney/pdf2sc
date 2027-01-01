//! Finds what lies near a place of the page, and counts the work.
//! Provenance: port of `web/page/read-near.js`, of this repository: a grid of cells.

use super::geometry::{Area, around};
use crate::shapes::Point;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::rc::Rc;

const CELL: f64 = 24.0;
/// Cells: what covers more is kept apart, and a larger question goes through all things.
const MANY: i64 = 400;

/// How many things may be looked at for one page. The largest test drawing takes 114,000; a page with thousands of
/// lines from one point has no end that a person would wait for.
const MOST_LOOKS: u64 = 60_000_000;

/// Counts what is looked at, for all searches of a page together. It counts and takes no time, so that a page has the same end on
/// each computer.
#[derive(Clone, Debug, Default)]
pub struct Work(Rc<Cell<u64>>);

impl Work {
    pub fn add(&self, looks: usize) {
        self.0.set(self.0.get().saturating_add(looks as u64));
    }

    pub fn is_too_much(&self) -> bool {
        self.0.get() > MOST_LOOKS
    }

    /// Does this, which the page can do without. When it was too much, its work counts no more for the page, and it comes back false.
    pub fn is_done_in_time(&self, what: impl FnOnce()) -> bool {
        let before = self.0.get();
        what();
        let is_done = !self.is_too_much() || before > MOST_LOOKS;
        if !is_done {
            self.0.set(before);
        }
        is_done
    }
}

impl Work {
    /// Does this with at most this much work of its own, which the page can do without, and counts none of it for the page: a page
    /// that had its sizes without it keeps them. None when it was too much.
    pub fn aside<T>(&self, most: u64, what: impl FnOnce() -> T) -> Option<T> {
        let before = self.0.get();
        if self.is_too_much() {
            return None;
        }
        self.0.set(MOST_LOOKS.saturating_sub(most));
        let out = what();
        let is_done = !self.is_too_much();
        self.0.set(before);
        is_done.then_some(out)
    }
}

/// Finds what lies near a place without going through all of it.
pub struct Near<T> {
    cells: HashMap<(i64, i64), Vec<usize>>,
    large: Vec<usize>,
    things: Vec<(T, Area)>,
    work: Work,
}

fn range(b: Area) -> [i64; 4] {
    b.map(|v| (v / CELL).floor() as i64)
}

fn count([a, b, c, d]: [i64; 4]) -> i64 {
    (c.saturating_sub(a).saturating_add(1)).saturating_mul(d.saturating_sub(b).saturating_add(1))
}

impl<T: Copy + Eq + Hash> Near<T> {
    pub fn new(work: &Work) -> Self {
        Self {
            cells: HashMap::new(),
            large: Vec::new(),
            things: Vec::new(),
            work: work.clone(),
        }
    }

    pub fn add(&mut self, thing: T, area: Area) {
        let id = self.things.len();
        self.things.push((thing, area));
        let cells = range(area);
        if count(cells) > MANY {
            self.large.push(id);
            return;
        }
        for x in cells[0]..=cells[2] {
            for y in cells[1]..=cells[3] {
                self.cells.entry((x, y)).or_default().push(id);
            }
        }
    }

    pub fn at(&mut self, thing: T, place: Point) {
        self.add(thing, around(place, 0.0));
    }

    /// Each thing once whose box touches this one. Nothing more is found when it was too much work: then the page has no result.
    pub fn within(&self, area: Area) -> Vec<T> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        if self.work.is_too_much() {
            return out;
        }
        let mut take = |id: usize| {
            let (thing, o) = self.things[id];
            let touches = o[0] <= area[2] && o[2] >= area[0] && o[1] <= area[3] && o[3] >= area[1];
            if touches && seen.insert(thing) {
                out.push(thing);
            }
        };
        let cells = range(area);
        if count(cells) > 10 * MANY {
            self.work.add(self.things.len());
            (0..self.things.len()).for_each(take);
            return out;
        }
        for x in cells[0]..=cells[2] {
            for y in cells[1]..=cells[3] {
                let here = self.cells.get(&(x, y)).map_or(&[][..], Vec::as_slice);
                self.work.add(here.len() + 1);
                here.iter().for_each(|id| take(*id));
            }
        }
        self.work.add(self.large.len());
        self.large.iter().for_each(|id| take(*id));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{MOST_LOOKS, Work};

    #[test]
    fn what_the_page_can_do_without_never_costs_it_its_sizes() {
        let work = Work::default();
        let most = MOST_LOOKS as usize;
        work.add(5);
        assert!(work.is_done_in_time(|| work.add(5)));
        assert!(!work.is_done_in_time(|| work.add(most)));
        assert!(!work.is_too_much() && work.0.get() == 10);
        // It was too much before: that stays so.
        work.add(most);
        work.is_done_in_time(|| ());
        assert!(work.is_too_much());
    }

    #[test]
    fn work_that_is_done_aside_is_not_counted_and_has_its_own_end() {
        let work = Work::default();
        work.add(MOST_LOOKS as usize - 5);
        assert_eq!(work.aside(100, || work.add(50)), Some(()));
        assert_eq!(work.aside(100, || work.add(101)), None);
        assert!(!work.is_too_much() && work.0.get() == MOST_LOOKS - 5);
        work.add(10);
        assert_eq!(work.aside(100, || ()), None);
        assert!(work.is_too_much());
    }
}
