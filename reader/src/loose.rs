//! A font that is set loosely (#372): each letter stands a little too far from the one before it, so that a gap that is a blank
//! elsewhere is none here, and T HR U is one word. The gaps of a row itself say so, never a list of words: those between its letters are
//! all alike, and those between its words are clearly larger. A row of two or three letters goes by the other rows of its size.
//! Provenance: original code. That a blank is about a quarter of the size wide: Adobe's public metrics of the 14 fonts of each PDF
//! program (Helvetica .278, Times .25), as tests/sheets/paper.py has them.

/// All in sizes of the letters. Letters that touch, or stand as the font has them, have a gap of less than this.
const LEAST: f64 = 0.03;
/// So much can the gaps between letters differ: many programs round their places.
const ALIKE: f64 = 0.1;
/// Narrower than the blank of any usual font.
const MOST: f64 = 0.22;
/// So much larger is the gap between two words at least.
const CLEAR: f64 = 0.12;
/// Fewer gaps than this say nothing by themselves: 1 2 could be two numbers.
const ENOUGH: usize = 3;
/// How far the gaps of a short row can be from those of the other rows, and how much their sizes can differ (a share).
const NEAR: f64 = 0.02;
const SAME_SIZE: f64 = 0.02;

/// Where a blank was put into a text only because its letters stand apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blank {
    pub in_text: usize,
    /// The part of the text (sight.rs) that has it too, and where.
    pub in_part: Option<(usize, usize)>,
}

/// The gap before a letter that a person sees. A blank that the file itself has is none of them.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub wide: f64,
    pub blank: Option<Blank>,
}

/// How far the letters of a loose row stand apart: from, to, and how large they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    from: f64,
    to: f64,
    size: f64,
}

impl Loose {
    /// None for a row that is set as usual, or that does not say it clearly.
    pub fn of(gaps: &[Gap], size: f64) -> Option<Self> {
        let mut wide: Vec<f64> = gaps.iter().map(|g| g.wide).collect();
        wide.sort_by(f64::total_cmp);
        let from = *wide.first().filter(|g| **g >= LEAST)?;
        let own = wide.partition_point(|g| *g <= from + ALIKE && *g < MOST);
        let to = *wide[..own].last()?;
        let is_clear = wide.get(own).is_none_or(|next| *next >= to + CLEAR);
        (own >= ENOUGH && is_clear).then_some(Self { from, to, size })
    }

    /// Whether a short row is set like this one.
    fn is_like(&self, gaps: &[Gap], size: f64) -> bool {
        let fits = |g: &Gap| {
            let is_letter = self.from - NEAR <= g.wide && g.wide <= self.to + NEAR;
            is_letter || g.wide >= self.to + CLEAR
        };
        (size / self.size - 1.0).abs() < SAME_SIZE && gaps.iter().all(fits)
    }
}

/// The blanks of a row that are none. `all`: the loose rows of the page.
pub fn no_blanks(gaps: &[Gap], size: f64, all: &[Loose]) -> Vec<Blank> {
    let own = Loose::of(gaps, size);
    let other = || {
        let is_short = gaps.len() < ENOUGH;
        all.iter()
            .find(|l| is_short && l.is_like(gaps, size))
            .copied()
    };
    let Some(loose) = own.or_else(other) else {
        return Vec::new();
    };
    let letters = gaps.iter().filter(|g| g.wide <= loose.to + NEAR);
    letters.filter_map(|g| g.blank).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row whose gaps are these, with a blank before each letter that stands more than a tenth away.
    fn row(wide: &[f64]) -> Vec<Gap> {
        let one = |(i, wide): (usize, &f64)| Gap {
            wide: *wide,
            blank: (*wide > 0.102).then_some(Blank {
                in_text: i,
                in_part: None,
            }),
        };
        wide.iter().enumerate().map(one).collect()
    }

    fn gone(wide: &[f64], all: &[Loose]) -> Vec<usize> {
        let found = no_blanks(&row(wide), 10.0, all);
        found.iter().map(|b| b.in_text).collect()
    }

    #[test]
    fn letters_that_stand_alike_are_one_word() {
        // T HR U
        assert_eq!(gone(&[0.12, 0.09, 0.13], &[]), [0, 2]);
        // UNC THRU: the blank between the two words stays.
        let two = [0.12, 0.09, 0.5, 0.11, 0.08, 0.13];
        assert_eq!(gone(&two, &[]), [0, 3, 5]);
    }

    #[test]
    fn real_words_and_sizes_side_by_side_stay_apart() {
        // A font as it is, with narrow blanks: its letters touch.
        assert!(gone(&[0.0, 0.15, 0.0, 0.0], &[]).is_empty());
        // The gap between the words is not clearly larger, or nothing says what is alike.
        assert!(gone(&[0.09, 0.13, 0.12, 0.24, 0.1], &[]).is_empty());
        assert!(gone(&[0.15], &[]).is_empty());
        // Numbers with a whole blank between them.
        assert!(gone(&[0.28, 0.28, 0.28], &[]).is_empty());
    }

    #[test]
    fn a_short_row_goes_by_the_others_of_its_size() {
        let other = |size: f64| Loose::of(&row(&[0.12, 0.09, 0.13]), size);
        let all = [other(10.0).expect("a loose row")];
        assert_eq!(gone(&[0.12], &all), [0]);
        assert!(gone(&[0.18], &all).is_empty());
        assert!(gone(&[0.3], &all).is_empty());
        let larger = [other(14.0).expect("a loose row")];
        assert!(gone(&[0.12], &larger).is_empty());
    }
}
