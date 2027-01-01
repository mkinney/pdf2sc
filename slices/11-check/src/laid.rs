//! Where a view of the part, drawn again, lies on the page: where most of its seen lines fit, at the scale that slice 8 settled. Only
//! strokes that are proven to be edges lay it (undecided.rs).
//! Provenance: original code.

use crate::compare::Fine;
use crate::flat::{Path, Piece};
use crate::geo::P2;
use crate::given::Look;
use crate::ink::Ink;

/// Where the corner 0, 0 of a view lies on the page, and how many of its marks found one of the sheet there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    pub at: P2,
    pub fit: usize,
    pub of: usize,
}

fn marks(paths: &[Path]) -> Vec<P2> {
    paths
        .iter()
        .flat_map(|p| match *p {
            Path::Line { a, b } => vec![a, b],
            Path::Arc { c, .. } => vec![c],
        })
        .collect()
}

/// The place where most fit: the densest heap of the ways from a mark of the part to a mark of the sheet, along one axis.
fn densest(mut ways: Vec<f64>, near: f64, wanted: f64) -> Option<f64> {
    ways.sort_by(f64::total_cmp);
    let mut best: Option<(usize, f64)> = None;
    let mut j = 0;
    for i in 0..ways.len() {
        while ways[j] < ways[i] - near {
            j += 1;
        }
        let (count, middle) = (
            i - j + 1,
            ways[j..=i].iter().sum::<f64>() / (i - j + 1) as f64,
        );
        // Of two heaps that are as large, the one nearer to where the box of the view says.
        let better = best.is_none_or(|(c, m)| {
            count > c || (count == c && (middle - wanted).abs() < (m - wanted).abs())
        });
        if better {
            best = Some((count, middle));
        }
    }
    best.map(|b| b.1)
}

/// Lays the seen lines of the part on the thick ink of the view. None: the part or the view has no line.
pub fn lay(pieces: &[Piece], ink: &Ink, look: &Look, fine: &Fine) -> Option<Laid> {
    let seen: Vec<Path> = pieces
        .iter()
        .filter(|p| p.seen)
        .flat_map(|p| look.paths([0.0, 0.0], &p.path))
        .collect();
    let (ours, theirs) = (marks(&seen), marks(&ink.thick));
    if ours.is_empty() || theirs.is_empty() {
        return None;
    }
    // Where the box of the part would lie in the box of the view: its left and its lower side.
    let left = seen
        .iter()
        .map(|p| reach(p).0)
        .fold(f64::INFINITY, f64::min);
    let low = seen
        .iter()
        .map(|p| reach(p).3)
        .fold(f64::NEG_INFINITY, f64::max);
    let ways = |k: usize| {
        ours.iter()
            .flat_map(|o| theirs.iter().map(move |t| t[k] - o[k]))
            .collect::<Vec<f64>>()
    };
    let at = [
        densest(ways(0), fine.near, look.area.left - left)?,
        densest(ways(1), fine.near, look.area.bottom - low)?,
    ];
    let fit = ours
        .iter()
        .filter(|o| {
            theirs.iter().any(|t| {
                (t[0] - o[0] - at[0]).abs() <= fine.near && (t[1] - o[1] - at[1]).abs() <= fine.near
            })
        })
        .count();
    Some(Laid {
        at,
        fit,
        of: ours.len(),
    })
}

/// Whether the strokes that are not proven would lay the view at another place, and all lines of the part find one there, though at
/// this place not all do. Then nothing says which of the two it is.
pub fn is_in_doubt(pieces: &[Piece], ink: &Ink, look: &Look, fine: &Fine, laid: &Laid) -> bool {
    if laid.fit == laid.of || ink.undecided.paths.is_empty() {
        return false;
    }
    let all = Ink {
        thick: [&ink.thick[..], &ink.undecided.paths].concat(),
        ..Ink::default()
    };
    let is_off = |at: P2| (0..2).any(|k| (at[k] - laid.at[k]).abs() > fine.near);
    lay(pieces, &all, look, fine).is_some_and(|other| other.fit == other.of && is_off(other.at))
}

/// (left, top, right, bottom) of a path.
fn reach(p: &Path) -> (f64, f64, f64, f64) {
    match *p {
        Path::Line { a, b } => (
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[0].max(b[0]),
            a[1].max(b[1]),
        ),
        Path::Arc { c, r, .. } => (c[0] - r, c[1] - r, c[0] + r, c[1] + r),
    }
}
