//! The time that a picture takes, counted in pieces of lines, for the limit above which it is refused (docs/decisions/163-scan-faults.md).
//! Provenance: original code.

use super::lines::MOST;

/// The time that a crowded picture takes, in pieces of lines: with more than this it is refused.
const WORK: usize = 54_000;
/// To look at one piece that can be a letter takes as long as so many pieces of lines.
const LETTER: usize = 12;

/// To go over so many pixels once takes as long as one piece of lines: 12.5 million took 0.21 seconds, and a crowded sheet 0.22
/// milliseconds for each piece.
pub const PIXELS: usize = 12_500;
/// A first look at the picture as it came is free up to this, about 1.3 seconds: no sheet is refused for it that could be read without.
const FREE: usize = 6_000;
/// To begin with a picture anew, up to its letters, takes as long as so many passes.
pub const ANEW: usize = 5;

/// What was done on a sheet up to now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spent {
    /// Pieces that were looked at as letters.
    pub letters: usize,
    /// All else, as so many pieces of lines.
    pub lines: usize,
}

impl Spent {
    pub fn and(self, letters: usize) -> Self {
        let letters = self.letters + letters;
        Self { letters, ..self }
    }

    /// In pieces of lines.
    fn work(self) -> usize {
        LETTER * self.letters + self.lines
    }

    /// What of a first look counts for the picture that is made larger after it.
    pub fn of_first_look(self) -> Self {
        if self.work() <= FREE {
            Self::default()
        } else {
            self
        }
    }

    pub fn and_passes(self, n: usize, once: usize) -> Self {
        let lines = self.lines + n * once;
        Self { lines, ..self }
    }
}

/// Would a picture with so many pieces of lines take too long, with what was spent on it? Only a crowded one can.
pub fn too_much(lines: usize, spent: Spent) -> bool {
    4 * lines > 5 * MOST && lines + spent.work() > WORK
}

/// Is there time for a second reader too (second.rs)? In the plugin it took up to 8 seconds, so it is not asked on a picture that needs
/// a third of the time without it.
pub fn leaves_time(lines: usize, spent: Spent) -> bool {
    3 * (lines + spent.work()) < WORK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_first_look_is_free_and_a_long_one_counts() {
        let look = |letters: usize| Spent {
            letters,
            lines: 2_148,
        };
        assert_eq!(look(126).of_first_look(), Spent::default());
        assert_eq!(look(1_000).of_first_look(), look(1_000));
        assert!(!too_much(50_699, look(126).of_first_look().and(109)));
        assert!(too_much(50_699, look(1_000).of_first_look().and(109)));
    }
}
