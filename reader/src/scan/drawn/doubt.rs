//! What a row of drawn letters says that was read, and may not be so (#492): ink of it that is left over, a V whose strokes stand upright, and
//! a row of rounds or of other closed outlines alone, which can be the holes of the part.
//! Provenance: original code.

use crate::Text;
use crate::scan::sheet::{CAPITAL, Doubtful};
use crate::scan::text::Said;
use std::collections::HashSet;

/// Heights of a capital: so far beside a row a lost sign of it can stand.
const LOST: f64 = 0.3;
/// Letters that a hole or a slot looks like, those that a notch or a round end does, and what can stand between them.
const CLOSED: &str = "0OoDQ";
const OPEN: &str = "CcUu()";
const BETWEEN: &str = " .\u{fffd}";
/// Heights of a capital: so far apart are two words of one line at most, and so little higher or lower is the second.
const WORDS: f64 = 1.5;
const LINE: f64 = 0.15;

/// Has this row no other sign than rounds? Then its strokes can be edges of the part as well, and nothing says that they are a text. One
/// open letter alone is a text: a C for a change of the sheet, or the sign of a counterbore, which is read as a U.
pub fn is_of_rounds(s: &Said) -> bool {
    let count = |some: &str| s.text.chars().filter(|c| some.contains(*c)).count();
    let (closed, open) = (count(CLOSED), count(OPEN));
    let is_all = closed + open + count(BETWEEN) == s.text.chars().count();
    let has_v = s.unsure.iter().any(|d| matches!(d.other, Some('V' | 'v')));
    is_all && !has_v && (closed > 0 || open > 1)
}

/// What was read of the shapes of a page.
#[derive(Default)]
pub(crate) struct Read {
    pub texts: Vec<Text>,
    /// The shapes that are letters of these texts, by their place in the list.
    pub taken: HashSet<usize>,
    /// Texts, by their place in the list, whose strokes can be windows of the part, and these strokes: only who knows what such a text is
    /// used for can say that they are letters.
    pub open: Vec<(usize, Vec<usize>)>,
    /// Rows of rounds alone, with their shapes, and rows of other windows.
    pub(super) rounds: Vec<(Text, Vec<usize>)>,
    pub(super) windows: Vec<(Text, Vec<usize>)>,
}

/// Can all signs of this row be edges of the part? A letter with open ends speaks for a text, but not the same form again and again.
/// `signs`: of each, whether it can be a window, and the number of its outline.
pub fn can_be_windows(signs: impl Iterator<Item = (bool, usize)>) -> bool {
    let letters = signs.filter(|(is_window, _)| !is_window);
    let letters: Vec<usize> = letters.map(|(_, form)| form).collect();
    letters.len() != 1 && letters.iter().all(|form| *form == letters[0])
}

/// Does this text, which is more than rounds, stand on the line of such a row, a word away from it? Then the row is of it, as the 0 of 0 1 2.
fn goes_on(row: &Text, t: &Text) -> bool {
    let cap = CAPITAL * row.height;
    let (x, y) = (t.at[0] - row.at[0], t.at[1] - row.at[1]);
    let along = row.along[0] * x + row.along[1] * y;
    let up = row.along[1] * x - row.along[0] * y;
    let is_same = (CAPITAL * t.height / cap - 1.0).abs() < LINE
        && row.along[0] * t.along[0] + row.along[1] * t.along[1] > 0.99;
    let gap = (along - row.width).max(-along - t.width);
    is_same && up.abs() < LINE * cap && gap < WORDS * cap
}

impl Read {
    pub fn take(&mut self, (text, shapes): (Text, Vec<usize>)) {
        self.texts.push(text);
        self.taken.extend(shapes);
    }

    /// Of the rows that can be windows those that go on from a text that is one for sure. Of the others a row of rounds is no text, and what
    /// else was read stays open.
    pub fn take_rest(&mut self) {
        let sure = self.texts.len();
        let rounds = std::mem::take(&mut self.rounds).into_iter();
        let windows = std::mem::take(&mut self.windows).into_iter();
        let all = rounds.map(|r| (r, true)).chain(windows.map(|r| (r, false)));
        for (row, is_round) in all {
            if self.texts[..sure].iter().any(|t| goes_on(&row.0, t)) {
                self.take(row);
            } else if !is_round {
                self.open.push((self.texts.len(), row.1));
                self.texts.push(row.0);
            }
        }
    }
}

/// The strokes of this sign of a row meet in a point at its foot: as a U it has a doubt, for some letters have a V with two upright sides.
pub fn pointed(s: &mut Said, sign: usize) {
    let at = s.place_of(sign);
    if let Some(c) = s.text.chars().nth(sign).filter(|c| matches!(c, 'U' | 'u')) {
        s.unsure.push(Doubtful {
            at,
            sign: c,
            other: Some(if c == 'U' { 'V' } else { 'v' }),
            lost: false,
            second: false,
        });
    }
}

/// Ink that was not read and stands in a text that was: a point or a digit of it can be lost.
pub fn doubted(texts: &mut [Text], [x0, y0, x1, y1]: [f64; 4]) {
    let at = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    for t in texts {
        let (x, y) = (at[0] - t.at[0], at[1] - t.at[1]);
        let along = t.along[0] * x + t.along[1] * y;
        let up = t.along[1] * x - t.along[0] * y;
        let cap = CAPITAL * t.height;
        let is_in = (-LOST * cap..t.width + LOST * cap).contains(&along);
        if is_in && (-LOST * cap..(1.0 + LOST) * cap).contains(&up) {
            t.unclear.push(Doubtful {
                at,
                sign: '.',
                other: None,
                lost: false,
                second: false,
            });
        }
    }
}
