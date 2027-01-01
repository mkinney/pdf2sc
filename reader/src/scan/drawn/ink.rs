//! Paints the small filled shapes of a page, each alone, and puts the rows of them on one sheet of letters: only these are ever a
//! picture, and the net of this folder reads them there.
//! Provenance: original code. A shape is painted by counting the outlines that a ray crosses, four rays for each row of pixels, which is
//! the textbook way.

use crate::scan::grey::{Grey, Piece};
use crate::scan::words::Word;
use crate::shapes::Point;

const RAYS: usize = 4;
/// How dark a pixel of ink is at least: as in a picture, whose ink is nearly half as dark as its darkest place.
const INK: u8 = 115;
const PAPER: u8 = 255;
/// Pixels: the sheet is about so wide, and so much paper is around each row.
const WIDE: usize = 2048;
const ROOM: usize = 3;
const MOST_PIXELS: usize = 12_500_000;

/// One shape as a small picture: 255 is ink.
pub struct Patch {
    pub w: usize,
    pub h: usize,
    dark: Vec<u8>,
}

impl Patch {
    /// The outlines are in pixels, from the corner of their box on. So two shapes that are the same are the same pixels.
    pub fn of(rings: &[Vec<Point>], is_even_odd: bool) -> Self {
        let most = |k: usize| rings.iter().flatten().map(|p| p[k]).fold(0.0, f64::max);
        let [w, h] = [most(0), most(1)].map(|n| (n - 0.01).ceil().max(1.0) as usize);
        let mut ink = vec![0.0_f64; w * h];
        let mut cuts: Vec<(f64, i32)> = Vec::new();
        for ray in 0..h * RAYS {
            let y = (ray as f64 + 0.5) / RAYS as f64;
            cuts.clear();
            for ring in rings {
                let closed = ring.iter().zip(ring.iter().cycle().skip(1));
                for (p, q) in closed.filter(|(p, q)| (p[1] <= y) != (q[1] <= y)) {
                    let x = p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]);
                    cuts.push((x, if q[1] > p[1] { 1 } else { -1 }));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let row = &mut ink[ray / RAYS * w..][..w];
            let mut turns = 0;
            for (k, pair) in cuts.windows(2).enumerate() {
                turns += pair[0].1;
                let inside = if is_even_odd { k % 2 == 0 } else { turns != 0 };
                if inside {
                    span(row, pair[0].0, pair[1].0);
                }
            }
        }
        let dark = ink
            .iter()
            .map(|v| (v * 255.0 / RAYS as f64).round().min(255.0) as u8);
        Self {
            w,
            h,
            dark: dark.collect(),
        }
    }

    /// As a piece of a picture. `area`: where the shape lies, and `k`: so many pixels are one of its units across and down.
    pub fn piece(&self, id: u16, area: [f64; 4], k: [f64; 2]) -> Piece {
        let [x0, y0] = [0, 1].map(|n| (area[n] * k[n]).round().max(0.0) as usize);
        Piece {
            id,
            x0,
            y0,
            x1: x0 + self.w - 1,
            y1: y0 + self.h - 1,
            n: self.ink(),
        }
    }

    /// How many pixels are ink.
    pub fn ink(&self) -> usize {
        self.dark.iter().filter(|d| **d >= INK).count()
    }
}

/// Ink from `x0` to `x1` in one row.
fn span(row: &mut [f64], x0: f64, x1: f64) {
    let (x0, x1) = (x0.max(0.0), x1.min(row.len() as f64));
    for (x, place) in row.iter_mut().enumerate().skip(x0 as usize) {
        let x = x as f64;
        if x >= x1 {
            return;
        }
        *place += (x1.min(x + 1.0) - x0.max(x)).max(0.0);
    }
}

/// The rows, one beside and below the other, and which shape each pixel of ink belongs to.
pub struct Letters {
    pub pic: Grey,
    pub id: Vec<u16>,
    /// The rows as they stand there, in their order.
    pub words: Vec<Word>,
    /// How far each of them was moved.
    pub moved: Vec<[f64; 2]>,
}

impl Letters {
    pub const PAPER: u8 = PAPER;

    /// `patch`: the picture of the shape with this number. None: it would be too large.
    pub fn of<'a>(words: &[Word], patch: impl Fn(u16) -> &'a Patch) -> Option<Self> {
        let size = |w: &Word| [w.x1 - w.x0 + 1 + 2 * ROOM, w.y1 - w.y0 + 1 + 2 * ROOM];
        let widest = words.iter().map(|w| size(w)[0]).max()?;
        let wide = widest.max(WIDE);
        let (mut x, mut y, mut high) = (0, 0, 0);
        let mut corners = Vec::new();
        for word in words {
            let [w, h] = size(word);
            if x + w > wide {
                (x, y, high) = (0, y + high, 0);
            }
            corners.push([x + ROOM, y + ROOM]);
            (x, high) = (x + w, high.max(h));
        }
        let (w, h) = (wide, y + high);
        if w.checked_mul(h)? > MOST_PIXELS {
            return None;
        }
        let mut pic = Grey {
            w,
            h,
            g: vec![PAPER; w * h],
        };
        let mut id = vec![0; w * h];
        let (mut put, mut moved) = (Vec::new(), Vec::new());
        for (word, [x, y]) in words.iter().zip(corners) {
            let on = |p: &Piece| Piece {
                x0: p.x0 - word.x0 + x,
                x1: p.x1 - word.x0 + x,
                y0: p.y0 - word.y0 + y,
                y1: p.y1 - word.y0 + y,
                ..*p
            };
            let items: Vec<Piece> = word.items.iter().map(on).collect();
            for p in &items {
                let own = patch(p.id);
                for (v, row) in own.dark.chunks(own.w).enumerate() {
                    for (u, dark) in row.iter().enumerate().filter(|d| *d.1 > 0) {
                        let at = (p.y0 + v) * w + p.x0 + u;
                        pic.g[at] = pic.g[at].min(PAPER - dark);
                        if *dark >= INK {
                            id[at] = p.id;
                        }
                    }
                }
            }
            moved.push([x as f64 - word.x0 as f64, y as f64 - word.y0 as f64]);
            put.push(Word {
                items,
                up: word.up,
                x0: x,
                x1: word.x1 - word.x0 + x,
                y0: y,
                y1: word.y1 - word.y0 + y,
            });
        }
        Some(Self {
            pic,
            id,
            words: put,
            moved,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(from: f64, to: f64) -> Vec<Point> {
        vec![[from, from], [to, from], [to, to], [from, to]]
    }

    #[test]
    fn a_hole_is_open_by_the_rule_of_the_file() {
        let rings = [square(0.0, 9.0), square(3.0, 6.0)];
        assert_eq!(Patch::of(&rings, true).ink(), 81 - 9);
        // Both outlines go round the same way.
        assert_eq!(Patch::of(&rings, false).ink(), 81);
    }

    #[test]
    fn rows_stand_apart_on_the_sheet_and_know_how_far_they_moved() {
        let patch = Patch::of(&[square(0.0, 10.0)], true);
        let word = |id: u16, x0: usize| {
            let p = Piece {
                id,
                x0,
                y0: 500,
                x1: x0 + 9,
                y1: 509,
                n: 100,
            };
            Word {
                items: vec![p],
                up: false,
                x0: p.x0,
                x1: p.x1,
                y0: p.y0,
                y1: p.y1,
            }
        };
        let all = Letters::of(&[word(1, 7000), word(2, 90)], |_| &patch).unwrap();
        for (k, id) in [(0, 1), (1, 2)] {
            let w = &all.words[k];
            assert_eq!(all.id[w.y0 * all.pic.w + w.x0], id);
            assert_eq!(all.id.iter().filter(|i| **i == id).count(), 100);
        }
        assert_eq!(all.words[0].x0 as f64 - all.moved[0][0], 7000.0);
        assert!(all.words[1].x0 > all.words[0].x1 + 1);
        assert_eq!(all.pic.h, 16);
    }
}
