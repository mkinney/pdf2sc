//! A row read one way: each of its signs by the two witnesses, then what the row itself says about them.
//! Provenance: original code.

use crate::draft::heads_and_feet;
use crate::fraction::{Fraction, Part, fractions, of_a_rule};
use crate::frame::Frame;
use crate::judge::{Sign, slim};
use crate::line::{breaks, letters};
use crate::net::NONE;
use crate::read::Reader;
use crate::rows::Row;
use crate::settle::settle;
use crate::sheet::Sheet;
use crate::signs::digit_at_bar;
use crate::stroke::strokes;
use std::collections::BTreeSet;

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

    /// What the line says above and below the bar of a fraction of its row.
    pub fn fraction(&self, row: &Row, fraction: &Fraction) -> [String; 2] {
        [Part::Over, Part::Under].map(|part| {
            let own = self.signs.iter().zip(&row.signs);
            let own = own.filter(|(_, sign)| fraction.part(sign) == Some(part));
            own.map(|(s, _)| s.letter).collect()
        })
    }

    /// A fraction of its row is none of a rule.
    pub fn is_odd(&self, row: &Row) -> bool {
        row.fractions.iter().any(|f| {
            let [over, under] = self.fraction(row, f);
            !of_a_rule(&over, &under)
        })
    }

    pub fn letters(&self) -> String {
        letters(&self.signs, &self.breaks).0
    }
}

impl Reader {
    /// `818` is no fraction on its side: two signs with a stroke between them that are both sure when they are read across the
    /// bar. `odd`: no rule has this fraction. Then one sure digit is enough: `15` with the end of a dimension line before it.
    fn is_row(&self, sheet: &Sheet, f: &Fraction, odd: bool) -> bool {
        [90.0, -90.0].iter().any(|by| {
            let frame = f.frame.turn(*by);
            let digits = [f.over.concat(), f.under.concat()];
            let spans = [&digits[0], &digits[1]].map(|d| sheet.span(d, &frame));
            let lines = heads_and_feet(&spans, true);
            let mut across = digits.iter().map(|d| {
                let seen = sheet.seen(d, &frame, &lines);
                let sign = seen.map(|(input, _)| self.judge.sign(&input));
                sign.filter(|s| s.sure && !s.bare).map(|s| s.letter)
            });
            match odd {
                true => across.any(|s| s.is_some_and(|s| s.is_ascii_digit())),
                false => across.all(|s| s.is_some()),
            }
        })
    }

    /// The fractions with a level bar. One of their digits has to read as one that is no mere stroke or ring, or all together
    /// as a fraction of a rule; and none as a letter that is sure. Else it is a letter above a line, or dashes that cross.
    /// Each of them is whole: no ink hangs on its bar, and no other digit stands beside its own.
    pub(crate) fn fractions(&self, sheet: &Sheet) -> Vec<Fraction> {
        let span = |which: &[usize], frame: &Frame| sheet.span(which, frame);
        let mut all = fractions(sheet.count(), &span);
        all.retain(|f| {
            let digits = f
                .signs()
                .filter(|(part, _)| matches!(part, Part::Over | Part::Under));
            let seen =
                digits.filter_map(|(part, d)| sheet.seen(&d, &f.frame, &f.lines(part, &span)));
            let seen: Vec<_> = seen.map(|(input, _)| input).collect();
            // No rule has a 1 alone below the bar: a stroke there is the second dash of `-1-`.
            if f.under.len() == 1 && seen.last().is_some_and(slim) {
                return false;
            }
            let signs: Vec<Sign> = seen.iter().map(|input| self.judge.sign(input)).collect();
            let digits: String = seen
                .iter()
                .map(|input| self.judge.digit(input).letter)
                .collect();
            let (over, under) = digits.split_at_checked(f.over.len()).unwrap_or(("", ""));
            let number = signs.iter().any(|s| ('2'..='9').contains(&s.letter));
            let ruled = of_a_rule(over, under);
            // What is left of a hole and its centre lines is no fraction: with a line through it, a digit has to be seen.
            let cap = f.lines(Part::Over, &span).cap();
            let crossed = || sheet.crossed(&f.pieces(), &f.frame, cap);
            (number || ruled && !crossed())
                && !signs
                    .iter()
                    .any(|s| s.sure && digit_at_bar(s.letter).is_none())
                && !self.is_row(sheet, f, !ruled)
        });
        // In strokes a comma that has grown into the bar, or ends close to it, is one piece with it. In a picture it can look like
        // a part of the bar, and a point can be lost as dust: no fraction is sure there.
        let in_picture = |f: &Fraction| sheet.in_picture(&f.pieces());
        all.retain(|f| in_picture(f) || sheet.is_flat(f.bar, &f.frame));
        for f in &mut all {
            f.marked |= in_picture(f);
        }
        // Beside a fraction can stand another one. One that is none is a digit more at the other.
        loop {
            let (count, inside): (usize, BTreeSet<usize>) =
                (all.len(), all.iter().flat_map(Fraction::pieces).collect());
            all.retain(|f| f.more.iter().all(|piece| inside.contains(piece)));
            if all.len() == count {
                return all;
            }
        }
    }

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
            let part = row.in_fraction(which);
            if let Some((_, Part::Bar)) = part {
                thin.push(false);
                inputs.push(None);
                signs.push(Sign::sure('/'));
                continue;
            }
            let span = |which: &[usize], frame: &Frame| sheet.span(which, frame);
            let lines = part.map_or(row.lines, |(f, part)| f.lines(part, &span));
            let seen = sheet.seen(which, &row.frame, &lines);
            let high = seen.and_then(|(_, high)| high);
            pixels = high.map(|h| pixels.map_or(h, |p| p.min(h))).or(pixels);
            thin.push(seen.is_some_and(|(input, _)| slim(&input)));
            // A digit at the bar of a fraction is read by the height of its own number, and not by that of the row.
            let sign = seen.map_or(unknown.clone(), |(input, _)| match part {
                Some((_, Part::Inch)) => self.judge.inch(&input),
                Some(_) => self.judge.digit(&input),
                None => self.judge.sign(&input),
            });
            signs.push(match part {
                Some(_) => sign,
                None => self.or_with_hidden(sign, sheet, which, row),
            });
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
        let mut breaks = breaks(&row.spans, &row.lines);
        let stacked = row.stacked();
        // For a sign alone, the one who asks or a text near it says how high a capital is.
        let tall: Vec<f64> = match row.lines.placed || row.led {
            true => {
                let high = row.spans.iter().map(|s| s.high() / cap);
                high.zip(&stacked)
                    .map(|(h, stacked)| if *stacked { 1.0 } else { h })
                    .collect()
            }
            false => Vec::new(),
        };
        // What the bar of a fraction says about its digits is more than what the row says.
        let before = signs.clone();
        strokes(&mut signs, &inputs, &tall, asked);
        // `1 3/4`: what stands before a fraction, a number or a stroke of the height of one, is a number of its own.
        for i in (1..signs.len()).filter(|i| stacked[*i] && !stacked[i - 1]) {
            let whole = &mut signs[i - 1];
            if "Il/'".contains(whole.letter) && row.spans[i - 1].high() > 0.7 * cap {
                whole.take('1');
                whole.sure = false;
            }
            breaks[i] |= whole.letter.is_ascii_digit();
        }
        settle(&mut signs, &breaks, &tall);
        for (i, sign) in before.into_iter().enumerate().filter(|(i, _)| stacked[*i]) {
            signs[i] = sign;
        }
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
