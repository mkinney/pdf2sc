//! Which tolerance holds for a size: its own, else the general one of the drawing, which is always called so; and why a
//! size gets none. A size for reference and a basic one never get any.
//! Provenance: original code after docs/format.md, the same rules as web/page/general.js; format/general-cases.json
//! holds both to the same answers.

use crate::assume::{is_half, is_measured};
use crate::build::given::{fit_beside, is_reference, pieces};
use crate::comment;
use crate::file::{Dimension, Drawing, Kind, Tolerance, Unit};
use crate::general::{For, From, General, Role, Rule};
use crate::iso::by_standard;
use serde::{Deserialize, Serialize};

/// Why a size gets none from a table by decimals.
pub const NOT_CLEAR: &str = "it is not clear how many decimals it has";

/// What the general tolerance of the drawing is for one size.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Whole {
    #[serde(rename = "g")]
    Gives {
        #[serde(rename = "t")]
        tolerance: Tolerance,
        /// What gives it, such as `.XXX`; empty when one holds for all.
        #[serde(rename = "b", default, skip_serializing_if = "String::is_empty")]
        by: String,
        /// It does not stand on the drawing: a person chose it.
        #[serde(rename = "a", default)]
        assumed: bool,
    },
    /// Why the size gets none.
    #[serde(rename = "n")]
    None(String),
    /// The drawing has one, and it is not clear whether it is for this size: why.
    #[serde(rename = "o")]
    Open(String),
}

impl Whole {
    /// `general tolerance ±0.005 in from .XXX of the drawing`, in the unit of the size.
    pub fn text(&self, unit: Unit) -> Option<String> {
        if let Whole::Open(why) = self {
            return Some(format!("general tolerance of the drawing not clear, {why}"));
        }
        let Whole::Gives {
            tolerance,
            by,
            assumed,
        } = self
        else {
            return None;
        };
        let value = format!("{} {}", comment::tolerance(*tolerance), unit.sign());
        let by = if by.is_empty() {
            String::new()
        } else {
            format!(" from {by}")
        };
        Some(if *assumed {
            format!("ASSUMED general tolerance {value}{by}, not on the drawing")
        } else {
            format!("general tolerance {value}{by} of the drawing")
        })
    }
}

/// What a size is, when the drawing says that it has no tolerance.
pub fn role(d: &Dimension) -> Option<Role> {
    let words = d.words.as_deref().unwrap_or("");
    match d.role {
        Some(role) => Some(role),
        None if d.kind == Kind::Note => None,
        None if is_reference(words) => Some(Role::Reference),
        None if is_basic(words) => Some(Role::Basic),
        None => None,
    }
}

/// Whether BSC or BASIC stands beside a size.
fn is_basic(words: &str) -> bool {
    let upper = words.to_uppercase();
    pieces(&upper).any(|w| matches!(w.trim_end_matches('.'), "BSC" | "BASIC"))
}

/// The number of decimals as the drawing shows them.
#[derive(Debug, PartialEq)]
enum Places {
    Fraction,
    Decimals(usize),
}

/// 3 for `.500`, 0 for `40`; none when that is not clear.
fn places(text: &str) -> Option<Places> {
    if text.contains(['/', '\u{2044}']) {
        return Some(Places::Fraction);
    }
    let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
    let all: Vec<char> = text.chars().collect();
    let run = |from: usize| from + all[from..].iter().take_while(|c| digit(Some(c))).count();
    // (digits before the sign, the sign, digits behind it)
    let (mut found, mut i) = (Vec::new(), 0);
    while i < all.len() {
        let whole = run(i);
        let sign = all.get(whole).copied().filter(|c| ".,".contains(*c));
        if sign.is_some() && digit(all.get(whole + 1)) {
            let end = run(whole + 1);
            found.push((whole - i, sign, end - whole - 1, all[i] != '0'));
            i = end;
        } else if whole > i {
            found.push((whole - i, None, 0, false));
            i = whole;
        } else {
            i += 1;
        }
    }
    match found[..] {
        // 1,250 can be two numbers.
        [(1..=3, Some(','), 3, true)] => None,
        [(_, _, places, _)] => Some(Places::Decimals(places)),
        _ => None,
    }
}

/// H7, g6, js5: letters of one case and a grade from 4 to 16. M6 counts too: what is not sure gets no tolerance.
fn has_fit(words: &str) -> bool {
    let starts = |c: char| c.is_whitespace() || ",(".contains(c);
    words.split(starts).any(|word| {
        let letters = word.chars().take_while(char::is_ascii_alphabetic).count();
        let (name, rest) = word.split_at(letters);
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let (grade, behind) = rest.split_at(digits);
        let one_case = name.chars().all(|c| c.is_ascii_uppercase())
            || name.chars().all(|c| c.is_ascii_lowercase());
        let ends = !behind.starts_with(|c: char| c.is_ascii_alphanumeric() || "_.".contains(c));
        let known = grade.len() < 3
            && !grade.starts_with('0')
            && grade.parse::<u32>().is_ok_and(|g| (4..=16).contains(&g));
        (1..=2).contains(&letters) && one_case && known && ends
    })
}

/// Why a size gets no general tolerance, whatever the drawing says.
fn without(d: &Dimension) -> Option<&'static str> {
    if is_half(d) {
        return Some("the drawing does not give this size, it was taken as half of a width");
    }
    if is_measured(d) {
        return Some("the drawing does not give this size, it was measured from the lines");
    }
    match d.role {
        Some(Role::Basic) => return Some("a basic size is exact"),
        Some(Role::Reference) => return Some("it is only for reference"),
        None => {}
    }
    // In a file of version 1 the words stand in the name.
    let both = [d.name.as_deref(), d.words.as_deref()];
    let words = both.into_iter().flatten().collect::<Vec<_>>().join(", ");
    let upper = words.to_uppercase();
    let has = |all: &[&str]| {
        let mut parts = upper.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        parts.any(|w| all.contains(&w))
    };
    if words.contains('±') {
        Some("a tolerance stands beside it")
    } else if has(&["MAX", "MIN"]) {
        Some("MAX or MIN is its limit")
    } else if has(&["BSC", "BASIC"]) {
        Some("a basic size is exact")
    } else if has(&["REF"]) || upper.contains("FOR REFERENCE") {
        Some("it is only for reference")
    } else {
        has_fit(&words).then_some("a fit stands beside it")
    }
}

fn called(r: &Rule) -> String {
    match (r.what, r.places) {
        (For::All, _) => String::new(),
        (For::Angle, _) => "angles".into(),
        (For::Fraction, _) => "fractions".into(),
        (For::Decimals, None) => "decimals".into(),
        (For::Decimals, Some(0.0)) => "whole numbers".into(),
        (For::Decimals, Some(n)) => format!(".{}", "X".repeat(n as usize)),
    }
}

fn by_rules(d: &Dimension, rules: &[Rule]) -> Result<(Tolerance, String), String> {
    let pick = |what: For, places: Option<f64>| {
        let mine = |r: &&Rule| r.what == what && r.places == places;
        rules.iter().find(mine)
    };
    let all = || pick(For::All, None);
    let (found, none) = if d.kind == Kind::Angle {
        (pick(For::Angle, None), "angles".into())
    } else {
        match places(d.text.as_deref().unwrap_or("")) {
            None => return Err(NOT_CLEAR.into()),
            Some(Places::Fraction) => (pick(For::Fraction, None).or_else(all), "fractions".into()),
            Some(Places::Decimals(n)) => {
                let any = || pick(For::Decimals, None).filter(|_| n > 0);
                let rule = pick(For::Decimals, Some(n as f64)).or_else(any);
                let none = match n {
                    0 => "sizes with no decimals".into(),
                    1 => "sizes with 1 decimal".into(),
                    n => format!("sizes with {n} decimals"),
                };
                (rule.or_else(all), none)
            }
        }
    };
    let found = found.ok_or_else(|| format!("none is given for {none}"))?;
    let (upper, lower) = (found.upper, found.lower);
    Ok((Tolerance { upper, lower }, called(found)))
}

/// What the general tolerance is for this size. None when there is nothing to say: no general one, no value, or a
/// tolerance of its own, which always wins.
pub fn whole(d: &Dimension, drawing: &Drawing) -> Option<Whole> {
    let open = drawing.general_open.as_ref();
    let general = drawing.general_tolerance.as_ref();
    if general.is_none() && open.is_none() {
        return None;
    }
    let (value, unit) = (d.value?, d.unit?);
    if d.kind == Kind::Note || d.tolerance.is_some() {
        return None;
    }
    let without = without(d);
    let Some(General {
        from,
        standard,
        rules,
        ..
    }) = general
    else {
        let open = open.filter(|_| without.is_none());
        return open.map(|why| Whole::Open(crate::short(why, 240)));
    };
    if let Some(why) = without {
        return Some(Whole::None(why.into()));
    }
    let found = match standard {
        Some(s) => by_standard(s, d.kind, value, unit).map(|t| (t, s.clone())),
        None => by_rules(d, rules),
    };
    Some(match found {
        Ok((tolerance, by)) => Whole::Gives {
            tolerance,
            by: crate::short(&by, 80),
            assumed: *from == From::Assumed,
        },
        Err(why) => Whole::None(crate::short(&why, 160)),
    })
}

/// The one fit of a hole.
pub fn its_fit(kind: Kind, words: &str) -> Option<String> {
    fit_beside(words).filter(|_| kind == Kind::Diameter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_decimals_are_those_of_the_text() {
        for (text, n) in [
            (".500", 3),
            ("40", 0),
            ("40.0", 1),
            ("12,5", 1),
            ("0,125", 3),
        ] {
            assert_eq!(places(text), Some(Places::Decimals(n)), "{text}");
        }
        assert_eq!(places("3 7/16"), Some(Places::Fraction));
        for text in ["1,250", "", "2 x 4", "ten"] {
            assert_eq!(places(text), None, "{text}");
        }
    }

    #[test]
    fn what_looks_like_a_fit_gets_no_general_tolerance() {
        for words in ["H7", "THRU, g6", "(js5)", "H7/g6", "H11 THRU", "M6"] {
            assert!(has_fit(words), "{words}");
        }
        for words in [
            "THRU", "H3", "H17", "Hg7", "H7.5", "HOLE 7", "X4", "4 HOLES",
        ] {
            assert_eq!(has_fit(words), words == "X4", "{words}");
        }
    }
}
