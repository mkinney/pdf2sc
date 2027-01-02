//! A sheet whose numbers are drawn, not text (#492): its letters are read from their shapes, go on as texts at their place, and their ink
//! goes off the page. All lines, arrows and arcs stay as the file has them. Only a sheet on which no number that is text stands at a
//! line is read so: one with real text stays as it is.
//! Letters that are filled are read first, and by themselves. Single strokes are asked only when no size is known by then.
//! What looks like letters and could not be read is still there as it was drawn, and is told with its place as on each sheet
//! (sizes/drawn_words.rs). Ink that is left in a row that was read gives that row a doubt, whatever it is (thin_ink.rs).
//! Provenance: original code.

use crate::scan::drawn;
use crate::shape::Shape;
use crate::shape_parts::letters;
use crate::shapes::Point;
use crate::thin::Stroke;
use crate::thin_ink::{Ink, doubt};
use crate::{Page, Text, thin_letters};
use std::collections::HashSet;

/// The texts of these shapes, and the numbers of the shapes that are their letters. Words alone, as of a logo, say nothing of a size: then
/// none.
fn read(shapes: &[Shape]) -> (Vec<Text>, HashSet<usize>) {
    let has_number = |t: &Text| t.text.contains(|c: char| c.is_ascii_digit());
    let read = drawn::read(shapes).filter(|r| r.texts.iter().any(has_number));
    read.map(|r| (r.texts, r.taken)).unwrap_or_default()
}

/// Is this text no more than a point, or a sign that the file does not name?
fn is_speck(t: &Text) -> bool {
    let is = |c: char| c.is_whitespace() || ".,\u{b7}\u{2022}'\u{fffd}".contains(c);
    t.text.chars().all(is)
}

impl Page {
    /// Reads the drawn letters, when the numbers of this page are not text.
    pub(crate) fn read_drawn(&mut self) {
        let shapes = std::mem::take(&mut self.shapes);
        let thin = std::mem::take(&mut self.thin);
        let is_empty = shapes.all.is_empty() && thin.all.is_empty();
        if is_empty || !self.can_have_drawn_numbers() {
            return;
        }
        let before = self.texts.len();
        // Ink that is no letter for either of the two.
        let corners = |t: &Text| {
            let [x0, y0, x1, y1] = t.area();
            [[x0, y0], [x1, y1]]
        };
        let texts: Vec<[Point; 2]> = self
            .texts
            .iter()
            .filter(|t| is_speck(t))
            .map(corners)
            .collect();
        let loose = thin.loose.iter().map(|l| Ink::of(&[l], false));
        let loose: Vec<Ink> = loose
            .chain(texts.iter().map(|t| Ink::of(&[t], false)))
            .collect();
        // Too much ink to keep all of it: then nobody can say that none is left in a row of strokes.
        let strokes = if shapes.full { Vec::new() } else { thin.all };
        let filled = letters(shapes.all.clone());
        let (mut texts, taken) = read(&filled);
        let small: Vec<Ink> = (strokes.iter())
            .map(|s| Ink::of(&[&s.points], true))
            .collect();
        doubt(
            &mut texts,
            &small.iter().chain(&loose).collect::<Vec<_>>(),
            true,
        );
        self.texts.extend(texts);
        let mut taken: Vec<Shape> = taken.into_iter().map(|i| filled[i].clone()).collect();
        if !strokes.is_empty() && !self.has_sizes_as_text() {
            let of_letters: HashSet<_> = taken.iter().flat_map(Shape::outlines).collect();
            let is_left = |s: &Shape| !s.outlines().any(|o| of_letters.contains(&o));
            let specks: Vec<Shape> = shapes.all.into_iter().filter(is_left).collect();
            let (texts, more) = self.read_strokes(&strokes, &specks, &loose);
            self.texts.extend(texts);
            taken.extend(more);
        }
        let areas: Vec<[f64; 4]> = self.texts[before..].iter().map(Text::area).collect();
        if !areas.is_empty() {
            self.drawn_letters = Some(areas.len());
            self.without(&taken.iter().collect::<Vec<_>>(), &areas);
        }
    }

    /// The texts of these strokes, and the shapes that are their letters. `specks`: the filled shapes that are no letters, `loose`: other ink.
    fn read_strokes(
        &self,
        all: &[Stroke],
        specks: &[Shape],
        loose: &[Ink],
    ) -> (Vec<Text>, Vec<Shape>) {
        let Some(found) = thin_letters::letters(all, specks, &self.others(all)) else {
            return Default::default();
        };
        let (mut texts, taken) = read(&found.shapes);
        let is_read: HashSet<usize> = taken.iter().map(|i| found.of[*i]).collect();
        let left = (found.ink.iter().enumerate()).filter(|(n, _)| !is_read.contains(n));
        let left: Vec<&Ink> = left.map(|(_, ink)| ink).chain(loose).collect();
        doubt(&mut texts, &left, false);
        let shapes = found.shapes.into_iter().enumerate();
        let shapes = shapes.filter(|(i, _)| taken.contains(i));
        (texts, shapes.map(|(_, s)| s).collect())
    }
}
