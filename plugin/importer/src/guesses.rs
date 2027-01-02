//! What the importer took by itself for a part, because the drawing does not say it or something on it does not fit (#188): how many
//! guesses, and how the first line of the report and its first rows say them.
//! Provenance: original code; which guesses are tried, and in which order, stands in tried.rs.

use crate::part::{Built, Why};
use crate::points::{LEFT, LOOK, Points};
use crate::rows::assumed;
use crate::thoughts::large;
use crate::usual_way::{IF_FIRST, MORE, USUAL};
use crate::words::plain;
use pdf2sc_plugin::short;
use pdf2sc_plugin::sketches::check_title;

/// The reason of the builder that is about lines in one view, which it names.
const LINES: &str = "lines inside a view: a pocket, a rib or a step that no outline shows";

#[derive(Clone, Debug, Default)]
pub struct Guesses {
    /// One sign on the sheet says that it shows several parts, and it was built as one.
    pub several: Option<String>,
    /// The unit, when too little on the sheet says it, or nothing (unit.rs): the sentence. Its row stands with those of the unit.
    pub unit: Option<String>,
    /// It is one flat plate, and so thick: `10 mm`.
    pub plate: Option<String>,
    /// What speaks against the plate, as a sentence.
    pub misfit: Option<String>,
    /// Sizes that no text gives, from the lines.
    pub measured: usize,
    /// Radii of round ends, as half of the width that the drawing gives (#420).
    pub half: usize,
    /// Holes and lengths that are taken as in the middle.
    pub middle: usize,
    /// Sizes that stand at one of several equal rounds, and are taken for all.
    pub equal: usize,
    /// Lengths across a round part that are taken as diameters.
    pub signs: usize,
    /// Circles out of line with the side of a round part are taken as its end.
    pub end: bool,
    /// Notes about a chamfer that do not say for how many edges they are, and are taken for all that are drawn that large.
    pub chamfers: usize,
    /// Sides that are drawn too small to be built were built straight: where they are.
    pub straight: Option<String>,
    /// The lines of the file are not exact, and its thin views are taken as straight: which views, and how far the lines are off.
    pub loose: Option<String>,
    /// The views fit a part with other heights too: which areas could be otherwise (levels.rs).
    pub heights: Option<String>,
    /// How many of the five steps were needed: the middle, the lines, another way to read a turned part, the plate, one odd line.
    pub steps: usize,
    /// All views beside that of the plate show only its edge.
    pub edges_only: bool,
    /// Something about the whole sheet was assumed, and has its row: by which symbol the views stand, which of two units counts, or
    /// that a view a little out of line belongs to the others.
    pub of_the_sheet: bool,
    /// Words of the sheet name its unit, also when a few sizes have the other one (mixed.rs).
    pub unit_is_said: bool,
    /// Words name both projections, or something is drawn like the symbol for the first angle and is not clear (usual_way.rs).
    pub doubts_projection: bool,
    /// Nothing says how its views stand, and it was built in third angle, as is usual (usual_way.rs).
    pub usual: bool,
    /// A text of the sheet asks for a hole or another shape that is not in the part (texts.rs).
    pub lacks: bool,
    /// The pages and sheets that were not read: their rows, each with what stands behind it (pages.rs).
    pub not_read: Vec<[String; 2]>,
    /// Where the part and the sheet differ, or two sizes of it, by the check of slice 11: the row, and all of it (again_marks.rs).
    pub differs: Vec<[String; 2]>,
    /// What that check could not find on the sheet, and stands at no size.
    pub unproved: Vec<[String; 2]>,
    /// It is made from tube, and the part is solid: the row, and what stands behind it (hollow.rs).
    pub tube: Option<[String; 2]>,
    /// Circles in its views were left out as numbers of an inspection: the row, and what stands behind it (circles.rs).
    pub circles: Option<[String; 2]>,
}

/// Why the views alone make no part, behind "Built as one flat plate".
pub fn misfit(why: &Why) -> String {
    if why.rule == LINES && why.about.starts_with("the view ") {
        let view = large(why.about.trim_end_matches('.'));
        return format!("{view} shows lines that do not fit this.");
    }
    format!("Its views alone make no part: {}.", plain(&why.rule).0)
}

fn many(n: usize, one: &str, more: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {more}")),
    }
}

impl Guesses {
    fn all(&self, odd: Option<&str>) -> Vec<String> {
        let mut out = Vec::new();
        // First, so that it always has room: the whole part can be the mirror image.
        if self.usual {
            out.push(format!("Built in {USUAL}. {IF_FIRST}."));
        }
        if let Some(sign) = &self.several {
            out.push(format!("Built as one part, but {sign}."));
        }
        if let Some(thick) = &self.plate {
            out.push(format!("Built as one flat plate, {thick} thick."));
            out.extend(self.misfit.clone());
        }
        if let Some(others) = &self.heights {
            out.push(format!(
                "Built, but its views fit another part too: {others}"
            ));
        }
        if let Some(odd) = odd {
            // Which line, and in which view. Where it is there stands in the rows.
            let line = odd.split(". ").next().unwrap_or(odd);
            out.push(format!("Built although one line does not fit: {line}."));
        } else if let Some([first, _]) = self.differs.first() {
            out.push(format!("Built although the drawing differs: {first}."));
        }
        let more = [
            self.unit.clone(),
            many(
                self.measured,
                "size was missing: it is measured from the lines.",
                "sizes were missing: they are measured from the lines.",
            ),
            many(
                self.half,
                "radius was missing: it is taken as half of a width.",
                "radii were missing: they are taken as half of a width.",
            ),
            many(
                self.middle,
                "place was missing: it is taken as in the middle.",
                "places were missing: they are taken as in the middle.",
            ),
            many(
                self.equal,
                "size is taken for all equal rounds.",
                "sizes are taken for all equal rounds.",
            ),
            many(
                self.signs,
                "size without a sign is taken as a diameter.",
                "sizes without a sign are taken as diameters.",
            ),
            self.end
                .then(|| "its end is taken from circles that are not in line with it.".into()),
            many(
                self.chamfers,
                "note is taken for all chamfers that are drawn this large.",
                "notes are taken for all chamfers that are drawn this large.",
            ),
        ];
        let begins = out.is_empty();
        let small = "a small slanted side is not in the part: it is drawn too small to be built.";
        out.extend(self.straight.as_ref().map(|_| small.into()));
        let loose = "the lines of this file are not exact, and a thin view is taken as straight.";
        out.extend(self.loose.as_ref().map(|_| loose.into()));
        out.extend(more.into_iter().flatten());
        if let Some(first) = out.first_mut().filter(|_| begins) {
            *first = format!("Built, but {first}");
        }
        out.iter().map(|t| large(t)).collect()
    }

    /// The beginning of the first line: what was taken, in plain words, in at most so many letters. None when nothing was.
    pub fn line(&self, odd: Option<&str>, most: usize) -> Option<String> {
        let all = self.all(odd);
        (1..=all.len()).rev().find_map(|n| {
            let mut text = all[..n].join(" ");
            if n < all.len() {
                // What has no room here has a row of its own below.
                text += " There are more guesses below.";
            }
            (n == 1 || text.chars().count() <= most).then_some(text)
        })
    }

    /// The rows that come before all others, each short enough to be read whole.
    pub fn rows(&self, odd: Option<&str>) -> Points {
        let mut out = Points::default();
        if self.usual {
            let row = format!("Assumed: third angle. {IF_FIRST}");
            let more = format!("{}.", large(MORE));
            out.add(LOOK, "guess", &row, &more);
        }
        for [row, more] in &self.not_read {
            out.add(LOOK, "pages", row, more);
        }
        if let Some([row, more]) = &self.tube {
            out.add(LOOK, "guess", row, more);
        }
        if let Some([row, more]) = &self.circles {
            out.add(LEFT, "guess", row, more);
        }
        if let Some(odd) = odd {
            let more = format!(
                "{odd}. All others fit, so the part is built without it. The sizes that lead to it say \"check this\" in Parameters. Look at this line first."
            );
            let first = odd.split(". ").next().unwrap_or(odd);
            out.add(LEFT, "odd", "One line that does not fit the others", &more);
            out.add(LEFT, "odd", first, &more);
        }
        for [row, whole] in &self.differs {
            let more = "The part is built by its sizes all the same. Look at this place first, and change the size that is wrong.";
            out.add(LEFT, "odd", row, &format!("{whole} {more}"));
        }
        if let Some(sign) = &self.several {
            let more = format!(
                "{}. If the sheet shows several parts, put together or beside each other, this part is wrong. Each size says \"check this\" in Parameters.",
                large(sign)
            );
            let row = "Guess: it is one part. Does the sheet show several?";
            out.add(LOOK, "guess", row, &more);
        }
        if let Some(thick) = &self.plate {
            let its = self.misfit.as_deref().unwrap_or_default();
            let more = format!(
                "It is made from one view and cut right through. {its} If it is no flat plate, this part is wrong."
            );
            let row = format!("Guess: it is one flat plate, {thick} thick");
            out.add(LOOK, "guess", &row, &more);
        }
        if let Some(others) = &self.heights {
            let more = format!(
                "{} The simplest part was built. Compare these areas with the drawing.",
                large(others)
            );
            let row = "Guess: which height some areas have";
            out.add(LOOK, "guess", row, &more);
        }
        if let Some(its) = &self.straight {
            let more = format!(
                "The part is fuller there than it is drawn: {its}. Compare these places with the drawing, and cut the side in the part."
            );
            let row = "Guess: a small slanted side was built straight";
            out.add(LOOK, "guess", row, &more);
        }
        if let Some(its) = &self.loose {
            let more = format!(
                "The ends of its lines do not meet, or lines that should be level are not. A slant that small could be the file or the part: {its}. Compare these views with the drawing."
            );
            let row = "Guess: the sides of a thin view are straight";
            out.add(LOOK, "guess", row, &more);
        }
        let measured = many(self.measured, "size", "sizes");
        let half = many(self.half, "radius", "radii");
        let middle = many(self.middle, "place", "places");
        let equal = many(self.equal, "size", "sizes");
        let signs = many(self.signs, "size", "sizes");
        let chamfers = many(self.chamfers, "note", "notes");
        for (what, behind, more) in [
            (
                measured,
                "measured from the lines",
                "No text on the drawing gives them, and its scale is proven. Each one says \"check this\" in Parameters.",
            ),
            (
                half,
                "taken as half of a width",
                "The two sides run into the round, and the drawing says how far they are apart. Each one says \"check this\" in Parameters.",
            ),
            (
                middle,
                "taken as in the middle",
                "They are drawn in the middle, and no text says so. Each one says \"check this\" in Parameters.",
            ),
            (
                equal,
                "taken for all equal rounds",
                "It stands at one of them only. Each one says \"check this\" in Parameters.",
            ),
            (
                signs,
                "without a sign taken as a diameter",
                "It goes across the middle of the part from edge to edge. Each one says \"check this\" in Parameters.",
            ),
            (
                chamfers,
                "taken for all chamfers drawn this large",
                "It does not say for how many edges it is. Each one says \"check this\" in Parameters.",
            ),
        ] {
            if let Some(what) = what {
                out.add(LOOK, "guess", &format!("Guess: {what} {behind}"), more);
            }
        }
        if self.end {
            let row = "Guess: its end is taken from circles that are not in line with it";
            let more = "With two round parts on one sheet they can be the end of the other one, and then this part is wrong. Compare both views.";
            out.add(LOOK, "guess", row, more);
        }
        for [row, whole] in &self.unproved {
            out.add(LOOK, "guess", row, whole);
        }
        out
    }

    /// Whether everything of the part is said by the drawing and sure: no text asks for a shape that the part lacks, it is not solid
    /// where it is made from tube, no line inside of a view can be an edge, no circle there was left out, and each page was read.
    pub fn is_sure(&self, built: &Built) -> bool {
        let is_assumed = |t: &String| assumed(t, &built.params).is_some();
        self.all(built.odd.as_deref()).is_empty()
            && !self.of_the_sheet
            && !self.lacks
            && self.not_read.is_empty()
            && self.tube.is_none()
            && self.differs.is_empty()
            && self.unproved.is_empty()
            && self.circles.is_none()
            && !built.can_be_edge
            && built.params.asked.is_empty()
            && !built.assumed.iter().any(is_assumed)
    }

    /// Why the name says CHECK when nothing was guessed and no size is doubtful, for the first line. None: it does not, or `line` says it.
    /// `sheet`: the row about what was assumed for the whole sheet.
    pub fn why(&self, built: &Built, sheet: Option<&str>) -> Option<String> {
        let is_assumed = |t: &String| assumed(t, &built.params).is_some();
        let all = [
            (self.lacks, "a text asks for a shape that it does not have"),
            (
                self.tube.is_some(),
                "it is solid, and the drawing says tube",
            ),
            (
                built.can_be_edge,
                "a line inside of a view can be an edge that it lacks",
            ),
            (
                self.circles.is_some(),
                "a circle with a number or a sign in it was left out",
            ),
            (!self.not_read.is_empty(), "not every page was read"),
            (
                self.of_the_sheet,
                sheet.unwrap_or("something about the whole sheet was assumed"),
            ),
            (
                built.assumed.iter().any(is_assumed),
                "what the drawing does not say was assumed",
            ),
            (
                !self.unproved.is_empty(),
                "not all of it could be held against the drawing",
            ),
        ];
        let mut all = all.iter().filter(|(is, _)| *is).map(|(_, why)| *why);
        let first = all.next()?;
        Some(match all.count() {
            0 => first.into(),
            _ => format!("{first}, and more below"),
        })
    }

    /// The name of the design: "CHECK: " and that of the drawing as soon as one thing of the part is not said by the drawing or not
    /// sure, or a text asks for a shape that the part lacks. Empty when all is sure: SolidCraft calls it after the file then.
    pub fn title(&self, built: &Built, name: Option<&str>) -> String {
        if self.is_sure(built) {
            String::new()
        } else {
            check_title(name)
        }
    }

    /// The name of the body: begins with "CHECK: " whenever `title` does, because saving in SolidCraft renames the design after its
    /// file while the body keeps its name.
    pub fn body(&self, built: &Built) -> String {
        if self.is_sure(built) {
            built.body.clone()
        } else {
            short(&format!("CHECK: {}", built.body), 80)
        }
    }
}
