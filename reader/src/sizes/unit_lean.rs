//! What the way of writing single numbers says about the unit, where a sheet has too few signs for more (unit_signs.rs). It is never
//! more than a mark.
//! Provenance: original code (#311); docs/standards/RULES.md, rule 47, and docs/decisions/311-sheet-facts.md for the zeros at the end.

use super::letters::tidy;
use super::pattern::{Pattern, patterns};
use super::unit_signs::{COMMA, INCH_ONLY, SIGN, WHOLE, found};
use super::{Kind, Sizes, Unit};

/// So many sizes with zeros at the end lean to inches.
const ZEROS: usize = 2;

patterns! {
    /// 0.7: a length below one with its zero is the mm way.
    ZERO = new(r"^0\.\d+$");
    /// 4.00 and 2.50: a sheet in mm leaves such zeros off. Not 41.0: many programs write mm with one decimal.
    AT_THE_END = new(r"^\d*\.\d+0$");
    /// 41.0: too little to choose a unit by, and enough to doubt a lone METRIC.
    ONLY_ZERO = new(r"^\d*\.0$");
}

/// The unit in which single numbers are written, when none is written the other way.
pub fn lean(sizes: &Sizes) -> Option<Unit> {
    of_texts(&texts(sizes), &[&AT_THE_END])
}

/// The same, to doubt a single word such as METRIC: here a zero as the only decimal counts too.
pub fn lean_beside_word(sizes: &Sizes) -> Option<Unit> {
    of_texts(&texts(sizes), &[&AT_THE_END, &ONLY_ZERO])
}

fn texts(sizes: &Sizes) -> Vec<String> {
    let plain = sizes.sizes.iter().filter(|s| s.kind != Kind::Angle);
    let texts = plain.filter(|s| s.value.is_some());
    texts.map(|s| SIGN.without(&tidy(&s.text))).collect()
}

fn of_texts(texts: &[String], zeros: &[&Pattern]) -> Option<Unit> {
    let count = |all: &[&Pattern]| all.iter().map(|p| found(texts, p).len()).sum::<usize>();
    let zeros = count(zeros);
    match (count(&[&COMMA, &WHOLE, &ZERO]), count(&[&INCH_ONLY])) {
        (0, 1..) => Some(Unit::Inch),
        (1.., 0) => Some(Unit::Mm),
        (0, 0) if zeros >= ZEROS => Some(Unit::Inch),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{AT_THE_END, ONLY_ZERO, Pattern, Unit, of_texts};

    fn of(texts: &[&str], zeros: &[&Pattern]) -> Option<Unit> {
        let texts: Vec<_> = texts.iter().map(|t| t.to_string()).collect();
        of_texts(&texts, zeros)
    }

    #[test]
    fn zeros_at_the_end_lean_to_inches_when_two_sizes_have_them() {
        let lean = |texts: &[&str]| of(texts, &[&AT_THE_END]);
        assert_eq!(lean(&["4.00", "2.50", "1.75"]), Some(Unit::Inch));
        assert_eq!(lean(&["4.00", "1.75"]), None, "one size alone");
        assert_eq!(lean(&["4.25", "1.75"]), None);
        // Many programs write mm with one decimal: such a zero says nothing (#386).
        assert_eq!(lean(&["41.0", "146.0", "17.0"]), None);
        assert_eq!(lean(&["4.00", "120.0"]), None, "one size with two decimals");
        // What is written the way of mm speaks against them.
        for mm in ["40", "12,5", "0.50"] {
            assert_eq!(lean(&["4.00", "2.50", mm]), Some(Unit::Mm), "{mm}");
        }
        assert_eq!(lean(&["40", ".500", "2.50", "4.00"]), None);
    }

    #[test]
    fn a_zero_as_the_only_decimal_counts_beside_a_single_word() {
        let lean = |texts: &[&str]| of(texts, &[&AT_THE_END, &ONLY_ZERO]);
        assert_eq!(lean(&["4.0", "2.0", "1.5"]), Some(Unit::Inch));
        assert_eq!(lean(&["4.00", "2.0"]), Some(Unit::Inch));
        assert_eq!(lean(&["4.0", "1.5"]), None, "one size alone");
        assert_eq!(lean(&["4.0", "2.0", "40"]), Some(Unit::Mm));
    }
}
