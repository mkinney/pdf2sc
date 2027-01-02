//! Why no size was found on a sheet. It is a picture, its letters are drawn as lines, its numbers were not joined to what they
//! measure, or its texts are not understood: a person has to do something else for each of them (#187, #188).
//! Provenance: original code; when the letters are looked for, and when a picture on a part of the page is the drawing, are the
//! rules of `isDrawn` and `isPicture` in `web/page/read-drawn.js`.

use super::alone::are_alone;
use super::at_ends::numbers_at_lines;
use super::drawn::letters_drawn;
use super::geometry::{box_of, holds};
use super::letters::strange;
use super::unsaid::shown;
use super::{Size, Sizes};
use crate::shapes::Point;
use crate::{Page, Text};

/// So much of the page has to be one picture: a logo is smaller.
const PICTURE: f64 = 0.5;
/// So much, when no number of the page stands at a line: a drawing in a book.
const PART: f64 = 0.1;
/// Texts: with more of them the sheet says enough by itself.
const FEW: usize = 60;
/// So many texts are named.
const MOST: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSizes {
    /// A scan or a photo, perhaps with a frame drawn around it.
    Picture,
    /// The drawing is a picture among real words.
    PartPicture,
    /// Its numbers are strokes or filled shapes.
    Drawn,
    /// Its numbers are text, and it is not known what they measure: a few of them. The letters that are drawn are others, as in
    /// a logo.
    NotJoined { texts: Vec<String> },
    /// The texts that have a number, a few of them. `strange`: the file does not say which letters some of its signs are.
    NotUnderstood { texts: Vec<String>, strange: bool },
    /// The only numbers stand away from each line, as the number of a page does: a few of them.
    Alone { texts: Vec<String> },
    /// There is nothing on it that a size could be.
    Nothing,
}

impl Page {
    /// Can its numbers be drawn? Where the page has no text at all, its few letters need not look like rows. Else they have to, and no
    /// number that is text stands at a line.
    pub(crate) fn can_have_drawn_numbers(&self) -> bool {
        let has_rows =
            || self.texts.len() < FEW && letters_drawn(self) && numbers_at_lines(self).is_none();
        !self.scanned && (self.texts.is_empty() || has_rows())
    }

    /// Does a size that is text belong to a line or a round, in any way that it can? Then its numbers are text, and what looks like letters
    /// beside them stays what it is (#492).
    pub(crate) fn has_sizes_as_text(&self) -> bool {
        let has_digit = |t: &crate::Text| t.text.contains(|c: char| c.is_ascii_digit());
        let is_joined = |s: &Size| s.value.is_some() && !s.points.is_empty();
        self.texts.iter().any(has_digit)
            && (self.sizes()).is_ok_and(|all| all.sizes.iter().any(is_joined))
    }

    /// Of each text of the page: is it a size that is as long as its line, a part of a note, or a field of the title block? So is a number, and
    /// no window of the part that looks like one (#492).
    pub(crate) fn used_numbers(&self) -> Vec<bool> {
        let Ok(all) = self.sizes() else {
            return vec![false; self.texts.len()];
        };
        let fits = |s: &&Size| s.value.is_some() && s.fits == Some(true);
        let left = all.left.iter().filter(|l| l.used || l.lined);
        let areas: Vec<[Point; 4]> = (all.sizes.iter().filter(fits).map(|s| s.corners))
            .chain(all.notes.iter().map(|n| n.corners))
            .chain(left.map(|l| l.corners))
            .collect();
        let is_used = |t: &Text| {
            let [x0, y0, x1, y1] = t.area();
            let at = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
            areas.iter().any(|a| holds(box_of(a), at, 0.0))
        };
        self.texts.iter().map(is_used).collect()
    }

    /// None: a size stands at a line, or there are sizes and nothing says that the others are missing.
    pub fn no_sizes(&self, sizes: &Sizes) -> Option<NoSizes> {
        // "4X ØD THRU" at a circle is a size that nobody can use.
        let per_point = sizes.scale.per_point.or(sizes.scale.per_words);
        let has_number = |s: &&Size| s.likelier(per_point).is_some();
        let read: Vec<&Size> = sizes.sizes.iter().filter(has_number).collect();
        if read.iter().any(|s| !s.points.is_empty()) {
            return None;
        }
        if self.pictured > PICTURE {
            return Some(NoSizes::Picture);
        }
        if !self.scanned && self.texts.len() < FEW && letters_drawn(self) {
            let Some(texts) = numbers_at_lines(self) else {
                return Some(NoSizes::Drawn);
            };
            let texts = texts.into_iter().take(MOST).map(shown).collect();
            return Some(NoSizes::NotJoined { texts });
        }
        let alone = !read.is_empty() && are_alone(self, sizes, &read);
        if self.pictured > PART && (read.is_empty() || alone) {
            return Some(NoSizes::PartPicture);
        }
        if alone {
            let texts = read.iter().take(MOST).map(|s| shown(&s.text)).collect();
            return Some(NoSizes::Alone { texts });
        }
        if !read.is_empty() {
            return None;
        }
        if self.texts.is_empty() {
            return Some(NoSizes::Nothing);
        }
        let number = |t: &&str| t.contains(|c: char| c.is_numeric());
        let all = self.texts.iter().map(|t| t.text.as_str());
        Some(NoSizes::NotUnderstood {
            texts: all.clone().filter(number).take(MOST).map(shown).collect(),
            strange: !self.scanned && all.clone().any(strange),
        })
    }
}
