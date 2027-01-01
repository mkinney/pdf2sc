//! What SolidCraft shows in a box after each import (#188): the first line says how it stands and the one thing to do next, and
//! each row below is a whole message, short enough to be read there. What can never matter for the part has no row (rows.rs).
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

mod no_part;

use crate::as_drawn::OUT_OF_LINE;
use crate::choice::Against;
use crate::doubts;
use crate::not_built::left;
use crate::part::Params;
use crate::points::{LEFT, LOOK, Points, ROW};
use crate::rows::{and_drawn, assumed, behind, of_topic};
use crate::sheet::About;
use crate::sizes::Read;
use crate::texts::only_texts;
use crate::thoughts::{asked, large};
use crate::tried::Tried;
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::{Value, json};

/// Letters of the first line. With more of them SolidCraft 0.75.0 does not open the drawing at all.
const LINE: usize = 240;
/// Share of the page up to which a raster picture is a small logo or stamp, not a view (reader/src/sizes/no_sizes.rs).
const SMALL_PICTURE: f64 = 0.1;

/// Rows about what cannot make the part wrong: reference-only or redundant sizes, centering marks, and small signs in line with
/// no view.
fn harmless(text: &str) -> bool {
    text.ends_with(", which the drawing has for reference only")
        || text.contains(": it is for reference only, and nothing checks how many there are")
        || (text.starts_with("a change of ") && text.ends_with("and the part does not go by it"))
        || text.contains(" nothing, such as ") && text.contains("centering mark")
        || text.contains("such as the sign of the projection (")
}

pub struct Report {
    /// Which page it is, when the file has more.
    page: String,
    summary: String,
    points: Points,
    /// What stands on the sheet and is in no size.
    pub asides: Vec<Aside>,
    from: From,
    small_pictures: bool,
    /// The unit that the person chose is not the one of the drawing.
    pub against: Option<Against>,
    /// What the first line says of the chosen unit when there is a part.
    pub chose: Option<String>,
    /// The rows about the thickness that the person typed.
    pub typed: Vec<[String; 2]>,
}

/// What was opened, and so where the person finds the drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum From {
    /// The sheet is a picture in the design.
    Picture,
    /// No picture of it could be made: its lines are a sketch.
    Lines,
    /// A file of sizes: the drawing is not in it.
    File,
}

/// What was not sure when the sizes were read.
pub struct Said {
    /// One row for all sizes.
    unit: Option<[String; 2]>,
    about: Vec<About>,
    unused: Vec<[String; 2]>,
    material: Option<String>,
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

    /// The row about a view that was set in line. Without a part it counts too: the reason rests on it.
    fn moved(&self) -> Option<&[String; 2]> {
        let mut all = self.about.iter().map(|a| &a.row);
        all.find(|row| row[0] == OUT_OF_LINE)
    }

    /// What was assumed for the whole sheet, and never a row that only says a fact: the unit is one when words of the sheet name it.
    fn why(&self, unit_is_said: bool) -> Option<&str> {
        let about = self.about.iter().filter(|a| a.is_assumed);
        let unit = self.unit.iter().filter(|_| !unit_is_said);
        about.map(|a| &a.row).chain(unit).map(|r| &r[0][..]).next()
    }
}

impl Report {
    pub fn new(page: &Page, pages: usize, painted: bool) -> Self {
        let mut out = Report {
            page: if pages > 1 {
                format!("This is page 1 of {pages}. ")
            } else {
                String::new()
            },
            summary: String::new(),
            points: Points::default(),
            asides: Vec::new(),
            from: if painted { From::Picture } else { From::Lines },
            small_pictures: page.pictured <= SMALL_PICTURE,
            against: None,
            chose: None,
            typed: Vec::new(),
        };
        for [code, row, more] in doubts::about(page) {
            out.add(LOOK, code, row, more);
        }
        if !painted {
            out.add(
                LOOK,
                "picture",
                "The picture of the sheet: only its lines are here",
                "",
            );
        }
        out
    }

    /// Of a file that the web page saved (saved.rs).
    pub fn of_a_file() -> Self {
        Report {
            page: String::new(),
            summary: String::new(),
            points: Points::default(),
            asides: Vec::new(),
            from: From::File,
            small_pictures: true,
            against: None,
            chose: None,
            typed: Vec::new(),
        }
    }

    fn add(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        self.points.add(severity, code, text, behind);
    }

    fn aside(&mut self, wanted: fn(Topic) -> bool) {
        let (all, others) = std::mem::take(&mut self.asides)
            .into_iter()
            .partition(|a| wanted(a.topic));
        self.asides = others;
        let all: Vec<Aside> = all;
        for a in all {
            use Topic::{
                Angles, Comments, Crowded, General, Hidden, Pictures, Plan, Scales, Tables,
            };
            let look = matches!(
                a.topic,
                // How exact a size is changes no size of the model.
                Angles | General | Comments | Crowded | Hidden | Plan | Scales | Tables
            ) || (a.topic == Pictures && self.small_pictures);
            let severity = if look { LOOK } else { LEFT };
            let (code, more) = behind(a.topic);
            for (i, row) in of_topic(&a).iter().enumerate() {
                let why = a.each.get(i).map(|e| &e[..]);
                let more = match why {
                    Some([text, why]) if a.topic == General && !why.is_empty() => {
                        format!("\"{text}\": {why}. {more}")
                    }
                    _ => more.into(),
                };
                self.add(severity, code, row, &more);
            }
        }
    }

    /// What was only left out as text, in one row behind all others. It is a loss only when it is about the shape, and only a person
    /// can say that.
    fn texts(&mut self) {
        if let Some([row, more]) = only_texts(&std::mem::take(&mut self.asides)) {
            self.add(LOOK, "notes", &row, &more);
        }
    }

    fn typed(&mut self) {
        for [row, more] in std::mem::take(&mut self.typed) {
            self.add(LOOK, "drawing", &row, &more);
        }
    }

    /// `named`: the text that has a row of its own already.
    fn unused(&mut self, said: &Said, named: Option<&str>) {
        let all = said.unused.iter().filter(|u| named != Some(&u[0]));
        for [size, why] in all {
            let row = format!("The size \"{size}\": {why}");
            let more = format!("{row}. Compare it");
            let row = if more.chars().count() <= ROW {
                more
            } else {
                row
            };
            self.add(LEFT, "unused", &row, "Nothing was made from it.");
        }
    }

    /// Also each doubtful size with its value and what is asked about it. What the person typed comes before them: it can be left over
    /// from another drawing. The notes of the sheet come last (`notes`).
    fn said(&mut self, said: &Said, params: &Params, named: Option<&str>) {
        self.unused(said, named);
        self.typed();
        if let Some([row, more]) = &said.unit {
            self.add(LOOK, "unit", row, more);
        }
        if !params.asked.is_empty() {
            let more = "The comment of each doubtful size begins with \"??\" and has the reason. In the list of parameters it can be cut off.";
            let row = "To find the doubtful sizes: type check in Parameters' Filter";
            self.add(LOOK, "find", row, more);
        }
        for [row, more] in asked(&params.checks, ROW) {
            self.add(LOOK, "check", &row, &more);
        }
        for [row, more] in said.about.iter().map(|a| &a.row) {
            self.add(LOOK, "drawing", row, more);
        }
        self.aside(|topic| {
            !matches!(
                topic,
                Topic::Notes | Topic::TitleBlock | Topic::Marks | Topic::Works
            )
        });
    }

    fn left(&mut self, not: &[String]) {
        for text in not {
            let severity = if harmless(text) { LOOK } else { LEFT };
            for row in left(text) {
                self.add(severity, "left", &row, &format!("{}.", large(text)));
            }
        }
    }

    /// `all`: what to do when there is no point below; `some`: when there is one. SolidCraft shows all that is left out before the
    /// questions, so the first line has their number.
    fn next(&mut self, how: &str, params: &Params, all: &str, some: &str) {
        let next = if self.points.is_empty() { all } else { some };
        let sizes = params.all.len();
        // A unit from the last drawing can still be chosen, so this stands in the first line. There is no room for the number of
        // doubtful sizes too: each has its row, and to check each size is more.
        let doubt = match (self.chose.take(), params.asked.len()) {
            (Some(line), _) => format!(" {line} Check each size."),
            (None, 0) => String::new(),
            (None, 1) => format!(" 1 of its {sizes} sizes is doubtful: look for \"Check\" below."),
            (None, n) => {
                format!(" {n} of its {sizes} sizes are doubtful: look for \"Check\" below.")
            }
        };
        self.summary = format!("{}{how}{doubt} Next: {next}.", self.page);
    }

    /// The person wants to see the sizes first.
    pub fn review(&mut self, said: &Said, params: &Params, not: &[String]) {
        self.aside(|topic| topic == Topic::Drawn);
        self.left(not);
        self.said(said, params, None);
        self.texts();
        let how = match params.all.len() {
            1 => "The sheet is open, with 1 size in Parameters and no part.".to_string(),
            n => format!("The sheet is open, with {n} sizes in Parameters and no part."),
        };
        self.next(
            &how,
            params,
            "check each size against the sheet",
            "check the points below against the sheet",
        );
    }

    pub fn part(&mut self, tried: &Tried) {
        let (said, built) = (&tried.said, &tried.built);
        let odd = built.odd.as_deref();
        self.points = tried
            .guesses
            .rows(odd)
            .and(std::mem::take(&mut self.points));
        self.aside(|topic| topic == Topic::Drawn);
        self.left(&built.not);
        self.said(said, &built.params, built.noted.as_deref());
        for text in &built.assumed {
            if let Some(row) = assumed(text, &built.params) {
                self.add(LOOK, "assumed", &row, &format!("{}.", large(text)));
            }
        }
        if let Some(note) = &built.noted {
            for a in self.asides.iter_mut().filter(|a| a.topic != Topic::Hidden) {
                a.each.retain(|e| e[0] != *note);
            }
        }
        let is_picture = self.from == From::Picture;
        // Without a doubt the first line says where the drawing is, and no row has to.
        let is_quiet =
            tried.guesses.is_sure(built) && self.points.are_notes() && self.chose.is_none();
        let has_texts = !self.asides.is_empty();
        if is_picture && !is_quiet && (has_texts || !self.points.is_empty()) {
            let row = "To see the drawing: press its eye, then Top, and zoom out";
            let more = "The drawing lies flat beside the part, and Fit goes by the part alone. Its eye is in the browser under Canvases, at \"Original drawing (does not change)\".";
            self.add(LOOK, "drawing", row, more);
        }
        self.texts();
        // The finished part comes alone, so the line says where the drawing is.
        let (how, drawing) = match self.from {
            From::Picture => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Canvases",
            ),
            From::Lines => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Sketches",
            ),
            From::File => ("The part is built from the saved sizes.", "your drawing"),
        };
        let seen = if is_picture {
            ", choose the view Top and zoom out"
        } else {
            ""
        };
        let all = format!("compare it with {drawing}{seen}");
        let some = format!("check the points below against {drawing}");
        let next = if is_quiet || self.points.is_empty() {
            &all
        } else {
            &some
        };
        // What was guessed is more than how many sizes are doubtful, and there is no room for both.
        let used = self.page.len() + next.len() + " Next: .".len();
        let chose = self
            .chose
            .as_deref()
            .map_or(0, |c| c.len() + " Check each size. ".len());
        let room = LINE.saturating_sub(used + chose);
        if let Some(line) = tried.guesses.line(odd, room) {
            let chose = self.chose.take().map(|c| format!(" {c} Check each size."));
            let chose = chose.unwrap_or_default();
            self.summary = format!("{}{line}{chose} Next: {next}.", self.page);
            return;
        }
        // The name says CHECK, and nothing in this line would say why.
        let sheet = said.why(tried.guesses.unit_is_said);
        let why = tried.guesses.why(built, sheet);
        let why = why.filter(|_| built.params.asked.is_empty()).map(|why| {
            // A row is a sentence of its own.
            let is_row = why.starts_with(char::is_uppercase);
            let line = |why| format!("The part is built, but check it{why}.");
            let long = match why.starts_with("Check ") {
                true => format!("The part is built. {why}."),
                false => line(format!("{} {why}", if is_row { "." } else { ":" })),
            };
            if long.chars().count() < room {
                long
            } else {
                line(": see the points below".into())
            }
        });
        self.next(why.as_deref().unwrap_or(how), &built.params, next, next);
    }

    pub fn json(self) -> Value {
        let items = self.points.items();
        let line = and_drawn(self.summary, &items, LINE);
        json!({"summary": short(&line, LINE), "items": items})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tried::{Answers, tried};
    use crate::unit_tests::read_in;

    #[test]
    fn points_below_is_not_said_when_there_are_no_points_below() {
        let read = read_in("forms-fractions", None).expect("read");
        let mut made = tried(read, Answers::default(), &[]).1.expect("tried");
        made.guesses.unit = Some("its unit is not named: it is taken as mm.".into());
        let mut report = Report::of_a_file();
        report.part(&made);
        let out = report.json();
        assert_eq!(out["items"], json!([]));
        let summary = out["summary"].as_str().expect("summary");
        assert!(!summary.contains("points below"), "{summary}");
        assert!(
            summary.contains("Next: compare it with your drawing."),
            "{summary}"
        );
    }
}
