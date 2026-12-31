//! A plan in words, and the sizes that its steps need. A refusal in words, on a sheet with one width of line (#109).
//! Provenance: original code; moved out of plan.rs.

use super::Stop;
use super::frame::with_frame;
use super::lost::TOO_SMALL;
use super::num::{named, sizes_in};
use super::one_width::Widths;
use super::page::TOO_MANY;
use super::places::NO_SIZE;
use super::plan::Plan;
use super::turned_reading::LIES;
use super::views::{Chosen, NO_LINE_UP, SMALL_SHAPE};
use serde_json::Value;
use std::collections::BTreeSet;

/// Which tolerances go onto dimensions. Fewer make a shorter plan; the others stay in the comments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    All,
    /// Not the general one.
    Own,
    None,
}

impl Plan {
    /// Remembers which tolerances of the `full` plan are not on the dimensions of this one.
    pub fn leaves_off(&mut self, full: &Plan) {
        let all = full.tolerated.iter().chain(&full.left_off).copied();
        self.left_off = all.filter(|i| !self.tolerated.contains(i)).collect();
    }

    pub(super) fn same(&self, other: &Plan) -> bool {
        let text = |p: &Plan| serde_json::to_string(p).ok();
        text(self).is_some() && text(self) == text(other)
    }

    /// What will be built, what was assumed for it, and what not. `name`: how a size is called.
    pub fn told(&self, name: &dyn Fn(usize) -> String) -> [String; 3] {
        let list = |all: &[String]| named(&all.join("; "), name);
        let not = [self.not.as_slice(), &self.over].concat();
        let not = if not.is_empty() {
            String::new()
        } else {
            format!("Not built: {}.", list(&not))
        };
        let lies = self.stands.then(|| LIES.to_string());
        let assumed: Vec<String> = self.assumed.iter().cloned().chain(lies).collect();
        let assumed = if assumed.is_empty() {
            String::new()
        } else {
            let all = list(&assumed);
            format!(
                "Assumed: {all}. If this is not so, change it on the web page, or the size in the design."
            )
        };
        [
            format!("Will be built: {}.", list(&self.will)),
            assumed,
            with_frame(not, self.framed),
        ]
    }

    /// The sizes that a step needs.
    pub fn needs(args: &Value) -> BTreeSet<usize> {
        sizes_in(&args.to_string()).collect()
    }
}

/// The report of the importer has a row for each thought.
const EQUAL: &str =
    "all lines of this sheet are equally wide; a line of a size can be taken for an edge";
const NOT_LOOKED: &str = "all lines of this sheet are equally wide; they are too many to look for those of the sizes; a line of a size can be taken for an edge";

/// A refusal with these words before its own.
fn with(words: &str, why: Stop) -> Stop {
    let about = if why.about.is_empty() {
        words.into()
    } else {
        format!("{words}; {}", why.about)
    };
    Stop { about, ..why }
}

impl Chosen {
    /// A refusal with what the sheet itself has to do with it.
    pub fn question(&self, why: Stop) -> Stop {
        let why = self.with_views(why);
        match self.widths {
            Widths::Equal => told(why),
            _ => self.not_looked(why),
        }
    }

    /// A refusal on a sheet whose lines are too many to be looked through says so, whatever its reason is.
    pub(super) fn not_looked(&self, why: Stop) -> Stop {
        if self.widths == Widths::TooMany {
            with(NOT_LOOKED, why)
        } else {
            why
        }
    }
}

/// A refusal because of the views, or of an edge that nothing explains, says what makes them hard to find on such a sheet.
fn told(why: Stop) -> Stop {
    let of_edges = [
        NO_LINE_UP,
        SMALL_SHAPE,
        TOO_MANY,
        "two views on the same side",
        "a shape as wide as the page",
        "a view without a closed outline",
        "lines inside a view that form no closed window",
        "lines inside a view: a pocket, a rib or a step that no outline shows",
        "a round without a size",
        "a corner without a size",
        NO_SIZE,
        TOO_SMALL,
    ];
    if !of_edges.contains(&why.rule.as_str()) {
        return why;
    }
    with(EQUAL, why)
}
