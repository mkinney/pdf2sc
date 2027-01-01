//! Takes the specks of old scans out before anything is measured. What can be the point of a number stays: it stands at the foot of a letter.
//! Provenance: original code.

use super::grey::{Grey, Ink, Piece, Pieces};
use super::heights::heights;

/// Heights of a letter: a speck is smaller, a point stands so near to a letter, and so near to its foot.
const SMALL: f64 = 0.3;
const NEAR: f64 = 0.5;
const FOOT: f64 = 0.15;
/// A sheet has specks when so many pieces belong to no letter and stand all over it: a dotted line stands in few places.
const LEAST: usize = 60;
const CELLS: usize = 10;
const SHARE: f64 = 0.4;

/// The ink of a picture in pieces.
pub struct Inked {
    pub ink: Ink,
    pub all: Pieces,
    /// It had specks, so a point can be one too.
    pub specked: bool,
}

/// Is the piece at the foot of this letter, beside it? A letter that is wider than high is read from the right.
fn is_point_of(p: &Piece, l: &Piece) -> bool {
    let high = l.high().max(l.wide()) as f64;
    let gap = |a: [usize; 2], b: [usize; 2]| {
        (a[0] as f64 - b[1] as f64)
            .max(b[0] as f64 - a[1] as f64)
            .max(0.0)
    };
    let (dx, dy) = (
        gap([p.x0, p.x1], [l.x0, l.x1]),
        gap([p.y0, p.y1], [l.y0, l.y1]),
    );
    let foot = |a: usize, b: usize| (a as f64 - b as f64).abs() < FOOT * high + 1.0;
    // Beside it, and not over or under it.
    let is_beside = |along: f64, across: f64| across == 0.0 && along > 0.0 && along < NEAR * high;
    if l.high() >= l.wide() {
        is_beside(dx, dy) && foot(p.y1, l.y1)
    } else {
        is_beside(dy, dx) && foot(p.x1, l.x1)
    }
}

/// Letters by the square of the sheet in which their middle lies.
struct Near<'a> {
    side: usize,
    wide: usize,
    squares: Vec<Vec<&'a Piece>>,
}

impl<'a> Near<'a> {
    fn of(letters: impl Iterator<Item = &'a Piece>, ink: &Ink, side: usize) -> Self {
        let wide = ink.w / side + 1;
        let mut squares = vec![Vec::new(); wide * (ink.h / side + 1)];
        for l in letters {
            let [x, y] = [l.x0 + l.x1, l.y0 + l.y1].map(|v| v / 2 / side);
            squares[y * wide + x].push(l);
        }
        Self {
            side,
            wide,
            squares,
        }
    }

    fn around(&self, p: &Piece) -> impl Iterator<Item = &'a Piece> {
        let (x, y) = (p.x0 / self.side, p.y0 / self.side);
        let high = self.squares.len() / self.wide;
        let rows = y.saturating_sub(1)..(y + 2).min(high);
        let all = rows.flat_map(move |j| {
            (x.saturating_sub(1)..(x + 2).min(self.wide)).map(move |i| j * self.wide + i)
        });
        all.flat_map(|k| self.squares[k].iter().copied())
    }
}

/// Takes the specks out, when there are many all over the sheet.
fn cleaned(ink: &mut Ink, all: &mut Pieces) -> bool {
    let Some(cap) = heights(&all.list).into_iter().next() else {
        return false;
    };
    let size = |p: &Piece| p.wide().max(p.high()) as f64;
    let is_letter = |p: &&Piece| (0.6 * cap..4.0 * cap).contains(&size(p));
    let near = Near::of(
        all.list.iter().filter(is_letter),
        ink,
        (4.0 * cap) as usize + 1,
    );
    let is_speck = |p: &&Piece| size(p) < SMALL * cap && !near.around(p).any(|l| is_point_of(p, l));
    let mut gone = vec![false; usize::from(u16::MAX) + 1];
    let mut cells = [false; CELLS * CELLS];
    let mut count = 0;
    for p in all.list.iter().filter(is_speck) {
        gone[usize::from(p.id)] = true;
        cells[p.y0 * CELLS / ink.h * CELLS + p.x0 * CELLS / ink.w] = true;
        count += 1;
    }
    let share = cells.iter().filter(|c| **c).count() as f64 / cells.len() as f64;
    if count < LEAST || share < SHARE {
        return false;
    }
    all.list.retain(|p| !gone[usize::from(p.id)]);
    for (b, id) in ink.b.iter_mut().zip(&mut all.id) {
        if gone[usize::from(*id)] {
            (*b, *id) = (0, 0);
        }
    }
    true
}

/// Without single pixels and pairs of them. On most sheets nothing else is so small.
fn without_dust(ink: &mut Ink) {
    let w = ink.w;
    let around = |b: &[u8], i: usize| -> usize {
        let rows = [i - w - 1, i - 1, i + w - 1];
        let all: u8 = rows.iter().flat_map(|k| &b[*k..k + 3]).sum();
        usize::from(all) - 1
    };
    let inner = (w + 1)..(ink.b.len().saturating_sub(w + 1));
    let few: Vec<usize> = inner
        .filter(|i| ink.b[*i] == 1 && around(&ink.b, *i) <= 1)
        .collect();
    let is_dust = |i: &usize| {
        let rows = [i - w - 1, i - 1, i + w - 1];
        let mut other = rows.iter().flat_map(|k| *k..k + 3).filter(|k| k != i);
        // Its one neighbour has no other: the end of a thin line has one that goes on.
        other.all(|k| ink.b[k] == 0 || few.binary_search(&k).is_ok())
    };
    let dust: Vec<usize> = few.iter().copied().filter(is_dust).collect();
    dust.into_iter().for_each(|i| ink.b[i] = 0);
}

/// The ink of the picture without its specks. None: there is far too much on it.
pub fn inked(pic: &Grey, paper: u8, reach: usize) -> Option<Inked> {
    let mut ink = pic.ink(paper, reach);
    let mut dusty = false;
    let mut all = match ink.pieces() {
        Some(all) => all,
        None => {
            without_dust(&mut ink);
            dusty = true;
            ink.pieces()?
        }
    };
    let specked = cleaned(&mut ink, &mut all) || dusty;
    Some(Inked { ink, all, specked })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Thirty letters as rings of 20 pixels, in rows of ten, and small squares of `size` at these places.
    fn sheet(squares: &[[usize; 2]], size: usize) -> Ink {
        let (w, h) = (1000, 1000);
        let mut b = vec![0; w * h];
        for k in 0..30 {
            let (x0, y0) = (100 + 30 * (k % 10), 100 + 200 * (k / 10));
            for y in 0..20_usize {
                for x in 0..14_usize {
                    if !(3..17).contains(&y) || !(3..11).contains(&x) {
                        b[(y0 + y) * w + x0 + x] = 1;
                    }
                }
            }
        }
        for [x, y] in squares {
            (*y..y + size).for_each(|y| b[y * w + x..y * w + x + size].fill(1));
        }
        Ink { w, h, b }
    }

    fn left(squares: &[[usize; 2]]) -> (bool, usize) {
        let mut ink = sheet(squares, 3);
        let mut all = ink.pieces().unwrap();
        let had = cleaned(&mut ink, &mut all);
        assert_eq!(ink.pieces().unwrap().list.len(), all.list.len());
        (had, all.list.len())
    }

    #[test]
    fn specks_go_and_the_points_of_numbers_and_dotted_lines_stay() {
        let mut all: Vec<[usize; 2]> = (0..100)
            .map(|k| [20 + 95 * (k % 10), 42 + 90 * (k / 10)])
            .collect();
        // Between two letters at their foot, and one as high as their middle.
        all.extend([[118, 117], [148, 108]]);
        assert_eq!(left(&all), (true, 31));
        let dots: Vec<[usize; 2]> = (0..150).map(|k| [50 + 6 * k, 800]).collect();
        assert_eq!(left(&dots), (false, 180));
    }

    #[test]
    fn single_pixels_go_and_a_thin_line_keeps_its_ends() {
        let mut ink = sheet(&[[500, 900], [600, 900], [601, 901]], 1);
        ink.b[950 * 1000 + 100..950 * 1000 + 140].fill(1);
        let before = ink.b.iter().filter(|b| **b == 1).count();
        without_dust(&mut ink);
        assert_eq!(ink.b.iter().filter(|b| **b == 1).count(), before - 3);
    }
}
