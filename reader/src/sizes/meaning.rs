//! What texts mean by themselves, on a sheet on which nothing is drawn: the door for the tests in `tests/meaning` (#301). No rule
//! stands here, it only asks those of the reader.
//! Provenance: original code.

use super::areas::sheet_of;
use super::arrows::arrows_of;
use super::geometry::round;
use super::ground::Ground;
use super::reading::{Reading, Sort};
use super::run::{Run, runs_of};
use super::words::read_drawn;
use super::{Kind, Size, Sizes, Unit, read};
use crate::{Page, Refusal, Text};

/// Points: a sheet that is large enough for a few texts.
const SHEET: [f64; 2] = [1200.0, 900.0];

pub struct Meaning {
    /// As for each page. No size stands at a line, and each says so.
    pub sizes: Sizes,
    /// Numbers among other words. Each is a size only when it stands at a line; here it is a note.
    pub loose: Vec<Size>,
}

/// `unit`: that of the sheet, when it is known.
pub fn meaning(texts: Vec<Text>, unit: Option<Unit>) -> Result<Meaning, Refusal> {
    let mut page = Page::new(SHEET[0], SHEET[1], false);
    page.texts = texts;
    let sizes = read(&page, unit, false)?;
    let unit = unit.or(sizes.unit);
    let mut ground = Ground::new(&page);
    let runs = runs_of(&mut ground);
    let others = sheet_of(&ground, &runs, &arrows_of(&ground)).others;
    let free = runs.iter().zip(&others).filter(|(_, why)| why.is_none());
    let loose = free.filter_map(|(r, _)| {
        let main = read_drawn(r, unit).into_iter().next()?;
        (main.loose && main.is_size()).then(|| size(main, r))
    });
    let loose = loose.collect();
    Ok(Meaning { sizes, loose })
}

fn size(main: Reading, r: &Run) -> Size {
    Size {
        kind: match main.sort {
            Sort::Radius => Kind::Radius,
            Sort::Diameter => Kind::Diameter,
            Sort::Angle => Kind::Angle,
            _ => Kind::Length,
        },
        text: main.text,
        value: main.value,
        tolerance: main.tolerance,
        count: main.count,
        counted: main.counted,
        others: main.others,
        words: main.words,
        points: Vec::new(),
        fits: None,
        reference: main.reference,
        basic: false,
        from_zero: false,
        doubts: main.doubts,
        told: main.told,
        alike: Vec::new(),
        corners: r.corners(0.0).map(round),
        at: round(r.middle()),
    }
}
