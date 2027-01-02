//! The check of slice 11 beside the look of the builder (`plugin/src/build/look.rs`): the plan of the builder and the page become
//! what the check takes, and it says what it finds.
//! Provenance: original code; the check is `slices/11-check` of this repository. Decision: docs/decisions/319-check-slice.md.

use crate::again_drawn::{as_the_part, look_has};
use crate::again_num::Sizes;
use crate::again_part::part;
use crate::again_sheet::{looks, sizes};
use crate::again_strokes::strokes;
use crate::model::Feature;
use crate::solid::Solid;
use pdf2sc_check::check::check;
use pdf2sc_check::compare::Fine;
use pdf2sc_check::given::{Given, Kind, Look, Place, Size};
use pdf2sc_check::verdict::Verdict;
use pdf2sc_plugin::build::looked::Looked;
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_plugin::row::Row;
use std::collections::BTreeSet;

/// A PDF draws a circle with four curves that are none, and in between they bulge by this share of the radius at most: so much too
/// wide the circle through them can be read. Worked out from the formula of such a curve with its ends and its middle on the circle.
const BULGE: f64 = 0.000_273;
/// So many bodies of a part, a hole being one, are drawn again. The work grows about with the square of them, and faster near the
/// limit: 100 holes in one view take 0.007 seconds natively, 196 take 0.04 and 324 take 0.19. In SolidCraft it is some times more.
const MOST: usize = 200;

/// Why a part was not checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// It has more than `MOST` bodies.
    Large,
    /// The check has no input for a shape of the part, or for the sheet.
    NoInput,
}

impl Unchecked {
    /// The row of the report, and what stands behind it.
    pub fn row(self) -> [String; 2] {
        let (row, why) = match self {
            Unchecked::Large => (
                format!("No second check: the part has more than {MOST} holes and shapes"),
                "the check ends there, so that a sheet with very many does not take too long",
            ),
            Unchecked::NoInput => (
                "No second check: it cannot take this part or this sheet".into(),
                "the check has no way to draw one of its shapes, or a view of the sheet",
            ),
        };
        let more = format!(
            "The part was not drawn again and held against the sheet, because {why}. The first look at its lines was done. Compare the part and its sizes with the drawing."
        );
        [row, more]
    }
}

/// What the check says about a part.
pub struct Again {
    pub given: Given,
    pub verdict: Verdict,
    /// The number in the file of each size that the check has.
    pub taken: Vec<usize>,
    /// Those that the check has no word for, by their number there: a thread, a hole seen from the side, a note without a place.
    pub without: BTreeSet<usize>,
}

/// `looked`: what the look of the builder has worked out about the part; `needed`: the sizes that the part goes by; `mm`: how large each size of the file is,
/// and `rows`: how the report calls it.
pub fn again(
    file: &File,
    plan: &Plan,
    (features, solid, looked): (&[Feature], &Solid, &Looked),
    needed: &BTreeSet<usize>,
    (mm, rows): (&[f64], &[Row]),
) -> Result<Again, Unchecked> {
    let taken: Vec<usize> = needed.iter().copied().collect();
    let unit = file.drawing.unit.unwrap_or(Unit::Mm).factor();
    let its = Sizes {
        mm,
        taken: &taken,
        unit,
    };
    let part = part(features, &its, solid).ok_or(Unchecked::NoInput)?;
    if part.bodies.len() > MOST {
        return Err(Unchecked::Large);
    }
    let views = looks(file, &plan.sheet, unit).ok_or(Unchecked::NoInput)?;
    let threads: BTreeSet<usize> = plan.taps.iter().map(|t| t.0).collect();
    let threads = threads
        .iter()
        .chain(plan.sheet.threads.iter().map(|t| &t.size));
    let threads: BTreeSet<usize> = threads.copied().collect();
    let mut without = BTreeSet::new();
    let sides = |v: &Look| (v.area.right - v.area.left).max(v.area.bottom - v.area.top);
    let wide = views.iter().map(sides).fold(0.0, f64::max);
    let fine = Fine {
        round: BULGE,
        near: slip(file.drawing.larger, wide),
        meet: Fine::default().meet * file.drawing.larger.unwrap_or(1.0),
    };
    let (strokes, gaps) = strokes(file, plan, &views, fine.near);
    // From lengths and angles alone the builder draws a view of its own, which is not on the page: that is no witness.
    if !views.iter().all(|v| strokes.iter().any(|s| look_has(v, s))) {
        return Err(Unchecked::NoInput);
    }
    let strokes = as_the_part(strokes, (&plan.sheet, looked), &views, unit);
    let placed = sizes(file, plan, (&views, &strokes), &its);
    let given = Given {
        sizes: placed
            .into_iter()
            .enumerate()
            .map(|(n, size)| {
                let size = size.filter(|_| !threads.contains(&taken[n]));
                size.unwrap_or_else(|| {
                    without.insert(n);
                    nowhere(mm[taken[n]] / unit)
                })
            })
            .collect(),
        part,
        views,
        strokes,
        gaps,
    };
    let mut given = given;
    for (size, i) in given.sizes.iter_mut().zip(&taken) {
        if let Some(row) = rows.get(*i) {
            size.words.clone_from(&row.size);
        }
    }
    let verdict = check(&given, &fine);
    Ok(Again {
        given,
        verdict,
        taken,
        without,
    })
}

/// How exactly the check draws, as a share of the part. It looks beside a line, 1/100,000 of the part away (draw.rs): beside a round
/// wall it sees past the wall there, and where a hole ends in a slope, the seen piece begins too low. By the square root of twice that
/// way times the radius, which is 1/500 of the part for a hole a fifth of it in radius.
const DRAWN: f64 = 0.002;

/// How far a line may lie from its place. A sheet with very small sides is looked at larger (small_sides.rs), and what the check draws
/// is no finer there: `wide` is the largest view on that sheet. Never more than the slip of the page as it came.
fn slip(larger: Option<f64>, wide: f64) -> f64 {
    let near = Fine::default().near;
    (DRAWN * wide).max(near).min(near * larger.unwrap_or(1.0))
}

/// A size that stands in no view.
fn nowhere(value: f64) -> Size {
    Size {
        kind: Kind::Length,
        value: Some(value),
        step: 1.0,
        count: 1,
        view: usize::MAX,
        place: Place::NoWord,
        from_nothing: false,
        not_to_scale: false,
        words: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::slip;

    #[test]
    fn only_a_sheet_that_is_looked_at_larger_has_more_slip() {
        assert_eq!(slip(None, 5000.0), 0.7);
        // As exactly as the check draws, but no more than 0.7 of the page as it came, and no less than on any sheet.
        assert_eq!(slip(Some(20.0), 5000.0), 10.0);
        assert_eq!(slip(Some(20.0), 9000.0), 14.0);
        assert_eq!(slip(Some(20.0), 100.0), 0.7);
    }
}
