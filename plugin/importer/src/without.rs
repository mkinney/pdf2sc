//! What the design has when no part can be made from a drawing (#201): the views as sketches in true size and the sizes as
//! parameters, so that a person can go on with them. What a part would stop at, such as an unknown unit, is taken as it is
//! likely here, and each size says "?? check this:".
//! Provenance: original code; how the views are found and how large they are stands in `plugin/src/sketches.rs`.

use crate::choice::Choice;
use crate::kept::Kept;
use crate::mixed;
use crate::one_or_several;
use crate::part::review;
use crate::sheet::all_lines;
use crate::sizes::{Read, Source, read_in};
use crate::tried::Doubt;
use crate::unit::{self, Taken, word};
use pdf2sc_plugin::file::{self, File, Kind};
use pdf2sc_plugin::size_lines::Counted;
use pdf2sc_plugin::sketches::{Called, Sketches, as_written, go_on, rows};
use pdf2sc_plugin::unit::is_known;
use pdf2sc_plugin::unit_named::Named;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Sizes, State, Unit};
use serde_json::Value;

/// A sketch is no part: a gap in the edges of a view is closed in it with either choice, and a row says so.
pub const CLOSED: Doubt = Doubt::Build;

#[derive(Default)]
pub struct Without {
    pub params: Vec<Value>,
    pub unit: Named,
    pub sketches: Option<Sketches>,
    pub kept: Kept,
}

/// The row about the unit of a file in which nobody has said it, and what stands behind it.
fn not_said(file: &File) -> [String; 2] {
    let its = match file.drawing.unit {
        Some(file::Unit::Mm) => Some("mm"),
        Some(file::Unit::Inch) => Some("inches"),
        _ => None,
    };
    let row = match (its, file.drawing.unit_from) {
        (None, _) => "Check the unit: the file does not name it".into(),
        // A file from before the field.
        (Some(its), None) => format!("Check the unit: the file does not say who chose {its}"),
        (Some(its), _) => {
            format!("Check the unit: {its} was filled in, and nobody has chosen it")
        }
    };
    let more = "If it is wrong, choose the unit on the web page and save the file again.";
    [row, more.into()]
}

impl Without {
    pub fn new(read: Read) -> Self {
        // Such a question is only about the unit.
        let unit_doubt = read.doubts.values().flatten().any(|q| q.of_unit);
        let (file, about) = (read.file.clone(), read.about.clone());
        // Without a size nothing is as large as the unit says.
        let has_sizes = file.dimensions.iter().any(|d| d.value.is_some());
        let unit = read.unit.clone();
        let unit = unit.or_else(|| (!is_known(&read.file)).then(|| not_said(&read.file)));
        let named = read.unit_named();
        let circles = read.guesses.circles.clone();
        let reviewed = review(read).ok();
        let called = reviewed.as_ref().map(|(params, _)| Called {
            names: params.names.clone(),
            asked: params.asked.clone(),
        });
        let sketches = Sketches::new(&file, unit_doubt);
        let sketches = sketches.map(|s| s.with_sizes(&file, called.unwrap_or_default()));
        // What was assumed is said in every outcome. Whether all views are of one part has a row with the sketches.
        let has_own_row = |row: &[String; 2]| sketches.is_some() && row[0] == one_or_several::ROW;
        let assumed = about.into_iter().filter(|a| !has_own_row(&a.row));
        let assumed = assumed.filter(|a| a.is_assumed);
        let mut out = Without {
            kept: Kept {
                assumed: assumed.map(|a| a.row).collect(),
                views: sketches.as_ref().map_or(0, Sketches::count),
                unsure: sketches.as_ref().map_or(0, Sketches::unsure),
                of_sizes: sketches.as_ref().map_or(Counted::default(), |s| s.of_sizes),
                of_views: sketches
                    .as_ref()
                    .map_or(Vec::new(), |s| s.of_views().to_vec()),
                unit: unit.filter(|_| has_sizes),
                unit_doubt,
                circles,
                ..Kept::default()
            },
            sketches,
            unit: named,
            ..Without::default()
        };
        if let Some((params, not)) = reviewed {
            // Those that are not there, each with its reason. A note is no size.
            let kinds = file.dimensions.iter().map(|d| d.kind);
            let gone = params.names.iter().zip(kinds).filter(|(n, _)| n.is_none());
            let not = gone.zip(not).filter(|((_, kind), _)| *kind != Kind::Note);
            out.kept.there = params.all.len();
            out.kept.doubtful = params.asked.len();
            out.kept.not = not.map(|(_, text)| text).collect();
            let size = |i: usize| as_written(&params.names, &params.all, i);
            let inch = file.drawing.unit == Some(file::Unit::Inch);
            if let Some(told) = out.sketches.as_ref().map(Sketches::told) {
                out.kept.dimensions = rows(&told, &size, inch);
                let mut next = go_on(&told);
                // What is sure needs no row of its own: it stands behind the one that says how to go on (#360).
                let is_one = out.sketches.as_ref().is_some_and(Sketches::is_one);
                if let Some([_, more]) = next
                    .as_mut()
                    .filter(|_| is_one && !out.kept.of_views.is_empty())
                {
                    let [row, weighed] = out.kept.of_views.remove(0);
                    *more = format!("{more} {row}. {weighed}");
                }
                out.kept.dimensions.extend(next);
            }
            out.params = params.all;
        }
        out
    }
}

/// The unit that fits the lines, or else the one with more signs.
fn likely(page: &Page, sizes: &Sizes) -> Unit {
    let fits = |unit: &Unit| {
        let read = page.sizes_in(Some(*unit));
        read.is_ok_and(|s| s.scale.state == State::Agree)
    };
    let signs = page.unit_signs(sizes);
    let more = if signs.of(Unit::Inch).len() > signs.of(Unit::Mm).len() {
        Unit::Inch
    } else {
        Unit::Mm
    };
    let by_lines = [Unit::Mm, Unit::Inch].into_iter().find(fits);
    sizes.scale.unit.or(by_lines).unwrap_or(more)
}

/// `sizes`: as they were read for the part.
pub fn without(
    page: &Page,
    sizes: &Sizes,
    source: &Source,
    choice: Option<&Choice>,
    on_doubt: Doubt,
) -> Without {
    let read = match unit::taken(page, sizes, choice, on_doubt) {
        Ok(mut taken) => {
            let again = mixed::again(page, sizes, choice, &mut taken);
            let sizes = again.as_ref().unwrap_or(sizes);
            read_in(page, sizes, source, choice, (taken, CLOSED))
        }
        Err(why) if sizes.foreign.is_some() => Err(why),
        Err(_) => {
            let unit = likely(page, sizes);
            let its = page.sizes_guessed(unit);
            read_in(
                page,
                its.as_ref().unwrap_or(sizes),
                source,
                None,
                (guess(unit), CLOSED),
            )
        }
    };
    // Without its sizes a sheet still has its views.
    let read = read.or_else(|_| {
        let mut bare = sizes.clone();
        bare.sizes.clear();
        bare.notes.clear();
        (bare.scale.per_point, bare.scale.per_words) = (None, None);
        read_in(page, &bare, source, None, (guess(Unit::Mm), CLOSED))
    });
    let Ok(mut read) = read else {
        return Without::default();
    };
    if read.file.drawing.lines.is_none() {
        read.file.drawing.lines = all_lines(page);
    }
    let foreign = sizes.foreign.map(|unit| {
        let why = format!("the drawing is in {unit}, and only mm and inches are read.");
        Named::new(&read.file, Some(&why))
    });
    let mut out = Without::new(read);
    out.unit = foreign.unwrap_or(out.unit);
    out
}

fn guess(unit: Unit) -> Taken {
    let its = word(unit);
    let text = format!("The drawing does not say for sure in which unit it is. {its} was taken.");
    let row = format!("Check the unit: {its} was taken for these sizes and sketches");
    let more = "If it is wrong, open the drawing again and choose its Unit. Each size says so in Parameters.";
    Taken {
        unit,
        from: "default",
        doubt: Some(text),
        told: Some([row, more.into()]),
        guess: None,
        is_said: false,
    }
}
