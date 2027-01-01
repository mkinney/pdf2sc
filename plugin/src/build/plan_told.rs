//! What a plan has, the plan in words, and the sizes that its steps need. A refusal in words, on a sheet with one width of line (#109).
//! Provenance: original code; moved out of plan.rs.

use super::Stop;
use super::chamfer_note::Said;
use super::frame::with_frame;
use super::levels::Fits;
use super::lost::TOO_SMALL;
use super::num::{named, sizes_in};
use super::one_width::Widths;
use super::page::TOO_MANY;
use super::places::NO_SIZE;
use super::sheet::Sheet;
use super::steps::Step;
use super::threads::Tap;
use super::turned_reading::LIES;
use super::views::{Chosen, NO_LINE_UP, SMALL_SHAPE};
use super::which_end::Ends;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Which tolerances go onto dimensions. Fewer make a shorter plan; the others stay in the comments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    All,
    /// Not the general one.
    Own,
    None,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Plan {
    pub kind: String,
    pub will: Vec<String>,
    pub not: Vec<String>,
    /// What the drawing does not say and the builder took as it usually is.
    pub assumed: Vec<String>,
    /// The lines that are passed over, though they could be edges.
    pub over: Vec<String>,
    /// One of these inside of a view can be an edge (inside.rs).
    #[serde(skip)]
    pub can_be_edge: bool,
    /// The diameters that are drawn in another size than their number says.
    pub otherwise: Vec<usize>,
    /// A closed shape in other lines is the frame of the sheet or its title block.
    pub framed: bool,
    /// A turned part that the drawing shows standing. The steps have it lying.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stands: bool,
    pub steps: Vec<Step>,
    /// The sizes of the drawing that the builder went by.
    pub sizes: Vec<usize>,
    /// Those whose tolerance goes onto a dimension of a sketch. All others have theirs in the comment only.
    pub tolerated: Vec<usize>,
    /// Those whose tolerance would go there too, and does not, so that the plan is shorter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_off: Vec<usize>,
    pub sheet: Sheet,
    /// The texts of the sheet that `not` names, whole.
    #[serde(skip)]
    pub texts: Vec<String>,
    #[serde(skip)]
    pub roles: BTreeMap<usize, String>,
    /// The notes about a thread that became the size of a hole.
    #[serde(skip)]
    pub taps: Vec<(usize, Tap)>,
    /// The notes about a chamfer that became a length.
    #[serde(skip)]
    pub chamfers: Vec<(usize, Said)>,
    /// The edges that are seen from both ends of a turned part.
    #[serde(skip)]
    pub ends: Ends,
    /// The sizes that differ from the sum of others as after rounding, and what is to say about each (rounding.rs).
    #[serde(skip)]
    pub rounded: Vec<(usize, String)>,
    /// The sizes by which a place goes that only a middle line gives (open_notes.rs).
    #[serde(skip)]
    pub even: BTreeSet<usize>,
    /// Which other parts these views fit too, when it was asked for one with places of different height (levels/).
    #[serde(skip)]
    pub levels: Option<Fits>,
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
