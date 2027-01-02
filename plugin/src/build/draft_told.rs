//! What a draft says of its holes: what was taken for them, and the floor that a note gives.
//! Provenance: original code; moved out of mod.rs.

use super::explain::Floor;
use super::page::View;
use super::{Draft, Given};

impl Draft {
    /// A hole goes through, though nothing beside its size says so. `noted`: the note ALL HOLES THROUGH answers for it.
    pub(super) fn takes(&mut self, noted: bool, told: String) {
        let all = if noted {
            &mut self.noted
        } else {
            &mut self.assumed
        };
        if !all.contains(&told) {
            all.push(told);
        }
    }

    /// Keeps the last floor when it is that of a hole whose note says how deep it is: the axis, and how far along it on the page.
    pub(super) fn noted(&mut self, views: &[View], given: &Given, floors: &[Floor]) {
        let floor = floors.last().filter(|_| given.depth.is_some());
        self.deep.extend(floor.and_then(|f| f.on_page(views)));
    }

    /// What was taken for the holes, asked about or not: unseen.rs looks for what speaks against each of them.
    pub(super) fn taken(&self) -> Vec<String> {
        [self.assumed.as_slice(), &self.noted].concat()
    }
}
