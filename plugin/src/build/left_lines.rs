//! What the builder takes for no part of a view, counted and told: the frame of the sheet, marks, the turns of threads, and closed shapes
//! that stand in line with no view.
//! Provenance: original code; moved out of frame.rs.

use super::frame::{SMALL, place};
use super::page::Group;
use super::title_block::Block;

const FRAME: &str = "of the sheet (its frame, what lies outside of it or touches it)";
const SIGNS: &str = "of the signs of the sheet and of its texts, such as a stamp, the sign of the projection or a drawn \u{d8}";
const MARKS: &str = "in small marks beside the views, such as the ends of a section line";

/// The importer makes its row from this one.
pub const AT_VIEW: &str = "that close nothing right at the edge of a view (if they are edges of the part, this is not the whole part)";

/// How the text ends about lines that are known for something else (inside.rs).
pub const KNOWN: &str =
    "that are no edges, such as a leader, a middle line or the hatching of a section";

/// Whether a text of what is not built is only about the frame of the sheet, its signs or marks, or lines that are no edges, which are
/// never a part of the shape.
pub fn of_the_sheet(text: &str) -> bool {
    [FRAME, SIGNS, MARKS, KNOWN]
        .iter()
        .any(|what| text.ends_with(what))
}

/// The importer makes its row from these two.
pub const TURNS: &str = "of the turns of a thread that are drawn one by one";
const STRANGE: &str = " (no note names a thread as wide as they are; if they are a groove or a spring, this is not the whole part)";

/// A closed shape in another kind of line than the outlines.
pub struct Shape {
    pub bounds: [f64; 4],
    pub around_a_view: bool,
}

/// How many lines and arcs are taken for no part of a view.
#[derive(Default)]
pub struct Left {
    pub frame: usize,
    pub single: usize,
    pub small: usize,
    /// Small open shapes that touch a view: a boss can be drawn so.
    pub at_view: usize,
    /// The lines of the turns of threads (drawn_turns.rs).
    pub turns: usize,
    /// No note names a thread as wide as some of them, so they can be a shape of the part (noted_turns.rs).
    pub strange: bool,
    /// Closed shapes and lines that are signs (signs.rs).
    pub signs: usize,
    /// Closed shapes in line with no view, without the frame and what stands on it.
    pub shapes: Vec<Shape>,
    /// Those that stand where a frame or a title block does, until each of them is known (title_block.rs).
    pub blocks: Vec<Block>,
    /// One was the frame of the sheet, or its title block.
    pub has_frame: bool,
    /// The lines in other kinds that close nothing.
    pub loose: Group,
}

impl Left {
    /// In words, one text for each kind. `page`: its left, upper, right and lower end.
    pub fn told(&self, page: [f64; 4]) -> Vec<String> {
        let line = |n: usize| format!("{n} {}", if n == 1 { "line" } else { "lines" });
        let mut out = Vec::new();
        if self.frame > 0 {
            out.push(format!("{} {FRAME}", line(self.frame)));
        }
        if self.single > 0 {
            let what = match self.single {
                1 => "that encloses nothing, such as a centering mark",
                _ => "that enclose nothing, such as centering marks",
            };
            out.push(format!("{} {what}", line(self.single)));
        }
        if self.small > 0 {
            out.push(format!("{} {MARKS}", line(self.small)));
        }
        if self.at_view > 0 {
            out.push(format!("{} {AT_VIEW}", line(self.at_view)));
        }
        if self.turns > 0 {
            let sure = if self.strange { STRANGE } else { "" };
            out.push(format!("{} {TURNS}{sure}", line(self.turns)));
        }
        if self.signs > 0 {
            out.push(format!("{} {SIGNS}", line(self.signs)));
        }
        if !self.shapes.is_empty() {
            let size = |b: &[f64; 4]| (b[2] - b[0]).max(b[3] - b[1]);
            let free = self.shapes.iter().filter(|s| !s.around_a_view);
            let largest = free
                .map(|s| s.bounds)
                .max_by(|a, b| size(a).total_cmp(&size(b)));
            let (what, the) = match self.shapes.len() {
                1 => ("1 closed shape in another kind of line".into(), "it is"),
                n => (
                    format!("{n} closed shapes in other kinds of lines"),
                    "the largest is",
                ),
            };
            let (like, at) = match largest {
                None => ("the frame of the sheet", String::new()),
                Some(b) => {
                    let small = size(&b) <= SMALL;
                    let like = ["a table or a symbol", "the sign of the projection"];
                    (
                        like[usize::from(small)],
                        format!("{the} {}; ", place(b, page)),
                    )
                }
            };
            out.push(format!(
                "{what}, in line with no view, such as {like} ({at}if one is a view of the part, this is not the whole part)"
            ));
        }
        out
    }
}
