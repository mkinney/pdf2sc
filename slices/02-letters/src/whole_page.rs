//! A page read one way: its pieces as rows, each row as a text, and what the whole page says about them. With fractions, each of
//! them stands in its row as one sign; without them this is how every page is read, and `both.rs` says what counts.
//! Provenance: original code.

use crate::alone::{Alone, NEAR, beside, kept, torn, unlike, usual};
use crate::fraction::Fraction;
use crate::frame::{Frame, Span};
use crate::ink::{Named, Page, Refusal};
use crate::joined::{cut, joined};
use crate::read::{Found, Left, Read, Reader};
use crate::row::lead;
use crate::rows::{Lead, rows};
use crate::sheet::Sheet;
use crate::stubs::UNKNOWN_NEXT;
use pdf2sc_sheet::{Area, Claim, Text};
use std::collections::BTreeSet;

impl Found {
    /// A text that the PDF names.
    fn named(named: &Named) -> Self {
        let text = Text {
            letters: named.letters.clone(),
            area: named.area,
            alts: Vec::new(),
        };
        Self {
            claim: Claim::only(text),
            turned: 0.0,
            named: true,
            unread: Vec::new(),
            wide: Vec::new(),
            pieces: Vec::new(),
            fractions: Vec::new(),
        }
    }
}

impl Reader {
    /// `fractions`: those of the page that are read as such. `only`: the pieces that are read, where it is not the whole page.
    pub(crate) fn one_way(
        &self,
        page: &Page,
        sheet: &Sheet,
        fractions: &[Fraction],
        only: Option<Vec<usize>>,
    ) -> Result<Read, Refusal> {
        let mut left = sheet.large;
        let leads: Vec<Lead> = page.named.iter().map(lead).collect();
        // The number of a fraction that stands for its pieces comes after those of all pieces.
        let pieces = sheet.count();
        let of_page = |which: &[usize], frame: &Frame| sheet.span(which, frame);
        let whole =
            |piece: usize| -> Option<&Fraction> { fractions.get(piece.checked_sub(pieces)?) };
        let inside: BTreeSet<usize> = fractions.iter().flat_map(Fraction::pieces).collect();
        let mut again = only.unwrap_or_else(|| (0..pieces + fractions.len()).collect());
        again.retain(|piece| !inside.contains(piece));
        let mut texts: Vec<Found> = page.named.iter().map(Found::named).collect();
        let (mut shapes, mut stubs): (Vec<Area>, Vec<Area>) = Default::default();
        let mut alone: Vec<Alone> = Vec::new();
        let box_high = |n: &Named| (n.area.bottom - n.area.top).min(n.area.right - n.area.left);
        let mut caps: Vec<f64> = page.named.iter().map(box_high).collect();
        let asked = page.cap.is_some();
        let mut rows_read = 0;
        // Small marks that were put to a row which says nothing (lines of the drawing) are read by themselves: at most
        // three times, as each time fewer are left.
        for _ in 0..3 {
            let own = |which: &[usize]| -> Vec<usize> {
                which
                    .iter()
                    .filter_map(|i| again.get(*i).copied())
                    .collect()
            };
            let span = |which: &[usize], frame: &Frame| {
                let one = |piece: usize| match whole(piece) {
                    Some(fraction) => fraction.in_row(frame, &of_page),
                    None => sheet.span(&[piece], frame),
                };
                let all = own(which).into_iter().map(one);
                all.fold(Span::NOTHING, |all, s| all.and(&s))
            };
            let stands = |i: usize| whole(*again.get(i)?).map(|f| f.frame);
            let mut waiting = rows(again.len(), (&span, &stands), page.cap, &leads)?;
            for row in waiting.iter_mut() {
                let all = row.signs.iter_mut().chain(row.rings.iter_mut());
                all.chain(std::iter::once(&mut row.guests))
                    .for_each(|sign| *sign = own(sign));
                row.with_fractions(&whole, &of_page);
            }
            again = Vec::new();
            while let Some(mut row) = waiting.pop() {
                row.ringed_are_hosts();
                rows_read += 1;
                match self.text(sheet, &row, asked) {
                    Ok(text) => {
                        texts.push(text);
                        caps.push(row.lines.cap());
                    }
                    Err(Left::Shape(areas)) => shapes.extend(areas),
                    Err(Left::Alone(one)) => alone.push(*one),
                    Err(Left::Stub(area)) => stubs.push(area),
                    Err(Left::Line) => {}
                    Err(Left::Apart(marks)) => {
                        rows_read -= 1;
                        let span = |which: &[usize]| sheet.span(which, &row.frame);
                        waiting.push(row.without(&marks, &span));
                        again.extend(marks);
                    }
                }
            }
            if again.is_empty() {
                break;
            }
        }
        let usual = usual(&caps);
        unlike(&mut texts, &caps, usual, page.usual);
        let (more, not_read) = kept(alone, usual);
        caps.extend(more.iter().map(|_| 0.0));
        texts.extend(more);
        shapes.extend(not_read);
        shapes.extend(texts.iter().flat_map(|t| t.unread.iter().copied()));
        left += rows_read + page.named.len() - texts.len();
        beside(&mut texts, &caps, &shapes, NEAR);
        stubs.extend(torn(&texts));
        beside(&mut texts, &caps, &stubs, UNKNOWN_NEXT);
        joined(&mut texts);
        cut(&mut texts, &caps);
        Ok(Read { texts, left })
    }
}
