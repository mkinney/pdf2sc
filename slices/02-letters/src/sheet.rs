//! A page with its pieces of ink: where a sign made of some pieces lies in a row, and its small picture, whichever of the
//! three forms its ink has.
//! Provenance: original code.

use crate::blobs::{Blobs, Run};
use crate::flat::is_drawn_flat;
use crate::frame::{Frame, LEVEL, Lines, Span};
use crate::ink::{Page, Refusal};
use crate::look::Ink;
use crate::net::INPUT;
use crate::pieces::{Piece, Pieces, largest, span};
use crate::short::Bars;
use crate::through::Through;
use pdf2sc_sheet::{Area, Point};
use std::collections::BTreeMap;

/// So much of a row, in heights of a capital, may a line touch at its heads and feet without running through it.
const TRIM: f64 = 0.12;

/// A line that runs across a row at most this far from its end, in heights of a capital, can hide a point or a slim sign.
const END: f64 = 0.3;
/// And so far before a point: the digit in front of it can lie in the line.
const BEFORE_POINT: f64 = 0.8;

/// Which ink of the lines that were taken out of a picture a sign is seen with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hidden {
    No,
    Own,
    Row,
}

pub struct Sheet<'a> {
    page: &'a Page,
    blobs: Vec<Blobs>,
    pieces: Vec<Piece>,
    lines: Through,
    short: Through,
    /// A line that was found has the form of the bar of a fraction.
    bar: bool,
    /// How much of its ink is too large for a letter.
    pub large: usize,
}

impl<'a> Sheet<'a> {
    /// The page with its pieces.
    pub fn of(page: &'a Page) -> Result<Self, Refusal> {
        page.check()?;
        Self::made(page, Bars::Out)
    }

    /// The same page, where a line that has the form of the bar of a fraction stays. None: it has no such line, or it is too
    /// much.
    pub fn with_bars(&self) -> Option<Self> {
        let kept = self.bar.then(|| Self::made(self.page, Bars::Kept));
        kept.and_then(Result::ok)
    }

    fn made(page: &'a Page, bars: Bars) -> Result<Self, Refusal> {
        let blobs: Vec<Blobs> = page
            .pictures
            .iter()
            .map(|p| Blobs::of(p, largest(page), page.cap.or(page.usual), bars))
            .collect();
        let pieces = Pieces::of(page, &blobs, bars)?;
        Ok(Self {
            page,
            lines: Through::new(page, &pieces.lines),
            short: Through::new(page, &pieces.short),
            bar: pieces.bar || blobs.iter().any(|b| b.bar),
            large: pieces.large,
            pieces: pieces.list,
            blobs,
        })
    }

    /// The blobs of each picture of the page.
    pub fn blobs(&self) -> &[Blobs] {
        &self.blobs
    }

    pub fn count(&self) -> usize {
        self.pieces.len()
    }

    pub(crate) fn own(&self, which: &[usize]) -> Vec<&Piece> {
        which.iter().filter_map(|i| self.pieces.get(*i)).collect()
    }

    /// The rows of pixels of a blob of a picture.
    pub(crate) fn runs(&self, picture: usize, blob: usize) -> &[Run] {
        let blob = self.blobs.get(picture).and_then(|b| b.list.get(blob));
        blob.map_or(&[], |b| &b.runs)
    }

    /// The box of some pieces in a frame.
    pub fn span(&self, which: &[usize], frame: &Frame) -> Span {
        span(self.page, &self.blobs, &self.own(which), frame)
    }

    /// The box of some pieces on the page.
    pub fn area(&self, which: &[usize]) -> Area {
        let s = self.span(which, &LEVEL);
        Area::of([s.u0, s.v0, s.u1, s.v1])
    }

    /// A line was taken out of the ink of these pieces of a picture, or a line of the drawing runs through their
    /// strokes: they can be what is left of the line, or a part of it. `cap`: how high a capital of the row is.
    pub fn torn(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        let torn = |[p, b]: [usize; 2]| {
            let found = self.blobs.get(p);
            found.is_some_and(|f| f.torn.get(b).copied().unwrap_or(false))
        };
        let own = self.own(which);
        own.iter().filter_map(|piece| piece.blob).any(torn) || self.lined(which, frame, cap)
    }

    /// A line of the drawing runs through these pieces of a row, or was taken out of their ink: a sign can be hidden in
    /// it, or have lost a part.
    pub fn crossed(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        let own = self.own(which);
        let torn = |[p, b]: [usize; 2]| self.blobs.get(p).is_some_and(|found| found.crossed(b));
        own.iter().filter_map(|piece| piece.blob).any(torn) || self.lined(which, frame, cap)
    }

    /// A line of the drawing runs across the row right before these pieces or right behind them, from the heads to the feet:
    /// a point or a 1 can lie in it. One that runs along the row, as a dimension line does, hides nothing there.
    /// `point`: it begins with a point.
    pub fn ends_at_line(&self, which: &[usize], frame: &Frame, cap: f64, point: bool) -> bool {
        let own = self.span(which, frame);
        let before = cap * if point { BEFORE_POINT } else { END };
        let crosses = |u0: f64, u1: f64| {
            let quarter = own.high() / 4.0;
            let parts = [(own.v0, own.v0 + quarter), (own.v1 - quarter, own.v1)];
            parts.into_iter().all(|(v0, v1)| {
                let area = Span { u0, u1, v0, v1 };
                let level = self.span(which, &LEVEL).wider(before.max(END * cap));
                self.lines.crosses(self.page, frame, &area, &level)
                    || self.short.crosses(self.page, frame, &area, &level)
                    || self.taken_from(frame, &area)
            })
        };
        own.is_something()
            && (crosses(own.u0 - before, own.u0) || crosses(own.u1, own.u1 + END * cap))
    }

    fn lined(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        // A line that only touches the heads or the feet of the letters runs beside the row, not through it.
        let whole = self.span(which, frame);
        let mut inner = whole;
        let trim = (TRIM * cap).min(inner.high() / 4.0);
        (inner.v0, inner.v1) = (inner.v0 + trim, inner.v1 - trim);
        let level = self.span(which, &LEVEL);
        inner.is_something()
            && (self.lines.crosses(self.page, frame, &inner, &level)
                || self.short.crosses(self.page, frame, &whole, &level)
                || self.taken_from(frame, &inner))
    }

    /// Was a line taken out of a picture inside this box of a row?
    fn taken_from(&self, frame: &Frame, area: &Span) -> bool {
        let all = self.blobs.iter().zip(&self.page.pictures);
        all.into_iter()
            .any(|(blobs, picture)| blobs.lines_in(picture, frame, area))
    }

    /// (what the readers get for the sign that these pieces are, how many pixels high a capital is where it is a picture)
    pub fn seen(
        &self,
        which: &[usize],
        frame: &Frame,
        lines: &Lines,
    ) -> Option<([f32; INPUT], Option<f64>)> {
        self.seen_with(which, frame, lines, Hidden::No)
    }

    /// The same sign of a picture with the ink of the lines that ran along it: as far as what is left of it reaches, and
    /// from head to foot of its row. None: no line did.
    pub fn with_hidden(&self, which: &[usize], frame: &Frame, lines: &Lines) -> Vec<[f32; INPUT]> {
        let ways = [Hidden::Own, Hidden::Row];
        let ways = ways.iter().filter(|w| **w == Hidden::Own || lines.placed);
        let seen = ways.filter_map(|w| self.seen_with(which, frame, lines, *w));
        seen.filter(|(_, high)| high.is_some())
            .map(|(input, _)| input)
            .collect()
    }

    fn seen_with(
        &self,
        which: &[usize],
        frame: &Frame,
        lines: &Lines,
        hidden: Hidden,
    ) -> Option<([f32; INPUT], Option<f64>)> {
        let own = self.own(which);
        if let Some([p, _]) = own.iter().find_map(|piece| piece.blob) {
            let of_picture = own
                .iter()
                .filter_map(|piece| piece.blob)
                .filter(|b| b[0] == p);
            let ids: Vec<usize> = of_picture.map(|b| b[1]).collect();
            let picture = self.page.pictures.get(p)?;
            let (blobs, high) = (self.blobs.get(p)?, lines.cap() / picture.step());
            let own = self.span(which, frame);
            let in_row = |x: f64, y: f64| {
                let [u, v] = frame.of(picture.at(x, y));
                let room = 0.25 * lines.cap();
                (lines.top..=lines.base).contains(&v)
                    && (own.u0 - room..=own.u1 + room).contains(&u)
            };
            let more = match hidden {
                Hidden::No => None,
                Hidden::Own => Some(blobs.hidden(&ids, high, None)?),
                Hidden::Row => Some(blobs.hidden(&ids, high, Some(&in_row))?),
            };
            let seen = blobs.seen(picture, &ids, more.as_ref(), frame, lines)?;
            return Some((seen, Some(high)));
        }
        Some((self.ink(&own).seen(frame, lines)?, None))
    }

    /// Some of these pieces are ink of a picture.
    pub fn in_picture(&self, which: &[usize]) -> bool {
        self.own(which).iter().any(|piece| piece.blob.is_some())
    }

    /// A plain flat stroke or filled shape: no more ink at any place along it than it is thick.
    pub fn is_flat(&self, piece: usize, frame: &Frame) -> bool {
        is_drawn_flat(&self.ink(&self.own(&[piece])), frame)
    }

    /// The strokes and filled shapes of some pieces.
    fn ink(&self, own: &[&Piece]) -> Ink<'_> {
        let strokes = own.iter().flat_map(|piece| &piece.strokes);
        let strokes = strokes.filter_map(|i| self.page.strokes.get(*i)).collect();
        // The outlines of one filled shape are painted together, so that its holes stay open.
        let mut shapes: BTreeMap<usize, Vec<&[Point]>> = BTreeMap::new();
        for [fill, ring] in own.iter().flat_map(|piece| &piece.rings) {
            if let Some(ring) = self.page.fills.get(*fill).and_then(|f| f.rings.get(*ring)) {
                shapes.entry(*fill).or_default().push(ring);
            }
        }
        Ink {
            strokes,
            shapes: shapes.into_values().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::Picture;

    /// A 7 of 50 pixels among what is left of a page: marks of 8 pixels. By their height its strokes are lines of the drawing.
    #[test]
    fn a_large_sign_stays_whole_when_the_letters_of_the_page_are_known() {
        let (w, h) = (200, 100);
        let of_seven = |x: usize, y: usize| {
            (20..70).contains(&y) && ((60..64).contains(&x) || y < 24 && (30..64).contains(&x))
        };
        let of_mark = |x: usize, y: usize| (80..88).contains(&y) && x % 30 < 6;
        let ink = |i: usize| of_seven(i % w, i / w) || of_mark(i % w, i / w);
        let mut page = Page {
            width: w as f64,
            height: h as f64,
            pictures: vec![Picture {
                w,
                h,
                grey: (0..w * h).map(|i| if ink(i) { 0 } else { 255 }).collect(),
                to_page: [1.0, 0.0, 0.0, 1.0, 0.5, 0.5],
            }],
            ..Page::default()
        };
        let whole = |page: &Page| {
            let cap = page.cap.or(page.usual);
            let blobs = Blobs::of(&page.pictures[0], largest(page), cap, Bars::Out);
            let is_seven =
                |(b, torn): (&crate::blobs::Blob, &bool)| b.sides() == [30, 20, 63, 69] && !torn;
            blobs.list.iter().zip(&blobs.torn).any(is_seven)
        };
        assert!(!whole(&page));
        page.usual = Some(25.0);
        assert!(whole(&page));
    }
}
