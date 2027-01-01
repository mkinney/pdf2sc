//! The first line of the report when there is no part: what a person has to go on with, views as sketches and sizes, and what to
//! do. And the rows about them.
//! Provenance: original code; the reasons and their next steps are those of reasons.txt.

use crate::words::Next;
use pdf2sc_plugin::size_lines::Counted;

/// What is there, when there is no part.
#[derive(Clone, Default)]
pub struct Kept {
    /// How many sizes are in Parameters, and how many of them say "?? check this:".
    pub there: usize,
    pub doubtful: usize,
    /// The others, and why.
    pub not: Vec<String>,
    /// How many views are sketches, and at how many of them the scale is not sure.
    pub views: usize,
    pub unsure: usize,
    /// The lines of the sizes that would have been edges of these sketches by their width.
    pub of_sizes: Counted,
    /// What was found out about the views: which are of one part, and from where they are seen.
    pub of_views: Vec<[String; 2]>,
    /// What was closed or assumed for the whole sheet: the sketches and the reason rest on it.
    pub assumed: Vec<[String; 2]>,
    /// When the unit is not known: the row about it, and what stands behind it.
    pub unit: Option<[String; 2]>,
    /// Each size says "?? check this:" because of the unit, so their number says nothing more.
    pub unit_doubt: bool,
    /// The person chose another unit than the drawing says, and that is not why there is no part.
    pub other_unit: bool,
    /// Of a file in which a view was set in line: all views as they are drawn, with the numbers to choose them by.
    pub drawn: Option<String>,
    /// The rows about the dimensions in the sketches (plugin/src/sketches/said.rs).
    pub dimensions: Vec<[String; 2]>,
    /// Circles that the sketches lack because they were taken as numbers of an inspection: the row, and what stands behind it.
    pub circles: Option<[String; 2]>,
}

/// The page reads the drawing again, not the file.
pub fn of_a_file(next: Next) -> String {
    next.said()
        .replace("open this drawing on", "open your drawing on")
}

fn many(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

impl Kept {
    /// How it stands with a file of sizes. Nobody should look for sizes that are not there.
    fn how_of_a_file(&self) -> String {
        let all = self.there + self.not.len();
        let what = match self.there {
            _ if all == 0 => "and the file has no sizes".into(),
            0 => "and none of its sizes could go into Parameters".into(),
            n if n == all => "but its sizes are in Parameters".into(),
            n => format!("and only {n} of its {all} sizes are in Parameters"),
        };
        format!("There is no part yet, {what}.")
    }

    /// How it stands with a drawing.
    pub fn how(&self) -> String {
        let views = format!("sketches of {}", many(self.views, "view"));
        let sizes = many(self.there, "size");
        match (self.views, self.there) {
            (0, 0) => "There is no part yet.".into(),
            (0, _) => format!("There is no part yet, only {sizes} in Parameters."),
            (_, 0) => format!("There is no part yet, only {views}."),
            _ => format!("There is no part yet, only {views} and {sizes}."),
        }
    }

    /// What to do next with a drawing.
    pub fn next(&self, next: Next) -> String {
        match (next, self.views, self.there) {
            (Next::Yourself, 0, 0) => "draw the part yourself.".into(),
            (Next::Yourself, 0, _) => "draw the part yourself with these sizes.".into(),
            (Next::Yourself, ..) => "draw the part yourself from these sketches.".into(),
            // With the thickness alone the next part would still be in the wrong unit.
            _ if self.other_unit => {
                let again = "open this file again";
                next.said()
                    .replacen(again, &format!("{again}, check its Unit"), 1)
            }
            _ => next.said(),
        }
    }

    pub fn line(&self, next: Next) -> String {
        let next = match next {
            Next::Yourself if self.there == 0 => "draw the part yourself.".into(),
            Next::Yourself => "draw the part yourself with them.".into(),
            Next::There(what) if what.contains("which views to use") => {
                "open this file again, and type which views to use.".into()
            }
            next => of_a_file(next),
        };
        format!("{} Next: {next}", self.how_of_a_file())
    }

    /// The rows about what is there: each with its code and what stands behind it.
    pub fn rows<'a>(&'a self) -> Vec<(&'static str, String, &'a str)> {
        let mut out = Vec::new();
        let mut add = |code, row, more: &'a str| out.push((code, row, more));
        if let Some([row, more]) = &self.unit {
            add("unit", row.clone(), more);
        }
        for [row, more] in &self.of_views {
            add("drawing", row.clone(), more);
        }
        if let Some([row, more]) = &self.circles {
            add("about", row.clone(), more);
        }
        let more = "Compare one length of each with the drawing before you use it.";
        match (self.unsure, self.views) {
            (0, _) => {}
            (n, all) if n == all => add(
                "about",
                "Check the sketches: their scale is not sure".into(),
                more,
            ),
            (n, all) => add(
                "about",
                format!("Check the sketches: the scale of {n} of {all} is not sure"),
                more,
            ),
        }
        let Counted { left_out, doubtful } = self.of_sizes;
        if doubtful > 0 {
            let row = format!(
                "{} for construction: is it an edge?",
                many(doubtful, "line")
            );
            let more = "These lines of the sketches hang on the lines of a size, have their color or stand in a row as dashes do, and can still be edges. If one is an edge, make it a real line.";
            add("size_lines", row, more);
        }
        if left_out > 0 {
            let row = format!("Not in the sketches: {} of sizes", many(left_out, "line"));
            let more = "They have an arrow, end at a text, or lead to such a line. The sketch \"Original drawing\" has them all. If an edge is missing, copy it from there.";
            add("size_lines", row, more);
        }
        for [row, more] in &self.dimensions {
            add("about", row.clone(), more);
        }
        if self.doubtful > 0 && !self.unit_doubt {
            let is = if self.doubtful == 1 { "is" } else { "are" };
            let row = format!(
                "{} of {} {is} doubtful. To find: Parameters, Filter, \"check\"",
                self.doubtful,
                many(self.there, "size")
            );
            add(
                "about",
                row,
                "The comment of each one begins with \"??\" and has the question about it. Type check into the Filter of Parameters to see only these.",
            );
        }
        out
    }
}
