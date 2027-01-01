//! A fraction with a level bar in its row: while the rows are made it stands there as one sign, and then its digits, its bar and
//! its inch sign take the place of that sign.
//! Provenance: original code.

use crate::draft::heads_and_feet;
use crate::fraction::{Fraction, Part, SpanOf};
use crate::frame::{Frame, Span};
use crate::row::Row;
use std::collections::{BTreeMap, BTreeSet};

/// A sign of the row that has this part of the height of such a digit says how high its capitals are.
const CAPITAL: f64 = 0.8;

/// The numbers that have the form of a fraction with another one and are none, by a small mark at one of the two.
#[derive(Default)]
pub(crate) struct Halves {
    /// The way in which each stands, its digits, the marks that belong to it, and those that belong to the other one.
    numbers: Vec<(Frame, [Vec<usize>; 3])>,
    /// The number of each digit.
    of: BTreeMap<usize, usize>,
}

impl Halves {
    pub fn of(places: &[Fraction]) -> Self {
        let mut out = Self::default();
        for f in places {
            let [over, under] = &f.apart;
            for (digits, mark, other) in [(&f.over, over, under), (&f.under, under, over)] {
                let digits = digits.concat();
                for piece in &digits {
                    out.of.entry(*piece).or_insert(out.numbers.len());
                }
                out.numbers
                    .push((f.frame, [digits, mark.clone(), other.clone()]));
            }
        }
        out
    }

    /// The way in which a digit of such a number stands.
    pub fn way(&self, piece: usize) -> Option<Frame> {
        let number = self.numbers.get(*self.of.get(&piece)?);
        number.map(|(frame, _)| *frame)
    }
}

impl Row {
    /// The signs of each fraction in place of the one sign that stood for it. `whole`: the fraction that a piece stands for.
    pub fn with_fractions<'a>(
        &mut self,
        whole: &dyn Fn(usize) -> Option<&'a Fraction>,
        span: SpanOf,
    ) {
        let of = |sign: &Vec<usize>| sign.iter().find_map(|p| whole(*p));
        let own: Vec<Option<&Fraction>> = self.signs.iter().map(of).collect();
        let Some(first) = own.iter().flatten().next() else {
            return;
        };
        if own.len() == 1 {
            self.frame = first.frame;
        }
        // The capitals of the row are those of its other signs, where it has one as high as a digit of the fraction.
        let others = self.signs.iter().zip(&self.spans).zip(&own);
        let others = others.filter(|((sign, s), fraction)| {
            let guest = sign.iter().all(|p| self.guests.contains(p));
            fraction.is_none() && !guest && s.high() >= CAPITAL * first.digit(span)
        });
        let mut others: Vec<Span> = others.map(|((_, s), _)| *s).collect();
        if others.is_empty() {
            others.push(first.in_row(&self.frame, span));
        }
        self.lines = heads_and_feet(&others, true);
        self.led = true;
        let (mut signs, mut rings, mut spans) = (Vec::new(), Vec::new(), Vec::new());
        for (i, fraction) in own.iter().enumerate() {
            let (mut sign, mut ring) = (self.signs[i].clone(), self.rings[i].clone());
            if let Some(fraction) = fraction {
                let all = span(&fraction.pieces(), &self.frame);
                // What was taken for a part of this sign is one of its own, before the fraction or behind it.
                sign.retain(|p| whole(*p).is_none());
                let rest = (!sign.is_empty()).then(|| span(&sign, &self.frame));
                let before = rest.filter(|s| s.u0 + s.u1 < all.u0 + all.u1);
                if let Some(rest) = before {
                    spans.push(rest);
                    signs.push(std::mem::take(&mut sign));
                    rings.push(Vec::new());
                }
                for (_, pieces) in fraction.signs() {
                    spans.push(Span {
                        u0: all.u0,
                        u1: all.u1,
                        ..span(&pieces, &self.frame)
                    });
                    signs.push(pieces);
                    rings.push(std::mem::take(&mut ring));
                }
                self.fractions.push((*fraction).clone());
                let Some(rest) = rest.filter(|_| before.is_none()) else {
                    continue;
                };
                spans.push(rest);
            } else {
                spans.push(self.spans[i]);
            }
            signs.push(sign);
            rings.push(ring);
        }
        (self.signs, self.rings, self.spans) = (signs, rings, spans);
    }

    /// Notes the numbers of this row that are no part of a fraction by a small mark that stands at them.
    pub(crate) fn with_halves(&mut self, halves: &Halves) {
        let pieces = self.pieces();
        let own = pieces.iter().filter_map(|p| halves.of.get(p));
        let own: BTreeSet<&usize> = own.collect();
        let own = own.into_iter().filter_map(|i| halves.numbers.get(*i));
        self.halves = own.map(|(_, number)| number.clone()).collect();
    }

    /// A small mark can belong to a number of a fraction, or a number has lost the mark or a digit that stands at it, or has the
    /// mark of the other one: `,15` is not 15, and with `5,` above it an 8 is not `8'`.
    pub fn is_marked(&self) -> bool {
        let pieces = self.pieces();
        let has = |p: &usize| pieces.contains(p);
        let doubtful = |[digits, mark, other]: &[Vec<usize>; 3]| {
            let whole = digits.iter().chain(mark).all(has);
            digits.iter().any(has) && (!whole || other.iter().any(has))
        };
        self.fractions.iter().any(|f| f.marked) || self.halves.iter().any(doubtful)
    }

    /// Which of its signs are of a fraction.
    pub fn stacked(&self) -> Vec<bool> {
        let of = |sign: &Vec<usize>| self.in_fraction(sign).is_some();
        self.signs.iter().map(of).collect()
    }

    /// The fraction to which a sign of this row belongs, and which part of it the sign is.
    pub fn in_fraction(&self, sign: &[usize]) -> Option<(&Fraction, Part)> {
        self.fractions
            .iter()
            .find_map(|f| f.part(sign).map(|part| (f, part)))
    }
}
