//! Reads the sizes of a page, and where no word says the unit, the whole page once in mm and once in inches. When some sizes name
//! a unit, their lines say the scale, and the others have to fit it. When none does, the scale that the sheet states and the lines
//! can agree in one unit only: then a size whose own line fits only in the other unit is taken in that one, with a mark. When the
//! only word for the unit does not fit the rest of the sheet, it is read without that word (unit_word.rs). When the words name one
//! unit and the general tolerance the other one, it is read again as a sheet that can name both (`unit_rule::gives_way`). A sheet that
//! names two units is read in two ways, and the surer one is never taken (`unit_rule::never_surer`).
//! Provenance: original code; the rules are in docs/decisions/301-unit-kinds.md and 301-plain-parts.md (#301).

use super::read::read_as;
use super::read_texts::{Try, texts_of};
use super::unit_rule::{Heard, names_two, never_surer};
use super::{By, Proof, Sizes, State, Unit};
use crate::{Page, Refusal};
use std::collections::HashSet;

/// So many sizes have to fit their lines at the scale that the sheet states, before a size is taken in the other unit.
const LINES: usize = 2;

fn misfits(all: &Sizes) -> usize {
    let is = |fits: Option<bool>| fits == Some(false);
    all.sizes.iter().filter(|s| is(s.fits)).count()
}

/// The unit in which the stated scale is that of the lines, when a size does not fit its line there.
fn by_scale(first: &Sizes) -> Option<Unit> {
    let scale = &first.scale;
    let agrees = scale.state == State::Unit && scale.fit >= LINES;
    scale.unit.filter(|_| agrees && misfits(first) > 0)
}

/// The same page with the sizes that fit their own line only in the other unit, when all lines fit then. The sheet still names no
/// unit: who takes the one of its scale says so at each number, as before.
fn with_own_units(first: &Sizes, own: Sizes) -> Option<Sizes> {
    let by_line = own.kinds.others.iter().any(|o| o.by == Proof::Line);
    let is_better = by_line && !own.kinds.is_open && misfits(&own) == 0;
    is_better.then(|| Sizes {
        unit: first.unit,
        by: first.by,
        units: first.units.clone(),
        scale: first.scale.clone(),
        ..own
    })
}

/// `chosen`: the unit that a person chose. `is_guess`: no person did, and the only word that names a unit does not count. `known`: the texts of the page that something else has read.
pub fn read_page(
    page: &Page,
    chosen: Option<Unit>,
    is_guess: bool,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let begin = |heard: Heard| Try {
        is_deaf: is_guess,
        heard,
        ..Try::default()
    };
    let own = || read_in_a_way(page, chosen, begin(Heard::OfSheet), known);
    let runs = texts_of(page, known).seen.runs;
    if !names_two(runs.iter().map(|r| r.text.as_str())) {
        return own();
    }
    let each = read_in_a_way(page, chosen, begin(Heard::Each), known)?;
    match each.unit {
        Some(_) => Ok(never_surer(each, &own()?)),
        // It is asked already, and there is no unit that could be doubted.
        None => Ok(each),
    }
}

/// `begin`: which words name the unit, and whether the only one counts.
fn read_in_a_way(
    page: &Page,
    chosen: Option<Unit>,
    begin: Try,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let mut first = read_as(page, chosen, begin, known)?;
    let can_give_way = chosen.is_none() && begin.heard == Heard::OfSheet;
    let is_named = can_give_way && first.by == Some(By::Words) && first.both.is_none();
    let its = first.general.unit;
    let against = its.filter(|_| is_named && its != first.unit);
    let again = Try { against, ..begin };
    if against.is_some() {
        first = read_as(page, None, again, known)?;
    }
    let word = first.word.clone().filter(|_| chosen.is_none());
    let is_deaf = word.is_some();
    if let Some(word) = &word {
        let without = read_as(page, None, Try { is_deaf, ..again }, known)?;
        if without.unit.is_some() || page.against_word(&without, word).is_empty() {
            return Ok(first);
        }
        first = Sizes {
            units: Vec::new(),
            ..without
        };
    }
    let stated = match chosen {
        None => super::stated::without_stated(page, &first, again, known)?,
        Some(_) => None,
    };
    let is_deaf = is_deaf || stated.is_some();
    let first = stated.unwrap_or(first);
    let tried = |unit: Unit| {
        let unit = Some(unit);
        let tried = Try {
            unit,
            is_deaf,
            ..again
        };
        read_as(page, None, tried, known)
    };
    let is_open = chosen.is_none() && first.unit.is_none() && first.foreign.is_none();
    if !is_open {
        return Ok(first);
    }
    if is_deaf || !first.kinds.can_say() {
        let Some(unit) = by_scale(&first) else {
            return Ok(first);
        };
        let own = tried(unit)?;
        return Ok(with_own_units(&first, own).unwrap_or(first));
    }
    let [mm, inch] = [Unit::Mm, Unit::Inch].map(tried);
    let (mm, inch) = (mm?, inch?);
    // Both or neither: the person has to say it.
    Ok(match (mm.kinds.fits(), inch.kinds.fits()) {
        (true, false) => mm,
        (false, true) => inch,
        _ => first,
    })
}
