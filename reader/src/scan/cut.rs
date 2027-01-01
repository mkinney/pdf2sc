//! Cuts the pieces of ink that can be letters of one height free from the lines that they touch.
//! Provenance: original code; how a number is cut free from its line follows `web/page/scan.js`, of this repository.

use super::beside;
use super::grey::{Ink, Piece, Pieces};

/// Heights of a capital: no stroke of a letter is so long.
const LINE: f64 = 1.7;
/// So many pieces like a square bracket stand on a sheet whose sizes have a second unit in brackets.
const BRACKETS: usize = 8;

/// The pieces that can be letters. A number that touches its line stands free when the long lines are out; of what is cut so, only
/// pieces as large as a letter are taken, as the rest are ends of lines. Where `whole` has no number any more, a letter was read.
/// Behind them those that are as large as a letter and were taken for the barb of an arrow or the edge of a line: one of them can be a
/// digit all the same (beside.rs). And so can one that went whole as a line: a 1 of a size can be as long as a line beside small
/// letters. These have no number of their own.
pub fn letters(ink: &Ink, whole: &Pieces, cap: f64) -> Option<(Pieces, Vec<Piece>, Vec<Piece>)> {
    let mut free = ink.without_lines((LINE * cap) as usize);
    for (b, id) in free.b.iter_mut().zip(&whole.id) {
        *b &= u8::from(*id != 0);
    }
    let mut cut = free.pieces()?;
    drop(free);
    let mut from = vec![0_u16; cut.list.len() + 1];
    for (own, old) in cut.id.iter().zip(&whole.id) {
        from[usize::from(*own)] = *old;
    }
    // By its number, not by its place: the pieces of shaded pictures are out of the list.
    let mut pixels = vec![0; usize::from(u16::MAX) + 1];
    for o in &whole.list {
        pixels[usize::from(o.id)] = o.n;
    }
    let id = &cut.id;
    // 40 [1.575in] stands on its line with the brackets. There an n is a letter too, and so is a bracket.
    let brackets = cut.list.iter().filter(|p| is_bracket(p, cap)).count();
    let sizes = if brackets >= BRACKETS {
        0.65..1.45
    } else {
        0.8..1.25
    };
    let mut barbs = Vec::new();
    cut.list.retain(|p| {
        let same = pixels[usize::from(from[usize::from(p.id)])] == p.n;
        let [w, h] = [p.wide(), p.high()].map(|n| n as f64 / cap);
        let is_letter = |v: f64| sizes.contains(&v);
        // A point is small.
        if same || w.max(h) < 0.3 {
            return true;
        }
        let large = is_letter(w.max(h)) || is_letter(w.min(h));
        let barb = large && is_barb(ink, id, p);
        if barb {
            barbs.push(*p);
        }
        large && !barb
    });
    // What a pass before this one has read is no line.
    let mut gone = vec![false; usize::from(u16::MAX) + 1];
    whole.id.iter().for_each(|id| gone[usize::from(*id)] = true);
    for p in &cut.list {
        gone[usize::from(from[usize::from(p.id)])] = false;
    }
    let erased = whole.list.iter().filter(|p| gone[usize::from(p.id)]);
    let erased = erased.map(|p| Piece {
        id: beside::ERASED,
        ..*p
    });
    let erased = erased.collect();
    Some((cut, barbs, erased))
}

/// Higher than a capital, slim, and not one plain stroke.
fn is_bracket(p: &Piece, cap: f64) -> bool {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    let (long, short) = (w.max(h) / cap, w.min(h) / cap);
    let share = p.n as f64 / (w * h);
    (1.22..1.5).contains(&long) && (0.15..0.42).contains(&short) && (0.25..0.75).contains(&share)
}

/// Is this left of an arrow or of a thick line that was taken out? It lies along that line, and it is one pixel thin
/// (the edge of the line) or narrows to one end (a barb). A 1 beside a line does neither.
fn is_barb(ink: &Ink, id: &[u16], p: &Piece) -> bool {
    let (w, h) = (p.wide(), p.high());
    if 10 * w.min(h) > 4 * w.max(h) {
        return false;
    }
    let at = |along: usize, across: usize| {
        if w > h {
            across * ink.w + along
        } else {
            along * ink.w + across
        }
    };
    let [[from, to], [low, high]] = if w > h {
        [[p.x0, p.x1], [p.y0, p.y1]]
    } else {
        [[p.y0, p.y1], [p.x0, p.x1]]
    };
    let beside = |c: usize| {
        let gone = |i: usize| ink.b.get(i) == Some(&1) && id[i] == 0;
        (from..=to).filter(|k| gone(at(*k, c))).count()
    };
    let touch = beside(low.saturating_sub(1)).max(beside(high + 1));
    let third = w.max(h) / 3;
    let mass = |a: usize, b: usize| {
        (a..=b)
            .flat_map(|k| (low..=high).map(move |c| (k, c)))
            .filter(|(k, c)| id[at(*k, *c)] == p.id)
            .count()
    };
    let (one, two) = (mass(from, from + third), mass(to - third, to));
    let is_edge = 10 * p.n <= 13 * w.max(h);
    2 * touch > w.max(h) && (is_edge || 100 * one.max(two) > 135 * one.min(two))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stroke as long as a line goes whole, and it is told: it can be a 1 of larger letters. Not when it was read before.
    #[test]
    fn a_stroke_that_went_whole_is_told_once() {
        let (w, h) = (60, 60);
        let mut b = vec![0; w * h];
        (10..50).for_each(|y| b[y * w + 20..y * w + 23].fill(1));
        let ink = Ink { w, h, b };
        let mut whole = ink.pieces().unwrap();
        let told = |whole: &Pieces| letters(&ink, whole, 20.0).unwrap().2.len();
        assert_eq!(told(&whole), 1);
        whole.id.fill(0);
        assert_eq!(told(&whole), 0);
    }
}
