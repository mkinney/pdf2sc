//! The views in a file of dimensions, as a person has named them.
//! Provenance: original code after docs/format.md and the schemas in format/ of this repository.

use crate::fields::given;
use serde::Deserialize;

/// Where the view from above stands: above the front view, or below it.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Projection {
    Third,
    First,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ViewKind {
    Front,
    Top,
    Bottom,
    Left,
    Right,
    Back,
    Section,
    Detail,
    Other,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Along {
    Horizontal,
    Vertical,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub id: String,
    #[serde(rename = "kind")]
    pub _kind: ViewKind,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
    #[serde(rename = "box", deserialize_with = "given")]
    pub _box: Option<[f64; 4]>,
    pub lines_up_with: Vec<LinesUp>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LinesUp {
    pub view: String,
    #[serde(rename = "along")]
    pub _along: Along,
}
