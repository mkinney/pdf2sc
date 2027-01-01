//! What a page answers when it is asked for its sizes.
//! Provenance: original code.

use crate::{Page, Refusal, sizes};

impl Page {
    /// The sizes of the page, its unit, its scale and its title block, each with what is doubtful about it.
    pub fn sizes(&self) -> Result<sizes::Sizes, Refusal> {
        self.sizes_in(None)
    }

    /// The same when a person has chosen the unit.
    pub fn sizes_in(&self, unit: Option<sizes::Unit>) -> Result<sizes::Sizes, Refusal> {
        self.sizes_read(unit, false)
    }

    /// The same when a program takes the unit as a guess. The only word that names another one does not count then, so a size with
    /// its own unit keeps that.
    pub fn sizes_guessed(&self, unit: sizes::Unit) -> Result<sizes::Sizes, Refusal> {
        self.sizes_read(Some(unit), true)
    }

    fn sizes_read(
        &self,
        unit: Option<sizes::Unit>,
        guessed: bool,
    ) -> Result<sizes::Sizes, Refusal> {
        let mut all = sizes::read(self, unit, guessed)?;
        // Last, so that the sizes of a table of holes are among them.
        sizes::call_basic(&mut all);
        Ok(all)
    }

    /// What stands on the sheet and is in none of its `sizes`, in sentences for the person.
    pub fn asides(&self, sizes: &sizes::Sizes) -> Vec<sizes::Aside> {
        sizes::asides(self, sizes)
    }
}
