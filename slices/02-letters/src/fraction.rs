//! A fraction with a level bar: a flat stroke with one or two digits close above it and one or two close below it. In its row
//! it stands as one sign at the height of its bar, so that the whole number before it and the words behind it are one text
//! with it. Above and below such a bar stand digits only.
//! Provenance: original code. Which fractions a drawing writes, halves to 64ths, is the division of a rule in inches.

use crate::apart::one_at;
use crate::draft::heads_and_feet;
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};

/// A bar is lower than this part of its width: a hand does not draw it quite level.
const FLAT: f64 = 0.5;
/// How wide a bar is, in heights of the digits at it: at two digits, and at most between one digit and one digit. A longer one
/// is the 1 of `-1-`.
const WIDE: [f64; 2] = [0.33, 3.2];
const WIDE_ALONE: f64 = 2.2;
/// The two numbers reach at most this part of a digit beyond the bar on each side.
const BEYOND: f64 = 0.65;
/// So far from the bar the digits stand at most, and so far they reach into its box, as it can lie aslant.
const AWAY: f64 = 0.6;
const INTO: f64 = 0.3;
/// The lower one of two digits beside each other has this part of the height of the higher one, and the lower one of the two
/// numbers that of the other.
pub(crate) const LIKE: f64 = 0.6;
const LESS: f64 = 0.5;
/// Two digits beside each other have their heads and their feet so near to one height, in heights of the higher one.
const LEVEL_WITH: f64 = 0.3;
/// A digit is at most this many times as wide as high: a 4 and a 5 of a quick hand.
const DIGIT: f64 = 1.5;
/// Each stroke of an inch sign has between these parts of the height of a digit, and the sign stands at most so far above the
/// digits and behind them, in their heights.
const STROKE: [f64; 2] = [0.15, 0.65];
const FLAT_STROKE: f64 = 1.3;
const ABOVE: f64 = 1.1;
const BEHIND: f64 = 0.9;
/// A point is lower than this part of a digit.
const POINT: f64 = 0.3;
/// The letters of a word across a row have their heads and their feet so near to one line, and the next one stands at most so
/// far away, in heights of a letter.
const IN_LINE: f64 = 0.25;
const EXACT: f64 = 0.1;
const NEXT: f64 = 0.7;
/// A strip of the page with more pieces than this above and below a stroke is no text: it is not looked through.
const MOST_NEAR: usize = 2_000;
/// How high the whole fraction counts in its row, in heights of its digits: whole numbers are a little higher than these.
const IN_ROW: f64 = 1.25;

/// The pieces of one fraction, and the way in which it is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Fraction {
    pub frame: Frame,
    pub bar: usize,
    /// The pieces of each digit above the bar, and of each below it.
    pub over: Vec<Vec<usize>>,
    pub under: Vec<Vec<usize>>,
    /// The strokes of an inch sign high behind it: its feet stand above the bar, where no comma stands.
    pub inch: Vec<usize>,
}

/// Which part of a fraction a sign is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Over,
    Bar,
    Under,
    Inch,
}

pub(crate) type SpanOf<'a> = &'a dyn Fn(&[usize], &Frame) -> Span;

impl Fraction {
    pub fn pieces(&self) -> Vec<usize> {
        let digits = self.over.iter().chain(&self.under).flatten().copied();
        let more = self.inch.iter().copied().chain([self.bar]);
        digits.chain(more).collect()
    }

    /// Its signs in the order of reading.
    pub fn signs(&self) -> impl Iterator<Item = (Part, Vec<usize>)> + '_ {
        let over = self.over.iter().map(|d| (Part::Over, d.clone()));
        let under = self.under.iter().map(|d| (Part::Under, d.clone()));
        let inch = Some((Part::Inch, self.inch.clone())).filter(|(_, own)| !own.is_empty());
        over.chain([(Part::Bar, vec![self.bar])])
            .chain(under)
            .chain(inch)
    }

    pub fn part(&self, sign: &[usize]) -> Option<Part> {
        self.signs().find(|(_, own)| own == sign).map(|(p, _)| p)
    }

    /// The heads and feet of the digits above its bar, or of those below it.
    pub fn lines(&self, part: Part, span: SpanOf) -> Lines {
        let digits = match part {
            Part::Under => &self.under,
            _ => &self.over,
        };
        let spans: Vec<Span> = digits.iter().map(|d| span(d, &self.frame)).collect();
        heads_and_feet(&spans, true)
    }

    /// How high its digits are.
    pub(crate) fn digit(&self, span: SpanOf) -> f64 {
        let high = |part| self.lines(part, span).cap();
        high(Part::Over).max(high(Part::Under))
    }

    /// Its box as one sign of a row: as wide as it is, and around its bar as high as a digit of the row.
    pub fn in_row(&self, frame: &Frame, span: SpanOf) -> Span {
        let (all, bar) = (span(&self.pieces(), frame), span(&[self.bar], frame));
        let (middle, half) = ((bar.v0 + bar.v1) / 2.0, IN_ROW * self.digit(span) / 2.0);
        Span {
            v0: middle - half,
            v1: middle + half,
            ..all
        }
    }
}

/// The pieces of one number beside each other as its digits: what stands above each other, as the hat of a 5, is one.
fn digits(mut own: Vec<(usize, Span)>) -> Vec<(Vec<usize>, Span)> {
    own.sort_by(|a, b| a.1.u0.total_cmp(&b.1.u0));
    let mut out: Vec<(Vec<usize>, Span)> = Vec::new();
    for (piece, here) in own {
        if let Some((all, last)) = out.last_mut() {
            let [along, down] = last.shared(&here);
            let slim = last.wide().min(here.wide());
            if along > 0.6 * slim && down < 0.3 * last.high().min(here.high()) {
                all.push(piece);
                *last = last.and(&here);
                continue;
            }
        }
        out.push((vec![piece], here));
    }
    out
}

/// The digits on one side of a bar, and how high they are. `near`: how far a box is from the bar on that side.
fn number(
    spans: &[Span],
    bar: &Span,
    near: &dyn Fn(&Span) -> f64,
) -> Option<(Vec<Vec<usize>>, f64)> {
    let at_bar = |s: &Span| {
        let high = s.high();
        let [along, _] = s.shared(bar);
        along > -0.2 * high && near(s) < AWAY * high && near(s) > -INTO * high
    };
    let over_bar = |s: &Span| s.shared(bar)[0] > 0.3 * s.wide().min(bar.wide());
    let all = || spans.iter().enumerate().filter(|(_, s)| at_bar(s));
    let first = all().map(|(_, s)| s).filter(|s| over_bar(s));
    let first = *first.max_by(|a, b| a.high().total_cmp(&b.high()))?;
    // A slanted 1 of `16` can stand just beyond a short bar. Then it is level with the 6, which a whole number before the
    // fraction is not.
    let level = |s: &Span| {
        let most = LEVEL_WITH * first.high();
        (s.v0 - first.v0).abs() < most && (s.v1 - first.v1).abs() < most
    };
    let own = all().filter(|(_, s)| over_bar(s) || level(s));
    let own = digits(own.map(|(i, s)| (i, *s)).collect());
    let high = own.iter().map(|(_, s)| s.high()).fold(0.0, f64::max);
    // A stroke that is much lower is the end of an inch sign or dust, and no digit.
    let own: Vec<_> = own
        .into_iter()
        .filter(|(_, s)| s.high() >= LIKE * high)
        .collect();
    let (u0, u1) = own.iter().fold((f64::MAX, f64::MIN), |(a, b), (_, s)| {
        (a.min(s.u0), b.max(s.u1))
    });
    let fits = (1..=2).contains(&own.len())
        && own.iter().all(|(_, s)| s.wide() <= DIGIT * s.high())
        && bar.u0 - u0 <= BEYOND * high
        && u1 - bar.u1 <= BEYOND * high;
    fits.then(|| (own.into_iter().map(|(all, _)| all).collect(), high))
}

/// A piece too small for two strokes that stands at the feet of the number: a point.
fn is_point(s: &Span, head: &Span, high: f64) -> bool {
    s.high() < POINT * high && s.v1 > head.v1 - POINT * high
}

/// The two strokes of an inch sign among the pieces that are left: beside each other, high behind the number above the bar
/// (`head`). `high`: how high the digits are.
fn inch(mut free: Vec<(usize, Span)>, head: &Span, bar: &Span, high: f64) -> Vec<usize> {
    let end = head.u1.max(bar.u1);
    free.retain(|(_, s)| {
        (STROKE[0] * high..=STROKE[1] * high).contains(&s.high())
            && s.wide() <= FLAT_STROKE * s.high()
            && s.u0 >= head.u1 - INTO * high
            && s.u0 <= end + BEHIND * high
            && s.v0 >= head.v0 - ABOVE * high
            && s.v1 <= bar.v0
    });
    free.sort_by(|a, b| a.1.u0.total_cmp(&b.1.u0));
    match free.as_slice() {
        [(a, one), (b, two)] => {
            let [along, down] = one.shared(two);
            let (low, large) = (one.high().min(two.high()), one.high().max(two.high()));
            let pair = -along <= large && down >= 0.5 * low && low >= 0.5 * large;
            if pair { vec![*a, *b] } else { Vec::new() }
        }
        // Two strokes whose ink hangs together. A point at the feet of the number is as wide as high too, and smaller.
        [(both, s)] if s.wide() > 0.6 * s.high() && !is_point(s, head, high) => vec![*both],
        _ => Vec::new(),
    }
}

/// `TIT` of `TITLE` is no fraction on its side: its letters have their heads and feet on the two lines of the bar between them,
/// and so has the letter that comes before or after them. On the other side can stand the end of a dimension line.
/// Where no other letter stands (`DIM`), all three have them there exactly.
fn in_a_word(bar: &Span, over: &Span, under: &Span, others: &[Span]) -> bool {
    let long = bar.wide();
    let off = |s: &Span| (s.u0 - bar.u0).abs().max((s.u1 - bar.u1).abs()) / long;
    let in_line = |s: &Span| off(s) < IN_LINE;
    if off(over).max(off(under)) < EXACT {
        return true;
    }
    let near = |away: f64| (-0.1 * long..NEXT * long).contains(&away);
    let before = |s: &Span| in_line(s) && near(over.v0 - s.v1);
    let behind = |s: &Span| in_line(s) && near(s.v0 - under.v1);
    in_line(over) && others.iter().any(before) || in_line(under) && others.iter().any(behind)
}

/// All places of the page that have the form of a fraction, level or on its side. What its digits say is not known yet.
pub fn fractions(count: usize, span: SpanOf) -> Vec<Fraction> {
    let mut out: Vec<Fraction> = Vec::new();
    let mut taken = vec![false; count];
    for frame in [LEVEL, UPRIGHT] {
        let spans: Vec<Span> = (0..count).map(|i| span(&[i], &frame)).collect();
        // In the order in which they begin, so that only the neighbours of a bar are looked at.
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|a, b| spans[*a].u0.total_cmp(&spans[*b].u0));
        for (bar, own) in spans.iter().enumerate() {
            if taken[bar] || own.high() > FLAT * own.wide() {
                continue;
            }
            // No digit at this bar is higher than `highest`.
            let highest = own.wide() / WIDE[0];
            let from = order.partition_point(|i| spans[*i].u0 < own.u0 - DIGIT * highest);
            let to = order.partition_point(|i| spans[*i].u0 < own.u1 + highest);
            if to - from > MOST_NEAR {
                continue;
            }
            let near: Vec<usize> = order[from..to]
                .iter()
                .copied()
                .filter(|i| *i != bar && !taken[*i])
                .collect();
            let boxes: Vec<Span> = near.iter().map(|i| spans[*i]).collect();
            let over = number(&boxes, own, &|s| own.v0 - s.v1);
            let under = number(&boxes, own, &|s| s.v0 - own.v1);
            let (Some((over, above)), Some((under, below))) = (over, under) else {
                continue;
            };
            let (high, low) = (above.max(below), above.min(below));
            let most = if over.len().max(under.len()) == 1 {
                WIDE_ALONE
            } else {
                WIDE[1]
            };
            if low < LESS * high || !(WIDE[0] * high..=most * high).contains(&own.wide()) {
                continue;
            }
            let named = |all: Vec<Vec<usize>>| -> Vec<Vec<usize>> {
                let of = |digit: Vec<usize>| digit.iter().map(|i| near[*i]).collect();
                all.into_iter().map(of).collect()
            };
            let (over, under) = (named(over), named(under));
            let used: Vec<usize> = over.iter().chain(&under).flatten().copied().collect();
            let whole = |all: &[Vec<usize>]| {
                let all = all.iter().flatten().map(|i| &spans[*i]);
                all.fold(Span::NOTHING, |all, s| all.and(s))
            };
            let head = whole(&over);
            if in_a_word(own, &head, &whole(&under), &boxes) {
                continue;
            }
            let free = near.into_iter().filter(|i| !used.contains(i));
            let free: Vec<(usize, Span)> = free.map(|i| (i, spans[i])).collect();
            let inch = inch(free.clone(), &head, own, high);
            let left = free.iter().filter(|(i, _)| !inch.contains(i));
            let left: Vec<Span> = left.map(|(_, s)| *s).collect();
            let boxes = |all: &[Vec<usize>]| -> Vec<Span> {
                all.iter().map(|d| whole(std::slice::from_ref(d))).collect()
            };
            if one_at(&left, [&boxes(&over), &boxes(&under)]) {
                continue;
            }
            let found = Fraction {
                frame,
                bar,
                inch,
                over,
                under,
            };
            found.pieces().iter().for_each(|i| taken[*i] = true);
            out.push(found);
        }
    }
    out
}

/// A fraction that a rule in inches has: halves to 64ths, and no number above the bar that could be made smaller.
pub fn of_a_rule(over: &str, under: &str) -> bool {
    let number = |text: &str| text.parse::<u32>().ok().filter(|_| !text.starts_with('0'));
    match (number(over), number(under)) {
        (Some(over), Some(under)) => {
            [2, 4, 8, 16, 32, 64].contains(&under) && over < under && over % 2 == 1
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(all: &[[f64; 4]], turned: bool) -> Vec<Fraction> {
        let span = |which: &[usize], frame: &Frame| {
            which.iter().fold(Span::NOTHING, |a, i| {
                let [x0, y0, x1, y1] = all[*i];
                // On its side: a quarter against the clock.
                let at = |x: f64, y: f64| if turned { [y, 300.0 - x] } else { [x, y] };
                a.with(frame.of(at(x0, y0)), 0.0)
                    .with(frame.of(at(x1, y1)), 0.0)
            })
        };
        fractions(all.len(), &span)
    }

    /// 13 over 16, with a whole 2 before it and an inch sign behind it.
    const SIZE: [[f64; 4]; 8] = [
        [0.0, 7.0, 7.0, 18.0],
        [10.0, 0.0, 12.0, 10.0],
        [13.0, 0.0, 19.0, 10.0],
        [9.0, 12.0, 21.0, 13.0],
        [10.0, 15.0, 12.0, 25.0],
        [13.0, 15.0, 19.0, 25.0],
        [21.5, 0.0, 22.0, 4.0],
        [23.0, 0.0, 23.5, 4.0],
    ];

    #[test]
    fn digits_above_and_below_a_flat_bar_are_a_fraction_level_and_on_its_side() {
        for (turned, frame) in [(false, LEVEL), (true, UPRIGHT)] {
            let all = found(&SIZE, turned);
            assert_eq!(all.len(), 1, "on its side: {turned}");
            assert_eq!(all[0].frame, frame);
            assert_eq!((all[0].bar, &all[0].over), (3, &vec![vec![1], vec![2]]));
            assert_eq!(all[0].under, [vec![4], vec![5]]);
            assert_eq!(all[0].inch, [6, 7], "the inch sign behind it");
        }
    }

    #[test]
    fn a_plus_and_a_number_at_a_line_are_no_fractions() {
        // A plus over its bar, and a number over a line that goes on.
        let plus = [[0.0, 0.0, 6.0, 6.0], [0.0, 8.0, 6.0, 9.0]];
        assert!(found(&plus, false).is_empty());
        let line = [
            [20.0, 0.0, 26.0, 10.0],
            [0.0, 12.0, 46.0, 12.5],
            [20.0, 15.0, 26.0, 25.0],
        ];
        assert!(found(&line, false).is_empty());
    }

    #[test]
    fn three_letters_of_a_word_are_no_fraction_on_its_side() {
        let word = [
            [0.0, 0.0, 7.0, 10.0],
            [9.0, 0.0, 10.5, 10.0],
            [12.0, 0.0, 19.0, 10.0],
            [21.0, 0.0, 27.0, 10.0],
        ];
        assert!(found(&word, false).is_empty());
        assert!(found(&word, true).is_empty());
        assert!(found(&word[..3], false).is_empty(), "three letters alone");
    }

    #[test]
    fn a_fraction_of_a_rule() {
        for (over, under) in [("1", "2"), ("13", "16"), ("63", "64")] {
            assert!(of_a_rule(over, under), "{over}/{under}");
        }
        for (over, under) in [
            ("3", "2"),
            ("1", "3"),
            ("2", "4"),
            ("1", "18"),
            ("", "8"),
            ("0", "8"),
            ("�", "8"),
        ] {
            assert!(!of_a_rule(over, under), "{over}/{under}");
        }
    }
}
