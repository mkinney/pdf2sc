//! From the ink of a page to its texts: pieces, rows, each sign by two witnesses, the rules of the row, and one claim for
//! each row with what else it can say and what is doubtful about it. Texts that the PDF names go through as they are.
//! Provenance: original code. That a row is tried from its other end when it cannot be read follows rule 10 of
//! `docs/standards/RULES.md`: level first, then from the right, and a mark where both read.

use crate::alike::ring_or_d;
use crate::alone::{Alone, NEAR, beside, kept, torn, unlike, usual};
use crate::claim::{Said, claim};
use crate::doubt::Doubt;
use crate::form::bar;
use crate::fraction::Fraction;
use crate::frame::{Frame, Span};
use crate::ink::{Named, Page, Refusal};
use crate::joined::{cut, joined};
use crate::judge::{Judge, Way};
use crate::kept::Kept;
use crate::line::says_nothing;
use crate::net::{NONE, Net};
use crate::row::lead;
use crate::rows::{Lead, Row, rows};
use crate::settle::any_size;
use crate::sheet::Sheet;
use crate::signs::{plain, small};
use crate::stacked::Halves;
use crate::stubs::{UNKNOWN_NEXT, all_stubs, as_digits, as_high, at_ends};
use crate::turn::{as_two, on_its_head, on_its_side};
use pdf2sc_sheet::{Area, Claim, Text};
use std::collections::BTreeSet;

static LETTERS: &[u8] = include_bytes!("letters.bin");
static EXAMPLES: &[u8] = include_bytes!("examples.bin");

/// Pixels: a capital that is lower in a picture is too coarse to be read surely.
const COARSE: f64 = 7.0;
/// Pixels: where a capital is lower than this, a point is three pixels or fewer and can be lost as dust.
const FAINT: f64 = 24.0;

/// Why a row is not handed on: a bare line of the drawing, or a shape that says nothing, with where it is.
enum Left {
    Line,
    /// A sign alone that nothing leads: the whole page decides whether it is handed on.
    Alone(Box<Alone>),
    /// The row and these small marks that were put to it are to be read apart.
    Apart(Vec<usize>),
    /// With the box of each of its signs: a text beside one of them gets a mark.
    Shape(Vec<Area>),
    /// What is left of a line, or a digit that a line spoiled.
    Stub(Area),
}

pub struct Reader {
    pub(crate) judge: Judge,
}

/// One text with where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub claim: Claim<Text, Doubt>,
    /// By how many degrees the row is turned against the clock: 0 is level, 90 is read from the right of the sheet.
    pub turned: f64,
    /// The PDF named these letters: nothing was read.
    pub named: bool,
    /// Where signs of it stand that could not be read: another text beside them can go on in them.
    pub unread: Vec<Area>,
    /// Each sign that was read, with its width in heights of a capital: one that is wider than its like can be two.
    pub wide: Vec<(char, f64)>,
}

pub struct Read {
    pub texts: Vec<Found>,
    /// How much ink of the page was not looked at as letters: lines of the drawing, and rows that say nothing.
    pub left: usize,
}

impl Reader {
    /// With the numbers that this crate was built with. None: they are broken, which a test of this crate would have found.
    pub fn new() -> Option<Self> {
        Some(Self::with(
            Net::from_bytes(LETTERS)?,
            Kept::from_bytes(EXAMPLES)?,
            Way::Both,
        ))
    }

    pub fn with(net: Net, kept: Kept, way: Way) -> Self {
        Self {
            judge: Judge { net, kept, way },
        }
    }

    /// The same reader with other witnesses: for the trial that chose the way.
    pub fn on(mut self, way: Way) -> Self {
        self.judge.way = way;
        self
    }

    /// `asked`: the one who asks says that this is writing, and how high.
    fn text(&self, sheet: &Sheet, row: &Row, asked: bool) -> Result<Found, Left> {
        let mut row = row.clone();
        let mut line = self.line(sheet, &row, asked);
        // What is left of a line of the drawing: the stub of a leader, the head of an arrow (`stubs`). A row of nothing
        // else is no text; at the ends of a row they are no signs of it, and the row gets its mark for the line.
        let cap = row.lines.cap();
        let torn = |which: &Vec<usize>| sheet.torn(which, &row.frame, cap);
        // A fraction is no stub: its digits and its bar vouch for each other.
        let torn = row.signs.iter().map(torn).zip(row.stacked());
        let torn: Vec<bool> = torn.map(|(torn, stacked)| torn && !stacked).collect();
        if all_stubs(&line.signs, &line.slim, &torn) {
            // As high as a digit it can be one that the line spoiled: a text beside it gets a mark.
            return Err(match as_high(&row.spans[0], cap) {
                true => Left::Stub(sheet.area(&row.pieces())),
                false => Left::Line,
            });
        }
        let digits = as_digits(&line.signs, &row.spans, cap);
        let (first, last) = at_ends(&line.signs, &torn, &digits);
        if first + last > 0 && first + last < row.signs.len() {
            let keep = first..row.signs.len() - last;
            let mut cut = row.clone();
            cut.signs = row.signs[keep.clone()].to_vec();
            cut.rings = row.rings[keep.clone()].to_vec();
            cut.spans = row.spans[keep].to_vec();
            // One sign that is left does not say which way it stands: the stubs made the row.
            cut.lines.placed = cut.signs.len() > 1;
            cut.led &= cut.lines.placed;
            // The stubs were marks put to one sign in its ring and gave the row its way: it is read again by itself.
            let host = |sign: &Vec<usize>| !sign.iter().any(|p| row.guests.contains(p));
            if cut.signs.len() == 1
                && !row.guests.is_empty()
                && !cut.rings[0].is_empty()
                && host(&cut.signs[0])
            {
                return Err(Left::Apart(row.guests.clone()));
            }
            let rest = self.line(sheet, &cut, asked);
            // Where what is left cannot be read either, the line ran through a text: the whole row stays, marked.
            if rest.is_sure() || row.signs.len() < 3 {
                (row, line) = (cut, rest);
            }
            row.crossed = true;
        }
        let mut other: Option<String> = None;
        let alone = row.signs.len() == 1 && !row.lines.placed;
        let upright = (45.0..135.0).contains(&row.frame.turned().abs());
        // A fraction says itself which way it stands.
        if row.fractions.is_empty() && (!line.is_sure() || (upright && !alone)) {
            // From its other end; a sign alone that nothing leads also on each of its sides, and two pieces above each
            // other also as two signs of a row on its side.
            let mut turned = vec![on_its_head(&row)];
            if alone && (asked || !row.led) {
                turned.extend([90.0, -90.0].map(|by| on_its_side(sheet, &row, by)));
                turned.extend(as_two(sheet, &row));
            }
            let read = turned
                .into_iter()
                .map(|row| (self.line(sheet, &row, asked), row));
            // A ± on its head has the outline of a ↧: as it stands on the sheet it says which of them it is.
            let level = line.letters();
            let same = |turned: &str| turned == level || (turned == "↧" && level == "±");
            let mut read = read.filter(|(l, _)| l.is_sure() && !same(&l.letters()));
            if let Some((turned, as_turned)) = read.next() {
                let said = line.signs.iter().any(|s| s.letter != NONE);
                // One sign alone stands as it is read upright: nothing says that it is turned, but for two signs that are
                // both sure from the side.
                let one = alone && as_turned.signs.len() == 1;
                if line.is_sure() || (one && said) {
                    other = Some(turned.letters());
                } else {
                    // A row that reads only from the right stands so; one sign alone that reads only when it is
                    // turned keeps a mark, as no second sign says which way it stands.
                    other = (said || as_turned.signs.len() == 1).then(|| line.letters());
                    (line, row) = (turned, as_turned);
                }
            }
        }
        let (row, frame) = (&row, row.frame);
        let alone = row.signs.len() == 1 && !row.lines.placed;
        // Small marks were put to this row that do not belong to it: they are read apart.
        let strangers = row.strangers(&line.signs);
        if !strangers.is_empty() {
            return Err(Left::Apart(strangers));
        }
        let framed = row.rings.iter().any(|r| !r.is_empty());
        // A bar (true) or a shape that is not known (false) which stands alone and which nothing leads.
        let mut lone: Option<bool> = None;
        if alone && let [one] = line.signs.as_mut_slice() {
            // A stroke or a ring alone is a letter only where letters of its height are near; else it is a line.
            let high = row.spans[0].high().max(row.spans[0].wide()) / row.lines.cap();
            let fits = small(one.letter) || (0.7..1.3).contains(&high);
            if one.bare && !(asked || row.led && fits) {
                // Without a text near it, the whole page decides whether a bar is a 1: `alone::kept`.
                if row.led || !"Il1".contains(one.letter) {
                    return Err(Left::Line);
                }
                lone = Some(true);
                if one.letter != '1' {
                    one.alts.retain(|c| *c != '1');
                    one.alts.insert(0, one.letter);
                    one.letter = '1';
                }
            }
            ring_or_d(one);
            // And a shape that drawings have everywhere is never sure without a row around it, nor a letter that is large or
            // small where no height says which.
            let tall = row.led.then(|| row.spans[0].high() / row.lines.cap());
            one.sure &= !plain(one.letter) && !one.open && !any_size(one.letter, tall);
        }
        // What stands beside a text is handed on, also when it is plain or not known: only bare lines are dropped there.
        // Elsewhere a row has to say something.
        let area = sheet.area(&row.pieces());
        let bars = |all: &str| line.signs.iter().all(|s| s.bare && all.contains(s.letter));
        let nothing = line.signs.iter().all(|s| s.nothing);
        let (line_only, idle) = match (asked, alone && row.led, row.beside) {
            (true, _, _) => (false, nothing),
            // A bar in the row of a named text can be what is left of a sign: it is handed on, with its mark.
            (_, true, _) => (bars("Il/") && !row.beside, false),
            (_, _, true) => (bars("Il/-_"), nothing),
            _ => (bars("Il/-_.,'"), says_nothing(&line.signs)),
        };
        if line_only && lone.is_none() {
            return Err(Left::Line);
        }
        if idle && lone.is_none() {
            let unknown = line.signs.iter().all(|s| s.letter == NONE);
            // Two signs or more that a line of the drawing ran through are a text that the line cut: handed on, marked.
            // Where no witness sees a sign in them, they have to be as high as digits.
            let cut = row.signs.len() > 1
                && row.lines.placed
                && (!nothing || row.spans.iter().all(|s| as_high(s, cap)))
                && (row.crossed || sheet.crossed(&row.signs.concat(), &frame, cap));
            if cut {
            } else if !(alone && !row.led && unknown) {
                let each = row.signs.iter().map(|which| sheet.area(which));
                return Err(Left::Shape(each.collect()));
            }
            lone = Some(false);
        }
        let cap = row.lines.cap().max(f64::MIN_POSITIVE);
        let gaps: Vec<f64> = std::iter::once(0.0)
            .chain(row.spans.windows(2).map(|w| (w[1].u0 - w[0].u1) / cap))
            .collect();
        let stacked = row.stacked();
        let claim = claim(&Said {
            signs: &line.signs,
            breaks: &line.breaks,
            gaps: &gaps,
            stacked: &stacked,
            area,
            other,
            coarse: line.pixels.is_some_and(|p| p < COARSE),
            faint: line.pixels.is_some_and(|p| p < FAINT),
            framed,
            parted: row.parted,
            crossed: row.crossed
                || sheet.crossed(&row.signs.concat(), &frame, cap)
                || sheet.ends_at_line(
                    &row.signs.concat(),
                    &frame,
                    cap,
                    line.letters().starts_with('.'),
                ),
            odd: line.is_odd(row),
            marked: row.is_marked(),
        });
        let lost = line.signs.iter().zip(&row.signs);
        let lost = lost
            .filter(|(s, _)| s.letter == NONE)
            .map(|(_, which)| sheet.area(which));
        // The digits of a fraction are smaller than those of the row: their width says nothing about these.
        let wide = line.signs.iter().zip(&row.spans).zip(&row.rings);
        let wide = wide
            .zip(&stacked)
            .filter(|(((s, _), ring), stacked)| {
                s.letter != NONE && !s.bare && !bar(s.letter) && ring.is_empty() && !**stacked
            })
            .map(|(((s, span), _), _)| (s.letter, span.wide() / cap));
        let found = Found {
            claim,
            turned: frame.turned(),
            named: false,
            unread: lost.collect(),
            wide: wide.collect(),
        };
        match lone {
            None => Ok(found),
            Some(bar) => Err(Left::Alone(Box::new(Alone {
                found,
                size: row.spans[0].high(),
                bar,
            }))),
        }
    }

    pub fn read(&self, page: &Page) -> Result<Read, Refusal> {
        let (sheet, large) = Sheet::of(page)?;
        let mut left = large;
        let leads: Vec<Lead> = page.named.iter().map(lead).collect();
        // A fraction with a level bar stands in its row as one sign, whose number comes after those of all pieces.
        // Two numbers that are none still say which way they stand.
        let (fractions, halves) = self.fractions(&sheet);
        let halves = Halves::of(&halves);
        let pieces = sheet.count();
        let of_page = |which: &[usize], frame: &Frame| sheet.span(which, frame);
        let whole =
            |piece: usize| -> Option<&Fraction> { fractions.get(piece.checked_sub(pieces)?) };
        let inside: BTreeSet<usize> = fractions.iter().flat_map(Fraction::pieces).collect();
        let mut again: Vec<usize> = (0..pieces + fractions.len()).collect();
        again.retain(|piece| !inside.contains(piece));
        let mut texts: Vec<Found> = Vec::new();
        for named in &page.named {
            let text = Text {
                letters: named.letters.clone(),
                area: named.area,
                alts: Vec::new(),
            };
            texts.push(Found {
                claim: Claim::only(text),
                turned: 0.0,
                named: true,
                unread: Vec::new(),
                wide: Vec::new(),
            });
        }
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
            let stands = |i: usize| {
                let piece = *again.get(i)?;
                whole(piece).map(|f| f.frame).or(halves.way(piece))
            };
            let mut waiting = rows(again.len(), (&span, &stands), page.cap, &leads)?;
            for row in waiting.iter_mut() {
                let all = row.signs.iter_mut().chain(row.rings.iter_mut());
                all.chain(std::iter::once(&mut row.guests))
                    .for_each(|sign| *sign = own(sign));
                row.with_fractions(&whole, &of_page);
                row.with_halves(&halves);
            }
            again = Vec::new();
            while let Some(mut row) = waiting.pop() {
                row.ringed_are_hosts();
                rows_read += 1;
                match self.text(&sheet, &row, asked) {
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
