//! The unit in a file of dimensions, and who said it.
//! Provenance: original code after docs/format.md and the schemas in format/ of this repository.

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Mm,
    Inch,
    Degree,
}

impl Unit {
    /// The unit as SolidCraft's expressions write it.
    pub fn sign(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Inch => "in",
            Unit::Degree => "deg",
        }
    }

    /// How many mm or degrees one of it is: SolidCraft replies in these.
    pub fn factor(self) -> f64 {
        if self == Unit::Inch { 25.4 } else { 1.0 }
    }
}

/// Who said the unit of the drawing.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum UnitFrom {
    Person,
    Drawing,
    LastTime,
    Default,
}
