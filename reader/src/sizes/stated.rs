//! The words of a sheet state its unit, and the scale in its title block fits its lines only in the other one, as INCHES of a template
//! over a line of 90 mm with the number 90 at SCALE 1:1 (#421). Then the sheet is read without these words, and the unit is a question.
//! Provenance: original code; the rule is in docs/decisions/311-sheet-facts.md, "Words that the scale of the sheet does not fit".

use super::letters::{tidy, upper};
use super::pattern::{Pattern, patterns};
use super::read::read_as;
use super::read_texts::Try;
use super::unit_scale::stated_in_other;
use super::unit_signs::{COMMA, INCH_ONLY, SIGN, found};
use super::{By, Kind, Sizes, State, Unit};
use crate::{Page, Refusal};
use std::collections::HashSet;

patterns! {
    /// A size with its unit behind it.
    OWN_MM = new(r"\d ?MM$");
    OWN_INCH = new(r#"\d ?(?:"|IN\.?|INCH(?:ES)?)$"#);
}

/// Is this unit written at the sizes themselves, as no sheet in the other one has it: `2"`, or .250 and 3/8 twice, or 12 mm and 12,5?
/// Then the words are not left over from a template, and it is the scale that is not true. Only a size whose line has the scale of the
/// others says so: 1/4" on a sheet in mm is the unit of that size alone. Whole numbers stand on both kinds of sheets, and a general
/// tolerance belongs to the title block, as the words do. `sizes`: as they are read in this unit.
fn is_of_sizes(sizes: &Sizes, unit: Unit) -> bool {
    let plain = sizes.sizes.iter().filter(|s| s.kind != Kind::Angle);
    let alike = plain.filter(|s| s.fits == Some(true));
    let texts: Vec<String> = alike
        .map(|s| SIGN.without(&upper(&tidy(&s.text))))
        .collect();
    let has = |is: &Pattern| texts.iter().any(|t| is.is(t));
    match unit {
        Unit::Mm => has(&OWN_MM) || has(&COMMA),
        Unit::Inch => has(&OWN_INCH) || found(&texts, &INCH_ONLY).len() > 1,
    }
}

/// The same page without the words that state its unit, when its own scale is against them (#421). None: they hold. `tried`: how
/// `first` was read.
pub fn without_stated(
    page: &Page,
    first: &Sizes,
    tried: Try,
    known: &HashSet<usize>,
) -> Result<Option<Sizes>, Refusal> {
    let is_stated = first.by == Some(By::Words) && first.both.is_none() && first.word.is_none();
    let holds = |unit: Unit| is_of_sizes(first, unit);
    if !is_stated || first.unit.is_none_or(holds) {
        return Ok(None);
    }
    let Some(its) = stated_in_other(&first.scale) else {
        return Ok(None);
    };
    let deaf = Try {
        is_deaf: true,
        ..tried
    };
    let without = read_as(page, None, deaf, known)?;
    let scale = &without.scale;
    let is_open = without.unit.is_none() && without.word.is_some();
    let is_it = is_open && scale.state == State::Unit && scale.unit == Some(its);
    Ok(is_it.then(|| Sizes {
        units: Vec::new(),
        ..without
    }))
}
