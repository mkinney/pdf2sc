//! What does this slice read in a row that stands alone, level, with the height of its capitals known? That is how #492 wants to
//! ask it, so a fault here is one of the sign and not of the lines around it.
//! Provenance: original code.

use crate::rows::{Row, Sign};
use crate::take::corners;
use pdf2sc_letters::ink::{Fill, Page, Stroke};
use pdf2sc_letters::read::{Found, Reader};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Points: room around the row.
const ROOM: f64 = 20.0;
const THREADS: usize = 6;

#[derive(Clone, Default)]
pub struct Said {
    /// All texts that it hands on, from left to right.
    pub letters: String,
    /// Each of them is sure.
    pub sure: bool,
}

/// How high the digits and capitals of the row are: the middle one of the signs that are about as high as a capital.
fn seen(row: &Row) -> f64 {
    let like = |s: &&Sign| (0.85..1.12).contains(&(s.area.height() / row.cap));
    let mut all: Vec<f64> = row
        .signs
        .iter()
        .filter(like)
        .map(|s| s.area.height())
        .collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(row.cap)
}

fn page_of(row: &Row) -> Page {
    let wide = row.signs.iter().map(|s| s.area.x1).fold(0.0, f64::max);
    let mut page = Page {
        width: wide + 2.0 * ROOM,
        height: 3.0 * row.cap + 2.0 * ROOM,
        cap: Some(seen(row)),
        ..Page::default()
    };
    let down = ROOM + 2.0 * row.cap;
    let lines = |sign: &Sign| -> Vec<Vec<[f64; 2]>> {
        let all = corners(&sign.path, row.cap / 400.0).into_iter();
        all.map(|l| l.iter().map(|p| [p.x + ROOM, p.y + down]).collect())
            .collect()
    };
    for sign in &row.signs {
        if sign.filled {
            page.fills.push(Fill { rings: lines(sign) });
        } else {
            let strokes = lines(sign).into_iter();
            page.strokes.extend(strokes.map(|points| Stroke {
                points,
                pen: sign.pen,
            }));
        }
    }
    page
}

fn one(reader: &Reader, row: &Row) -> Said {
    let Ok(read) = reader.read(&page_of(row)) else {
        return Said::default();
    };
    let mut texts: Vec<&Found> = read.texts.iter().collect();
    let left = |f: &Found| f.claim.value().area.left;
    texts.sort_by(|a, b| left(a).total_cmp(&left(b)));
    let letters: Vec<&str> = texts
        .iter()
        .map(|t| t.claim.value().letters.as_str())
        .collect();
    Said {
        letters: letters.join(" ").replace(['\t', '\n'], " "),
        sure: !texts.is_empty() && texts.iter().all(|t| t.claim.is_sure()),
    }
}

pub fn ask(rows: &[&Row]) -> Result<Vec<Said>, String> {
    let next = AtomicUsize::new(0);
    let work = || -> Option<Vec<(usize, Said)>> {
        let reader = Reader::new()?;
        let mut out = Vec::new();
        while let Some((i, row)) =
            Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| rows.get(i).map(|row| (i, row)))
        {
            out.push((i, one(&reader, row)));
        }
        Some(out)
    };
    let mut said = vec![Said::default(); rows.len()];
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..THREADS).map(|_| scope.spawn(work)).collect();
        for thread in all {
            let own = thread.join().ok().flatten();
            for (i, one) in own.ok_or("the reader of this slice stopped")? {
                said[i] = one;
            }
        }
        Ok(said)
    })
}
