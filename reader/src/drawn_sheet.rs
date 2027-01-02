//! A sheet whose numbers are drawn, not text (#492): its letters are read from their shapes, go on as texts at their place, and their ink
//! goes off the page. All lines, arrows and arcs stay as the file has them. Only a sheet on which no number that is text stands at a
//! line is read so: one with real text stays as it is.
//! What looks like letters and could not be read is still there as it was drawn, and is told with its place as on each sheet
//! (sizes/drawn_words.rs).
//! Provenance: original code.

use crate::scan::drawn;
use crate::shape::Shape;
use crate::shape_parts::letters;
use crate::{Page, Text};

impl Page {
    /// Reads the drawn letters, when the numbers of this page are not text.
    pub(crate) fn read_drawn(&mut self) {
        let shapes = std::mem::take(&mut self.shapes).all;
        if shapes.is_empty() || !self.can_have_drawn_numbers() {
            return;
        }
        let shapes = letters(shapes);
        // Words alone, as of a logo, say nothing of a size: the page stays as it is.
        let has_number = |t: &Text| t.text.contains(|c: char| c.is_ascii_digit());
        let Some(read) = drawn::read(&shapes).filter(|r| r.texts.iter().any(has_number)) else {
            return;
        };
        let taken: Vec<&Shape> = read.taken.iter().map(|i| &shapes[*i]).collect();
        let areas: Vec<[f64; 4]> = read.texts.iter().map(Text::area).collect();
        self.without(&taken, &areas);
        self.drawn_letters = Some(read.texts.len());
        self.texts.extend(read.texts);
    }
}
