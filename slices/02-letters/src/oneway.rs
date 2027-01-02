//! A row read one way: each of its signs by the two witnesses, then what the row itself says about them.
//! Provenance: original code.

use crate::judge::{Sign, slim};
use crate::line::{breaks, letters};
use crate::net::NONE;
use crate::read::Reader;
use crate::rows::Row;
use crate::settle::settle;
use crate::sheet::Sheet;
use crate::stroke::strokes;

/// A point at the end of a row stands at most this far behind the sign before it, in heights of a capital.
const APART: f64 = 0.25;
/// A point is at least this part of a capital wide and high.
const TINY: f64 = 0.08;

/// A row as it was read one way.
pub(crate) struct Line {
    pub signs: Vec<Sign>,
    pub breaks: Vec<bool>,
    /// In a picture: how many pixels high a capital of the row is.
    pub pixels: Option<f64>,
    /// For each sign: its ink reaches much farther one way than the other.
    pub slim: Vec<bool>,
}

impl Line {
    pub fn is_sure(&self) -> bool {
        self.signs
            .iter()
            .all(|s| s.sure && !s.open && s.letter != NONE)
    }

    pub fn letters(&self) -> String {
        letters(&self.signs, &self.breaks).0
    }
}

impl Reader {
    /// A sign that is not sure, or what it is with the ink of the line that ran along it, when that is sure or the only
    /// reading. The row has its mark for the line.
    fn or_with_hidden(&self, sign: Sign, sheet: &Sheet, which: &[usize], row: &Row) -> Sign {
        if sign.sure {
            return sign;
        }
        let ways = sheet.with_hidden(which, &row.frame, &row.lines);
        let ways: Vec<Sign> = ways.iter().map(|input| self.judge.sign(input)).collect();
        let whole = ways.iter().find(|s| s.sure);
        let any = || {
            ways.iter()
                .find(|s| s.letter != NONE && sign.letter == NONE)
        };
        let Some(mut whole) = whole.or_else(any).cloned() else {
            return sign;
        };
        if sign.letter != NONE && sign.letter != whole.letter {
            whole.alts.retain(|c| *c != sign.letter);
            whole.alts.insert(0, sign.letter);
        }
        whole
    }

    /// `asked`: the one who asks says that this is writing, and how high.
    pub(crate) fn line(&self, sheet: &Sheet, row: &Row, asked: bool) -> Line {
        let mut pixels: Option<f64> = None;
        let unknown = Sign {
            letter: NONE,
            alts: Vec::new(),
            sure: false,
            open: false,
            bare: false,
            nothing: false,
        };
        let (mut signs, mut thin): (Vec<Sign>, Vec<bool>) = (Vec::new(), Vec::new());
        let mut inputs = Vec::new();
        for which in &row.signs {
            let seen = sheet.seen(which, &row.frame, &row.lines);
            let high = seen.and_then(|(_, high)| high);
            pixels = high.map(|h| pixels.map_or(h, |p| p.min(h))).or(pixels);
            thin.push(seen.is_some_and(|(input, _)| slim(&input)));
            let sign = seen.map_or(unknown.clone(), |(input, _)| self.judge.sign(&input));
            signs.push(self.or_with_hidden(sign, sheet, which, row));
            inputs.push(seen.map(|(input, _)| input));
        }
        // A point that is smaller than the points of this writing can be is dust as likely as a point.
        let cap = row.lines.cap().max(f64::MIN_POSITIVE);
        for (sign, span) in signs.iter_mut().zip(&row.spans) {
            let tiny = span.high().max(span.wide()) < TINY * cap;
            sign.sure &= !(tiny && ".,".contains(sign.letter));
        }
        // In a picture, a point behind the last sign and a gap away from it is a speck as likely as a point.
        if let (Some(_), [.., before, last], [.., point]) =
            (pixels, row.spans.as_slice(), signs.as_mut_slice())
        {
            point.sure &= !(".,".contains(point.letter) && last.u0 - before.u1 > APART * cap);
        }
        // With a ring around it a bar is no line of the drawing.
        for (sign, _) in signs
            .iter_mut()
            .zip(&row.rings)
            .filter(|(_, r)| !r.is_empty())
        {
            sign.bare = false;
        }
        let breaks = breaks(&row.spans, &row.lines);
        // For a sign alone, the one who asks or a text near it says how high a capital is.
        let tall: Vec<f64> = match row.lines.placed || row.led {
            true => row.spans.iter().map(|s| s.high() / cap).collect(),
            false => Vec::new(),
        };
        strokes(&mut signs, &inputs, &tall, asked);
        settle(&mut signs, &breaks, &tall);
        // A dash behind the last digit of a row is what is left of a dimension line: no number ends so. In a picture a
        // dash before the first digit can be the same, and a minus is too much worth to guess it.
        if let [.., before, last] = signs.as_mut_slice() {
            last.sure &= !(last.letter == '-' && before.letter.is_ascii_digit());
        }
        if let (Some(_), [first, next, ..]) = (pixels, signs.as_mut_slice()) {
            first.sure &=
                !(first.letter == '-' && (next.letter.is_ascii_digit() || next.letter == '.'));
        }
        Line {
            signs,
            breaks,
            pixels,
            slim: thin,
        }
    }
}
