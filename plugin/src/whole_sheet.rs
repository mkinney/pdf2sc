//! What a reader assumed about the whole sheet, because no word on it says it (#303): it is told with what the builder assumes, and
//! stands in the design. Decision: docs/decisions/303-assumed-about-the-sheet.md.
//! Provenance: original code after docs/format.md of this repository.

use crate::build::plan::Plan;
use crate::file::{Dimension, File, Kind};
use serde::Deserialize;

pub const MOST: usize = 10;
pub const LONG: usize = 500;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Topic {
    /// The way the views stand, from a drawn symbol.
    Projection,
    /// The same with no sign of it: what is usual for the unit of the sheet (#636). Only the importer takes it, and no file has it.
    #[serde(skip)]
    Usual,
    /// One of the two units that the sheet has at its sizes, or the one that its scale fits against its words.
    Unit,
    /// A small circle is the origin of a table, and no hole.
    Origin,
    /// Rows of a table of holes that fit no circle.
    Holes,
    /// Rounds that are drawn a little flatter than round and were taken as circles, and no size proves it (#598).
    Rounds,
}

impl Topic {
    /// The name of its parameter in a design, and the text of that. The unit has its own (unit_named.rs).
    pub fn named(self) -> Option<[&'static str; 2]> {
        match self {
            Topic::Projection => Some(["drawing_projection", "from the symbol"]),
            Topic::Usual => Some(["drawing_projection", "third angle"]),
            Topic::Unit => None,
            Topic::Origin => Some(["table_origin", "no hole"]),
            Topic::Holes => Some(["table_of_holes", "not all fit"]),
            Topic::Rounds => Some(["flat_rounds", "taken as circles"]),
        }
    }
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Assumed {
    pub about: Topic,
    pub text: String,
}

/// The plan with it, before what the builder took by itself. A brace in a text would be read as the number of a size.
pub fn told(file: &File, mut plan: Plan) -> Plan {
    let all = file.drawing.assumed.iter();
    let all = all.map(|a| {
        a.text
            .trim_end_matches('.')
            .replace('{', "(")
            .replace('}', ")")
    });
    plan.assumed.splice(0..0, all);
    plan
}

/// Is this size a row of a table of holes that fits no circle, and that nobody has marked yet?
pub fn is_row(file: &File, d: &Dimension) -> bool {
    let has_rows = file.drawing.assumed.iter().any(|a| a.about == Topic::Holes);
    has_rows && d.kind == Kind::Diameter && d.value.is_none() && d.points.is_empty()
}
