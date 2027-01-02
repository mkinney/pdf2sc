//! A sheet in inches that says nothing of its projection, and whose lines do not tell it either (#636): it is built in third angle, as is
//! usual in the US, and the part says so. It is the last thing that is tried: a word, the sign, and lines that fit only one of the two
//! (either_way.rs) come first, and so does each part that needs no projection. A sheet in mm, one that names both or has
//! something like the symbol for the first angle, and one with a section stay a question (docs/decisions/201-always-a-file.md).
//! Provenance: original code; that US sheets are in third angle and most others in first is rule 107 of docs/standards/RULES.md.

use crate::part::Why;
use crate::sizes::Read;
use crate::tried::{Tried, Went};
use pdf2sc_plugin::build::hatched::has_hatching;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::{Projection, Unit};
use pdf2sc_plugin::whole_sheet::{Assumed, Topic};

/// The first line of the report and its first row say it (guesses.rs). `MORE` stands behind the row.
pub const USUAL: &str = "third-angle projection, which the drawing does not say";
pub const IF_FIRST: &str = "If it is in first angle, the part is mirrored";
pub const MORE: &str = "most drawings in inches have it. If this one is in first-angle projection, the part is wrong, such as its mirror image";

/// A saved file was asked about at the page, so only the sheet itself counts.
fn is_silent(read: &Read) -> bool {
    let drawing = &read.file.drawing;
    drawing.projection.is_none()
        && drawing.unit == Some(Unit::Inch)
        && read.file.unread.is_some()
        && !read.guesses.doubts_projection
}

/// Its views make it, with all their lines, and none of them is a section.
fn is_of_views(made: &Tried) -> bool {
    made.guesses.plate.is_none() && made.built.odd.is_none() && !made.built.cut
}

/// Whether the other projection speaks against this part: it needs fewer guesses, or has a section.
fn is_better(other: &Result<Tried, Why>, made: &Tried) -> bool {
    match other {
        Ok(other) => other.built.cut || other.guesses.steps < made.guesses.steps,
        Err(why) => why.cut,
    }
}

/// `go`: from the sizes to a part, in each way that there is.
pub fn usual_way(read: Read, go: &dyn Fn(Read) -> Went) -> Went {
    if !is_silent(&read) {
        return go(read);
    }
    let as_it_is = go(read.clone());
    let is_asked = |why: &Why| why.rule == NO_PROJECTION && !why.cut;
    if !as_it_is.1.as_ref().is_err_and(is_asked) || has_hatching(&read.file) {
        return as_it_is;
    }
    let with = |projection: Projection| {
        let mut read = read.clone();
        *read.file.drawing.projection = Some(projection);
        read.guesses.usual = true;
        read.file.drawing.assumed.push(Assumed {
            about: Topic::Usual,
            text: format!("{USUAL}: {MORE}"),
        });
        go(read)
    };
    let third = with(Projection::Third);
    let stands = |made: &Tried| is_of_views(made) && !is_better(&with(Projection::First).1, made);
    if third.1.as_ref().is_ok_and(stands) {
        third
    } else {
        as_it_is
    }
}
