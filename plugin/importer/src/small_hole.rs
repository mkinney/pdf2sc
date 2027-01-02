//! A length at a hole so small that its edge and its middle are one place on paper (hole_edges.rs of the builder): the question at the
//! size, and why there is no part when nobody may guess.
//! Provenance: original code.

use crate::part::{Why, refusal};
use pdf2sc_plugin::build::hole_edges::{SMALL, TAKEN};
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::stop;
use pdf2sc_plugin::file::File;

/// With "Stop and tell me" such a length is a question and no part.
pub fn edge_or_middle(file: &File) -> Option<Why> {
    let plan = plan_with(file, Which::None).ok()?;
    let length = sizes_in(plan.assumed.iter().find(|t| t.ends_with(SMALL))?).next()?;
    let about = format!("{{{length}}} ends at a small hole: at its edge, or at its middle?");
    Some(refusal(file.clone(), &stop(NO_SIZE, &about)))
}

/// What to ask at the size.
pub const WHICH: &str = "to the edge or the middle of the hole?";

/// The same in a whole sentence, when this line of the plan is about such a length.
pub fn whole(text: &str) -> Option<String> {
    let (_, taken) = text.strip_suffix(SMALL)?.split_once(TAKEN)?;
    Some(format!(
        "The edge and the middle of this hole are one place on the drawing. The size was taken to the {taken}."
    ))
}
