//! Which texts lie on the ink of a piece, where the pieces of a page were found in two ways: by the strokes and outlines of the
//! page and by the pixels of its pictures, which are the same in both.
//! Provenance: original code.

use crate::sheet::Sheet;
use std::collections::{BTreeMap, BTreeSet};

/// Ink of a text in one row of pixels: from where to where.
struct Stretch {
    x0: u32,
    x1: u32,
    text: usize,
}

/// The ink of some texts.
#[derive(Default)]
pub(crate) struct SameInk {
    strokes: BTreeMap<usize, usize>,
    rings: BTreeMap<[usize; 2], usize>,
    /// By picture and row of pixels.
    runs: BTreeMap<(usize, u32), Vec<Stretch>>,
}

impl SameInk {
    /// `texts`: the pieces of each on this sheet. No two have the same one.
    pub fn of<'a>(sheet: &Sheet, texts: impl Iterator<Item = &'a [usize]>) -> Self {
        let mut out = Self::default();
        for (text, pieces) in texts.enumerate() {
            for piece in sheet.own(pieces) {
                out.strokes.extend(piece.strokes.iter().map(|s| (*s, text)));
                out.rings.extend(piece.rings.iter().map(|r| (*r, text)));
                let Some([picture, blob]) = piece.blob else {
                    continue;
                };
                for run in sheet.runs(picture, blob) {
                    let row = out.runs.entry((picture, run.y)).or_default();
                    let (x0, x1) = (run.x0, run.x1);
                    row.push(Stretch { x0, x1, text });
                }
            }
        }
        out
    }

    /// The texts on whose ink this piece of a sheet of the same page lies.
    pub fn at(&self, sheet: &Sheet, piece: usize) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for piece in sheet.own(&[piece]) {
            out.extend(piece.strokes.iter().filter_map(|s| self.strokes.get(s)));
            out.extend(piece.rings.iter().filter_map(|r| self.rings.get(r)));
            let Some([picture, blob]) = piece.blob else {
                continue;
            };
            for run in sheet.runs(picture, blob) {
                let row = self.runs.get(&(picture, run.y)).into_iter().flatten();
                let shared = row.filter(|s| s.x0 <= run.x1 && run.x0 <= s.x1);
                out.extend(shared.map(|s| s.text));
            }
        }
        out
    }
}
