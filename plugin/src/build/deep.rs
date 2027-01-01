//! How deep a hole is, as a note about it says: `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`.
//! Provenance: original code.

use crate::file::{Dimension, Kind, Unit};

/// What a note about a depth says.
#[derive(Debug, PartialEq)]
pub struct Said {
    /// The number, with its unit when the note names one.
    pub text: String,
    pub value: f64,
    /// It names another unit than that of the drawing: the value is converted, and the text keeps its own (301-unit-kinds.md).
    pub other_unit: bool,
}

/// `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`, in a drawing with this unit. None when the note says more than one number or another
/// word, or when its number can mean two: then nobody knows what is meant.
pub fn deep(text: &str, unit: Unit) -> Option<Said> {
    let text = text
        .to_uppercase()
        .replace('↧', " DEEP ")
        .replace(['\u{201d}', '\u{2033}'], "\"");
    let (mut number, mut its, mut seen) = (None::<String>, None, false);
    for word in text.split_whitespace() {
        let bare = word.trim_end_matches(['.', ',', ';']);
        if matches!(bare, "" | "X" | "×" | "DEEP" | "DP" | "DEPTH") {
            continue;
        }
        let digits = bare.trim_end_matches(|c: char| c.is_alphabetic() || c == '"');
        if !digits.is_empty() {
            // 1 1/2 is one number.
            let whole = number.take().filter(|_| digits.contains('/'));
            if seen && whole.is_none() {
                return None;
            }
            let before = whole.map_or(String::new(), |w| w + " ");
            (number, seen) = (Some(before + digits), true);
        }
        let named = &bare[digits.len()..];
        if !named.is_empty() && its.replace(crate::number::unit_of(named)?.ok()?).is_some() {
            return None;
        }
    }
    let number = number?;
    // A fraction is a depth only where it says that it is in inches.
    let value = match its {
        Some(Unit::Inch) => crate::number::one_of(&number),
        _ => crate::number::decimal_of(&number),
    };
    let value = value.filter(|v| *v >= crate::number::LEAST)?;
    let other = its.filter(|u| *u != unit);
    let value = other.map_or(value, |u| value * u.factor() / unit.factor());
    Some(Said {
        text: its.map_or(number.clone(), |u| format!("{number} {}", u.sign())),
        value,
        other_unit: other.is_some(),
    })
}

/// The depth that a note gives a hole.
pub fn depth_of(d: &Dimension, unit: Unit) -> Option<Said> {
    // The angle of the point of a drill belongs to a hole too (tap_drill.rs).
    d.belongs_to.as_ref().filter(|_| d.kind != Kind::Angle)?;
    deep(d.text.as_deref()?, unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_depth_is_one_plain_number_and_nothing_else() {
        for (text, number) in [
            ("x 9 DEEP", Some("9")),
            ("↧ 12.5", Some("12.5")),
            ("DEPTH 9 mm", Some("9 mm")),
            ("X .50 DP.", Some(".50")),
            ("9 MIN DEEP", None),
            ("9 DEEP 12 DRILL", None),
            ("DEEP", None),
            ("1/2 DEEP", None),
            ("1/2\" DEEP", Some("1/2 in")),
            ("1 1/2 IN DEEP", Some("1 1/2 in")),
            ("1 2 1/2 IN DEEP", None),
            ("1/2 1/2 IN DEEP", None),
        ] {
            let said = deep(text, Unit::Mm).map(|s| s.text);
            assert_eq!(said.as_deref(), number, "{text}");
        }
    }
}
