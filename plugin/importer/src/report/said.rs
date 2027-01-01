//! What was not sure when the sizes were read, as the report says it.
//! Provenance: original code; moved out of report.rs.

use crate::sheet::About;
use crate::sizes::Read;

/// What was not sure when the sizes were read.
pub struct Said {
    /// One row for all sizes.
    pub(super) unit: Option<[String; 2]>,
    pub(super) about: Vec<About>,
    pub(super) unused: Vec<[String; 2]>,
    pub(super) material: Option<String>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            unit: read.unit.clone(),
            about: read.about.clone(),
            unused: read.unused.clone(),
            material: read.file.drawing.title_block.material.clone(),
        }
    }

    /// What was assumed for the whole sheet. Without a part it counts too: the reason rests on it.
    pub(super) fn assumed(&self) -> impl Iterator<Item = &[String; 2]> {
        let all = self.about.iter().filter(|a| a.is_assumed);
        all.map(|a| &a.row)
    }

    /// What was assumed for the whole sheet, and never a row that only says a fact: the unit is one when words of the sheet name it.
    pub(super) fn why(&self, unit_is_said: bool) -> Option<&str> {
        let about = self.about.iter().filter(|a| a.is_assumed);
        let unit = self.unit.iter().filter(|_| !unit_is_said);
        about.map(|a| &a.row).chain(unit).map(|r| &r[0][..]).next()
    }
}
