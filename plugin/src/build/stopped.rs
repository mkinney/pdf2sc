//! Why a part is not built: the rule that stops the builder, what it is about, and what is missing there.
//! Provenance: original code, the same rules as tools/roundtrip of this repository.

use super::{lack, page};
use serde::{Deserialize, Serialize};

/// Why the part is not built.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    /// The rule, in the words of tools/roundtrip where that has it too.
    pub rule: String,
    /// Which size or place: `{3}` stands for size 3, `<12.5>` for so many points on the page.
    pub about: String,
    /// The one length that is missing here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<Gap>,
    /// What has no size here, for lack.rs, which says what can be taken there. Never in a file.
    #[serde(skip)]
    pub(super) open: Option<Box<lack::Open>>,
    #[serde(skip)]
    pub lack: Option<Box<lack::Lack>>,
}

/// From an end of a view that has its place to a place that has none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    /// Points of the page as it is turned.
    pub from: page::P,
    pub to: page::P,
    /// Such as "the left edge of the front view".
    pub end: String,
}

pub type Res<T> = Result<T, Stop>;

pub fn stop(rule: &str, about: &str) -> Stop {
    Stop {
        rule: rule.into(),
        about: about.into(),
        gap: None,
        open: None,
        lack: None,
    }
}

/// So long on the page: what that is on the part is said later, where the scale is known.
pub(super) fn measured(points: f64) -> String {
    format!("<{points:.2}>")
}
