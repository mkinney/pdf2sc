//! A row of signs as the reader gets it, and what leads a sign that stands alone.
//! Provenance: original code.

use crate::fraction::Fraction;
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::ink::Named;
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::small;

/// A point reaches at most this far below the feet of its row, in heights of a capital.
const BELOW: f64 = 0.25;

/// A row of signs, in the order in which they are read.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub frame: Frame,
    pub lines: Lines,
    /// The pieces of each sign that are read, by their numbers.
    pub signs: Vec<Vec<usize>>,
    /// The pieces of a ring or box around each sign: mostly none.
    pub rings: Vec<Vec<usize>>,
    pub spans: Vec<Span>,
    /// The height of its capitals is known: from the row itself, from the one who asks, or from a text near it.
    pub led: bool,
    /// A text that the PDF names stands near it.
    pub beside: bool,
    /// A piece that stood in the row was too large for a sign and was left out: a line that runs through the row.
    pub crossed: bool,
    /// The small marks that were put to this row from elsewhere: when the row says nothing, they are read by themselves.
    pub guests: Vec<usize>,
    /// Its fractions with a level bar. Their digits and bars stand among `signs`, each as wide as its whole fraction.
    pub fractions: Vec<Fraction>,
    /// Its numbers that have the form of a fraction with another one and are none, by a small mark: their digits, their
    /// marks, and the marks of the other number.
    pub halves: Vec<[Vec<usize>; 3]>,
    /// Its capitals are much higher than those of the page: it can be lines of the drawing.
    pub large: bool,
    /// A small mark that stands at it was taken away again, or put to another row: it can have been its point.
    pub parted: bool,
}

impl Row {
    /// The small marks that were put to this row and do not belong to it: `signs` is what the row says with them. Where more
    /// than half of its own signs are sure, all marks belong to it. Where they are not, it can be lines of the drawing, or
    /// letters by hand: then a mark belongs to it that reads as one where such a mark stands, beside signs that say something.
    /// Taken away from between two digits it would leave another number: 1.500 and 1500.
    pub fn strangers(&self, signs: &[Sign]) -> Vec<usize> {
        let guest = |pieces: &[usize]| pieces.iter().any(|p| self.guests.contains(p));
        let hosts = || signs.iter().zip(&self.signs).filter(|(_, p)| !guest(p));
        // A bar says something beside a sign that says something and is no bar.
        let most = |says: &dyn Fn(&Sign) -> bool| {
            let firm = hosts().any(|(s, _)| says(s) && !s.bare);
            firm && 2 * hosts().filter(|(s, _)| says(s)).count() > hosts().count()
        };
        // What stands at a fraction was told before (`apart.rs`): its place says to what it belongs.
        if !self.fractions.is_empty() {
            return Vec::new();
        }
        let framed = self.rings.iter().any(|r| !r.is_empty());
        // One sign in its ring with a mark put to it that makes no text with it: the mark is the tick of a line.
        if most(&|s| s.sure) || (framed && hosts().count() != 1) {
            return Vec::new();
        }
        if self.large || !most(&|s| s.letter != NONE && !s.nothing && !small(s.letter)) {
            return self.guests.clone();
        }
        let last = signs.len().saturating_sub(1);
        let low = self.lines.base + BELOW * self.lines.cap();
        let belongs = |i: usize, sign: &Sign| match sign.letter {
            // At the end of a row a dash is what is left of a dimension line as likely as a minus.
            '-' | '_' | '=' => i > 0 && i < last,
            // No number ends with a colon: two dashes of the limits behind it look like one.
            ':' | ';' => i > 0 && (i < last || !signs[i - 1].letter.is_ascii_digit()),
            '.' => self.spans.get(i).is_some_and(|s| s.v1 <= low),
            // A sign of more than one piece: the bar of a ± is a mark below a plus.
            '±' | 'i' | 'j' => true,
            c => small(c) && i > 0,
        };
        let marks = signs.iter().zip(&self.signs).enumerate();
        let strange = marks.filter(|(i, (sign, _))| !belongs(*i, sign));
        let pieces = strange.flat_map(|(_, (_, pieces))| pieces);
        let pieces = pieces.filter(|p| self.guests.contains(p));
        pieces.copied().collect()
    }

    /// The row without these small marks that were put to it. A sign that was made of a mark and a piece of the row keeps
    /// the piece. `span`: the box of some pieces in the frame of the row.
    pub fn without(&self, marks: &[usize], span: &dyn Fn(&[usize]) -> Span) -> Row {
        let own = |sign: &Vec<usize>| -> Vec<usize> {
            let stays = sign.iter().filter(|p| !marks.contains(p));
            stays.copied().collect()
        };
        let signs: Vec<Vec<usize>> = self.signs.iter().map(own).collect();
        let keep: Vec<bool> = signs.iter().map(|s| !s.is_empty()).collect();
        let kept = |all: &Vec<Vec<usize>>| -> Vec<Vec<usize>> {
            let all = all.iter().zip(&keep).filter(|(_, k)| **k);
            all.map(|(s, _)| s.clone()).collect()
        };
        let (signs, rings) = (kept(&signs), kept(&self.rings));
        let whole =
            |(sign, ring): (&Vec<usize>, &Vec<usize>)| span(&[&sign[..], &ring[..]].concat());
        let mut lines = self.lines;
        lines.placed = signs.len() > 1;
        Row {
            lines,
            spans: signs.iter().zip(&rings).map(whole).collect(),
            signs,
            rings,
            guests: own(&self.guests),
            parted: true,
            ..self.clone()
        }
    }

    /// A sign in its ring is no mark that was put to a row: it is a sign of its own.
    pub fn ringed_are_hosts(&mut self) {
        let ringed = self.signs.iter().zip(&self.rings);
        let ringed: Vec<usize> = ringed
            .filter(|(_, ring)| !ring.is_empty())
            .flat_map(|(sign, _)| sign.clone())
            .collect();
        self.guests.retain(|p| !ringed.contains(p));
    }

    /// All its pieces, those of rings too.
    pub fn pieces(&self) -> Vec<usize> {
        let all = self.signs.iter().chain(&self.rings);
        all.flatten().copied().collect()
    }
}

/// What says how a sign alone is to be read: a row or a named text near it, with its box on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    pub area: Span,
    pub frame: Frame,
    pub cap: f64,
}

/// What a named text says about a sign that stands alone beside it: which way it is read, and how high a capital is.
/// Its box is the box of its capitals.
pub fn lead(named: &Named) -> Lead {
    let a = named.area;
    let area = Span {
        u0: a.left,
        u1: a.right,
        v0: a.top,
        v1: a.bottom,
    };
    let upright = area.high() > 1.3 * area.wide() && named.letters.chars().count() > 1;
    let (frame, thick) = if upright {
        (UPRIGHT, area.wide())
    } else {
        (LEVEL, area.high())
    };
    Lead {
        area,
        frame,
        cap: thick,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of signs of one piece each, a capital 10 high. `says`: a letter, `?` behind it when it is not sure, `*` behind it
    /// when it is a small mark that was put to the row. A mark stands at the feet of the row, or `low` below them.
    fn strangers(says: &str, low: f64) -> String {
        let (mut signs, mut spans, mut guests) = (Vec::new(), Vec::new(), Vec::new());
        for c in says.chars() {
            match (c, signs.last_mut()) {
                ('?', Some(Sign { sure, .. })) => *sure = false,
                ('*', _) => guests.push(signs.len() - 1),
                _ => signs.push(Sign {
                    letter: if c == '#' { NONE } else { c },
                    alts: Vec::new(),
                    sure: c != '#',
                    open: false,
                    bare: "1Il.-".contains(c),
                    nothing: false,
                }),
            }
        }
        for i in 0..signs.len() {
            let (u0, mark) = (8.0 * i as f64, guests.contains(&i));
            spans.push(Span {
                u0,
                u1: u0 + 6.0,
                v0: if mark { 9.0 + low } else { 0.0 },
                v1: if mark { 10.0 + low } else { 10.0 },
            });
        }
        let row = Row {
            frame: LEVEL,
            lines: Lines {
                top: 0.0,
                base: 10.0,
                placed: true,
            },
            signs: (0..signs.len()).map(|i| vec![i]).collect(),
            rings: vec![Vec::new(); signs.len()],
            spans: spans.clone(),
            led: true,
            beside: false,
            crossed: false,
            guests,
            large: false,
            parted: false,
            fractions: Vec::new(),
            halves: Vec::new(),
        };
        let strange = row.strangers(&signs);
        let large = Row {
            large: true,
            ..row.clone()
        };
        if signs.iter().any(|s| !s.sure) {
            assert_eq!(large.strangers(&signs), row.guests, "lines of the drawing");
        }
        let span = |which: &[usize]| which.iter().fold(Span::NOTHING, |a, i| a.and(&spans[*i]));
        let rest = row.without(&strange, &span);
        assert!(rest.signs.len() + strange.len() == signs.len() && rest.parted);
        strange.iter().map(|i| signs[*i].letter).collect()
    }

    #[test]
    fn a_point_stays_in_its_number_also_where_the_digits_are_not_sure() {
        for stays in [
            "1?.*5?0?0?",
            "0?.*8?",
            ".*3?#5?",
            "+?.*0?0?5?",
            "0?-*3?0?",
            "A?:*B?",
            "N?O?T?E?:*",
            "6?\"*",
        ] {
            assert_eq!(strangers(stays, 0.0), "", "{stays}");
        }
    }

    #[test]
    fn what_is_no_mark_or_stands_where_none_does_is_read_apart() {
        for (says, apart) in [
            ("L?L?J?c*1*", "c1"),
            ("7?-*", "-"),
            ("-*7?.*5?", "-"),
            ("'*1?5?", "'"),
            ("4?7?:*", ":"),
            ("##.*4?", "."),
            ("1?1?.*", "."),
        ] {
            assert_eq!(strangers(says, 0.0), apart, "{says}");
        }
        assert_eq!(strangers("4?.*7?", 3.0), ".", "a speck below the row");
        assert_eq!(
            strangers("47-*", 0.0),
            "",
            "a row that is sure keeps its marks"
        );
    }
}
