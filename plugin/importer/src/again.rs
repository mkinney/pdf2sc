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
use pdf2sc_check::given::{Given, Kind, Place, Size};
use pdf2sc_check::verdict::Verdict;
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_plugin::row::Row;
use serde_json::Value;
use std::collections::BTreeSet;

/// A PDF draws a circle with four curves that are none, and in between they bulge by this share of the radius at most: so much too
/// wide the circle through them can be read. Worked out from the formula of such a curve with its ends and its middle on the circle.
const BULGE: f64 = 0.000_273;

/// What the check says about a part.
pub struct Again {
    pub given: Given,
    pub verdict: Verdict,
    /// The number in the file of each size that the check has.
    pub taken: Vec<usize>,
    /// Those that the check has no word for, by their number there: a thread, a hole seen from the side, a note without a place.
    pub without: BTreeSet<usize>,
    /// Those whose line was picked by their number, or the other way round, by their number there.
    pub by_fit: BTreeSet<usize>,
    pub fine: Fine,
}

/// `shots`: the part as the look has it; `needed`: the sizes that the part goes by; `mm`: how large each size of the file is,
/// and `rows`: how the report calls it. None when the check cannot take the part.
pub fn again(
    file: &File,
    plan: &Plan,
    (features, solid, shots): (&[Feature], &Solid, &[Value]),
    needed: &BTreeSet<usize>,
    (mm, rows): (&[f64], &[Row]),
) -> Option<Again> {
    if plan.sheet.no_witness {
        return None;
    }
    let taken: Vec<usize> = needed.iter().copied().collect();
    let unit = file.drawing.unit.unwrap_or(Unit::Mm).factor();
    let its = Sizes {
        mm,
        taken: &taken,
        unit,
    };
    let part = part(features, &its, solid)?;
    let views = looks(file, &plan.sheet, unit)?;
    let threads: BTreeSet<usize> = plan.taps.iter().map(|t| t.0).collect();
    let threads = threads
        .iter()
        .chain(plan.sheet.threads.iter().map(|t| &t.size));
    let threads: BTreeSet<usize> = threads.copied().collect();
    let mut without = BTreeSet::new();
    let strokes = strokes(file, &plan.sheet, plan.stands);
    // From lengths and angles alone the builder draws a view of its own, which is not on the page: that is no witness.
    if !views.iter().all(|v| strokes.iter().any(|s| look_has(v, s))) {
        return None;
    }
    let strokes = as_the_part(strokes, (&plan.sheet, shots), &views, unit);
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
    };
    let fine = Fine {
        round: BULGE,
        ..Fine::default()
    };
    let mut given = given;
    for (size, i) in given.sizes.iter_mut().zip(&taken) {
        if let Some(row) = rows.get(*i) {
            size.words.clone_from(&row.size);
        }
    }
    let verdict = check(&given, &fine);
    let by_fit = (0..taken.len()).filter(|n| file.by_fit.contains(&taken[*n]));
    let by_fit = by_fit.collect();
    Some(Again {
        given,
        verdict,
        taken,
        without,
        by_fit,
        fine,
    })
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
        not_to_scale: false,
        words: String::new(),
    }
}
