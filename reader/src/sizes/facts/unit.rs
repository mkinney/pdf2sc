//! The unit of a sheet as a fact: named in words, said by the sizes themselves, one of two units at each size, or only likely by
//! signs. A unit that no word names is never more than marked; a sheet that says nothing at all is taken in mm, marked.
//! Provenance: original code (#311). The rules: docs/decisions/187-unit-from-the-sheet.md, 201-ends-and-units.md,
//! 301-unit-kinds.md and 311-sheet-facts.md; docs/standards/RULES.md, rules 46 to 49.

use super::{Fact, Sure, UnitKind, UnitSaid};
use crate::Page;
use crate::sizes::letters::{tidy, upper};
use crate::sizes::unit::units_of;
use crate::sizes::unit_lean::lean;
use crate::sizes::unit_signs::UnitSigns;
use crate::sizes::unit_word::UnitWord;
use crate::sizes::{By, Doubt, Says, SheetKind, Sizes, Unit};

/// Texts in a list of witnesses.
const SHOWN: usize = 6;

fn kind_of(unit: Unit, sizes: &Sizes) -> UnitKind {
    let marks = sizes.marks;
    match sizes.kinds.kind {
        Some(SheetKind::Both) => UnitKind::Both,
        Some(SheetKind::Mixed) => UnitKind::Mixed,
        _ if sizes.both.is_some() => UnitKind::Both,
        _ if marks.mm > 0 && marks.inch > 0 => UnitKind::Mixed,
        _ if unit == Unit::Mm => UnitKind::Mm,
        _ => UnitKind::Inch,
    }
}

/// The texts whose words name a unit of the sheet.
fn words(sizes: &Sizes) -> Vec<String> {
    let names = |text: &str| !units_of(&[upper(&tidy(text))]).is_empty();
    let all = sizes.left.iter().filter(|l| names(&l.text));
    all.map(|l| l.text.clone()).take(SHOWN).collect()
}

/// The sizes that name their own unit.
fn witnesses(sizes: &Sizes) -> Vec<String> {
    let all = sizes.kinds.witnesses.iter().take(SHOWN);
    all.map(|w| w.text.clone()).collect()
}

fn named(page: &Page, unit: Unit, sizes: &Sizes) -> Fact<UnitSaid> {
    let kind = kind_of(unit, sizes);
    let value = Some(UnitSaid { unit, kind });
    let said = words(sizes);
    let marked = |by: Vec<String>, why: String| Fact::new(value, Sure::Marked, by, why);
    if let Some(both) = &sizes.both {
        let pair = [both.mm.clone(), both.inch.clone()];
        let against: Vec<String> = both.against.iter().map(ToString::to_string).collect();
        let but = match against.is_empty() {
            true => String::new(),
            false => format!("; against it: {}", against.join(", ")),
        };
        let why = format!(
            "sizes stand in both units, {unit} taken by {}{but}",
            both.by
        );
        return marked([said, pair.to_vec()].concat(), why);
    }
    if sizes.kinds.is_open {
        let why = "some lines fit their numbers only in the other unit";
        return marked(said, why.into());
    }
    // A statement for the whole sheet wins, also against its numbers, but not without a mark.
    let is_stated = sizes.by == Some(By::Words) && sizes.word.is_none();
    let against = page.against_stated(sizes, unit);
    if let Some(numbers) = against.filter(|_| is_stated && kind != UnitKind::Both) {
        return marked(said, format!("words name {unit}, but its {numbers}"));
    }
    // Where each size names its own unit, what is written is no guess (docs/decisions/301-unit-kinds.md).
    let both_marks = sizes.marks.mm > 0 && sizes.marks.inch > 0 && !sizes.marks.all_say;
    match sizes.by {
        Some(By::Words) => Fact::new(value, Sure::Sure, said, "named in words"),
        _ if kind == UnitKind::Both && has_misfit(sizes) => marked(
            witnesses(sizes),
            format!("two numbers of one size are not 25.4 apart: {unit} by the others"),
        ),
        // Numbers that are 25.4 apart prove which one is in inches: that is no guess (docs/decisions/201-ends-and-units.md).
        _ if kind == UnitKind::Both => Fact::new(
            value,
            Sure::Sure,
            witnesses(sizes),
            format!("each size has both units, 25.4 apart, and the brackets say {unit}"),
        ),
        _ if both_marks => marked(
            witnesses(sizes),
            format!("the sizes name both units and no word names one: {unit} is that of most"),
        ),
        _ => Fact::new(
            value,
            Sure::Sure,
            witnesses(sizes),
            "the sizes name their unit themselves",
        ),
    }
}

/// Does a size have two numbers that are not the same length?
fn has_misfit(sizes: &Sizes) -> bool {
    let is = |d: &Doubt| matches!(d, Doubt::NotTheSame { .. });
    sizes.sizes.iter().any(|s| s.doubts.iter().any(is))
}

/// The only word that names it does not fit the rest of the sheet: the likelier unit of the two.
fn by_word(page: &Page, sizes: &Sizes, word: &UnitWord) -> Fact<UnitSaid> {
    let unit = page.beside_word(sizes, word);
    let kind = kind_of(unit, sizes);
    let mut by = vec![word.text.clone()];
    by.extend(page.against_word(sizes, word));
    let its = word.unit;
    let why = match word.is_stated {
        true => {
            format!("words name {its}, but the scale of the sheet fits its lines only in {unit}")
        }
        false => format!("one word alone names {its}, and the rest of the sheet speaks against it"),
    };
    Fact::new(Some(UnitSaid { unit, kind }), Sure::Marked, by, why)
}

/// No word and no size names it: what the signs say, and mm when they say nothing.
fn by_signs(page: &Page, sizes: &Sizes) -> Fact<UnitSaid> {
    let signs = page.unit_signs(sizes);
    let taken = |unit: Unit, by: Vec<String>, why: &str| {
        let kind = kind_of(unit, sizes);
        Fact::new(Some(UnitSaid { unit, kind }), Sure::Marked, by, why)
    };
    match signs.says() {
        Says::Likely(unit) => taken(unit, signs.of(unit).to_vec(), "likely by its signs"),
        Says::Written(unit) => taken(
            unit,
            signs.of(unit).to_vec(),
            "a guess by the way its numbers are written",
        ),
        Says::Differ | Says::TooFew => few(sizes, &signs),
    }
}

/// Too few signs, or signs for both units. A thread or a drill of the other unit proves nothing (RULES 48): it counts only
/// when nothing else on the sheet speaks for a unit.
fn few(sizes: &Sizes, signs: &UnitSigns) -> Fact<UnitSaid> {
    let taken = |unit: Unit, by: Vec<String>, why: &str| {
        let kind = kind_of(unit, sizes);
        Fact::new(Some(UnitSaid { unit, kind }), Sure::Marked, by, why)
    };
    let differ = |by: Vec<String>| {
        let why = "its signs for mm and for inches do not agree";
        Fact::new(None, Sure::Asked, by, why)
    };
    let (mm, inch) = (signs.made(Unit::Mm), signs.made(Unit::Inch));
    let bought = [signs.of(Unit::Mm).to_vec(), signs.of(Unit::Inch).to_vec()];
    match (mm.is_empty(), inch.is_empty(), lean(sizes)) {
        (false, false, _) => differ([mm, inch].concat()),
        (false, true, _) => taken(Unit::Mm, mm, "few signs, and all for mm"),
        (true, false, _) => taken(Unit::Inch, inch, "few signs, and all for inches"),
        (true, true, Some(unit)) => taken(
            unit,
            Vec::new(),
            "only by the way single numbers are written",
        ),
        (true, true, None) => match bought {
            [mm, inch] if !mm.is_empty() && !inch.is_empty() => differ([mm, inch].concat()),
            [mm, _] if !mm.is_empty() => taken(Unit::Mm, mm, "only a thread speaks for a unit"),
            [_, inch] if !inch.is_empty() => taken(
                Unit::Inch,
                inch,
                "only a thread or a drill speaks for a unit",
            ),
            _ => taken(Unit::Mm, Vec::new(), "nothing says the unit: mm"),
        },
    }
}

pub fn unit(page: &Page, sizes: &Sizes) -> Fact<UnitSaid> {
    if let Some(foreign) = sizes.foreign {
        let why = format!("it is in {foreign}, and only mm and inches are read");
        return Fact::new(None, Sure::Asked, words(sizes), why);
    }
    match sizes.unit {
        // Each word that names a unit says this one, and another rule does not (unit_rule.rs). It is taken, and asked about.
        Some(unit) if sizes.units.len() > 1 => {
            let fact = named(page, unit, sizes);
            let why = match fact.sure {
                Sure::Marked => format!("it names more than one unit, and {}", fact.why),
                _ => format!("it names more than one unit, and {unit} can be that of one thing"),
            };
            Fact::new(fact.value, Sure::Asked, fact.by, why)
        }
        Some(unit) => named(page, unit, sizes),
        None if sizes.units.len() > 1 => Fact::new(
            None,
            Sure::Asked,
            [words(sizes), witnesses(sizes)].concat(),
            "it names more than one unit",
        ),
        None => match &sizes.word {
            Some(word) => by_word(page, sizes, word),
            None => by_signs(page, sizes),
        },
    }
}

/// Of a sheet that names two units: the one that its sizes and lines speak for, marked. None when nothing speaks for either, or when
/// they speak for both: then a person has to say it (docs/decisions/311-sheet-facts.md, point 6).
pub fn unit_that_fits(page: &Page, sizes: &Sizes) -> Option<Fact<UnitSaid>> {
    let signs = page.unit_signs(sizes);
    let [mm, inch] = [Unit::Mm, Unit::Inch].map(|unit| signs.made(unit));
    let (unit, by) = match (mm.is_empty(), inch.is_empty()) {
        (false, true) => (Unit::Mm, mm),
        (true, false) => (Unit::Inch, inch),
        (true, true) => (lean(sizes)?, Vec::new()),
        (false, false) => return None,
    };
    let kind = kind_of(unit, sizes);
    let why = "the sheet names mm and inches, and only this one fits its sizes and lines";
    Some(Fact::new(
        Some(UnitSaid { unit, kind }),
        Sure::Marked,
        by,
        why,
    ))
}
