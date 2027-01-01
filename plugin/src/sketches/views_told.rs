//! What a person is told about the views when no part can be made (#360): whether they are of one part, and how they were put together. What
//! is not sure is said, never taken in silence.
//! Provenance: original code.

use super::folded::guess;
use crate::build::page::Bounds;
use crate::build::together::{Answer, Together};
use crate::file::{Drawing, Projection, Unit};

/// The projection of the sheet, and whether the sheet says it. Where its views do not say it either: most sheets in inches are in
/// third-angle projection, and most others in first.
pub fn projection(drawing: &Drawing, together: &Together, boxes: &[Bounds]) -> (Projection, bool) {
    if let Some(said) = *drawing.projection {
        return (said, true);
    }
    let usual = match drawing.unit {
        Some(Unit::Inch) => Projection::Third,
        _ => Projection::First,
    };
    (guess(together, boxes, usual), false)
}

/// Each row with what stands behind it. `folded`: the projection by which the views were put on their planes, when they were.
pub fn told(together: &Together, folded: Option<Projection>, is_said: bool) -> Vec<[String; 2]> {
    let mut out = Vec::new();
    let views: usize = together.parts.iter().map(Vec::len).sum();
    if views < 2 {
        return out;
    }
    let weighed = match together.told() {
        told if told.is_empty() => {
            "Nothing on the sheet shows which of them belong together.".into()
        }
        told => format!("What was weighed: {told}."),
    };
    let reason = &together.reason;
    let parts = together.parts.len();
    out.push(match together.answer {
        Answer::One => [
            format!("The {views} views were taken as those of one part"),
            weighed,
        ],
        Answer::Several if parts > 1 => [
            format!("The sheet seems to show {parts} parts, each with its own sketches"),
            format!("Why: {reason}. {weighed}"),
        ],
        Answer::Several => [
            "The sheet seems to show several parts. Whose views are these?".into(),
            format!("Why: {reason}. {weighed}"),
        ],
        Answer::NotSure => [
            "Are all views of one part? That is not sure".into(),
            format!("Why: {reason}. What seems to belong together was put together. {weighed}"),
        ],
    });
    if let Some(projection) = folded.filter(|_| !is_said) {
        let (name, other) = match projection {
            Projection::First => ("first", "third"),
            Projection::Third => ("third", "first"),
        };
        out.push([
            format!("Assumed: {name}-angle projection, which the drawing does not say"),
            format!(
                "In {other}-angle projection the views beside, above and below the front view are seen from the other side."
            ),
        ]);
    }
    out
}
