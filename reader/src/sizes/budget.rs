//! Counts the steps of all patterns for one page, and ends them when there are too many: a small file can hold long texts, and many
//! of them. It counts and takes no time, so that a page has the same end on each computer.
//! Provenance: original code.

use std::cell::Cell;

/// How many steps the patterns may take for one page. The largest test drawing takes 1 million. With all that is done around
/// them, this many take some seconds.
const MOST_STEPS: u64 = 200_000_000;

thread_local! {
    /// The patterns are used all over the rules, each page on one thread. Without a page nothing is counted down to an end.
    static LEFT: Cell<u64> = const { Cell::new(u64::MAX) };
}

/// Holds as long as one page is read.
pub struct Budget(());

impl Budget {
    pub fn begin() -> Self {
        LEFT.set(MOST_STEPS);
        Self(())
    }

    /// Then a pattern was perhaps not found that is there, and the page has no result.
    pub fn is_spent(&self) -> bool {
        is_spent()
    }
}

impl Drop for Budget {
    fn drop(&mut self) {
        LEFT.set(u64::MAX);
    }
}

pub fn spend(steps: usize) {
    LEFT.set(LEFT.get().saturating_sub(steps as u64));
}

pub fn is_spent() -> bool {
    LEFT.get() == 0
}

/// Does this with a tenth of the steps of a page for itself, which the page can do without, and takes none of them from the page. None
/// when it was too much.
pub fn aside<T>(what: impl FnOnce() -> T) -> Option<T> {
    let before = LEFT.get();
    if before == 0 {
        return None;
    }
    LEFT.set(MOST_STEPS / 10);
    let out = what();
    let is_done = !is_spent();
    LEFT.set(before);
    is_done.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::super::pattern::Pattern;
    use super::{Budget, LEFT, MOST_STEPS, aside, spend};

    #[test]
    fn steps_that_are_taken_aside_are_none_of_the_page() {
        let budget = Budget::begin();
        spend(MOST_STEPS as usize - 5);
        assert_eq!(aside(|| spend(50)), Some(()));
        assert_eq!(aside(|| spend(MOST_STEPS as usize / 10)), None);
        assert!(!budget.is_spent() && LEFT.get() == 5);
        spend(5);
        assert_eq!(aside(|| ()), None);
        assert!(budget.is_spent());
    }

    #[test]
    fn nothing_is_found_when_the_steps_are_spent() {
        let digit = Pattern::new(r"\d(?!\d)");
        {
            let budget = Budget::begin();
            assert!(digit.is("a1") && !budget.is_spent());
            spend(MOST_STEPS as usize);
            assert!(budget.is_spent() && !digit.is("a1") && digit.all("1 2").is_empty());
        }
        assert!(digit.is("a1"), "the next page begins anew");
    }

    /// Twice the text takes twice the steps, with a look at each letter and with many places.
    #[test]
    fn the_steps_grow_with_the_text_and_not_faster() {
        let steps = |pattern: &Pattern, times: usize| {
            let _budget = Budget::begin();
            pattern.all(&"+0.1 AB ".repeat(times));
            MOST_STEPS - LEFT.get()
        };
        for source in [
            r"(?<![\d.,])0(?:[.,]0*)?(?![\d.,])",
            r"[+-] ?\d+[.,]\d+(?=$| )",
            r"(?<![A-Z])AB(?![A-Z])",
        ] {
            let pattern = Pattern::new(source);
            let (one, two) = (steps(&pattern, 1_000), steps(&pattern, 2_000));
            assert!(two > one && two < 2 * one + 100, "{source}: {one}, {two}");
        }
    }
}
