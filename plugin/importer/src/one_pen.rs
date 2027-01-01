//! Slice 5: the second way through a sheet whose edges and size lines have one pen, when the first way gives no part.
//! Source: own rule (#312); the lines are told apart in `reader/src/one_pen.rs`.

use crate::sheet::About;
use crate::sizes::Read;
use crate::{Doubt, Then, Want};

pub const ROW: &str = "Assumed: the lines that end with an arrow are no edges of the part";
/// Of a picture (#360).
pub const OUTSIDE: &str = "Assumed: what stands outside of the views is no edge of the part";

/// Only a part that is built and marked goes this way: "stop and tell me" and the look at the sizes stay as they are.
pub fn may(want: &Want) -> bool {
    want.then == Then::Model && want.answers.doubt == Doubt::Build
}

/// The part from it is a guess: its name says `CHECK:`, and the report says why in its first lines.
pub fn mark(read: &mut Read, taken: usize, is_picture: bool) {
    read.about.insert(0, About::assumed(row(taken, is_picture)));
    read.guesses.of_the_sheet = true;
    read.guesses.steps += 1;
}

/// The row about it, and what stands behind it.
fn row(taken: usize, is_picture: bool) -> [String; 2] {
    let row = if is_picture { OUTSIDE } else { ROW };
    let more = if is_picture {
        format!(
            "{taken} lines of this picture were taken as lines of sizes or as letters: they close no shape, or are as small as a letter and in line with no view. If one of them is an edge, the part is wrong."
        )
    } else {
        one_pen(taken)
    };
    [row.into(), more]
}

fn one_pen(taken: usize) -> String {
    format!(
        "All lines of this drawing are of one thickness, so {taken} of them were taken as lines of sizes by their arrows, their ends and what hangs on them. If one of them is an edge, the part is wrong."
    )
}
