//! One word that names a unit and stands alone, such as METRIC over a column of threads: it is the unit of the sheet only when the
//! numbers, the tolerances and the lines do not speak for the other one. What is said for the whole sheet, in a sentence or in a
//! cell of the title block with its label, keeps winning, and it is marked when the numbers plainly say something else.
//! Provenance: original code (#311); docs/decisions/311-sheet-facts.md, "One word alone".

use super::letters::{tidy, upper};
use super::main_unit::other;
use super::pattern::patterns;
use super::run::{Run, over};
use super::scale::State;
use super::unit::NAMES_ELSEWHERE;
use super::unit_lean::lean_beside_word;
use super::unit_rule::Heard;
use super::unit_signs::UnitSigns;
use super::{Sizes, Unit};
use crate::Page;

/// Heights of the letters between a label and the word in the cell on its right.
const BESIDE: f64 = 25.0;

patterns! {
    /// THIS DRAWING IS METRIC and UNITS: MM say more than a word.
    ALONE = new(r"^\(?(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|METRIC(?: UNITS?| SYSTEM)?)\)?$");
    /// DIMENSIONS ARE IN, UNITS: the word behind or below such a label is said for the sheet.
    LABEL = new(r"\bIN$|^(?:ALL )?(?:DIM(?:ENSION)?S?\.?|UNITS?(?: OF MEASURE(?:MENT)?)?|(?:UNIT )?SYSTEM|LINEAR)(?: ARE)?$");
}

/// What a sign is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Numbers,
    Limits,
    /// The unit at a few of the sizes: it is that of these sizes.
    Marks,
    Lines,
    /// A thread or a drill: such a thing is bought, and can be of the other unit than the sheet.
    Bought,
}

/// The only word on the sheet that names a unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitWord {
    pub unit: Unit,
    pub text: String,
    /// It is said for the whole sheet, and the scale of the sheet fits its lines only in the other unit (#421).
    pub is_stated: bool,
}

fn has_label(runs: &[Run], r: &Run) -> bool {
    let em = r.size;
    let level = |o: &Run| (o.y - r.y).abs() < 0.5 * em && o.x1 <= r.x0 + 0.5 * em;
    let mine = || runs.iter().filter(|o| o.same_way(r));
    let before = mine().filter(|o| level(o) && r.x0 - o.x1 < BESIDE * em);
    let before = before.max_by(|a, b| a.x1.total_cmp(&b.x1));
    let above = mine().filter(|o| {
        let up = o.y - r.y;
        up > 0.5 * em && up < 3.0 * em && over(o, r) > -2.0 * em
    });
    before.into_iter().chain(above).any(|o| {
        let text = upper(&tidy(&o.text));
        let text = text.trim_end_matches([' ', ':', '：', '=']);
        LABEL.is(text) || NAMES_ELSEWHERE.contains(&text)
    })
}

/// The word, when nothing but such words names the unit. `texts`: those that can name it, in capital letters, with their runs. `heard`:
/// which words do.
pub fn alone(
    runs: &[Run],
    texts: &[(usize, String)],
    unit: Unit,
    heard: Heard,
) -> Option<UnitWord> {
    let is_alone = |t: &(usize, String)| ALONE.is(&t.1) && !has_label(runs, &runs[t.0]);
    let first = texts.iter().find(|t| is_alone(t))?;
    let names = |t: &&(usize, String)| !heard.units_of(std::slice::from_ref(&t.1)).is_empty();
    let is_all = texts.iter().filter(names).all(is_alone);
    is_all.then(|| UnitWord {
        unit,
        text: tidy(&runs[first.0].text),
        is_stated: false,
    })
}

/// What states the unit for the whole sheet. Only who reads the sheet without it hands it on. `texts`, `heard`: as for `alone`.
pub fn stated(
    runs: &[Run],
    texts: &[(usize, String)],
    unit: Unit,
    heard: Heard,
) -> Option<UnitWord> {
    let names = |t: &&(usize, String)| heard.units_of(std::slice::from_ref(&t.1)) == [unit];
    texts.iter().find(names).map(|t| UnitWord {
        unit,
        text: tidy(&runs[t.0].text),
        is_stated: true,
    })
}

impl UnitSigns {
    /// The signs for a unit that are about such things.
    fn about(&self, unit: Unit, is: impl Fn(What) -> bool) -> Vec<String> {
        let side = self.side(unit);
        let own = side.signs.iter().zip(&side.about).filter(|s| is(*s.1));
        own.map(|s| s.0.clone()).collect()
    }

    /// The same as `of` without threads and drills: a thread of the other unit proves nothing about a sheet.
    pub fn made(&self, unit: Unit) -> Vec<String> {
        self.about(unit, |what| what != What::Bought)
    }

    /// By the numbers, the tolerances and the lines. A unit at one size is that of this size.
    fn spoken(&self, unit: Unit) -> Vec<String> {
        self.about(unit, |what| !matches!(what, What::Bought | What::Marks))
    }

    /// Do the tolerances or the lines say this unit?
    fn is_proven(&self, unit: Unit) -> bool {
        let is = |what| matches!(what, What::Limits | What::Lines);
        !self.about(unit, is).is_empty()
    }

    /// Are the numbers written as only this unit has them?
    fn is_plain(&self, unit: Unit) -> bool {
        self.numbers == Some((unit, true))
    }

    /// Are the signs enough to take this unit, without a word?
    fn is_enough(&self, unit: Unit) -> bool {
        let has = |its: What| !self.about(unit, |what| what == its).is_empty();
        let kinds = [self.is_plain(unit), has(What::Limits), has(What::Lines)];
        let kinds = kinds.iter().filter(|k| **k).count();
        kinds > 1 || (kinds == 1 && self.by_title) || self.written == Some(unit)
    }
}

impl Page {
    /// What on the sheet speaks against the only word that names its unit. `sizes`: as they are read without that word.
    pub fn against_word(&self, sizes: &Sizes, word: &UnitWord) -> Vec<String> {
        let (signs, no) = (self.unit_signs(sizes), other(word.unit));
        // 7.000 on a sheet in mm: a program can write so, and other signs say that it is one.
        let is_weak = !signs.is_plain(no) && !signs.is_proven(no);
        if is_weak && signs.is_proven(word.unit) {
            return Vec::new();
        }
        let against = signs.spoken(no);
        let is_open = against.is_empty() && signs.spoken(word.unit).is_empty();
        if is_open && lean_beside_word(sizes) == Some(no) {
            let name = if no == Unit::Mm { "mm" } else { "inches" };
            return vec![format!("single numbers are written as {name} are")];
        }
        against
    }

    /// The likelier unit of a sheet whose only word does not fit the rest: the other one when nothing else speaks for the word,
    /// and enough speaks against it.
    pub(super) fn beside_word(&self, sizes: &Sizes, word: &UnitWord) -> Unit {
        if word.is_stated {
            return sizes.scale.unit.unwrap_or(word.unit);
        }
        let (signs, no) = (self.unit_signs(sizes), other(word.unit));
        if signs.spoken(word.unit).is_empty() && signs.is_enough(no) {
            no
        } else {
            word.unit
        }
    }

    /// The numbers, when they plainly speak against the unit that the sheet states, and no line and no tolerance is for it.
    pub(super) fn against_stated(&self, sizes: &Sizes, unit: Unit) -> Option<String> {
        let (signs, no) = (self.unit_signs(sizes), other(unit));
        let is_proven = sizes.scale.state == State::Agree || signs.is_proven(unit);
        let its = signs.about(no, |what| what == What::Numbers).pop();
        its.filter(|_| signs.is_plain(no) && !is_proven)
    }
}

#[cfg(test)]
mod tests {
    use super::{Heard, Run, Unit, alone};

    fn at(text: &str, x: f64, y: f64) -> Run {
        Run {
            x0: x,
            x1: x + 5.0 * text.len() as f64,
            y,
            size: 10.0,
            ..Run::plain(text)
        }
    }

    fn is_alone(all: &[Run], unit: Unit) -> bool {
        let texts: Vec<_> = all.iter().map(|r| r.text.clone()).enumerate().collect();
        alone(all, &texts, unit, Heard::Each).is_some()
    }

    #[test]
    fn a_word_without_a_label_is_alone() {
        for (text, unit) in [
            ("METRIC", Unit::Mm),
            ("(MM)", Unit::Mm),
            ("INCH", Unit::Inch),
        ] {
            assert!(is_alone(&[at(text, 200.0, 0.0)], unit), "{text}");
            for label in ["DIMENSIONS ARE IN", "UNITS:", "EINHEIT"] {
                for (x, y) in [(0.0, 0.0), (200.0, 14.0)] {
                    let all = [at(label, x, y), at(text, 200.0, 0.0)];
                    assert!(!is_alone(&all, unit), "{label} {text}");
                }
            }
            let head = [at("SIZE", 100.0, 0.0), at(text, 200.0, 0.0)];
            assert!(is_alone(&head, unit), "the head of a column: {text}");
        }
        for text in [
            "UNITS: MM",
            "THIS DRAWING IS METRIC",
            "ALL DIMENSIONS IN MM",
        ] {
            assert!(!is_alone(&[at(text, 0.0, 0.0)], Unit::Mm), "{text}");
        }
        // A sentence beside it says it for the sheet.
        let both = [
            at("METRIC", 0.0, 0.0),
            at("ALL DIMENSIONS IN MM", 0.0, 90.0),
        ];
        assert!(!is_alone(&both, Unit::Mm));
    }
}
