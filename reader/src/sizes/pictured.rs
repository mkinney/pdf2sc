//! What a person has to know about a size that was read from a picture.
//! Provenance: port of the plain part of `web/page/scan-doubt.js`, of this repository.

use super::doubt::Doubt;
use super::said::Said;
use super::scale::{Lines, Scale, State, weigh};
use super::{Kind, Note, Size, Unit};
use crate::Page;
use crate::scan::Doubtful;
use crate::shapes::{Point, distance};

/// So many signs of one text are named.
const MOST: usize = 3;
/// Points: so near a place is the same one.
const SAME: f64 = 1.0;

/// The signs of the text of a size or a note that were not clear.
fn unclear(doubts: &mut Vec<Doubt>, text: &str, signs: &[&Doubtful]) {
    let all = signs.iter();
    let mut out: Vec<Doubt> = all
        .map(|d| match d.lost {
            true => Doubt::LostPoint,
            false => Doubt::Sign(d.sign, d.other),
        })
        .collect();
    out.dedup();
    doubts.extend(out.into_iter().take(MOST));
    if is_lost_space(text) {
        doubts.push(Doubt::Sign('/', None));
    }
}

/// 2. was 2.2, and its last digit is lost.
fn open_end(text: &str) -> Option<char> {
    text.chars().last().filter(|c| ".,".contains(*c))
}

/// The space of 2 1/2 is often lost, and no shop drawing writes 21/2 for a length.
fn is_lost_space(text: &str) -> bool {
    let digits = |s: &str| -> String { s.chars().take_while(char::is_ascii_digit).collect() };
    let Some((before, behind)) = text.split_once('/') else {
        return false;
    };
    let back: String = before.chars().rev().collect();
    let above: String = digits(&back).chars().rev().collect();
    let number = |s: String| s.parse::<u32>().unwrap_or(0);
    let below = number(digits(behind));
    below > 0 && number(above) > below
}

/// A bare number on a picture that stands at no line can be a mark, a part of the frame or no number at all.
fn is_loose(points: usize, text: &str) -> bool {
    points == 0
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || " .,-".contains(c))
}

/// Gives a note of a picture its unclear signs.
pub fn note_of(page: &Page, mut note: Note, signs: &[&Doubtful]) -> Note {
    if page.is_recognized() {
        unclear(&mut note.doubts, &note.text, signs);
    }
    note
}

/// Gives a size of a picture its unclear signs. Is it a number that is not taken as a size?
pub fn is_aside(page: &Page, size: &mut Size, signs: &[&Doubtful]) -> bool {
    if !page.is_recognized() {
        return false;
    }
    unclear(&mut size.doubts, &size.text, signs);
    // A note may end with a point, a size may not.
    if let Some(point) = open_end(&size.text) {
        size.doubts.push(Doubt::Sign(point, None));
    }
    // What is a letter of a file is no speck.
    page.scanned && is_loose(size.points.len(), &size.text)
}

/// How long a point is by the title block alone. On a picture it does not say.
pub fn by_words(page: &Page, said: Option<&Said>, unit: Option<Unit>) -> Option<f64> {
    let scale = weigh(said, Vec::new(), unit, None);
    scale.seen_on(page, unit).per_words
}

/// The two ends of the line of a length, also of one that was read as a diameter without a sign (round_or_flat).
fn line_of(size: &Size) -> Option<[Point; 2]> {
    let ends = size.doubts.iter().find_map(|d| match d {
        Doubt::AsDiameter(its) => Some(its.ends),
        _ => None,
    });
    let length = || match size.points.as_slice() {
        &[a, b] if size.kind == Kind::Length => Some([a, b]),
        _ => None,
    };
    ends.or_else(length)
}

/// Each size and each note that was read from a picture says so, behind its other doubts. A depth, a thread or a chamfer becomes a
/// size of the part too. `lines`: the scale that the lengths agree on. Without one, where two lengths or more have their line,
/// a number of them is read wrong or the drawing is not to scale, and the lines cannot tell which: each of them says so. So it is
/// when one is ten, a hundred or a thousand times too small: it kept its point, and those that agree have lost theirs. One that is
/// too large has lost its own, does not fit, and says so. A number of a PDF is its text, and says nothing of the kind.
pub fn from_picture(sizes: &mut [Size], notes: &mut [Note], page: &Page, lines: Option<&Lines>) {
    if page.drawn_letters.is_some() {
        let notes = notes.iter_mut().map(|n| &mut n.doubts);
        let all = sizes.iter_mut().map(|s| &mut s.doubts).chain(notes);
        all.for_each(|doubts| doubts.push(Doubt::DrawnLetters));
    }
    if !page.scanned {
        return;
    }
    let has_line = |s: &Size| line_of(s).is_some() && !s.reference && s.value.is_some();
    let kept_point = |s: &Size| {
        let long = line_of(s).map_or(0.0, |[a, b]| distance(a, b)).max(1e-9);
        let off = lines.zip(s.value).map(|(l, v)| v / long / l.per_point);
        let tens = off.map_or(0.0, |o| o.max(1e-9).log10());
        tens.round() < 0.0 && (tens - tens.round()).abs() < 0.01
    };
    let with_line = || sizes.iter().filter(|s| has_line(s));
    if (lines.is_none() && with_line().count() >= 2) || with_line().any(kept_point) {
        let all = sizes.iter_mut().filter(|s| has_line(s));
        all.for_each(|s| s.doubts.push(Doubt::NoScale));
    }
    for size in sizes.iter_mut() {
        let is_end = |p: &Point| size.points.iter().any(|q| distance(*p, *q) < SAME);
        if page.bare.iter().any(|ends| ends.iter().any(is_end)) {
            size.doubts.push(Doubt::NoArrows);
        }
    }
    let notes = notes.iter_mut().map(|n| &mut n.doubts);
    let all = sizes.iter_mut().map(|s| &mut s.doubts).chain(notes);
    all.for_each(|doubts| doubts.push(Doubt::Picture));
}

impl Page {
    /// Were its letters recognized, from a picture or from the shapes of a PDF?
    pub(crate) fn is_recognized(&self) -> bool {
        self.scanned || self.drawn_letters.is_some()
    }
}

impl Scale {
    /// A picture does not show how large its paper was: the title block says nothing about how long its lines are, nor in which unit.
    pub fn seen_on(self, page: &Page, unit: Option<Unit>) -> Self {
        if !page.scanned {
            return self;
        }
        let state = self.per_point.map_or(State::None, |_| State::Lines);
        Self {
            state,
            unit,
            per_words: None,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_that_ends_with_a_point_has_lost_a_digit() {
        assert_eq!(open_end("Ø2."), Some('.'));
        assert_eq!(open_end("2,"), Some(','));
        assert_eq!(open_end("2.2"), None);
    }

    #[test]
    fn a_fraction_of_more_than_one_has_lost_its_space() {
        for text in ["21/2", "Ø11/2", "R17/8", "13/8 TYP"] {
            assert!(is_lost_space(text), "{text}");
        }
        for text in ["2 1/2", "1/2", "15/16", "Ø3/4", "12", "+0.1/-0.2"] {
            assert!(!is_lost_space(text), "{text}");
        }
    }
}
