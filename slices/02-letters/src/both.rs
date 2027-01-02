//! A page with fractions with a level bar is read two ways: without any rule of fractions, and with each fraction that was found
//! as one sign of its row. The second way counts only for the texts that have a fraction. Each other text is that of the first
//! way, letter for letter, sure or not; so no rule of fractions can spoil what is none.
//! Provenance: original code (#620).

use crate::doubt::{Doubt, named};
use crate::frame::{Frame, LEVEL, Span};
use crate::ink::{Page, Refusal};
use crate::read::{Found, Read, Reader};
use crate::same_ink::SameInk;
use crate::sheet::Sheet;
use pdf2sc_sheet::Slice;
use std::collections::BTreeSet;

/// Ink that stands so far before or behind a fraction or its row is ink of that row, in heights of a digit: as far as a small
/// mark stands from its row (`apart.rs`).
const BESIDE: f64 = 0.75;
/// Ink that stands so far above the upper number of a fraction or below its lower one can be a part of it, in heights of a digit:
/// the top stroke of a 7 that stands a little apart, so that the rest of it is read as a 1.
const OVER: f64 = 0.3;
/// Two texts are read the same way when they are turned by less than this from each other, in degrees.
const SAME_WAY: f64 = 45.0;

/// The letters of a text without its blanks.
fn letters(text: &Found) -> String {
    let all = text.claim.value().letters.chars();
    all.filter(|c| !c.is_whitespace()).collect()
}

/// A number that the first way is sure of, and that a text with a fraction does not say: it goes on past that text, or stands
/// there in other signs (`2,5` where the fraction is `25/64`). Then the fraction is none. A tick at a number is no part of it:
/// the comma of the row in `15/32, DRILL` makes a `32'` of the lower one.
fn is_against(plain: &Found, within: bool, with: &Found) -> bool {
    let own = letters(plain);
    let own = own.trim_matches(['\'', '"']);
    let number = plain.claim.is_sure() && own.chars().any(|c| c.is_ascii_digit());
    let same_way = (plain.turned - with.turned).abs() < SAME_WAY;
    number && !(within && (!same_way || letters(with).contains(own)))
}

/// The boxes on the page where ink of the row of a text with a fraction can stand: around each fraction, and along the row at the
/// height of its bar.
fn places(sheet: &Sheet, text: &Found) -> Vec<Span> {
    let span = |which: &[usize], frame: &Frame| sheet.span(which, frame);
    let mut out = Vec::new();
    for fraction in &text.fractions {
        let frame = fraction.frame;
        let digit = fraction.digit(&span);
        let room = BESIDE * digit;
        let all = span(&fraction.pieces(), &frame);
        let all = Span {
            v0: all.v0 - OVER * digit,
            v1: all.v1 + OVER * digit,
            ..all
        };
        let row = span(&text.pieces, &frame);
        let in_row = Span {
            u0: row.u0,
            u1: row.u1,
            ..fraction.in_row(&frame, &span)
        };
        for s in [all, in_row] {
            out.push(frame.on_page(&Span {
                u0: s.u0 - room,
                u1: s.u1 + room,
                ..s
            }));
        }
    }
    out
}

fn stands_in(piece: &Span, places: &[Span]) -> bool {
    let shared = |place: &Span| piece.shared(place).iter().all(|s| *s > 0.0);
    places.iter().any(shared)
}

fn doubt(text: &mut Found) {
    if !named(&text.claim).any(|d| d == Doubt::AtBar) {
        text.claim.doubt(Slice::Letters, Doubt::AtBar);
    }
}

impl Reader {
    pub fn read(&self, page: &Page) -> Result<Read, Refusal> {
        let sheet = Sheet::of(page)?;
        let plain = self.one_way(page, &sheet, &[], None)?;
        // A short line that is taken out of the first sheet can have the form of the bar of a fraction (`short.rs`).
        let kept = sheet.with_bars();
        let with_bars = kept.as_ref().unwrap_or(&sheet);
        let fractions = self.fractions(with_bars);
        if fractions.is_empty() {
            return Ok(plain);
        }
        Ok(match self.one_way(page, with_bars, &fractions, None) {
            Ok(with) => self.taken_over(page, (&sheet, plain), (with_bars, with)),
            Err(_) => plain,
        })
    }

    /// The same page without the rules of fractions with a level bar: what each text is that has no such fraction.
    pub fn read_without_fractions(&self, page: &Page) -> Result<Read, Refusal> {
        self.one_way(page, &Sheet::of(page)?, &[], None)
    }

    /// The texts with a fraction of the second way in place of those of the first way that lie on the same ink.
    fn taken_over(
        &self,
        page: &Page,
        (sheet, plain): (&Sheet, Read),
        (with_bars, with): (&Sheet, Read),
    ) -> Read {
        let with = with.texts.into_iter().filter(|t| !t.fractions.is_empty());
        let with: Vec<Found> = with.collect();
        let ink = SameInk::of(with_bars, with.iter().map(|t| &t.pieces[..]));
        let on: Vec<BTreeSet<usize>> = (0..sheet.count()).map(|p| ink.at(sheet, p)).collect();
        let mut counts = vec![true; with.len()];
        for text in &plain.texts {
            for i in text.pieces.iter().flat_map(|p| &on[*p]) {
                let within = text.pieces.iter().all(|p| on[*p].contains(i));
                counts[*i] &= !is_against(text, within, &with[*i]);
            }
        }
        let taken = |piece: usize| on[piece].iter().any(|i| counts[*i]);
        let (gone, mut texts): (Vec<Found>, Vec<Found>) = plain
            .texts
            .into_iter()
            .partition(|t| t.pieces.iter().any(|p| taken(*p)));
        // What is left of a text that had a part of a fraction is read by itself, and is not sure.
        let rest = gone.iter().flat_map(|t| &t.pieces).copied();
        let rest: Vec<usize> = rest.filter(|p| !taken(*p)).collect();
        if !rest.is_empty()
            && let Ok(more) = self.one_way(page, sheet, &[], Some(rest))
        {
            for mut text in more.texts.into_iter().filter(|t| !t.named) {
                doubt(&mut text);
                texts.push(text);
            }
        }
        let all: Vec<Span> = (0..with_bars.count())
            .map(|p| with_bars.span(&[p], &LEVEL))
            .collect();
        for (mut text, _) in with.into_iter().zip(counts).filter(|(_, counts)| *counts) {
            let places = places(with_bars, &text);
            let mut others = all.iter().enumerate();
            // Ink of its row that it does not say: it and the texts that stand there are not sure.
            if others.any(|(p, s)| stands_in(s, &places) && !text.pieces.contains(&p)) {
                let there = |p: &usize| stands_in(&sheet.span(&[*p], &LEVEL), &places);
                let beside = |t: &&mut Found| t.pieces.iter().any(there);
                for other in texts
                    .iter_mut()
                    .filter(|t| t.fractions.is_empty())
                    .filter(beside)
                {
                    doubt(other);
                }
                doubt(&mut text);
            }
            texts.push(text);
        }
        Read {
            texts,
            left: plain.left,
        }
    }
}
