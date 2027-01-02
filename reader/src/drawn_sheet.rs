//! A sheet whose numbers are drawn, not text (#492): its letters are read from their shapes, go on as texts at their place, and their ink
//! goes off the page. All lines, arrows and arcs stay as the file has them. Only a sheet on which no number that is text stands at a
//! line is read so: one with real text stays as it is.
//! Letters that are filled are read first, and by themselves. Single strokes are asked only when no size is known by then.
//! What looks like letters and could not be read is still there as it was drawn, and is told with its place as on each sheet
//! (sizes/drawn_words.rs).
//! Provenance: original code.

use crate::scan::drawn;
use crate::shape::Shape;
use crate::shape_parts::letters;
use crate::{Page, Text, thin_letters};

/// The texts of these shapes, and the shapes that are their letters. Words alone, as of a logo, say nothing of a size: then none.
fn read(shapes: &[Shape]) -> (Vec<Text>, Vec<&Shape>) {
    let has_number = |t: &Text| t.text.contains(|c: char| c.is_ascii_digit());
    let read = drawn::read(shapes).filter(|r| r.texts.iter().any(has_number));
    let Some(read) = read else {
        return Default::default();
    };
    let taken = read.taken.iter().map(|i| &shapes[*i]).collect();
    (read.texts, taken)
}

impl Page {
    /// Reads the drawn letters, when the numbers of this page are not text.
    pub(crate) fn read_drawn(&mut self) {
        let shapes = std::mem::take(&mut self.shapes).all;
        let strokes = std::mem::take(&mut self.thin).all;
        if shapes.is_empty() && strokes.is_empty() || !self.can_have_drawn_numbers() {
            return;
        }
        let before = self.texts.len();
        let filled = letters(shapes);
        let (texts, mut taken) = read(&filled);
        self.texts.extend(texts);
        let thin = if strokes.is_empty() || self.has_sizes_as_text() {
            Vec::new()
        } else {
            thin_letters::letters(&strokes, &self.others(&strokes))
        };
        if !thin.is_empty() {
            let (texts, more) = read(&thin);
            self.texts.extend(texts);
            taken.extend(more);
        }
        let areas: Vec<[f64; 4]> = self.texts[before..].iter().map(Text::area).collect();
        if !areas.is_empty() {
            self.drawn_letters = Some(areas.len());
            self.without(&taken, &areas);
        }
    }
}
