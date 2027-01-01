//! Small letters that run together in a coarse picture look like one sign of the sizes: TIT of TITLE is an 8 on its side. Such a one is
//! left for the letters that it stands among.
//! Provenance: original code.

use super::grey::Piece;
use super::heights::APART;
use super::signs::LEVEL;
use super::text::Said;
use std::collections::HashSet;

/// Heights of the small letters: the next one in a word is nearer than this.
const NEAR: f64 = 0.6;
/// Heights of the small letters: the heads and feet of a row are at most so far from one line.
const IN_ROW: f64 = 0.2;

/// Is this one sign on its side a piece of a level word? It is as high on the sheet as the small letters (`next`), and one of them
/// (`later`) stands beside it in its row. It can look like an 8 without a doubt.
fn is_of_word(s: &Said, pieces: &[Piece], later: &HashSet<u16>, next: f64) -> bool {
    if s.way == LEVEL || s.text.chars().count() != 1 {
        return false;
    }
    let mut own = pieces.iter().filter(|p| s.ids.contains(&p.id));
    let Some(first) = own.next() else {
        return false;
    };
    let [x0, x1, y0, y1] = own.fold([first.x0, first.x1, first.y0, first.y1], |b, p| {
        [
            b[0].min(p.x0),
            b[1].max(p.x1),
            b[2].min(p.y0),
            b[3].max(p.y1),
        ]
    });
    let high = (y1 - y0 + 1) as f64;
    let in_row = |p: &&Piece| {
        let off = p.y0.abs_diff(y0).max(p.y1.abs_diff(y1)) as f64;
        let gap = p.x0.saturating_sub(x1).max(x0.saturating_sub(p.x1)) as f64;
        later.contains(&p.id) && off <= (IN_ROW * next).max(1.0) && gap > 0.0 && gap < NEAR * next
    };
    high < APART * next && next < APART * high && pieces.iter().filter(in_row).count() > 0
}

/// Takes such signs out of what was read, and their ink out of `taken`, so that the pass over the small letters has it.
pub fn left(
    said: &mut Vec<Said>,
    pieces: &[Piece],
    later: &HashSet<u16>,
    taken: &mut HashSet<u16>,
    next: f64,
) {
    said.retain(|s| {
        let goes = is_of_word(s, pieces, later, next);
        if goes {
            taken.retain(|id| !s.ids.contains(id));
        }
        !goes
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::UP;

    fn piece(id: u16, [x0, y0, x1, y1]: [usize; 4]) -> Piece {
        Piece {
            id,
            x0,
            x1,
            y0,
            y1,
            n: 30,
        }
    }

    #[test]
    fn letters_that_run_together_wait_for_their_own_height() {
        // TIT as one piece with its L behind it; and the same sign at an upright line, with nothing beside it.
        let word = piece(1, [100, 50, 114, 59]);
        let next = piece(2, [117, 50, 122, 59]);
        let far = piece(3, [217, 50, 222, 59]);
        let below = piece(4, [117, 62, 122, 71]);
        let later = HashSet::from([2, 3, 4]);
        for (other, way, stays) in [
            (next, UP, false),
            (next, LEVEL, true),
            (far, UP, true),
            (below, UP, true),
        ] {
            let mut said = vec![Said {
                text: "8".into(),
                unsure: Vec::new(),
                way,
                at: [114.0, 59.0],
                long: 9.0,
                cap: 14.0,
                ids: vec![1],
                ends: vec![9.0],
            }];
            let mut taken = HashSet::from([1]);
            left(&mut said, &[word, other], &later, &mut taken, 10.0);
            assert_eq!(said.len(), usize::from(stays), "{other:?} {way:?}");
            assert_eq!(taken.len(), usize::from(stays));
        }
    }
}
