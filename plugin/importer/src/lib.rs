//! The importer of pdf2sc (#166, #168): a drawing that is opened in SolidCraft, or dropped on its window, as a PDF or a picture, becomes a new
//! design with the part that its sizes make, and the sheet as a hidden picture; or without a part, the sheet with its lines.
//! Provenance: original code; the interface is SolidCraft's (wit/plugin.wit).

mod again;
#[cfg(test)]
mod again_dashes_tests;
mod again_drawn;
mod again_loops;
mod again_marks;
#[cfg(test)]
mod again_middles_tests;
mod again_num;
mod again_part;
mod again_sheet;
mod again_strokes;
#[cfg(test)]
mod again_strokes_tests;
#[cfg(test)]
mod again_tests;
#[cfg(test)]
mod all_outputs;
mod also_said;
mod answers;
#[cfg(test)]
mod answers_tests;
#[cfg(test)]
mod arcs_tests;
mod as_drawn;
#[cfg(test)]
mod as_drawn_tests;
mod ask;
#[cfg(test)]
mod basic_same_tests;
#[cfg(test)]
mod basic_tests;
#[cfg(test)]
mod bite_tests;
#[cfg(test)]
mod boss_tests;
#[cfg(test)]
mod both_tests;
mod brief;
mod built;
#[cfg(test)]
mod by_shape_tests;
#[cfg(test)]
mod check_tests;
mod choice;
#[cfg(test)]
mod choice_tests;
mod circles;
#[cfg(test)]
mod circles_tests;
#[cfg(test)]
mod color_tests;
pub mod compare;
#[cfg(target_arch = "wasm32")]
mod component;
#[cfg(test)]
mod count_tests;
mod curves;
mod cutters;
mod design;
mod doubts;
#[cfg(test)]
mod drawn_tests;
mod edges;
mod either_way;
#[cfg(test)]
mod facts_tests;
mod features;
#[cfg(test)]
mod form_tests;
mod formula;
#[cfg(test)]
mod guessed_unit_tests;
mod guesses;
#[cfg(test)]
mod halves_tests;
mod holes;
#[cfg(test)]
mod holes_tests;
mod hollow;
#[cfg(test)]
mod in_line_tests;
#[cfg(test)]
mod inspected_tests;
mod kept;
#[cfg(test)]
mod let_pass_tests;
mod levels;
mod mark;
mod measured;
#[cfg(test)]
mod measured_tests;
mod meet;
mod mixed;
#[cfg(test)]
mod mixed_tests;
mod model;
#[cfg(test)]
mod mouth_tests;
#[cfg(test)]
mod named_tests;
mod no_sign;
#[cfg(test)]
mod no_sign_tests;
mod not_built;
mod not_to_scale;
#[cfg(test)]
mod not_to_scale_tests;
mod nothing;
#[cfg(test)]
mod odd_tests;
mod one_or_several;
mod one_pen;
#[cfg(test)]
mod one_pen_tests;
mod one_plate;
#[cfg(test)]
mod one_plate_tests;
mod one_size;
#[cfg(test)]
mod open_tolerance_tests;
mod opened;
#[cfg(test)]
mod over_round_tests;
mod pages;
mod params;
mod part;
mod path;
#[cfg(test)]
mod pictured_tests;
#[cfg(test)]
mod pitches_tests;
#[cfg(test)]
mod plain_report_tests;
#[cfg(test)]
mod plain_tests;
mod points;
#[cfg(test)]
mod quiet_tests;
mod report;
mod rows;
#[cfg(test)]
mod said_tests;
#[cfg(test)]
mod same_part_tests;
#[cfg(test)]
mod sane;
pub mod saved;
#[cfg(test)]
mod saved_circles_tests;
#[cfg(test)]
mod saved_tests;
mod second;
mod several;
#[cfg(test)]
mod several_tests;
mod sha256;
mod sheet;
mod shot;
#[cfg(test)]
mod side_holes_tests;
#[cfg(test)]
mod silent_tests;
mod sizes;
#[cfg(test)]
mod small_sides_tests;
mod solid;
mod some_views;
#[cfg(test)]
mod some_views_tests;
mod stands;
#[cfg(test)]
mod stands_tests;
mod surfaces;
#[cfg(test)]
mod tapped_tests;
#[cfg(test)]
mod tests;
mod texts;
mod thick;
mod thick_note;
mod thoughts;
mod tried;
#[cfg(test)]
mod tried_tests;
mod unit;
#[cfg(test)]
mod unit_tests;
#[cfg(test)]
mod unit_word_tests;
mod unread;
mod volume;
mod want;
mod without;
mod words;
#[cfg(test)]
mod work_tests;

use built::{ANOTHER, built};
use choice::{Choice, in_each_unit};
use compare::Host;
use design::{More, design};
use opened::{Again, Seen, by_one_pen, seen};
use part::Why;
use pdf2sc_plugin::build::known::Open;
use pdf2sc_reader::Refusal;
use report::Report;
use second::{End, Look, OTHER_VIEWS, Way};
use serde_json::Value;
use sizes::{Source, read};
use tried::{Doubt, tried};
pub use want::{Then, Want};
use without::Without;

/// The new design, as SolidCraft's own file, and the report that SolidCraft shows after it is open.
pub struct Opened {
    pub design: String,
    pub report: Value,
}

/// `name`: that of the file.
pub fn open(
    bytes: Vec<u8>,
    name: &str,
    want: Want,
    host: &mut dyn Host,
) -> Result<Opened, Refusal> {
    let _known = Open::new();
    let sha256 = sha256::sha256(&bytes);
    let (seen, drawing) = seen(bytes, name)?;
    let again = Again::of(&seen).filter(|_| one_pen::may(&want));
    let first = one_way(seen, &sha256, Look::default(), name, want, host)?;
    let end = first.end;
    // A picture without a part: once more with its views alone. Only a part of the same views counts (second.rs).
    let again = again.filter(|_| end == End::NoPart && first.sketches.is_some());
    if let Some((again, taken)) = again.and_then(Again::alone) {
        let before = first.sketches.as_ref();
        let second = one_way(again, &sha256, Look { taken, before }, name, want, host).ok();
        if let Some(second) = second.filter(|way| way.end == End::Part) {
            return Ok(second.opened);
        }
    }
    // No part from a PDF: are the lines of the sizes as thick as the edges? Then they are told apart by their arrows, and the part
    // is marked. When the second look fails, the report of the first one stands.
    let Some(drawing) = drawing.filter(|_| end != End::Part && one_pen::may(&want)) else {
        return Ok(first.opened);
    };
    let Ok(Some((again, taken))) = by_one_pen(&drawing) else {
        return Ok(first.opened);
    };
    let look = Look {
        taken,
        before: None,
    };
    let second = one_way(again, &sha256, look, name, want, host).ok();
    let second = second.filter(|way| way.end == End::Part);
    Ok(second.unwrap_or(first).opened)
}

/// One way through the page.
fn one_way(
    seen: Seen,
    sha256: &str,
    look: Look<'_>,
    name: &str,
    want: Want,
    host: &mut dyn Host,
) -> Result<Way, Refusal> {
    let Seen {
        mut page,
        painted,
        pages,
        kind,
    } = seen;
    let source = Source {
        name,
        sha256,
        pages,
        kind,
    };
    let sizes = page
        .sizes_in(want.unit)
        .map_err(|why| Why::new(why.to_string()));
    if let Ok(sizes) = &sizes {
        page.without_numbers(&sizes.numbered);
        page.thin_by_color(sizes);
        page.without_pictures(sizes);
    }
    let mut report = Report::new(&page, pages, painted.is_some());
    if let Ok(sizes) = &sizes {
        report.asides = page.asides(sizes);
    }
    let choice = want.unit.map(|unit| Choice::new(&page, unit)).transpose();
    let choice = choice.map_err(|why| Why::new(why.to_string()));
    if let Ok(Some(choice)) = &choice {
        report.against.clone_from(&choice.against);
        report.chose = choice.line();
    }
    let read = match (&sizes, &choice) {
        (Ok(sizes), Ok(choice)) => read(&page, sizes, &source, choice.as_ref(), want.answers.doubt),
        (Err(why), _) | (_, Err(why)) => Err(why.clone()),
    };
    let without = || match (&sizes, &choice) {
        (Ok(sizes), Ok(choice)) => {
            without::without(&page, sizes, &source, choice.as_ref(), want.answers.doubt)
        }
        _ => Without::default(),
    };
    let read = read.map(|mut read| {
        if look.taken > 0 {
            one_pen::mark(&mut read, look.taken, look.before.is_some());
        }
        read
    });
    // This reason goes before all others: in the right unit there would be no part either. The sizes alone can still be seen.
    let stop = want.answers.doubt == Doubt::Stop;
    let several = sizes.as_ref().ok();
    let several = several.and_then(|sizes| several::why(sizes, stop));
    let read = match several.filter(|_| want.then == Then::Model) {
        Some(why) => Err(why),
        None => read,
    };
    let look_at_unit = |report: &mut Report, why: &Why| {
        if let (Some(against), Ok(Some(choice))) = (&mut report.against, &choice) {
            let same = in_each_unit(why, choice, &page, &source, want, &report.asides);
            against.can_be_why = !same;
        }
    };
    let mut more = More::default();
    let mut end = End::NoPart;
    let whole = |more: &More, picture| design(Some(&page), picture, more).to_string();
    match (read, want.then) {
        (Err(why), _) => {
            look_at_unit(&mut report, &why);
            report.no_part(&why, None, more.without(without(), Some(name)));
        }
        (Ok(read), Then::Review) => {
            let said = report::Said::new(&read);
            more.unit = read.unit_named();
            match part::review(read) {
                Ok((params, not)) => {
                    report.review(&said, &params, &not);
                    more.params = params.all;
                }
                Err(why) => {
                    look_at_unit(&mut report, &why);
                    report.no_part(&why, Some(&said), more.without(without(), Some(name)));
                }
            }
        }
        (Ok(read), Then::Model) => {
            let before = report::Said::new(&read);
            let (typed, made) = tried(read, want.answers, &report.asides);
            report.typed = typed;
            let made = made.and_then(|tried| {
                let now = look.before.and_then(|_| without().sketches);
                if !look.counts(now.as_ref(), &tried.picked) {
                    return Err(Why::new(OTHER_VIEWS));
                }
                let with = built(&tried, Some(name), &|more| whole(more, None), host)?;
                Ok((tried, with))
            });
            match made {
                Ok((tried, with)) => {
                    report.part(&tried);
                    (more, end) = (with, End::Part);
                }
                Err(why) => {
                    if why.rule == ANOTHER {
                        end = End::Another;
                    }
                    look_at_unit(&mut report, &why);
                    let why = match &sizes {
                        Ok(sizes) => nothing::in_pictures(why, &page, sizes),
                        Err(_) => why,
                    };
                    report.no_part(&why, Some(&before), more.without(without(), Some(name)));
                }
            }
        }
    }
    let picture =
        painted.and_then(|p| mark::marked(&p, more.body.is_some()).or_else(|| p.packed()));
    let opened = Opened {
        design: whole(&more, picture.as_ref()),
        report: report.json(),
    };
    Ok(Way {
        opened,
        end,
        sketches: more.sketches,
    })
}
