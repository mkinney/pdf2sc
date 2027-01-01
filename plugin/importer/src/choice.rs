//! The unit that the person chose: it goes before what the sheet says, and the report says what is against it.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md.

use crate::part::{self, Why};
use crate::sizes::{Source, read};
use crate::tried::tried;
use crate::unit::{Taken, both_row, other, word};
use crate::{Then, Want, several};
use pdf2sc_reader::sizes::{Aside, Sizes, Unit, UnitSigns};
use pdf2sc_reader::{Page, Refusal};

/// The unit that the person chose. It can be left over from the drawing before.
pub struct Choice {
    pub unit: Unit,
    /// The sheet as it is read without the choice, which would hide what is against it.
    pub plain: Sizes,
    pub against: Option<Against>,
    signs: UnitSigns,
}

/// What the drawing says against the choice.
#[derive(Clone)]
pub struct Against {
    /// For the first line of the report.
    pub line: String,
    /// The same with the signs.
    pub whole: String,
    /// It can be why there is no part.
    pub can_be_why: bool,
}

impl Against {
    /// The row of the report.
    pub fn row(&self) -> String {
        let said = self.line.trim_end_matches('.');
        format!("Check the unit: {}", said.replacen("You", "you", 1))
    }
}

fn against(plain: &Sizes, signs: &UnitSigns, unit: Unit) -> Option<Against> {
    // Centimeters are refused in any case.
    if plain.unit == Some(unit) || plain.foreign.is_some() {
        return None;
    }
    let (yes, no) = (word(unit), word(other(unit)));
    let signs = signs.strong(other(unit));
    let word_against = plain.word.as_ref().filter(|w| w.unit != unit);
    let is_word = word_against.is_some();
    let is_stated = word_against.is_some_and(|w| w.is_stated);
    let says = if is_stated || (plain.unit.is_some() && plain.both.is_none()) {
        format!("the drawing says {no}")
    } else if is_word {
        format!("one word on the sheet says {no}")
    } else if plain.units.len() > 1 || plain.both.is_some() {
        format!("the drawing names {no} too")
    } else if signs.is_empty() {
        return None;
    } else {
        format!("the sheet speaks for {no}")
    };
    let line = format!("You chose {yes}, but {says}");
    let whole = if let Some(both) = &plain.both {
        let [_, more] = both_row(both, unit, "");
        format!("{line}. {more}")
    } else if plain.unit.is_some() || signs.is_empty() {
        format!("{line}.")
    } else {
        format!("{line}: {}.", signs.join("; "))
    };
    Some(Against {
        line: format!("{line}."),
        whole,
        can_be_why: true,
    })
}

impl Choice {
    pub fn new(page: &Page, unit: Unit) -> Result<Self, Refusal> {
        let plain = page.sizes()?;
        let signs = page.unit_signs(&plain);
        Ok(Choice {
            unit,
            against: against(&plain, &signs, unit),
            plain,
            signs,
        })
    }

    /// For the first line of a report with a part: what is against the choice, or that nothing speaks for it.
    pub fn line(&self) -> Option<String> {
        if let Some(against) = &self.against {
            return Some(against.line.clone());
        }
        let is_said = self.is_named() || !self.signs.strong(self.unit).is_empty();
        let yes = word(self.unit);
        (!is_said).then(|| format!("You chose {yes}; the drawing does not say its unit."))
    }

    /// Does the drawing name a unit, also by one word that the rest of it does not agree with?
    fn is_named(&self) -> bool {
        self.plain.unit.is_some() || self.plain.word.is_some()
    }

    /// The person has the last word. When the drawing says something else, each number tells it.
    pub fn taken(&self) -> Taken {
        let doubt = self.against.as_ref().map(|a| a.whole.clone());
        let told = match &self.against {
            Some(against) => Some([against.row(), against.whole.clone()]),
            None if self.is_named() => {
                let from = format!("You chose {}.", word(self.unit));
                let both = self.plain.both.as_ref();
                both.map(|b| both_row(b, self.unit, &from))
            }
            None => {
                let (yes, no) = (word(self.unit), word(other(self.unit)));
                let mut whole = format!("The drawing does not name its unit. You chose {yes}.");
                // Strong ones are in `against`.
                let weak = self.signs.of(other(self.unit));
                if !weak.is_empty() {
                    whole += &format!(" A weak sign for {no}: {}.", weak.join("; "));
                }
                let row = format!("Check the unit: you chose {yes}, and the drawing names none");
                Some([row, whole])
            }
        };
        Taken {
            unit: self.unit,
            from: "person",
            told,
            doubt,
            guess: None,
            is_said: false,
        }
    }
}

/// Is there no part for the same reason when nobody chooses a unit? Then the choice is not why.
pub fn in_each_unit(
    why: &Why,
    choice: &Choice,
    page: &Page,
    source: &Source,
    want: Want,
    asides: &[Aside],
) -> bool {
    if several::is_why(why) {
        return true;
    }
    let plain = read(page, &choice.plain, source, None, want.answers.doubt);
    let made = match want.then {
        Then::Review => plain.and_then(part::review).map(drop),
        Then::Model => plain
            .and_then(|read| tried(read, want.answers, asides).1)
            .map(drop),
    };
    made.is_err_and(|its| its.rule == why.rule)
}
