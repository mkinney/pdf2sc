//! A row while it is put together: its pieces in the order of reading, the heads and feet of its capitals, whether it lies
//! aslant, and which pieces are one sign: pieces above each other (±, =, :, i), and a sign with a ring or box around it.
//! Provenance: original code. That pieces above each other are one sign follows `columnsOf` in `web/page/scan-letters.js`
//! of this repository.

use crate::frame::{Frame, Lines, Span};

/// A row lies aslant from this many degrees on.
const ASLANT: f64 = 6.0;
/// Pieces above each other are one sign when the slimmer one has this part of the width of the other: the dot of an i,
/// and not a point that stands close below a sign.
const ALIKE: f64 = 0.3;
/// A ring or box around a sign is at most this many times as wide and as high as the sign.
const AROUND: f64 = 3.0;

pub struct Draft {
    pub frame: Frame,
    pub lines: Lines,
    pub members: Vec<usize>,
    pub spans: Vec<Span>,
    /// The small marks that were put to this row from elsewhere.
    pub guests: Vec<usize>,
    /// A small mark that stands in this row was put to another one.
    pub robbed: bool,
}

/// One sign of a row: the pieces that are read, the pieces of a ring or box around them, and the box of all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub read: Vec<usize>,
    pub ring: Vec<usize>,
    pub span: Span,
    inner: Span,
}

fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// The heads and feet of the capitals of a row: the middle one of its high signs.
pub fn heads_and_feet(spans: &[Span], placed: bool) -> Lines {
    let highest = spans.iter().map(Span::high).fold(0.0, f64::max);
    let high = || spans.iter().filter(|s| s.high() >= 0.75 * highest);
    Lines {
        top: middle(high().map(|s| s.v0).collect()),
        base: middle(high().map(|s| s.v1).collect()),
        placed,
    }
}

/// By how many degrees a row of three or more runs up or down in its frame.
fn slope(spans: &[Span]) -> f64 {
    let n = spans.len() as f64;
    let mid = |s: &Span| [(s.u0 + s.u1) / 2.0, (s.v0 + s.v1) / 2.0];
    let [mu, mv] = spans
        .iter()
        .map(mid)
        .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    let (uu, uv) = spans.iter().map(mid).fold((0.0, 0.0), |a, p| {
        (a.0 + (p[0] - mu).powi(2), a.1 + (p[0] - mu) * (p[1] - mv))
    });
    if spans.len() < 3 || uu <= 0.0 {
        0.0
    } else {
        -(uv / uu).atan().to_degrees()
    }
}

/// `inner` lies in `outer`, which is larger, but not so much larger that it is a field of a table.
fn around(outer: &Span, inner: &Span) -> bool {
    let slack = 0.1 * inner.high().max(inner.wide());
    let inside = inner.u0 >= outer.u0 - slack
        && inner.u1 <= outer.u1 + slack
        && inner.v0 >= outer.v0 - slack
        && inner.v1 <= outer.v1 + slack;
    let larger = outer.wide() > inner.wide() && outer.high() > inner.high();
    let size = inner.high().max(inner.wide());
    inside && larger && outer.wide() <= AROUND * size && outer.high() <= AROUND * size
}

impl Draft {
    pub fn new(members: Vec<usize>, frame: Frame, span: &dyn Fn(&[usize], &Frame) -> Span) -> Self {
        let of = |frame: &Frame| {
            members
                .iter()
                .map(|m| span(&[*m], frame))
                .collect::<Vec<_>>()
        };
        let mut spans = of(&frame);
        let turn = slope(&spans);
        let mut frame = frame;
        if turn.abs() > ASLANT {
            frame = frame.turn(turn);
            spans = of(&frame);
        }
        let mut order: Vec<usize> = (0..members.len()).collect();
        order.sort_by(|a, b| spans[*a].u0.total_cmp(&spans[*b].u0));
        let lines = heads_and_feet(&spans, members.len() > 1);
        Self {
            frame,
            lines,
            members: order.iter().map(|i| members[*i]).collect(),
            spans: order.iter().map(|i| spans[*i]).collect(),
            guests: Vec::new(),
            robbed: false,
        }
    }

    pub fn all(&self) -> Span {
        self.spans.iter().fold(Span::NOTHING, |a, s| a.and(s))
    }

    /// How high a capital of this row is; of one piece alone, how high the piece is.
    pub fn high(&self) -> f64 {
        match self.spans.as_slice() {
            [one] => one.high(),
            _ => self.lines.cap(),
        }
    }

    pub fn take_out(&mut self, piece: usize) {
        if let Some(at) = self.members.iter().position(|m| *m == piece) {
            self.members.remove(at);
            self.spans.remove(at);
        }
    }

    pub fn put_in(&mut self, piece: usize, own: Span) {
        let at = self.spans.iter().position(|s| s.u0 > own.u0);
        let at = at.unwrap_or(self.spans.len());
        self.guests.push(piece);
        self.members.insert(at, piece);
        self.spans.insert(at, own);
    }

    /// The signs of the row. Pieces above each other are one sign: they share most of their width, and nearly nothing of
    /// their height. A piece that lies in the one before it is the sign, and the one before it a ring around it.
    pub fn signs(&self) -> Vec<Made> {
        let mut signs: Vec<Made> = Vec::new();
        for (member, span) in self.members.iter().zip(&self.spans) {
            if let Some(last) = signs.last_mut() {
                let [along, down] = last.span.shared(span);
                let (slim, wide) = (
                    last.span.wide().min(span.wide()),
                    last.span.wide().max(span.wide()),
                );
                let above = along > 0.5 * slim
                    && slim >= ALIKE * wide
                    && down < 0.2 * last.span.high().min(span.high());
                if last.ring.is_empty() && above {
                    last.read.push(*member);
                    last.span = last.span.and(span);
                    last.inner = last.span;
                    continue;
                }
                if !last.ring.is_empty() && around(&last.span, &last.inner.and(span)) {
                    last.read.push(*member);
                    last.inner = last.inner.and(span);
                    continue;
                }
                if last.ring.is_empty() && around(&last.span, span) {
                    last.ring = std::mem::replace(&mut last.read, vec![*member]);
                    last.inner = *span;
                    continue;
                }
            }
            signs.push(Made {
                read: vec![*member],
                ring: Vec::new(),
                span: *span,
                inner: *span,
            });
        }
        signs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::LEVEL;

    fn boxes(all: &[[f64; 4]]) -> Draft {
        let (all, count) = (all.to_vec(), all.len());
        let span = move |which: &[usize], _: &Frame| {
            which.iter().fold(Span::NOTHING, |a, i| {
                let [u0, v0, u1, v1] = all[*i];
                a.and(&Span { u0, u1, v0, v1 })
            })
        };
        Draft::new((0..count).collect(), LEVEL, &span)
    }

    #[test]
    fn pieces_above_each_other_are_one_sign() {
        // a 5, a plus with its bar below, a 1
        let row = boxes(&[
            [0.0, 0.0, 6.0, 10.0],
            [8.0, 0.0, 14.0, 7.0],
            [8.0, 8.5, 14.0, 9.5],
            [16.0, 0.0, 18.0, 10.0],
        ]);
        let signs: Vec<Vec<usize>> = row.signs().into_iter().map(|s| s.read).collect();
        assert_eq!(signs, [vec![0], vec![1, 2], vec![3]]);
    }

    #[test]
    fn a_ring_around_a_letter_is_no_letter_and_a_field_of_a_table_is_no_ring() {
        let row = boxes(&[
            [0.0, 0.0, 12.0, 12.0],
            [3.0, 2.0, 9.0, 10.0],
            [14.0, 2.0, 20.0, 10.0],
        ]);
        let signs = row.signs();
        assert_eq!(
            (signs.len(), &signs[0].read, &signs[0].ring),
            (2, &vec![1], &vec![0])
        );
        let field = boxes(&[
            [0.0, 0.0, 40.0, 12.0],
            [3.0, 2.0, 9.0, 10.0],
            [11.0, 2.0, 17.0, 10.0],
        ]);
        assert!(field.signs().iter().all(|s| s.ring.is_empty()));
    }
}
