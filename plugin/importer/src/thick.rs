//! Which texts of a sheet say how thick the part is, or can say it (#196). None of them is ever taken for the size: the report
//! names them, so that the person who types the thickness finds it. One text too many costs a look.
//! Provenance: original code.

use crate::thick_note::{STOCK, number};
use pdf2sc_reader::sizes::{Aside, Topic};

/// How reasons.txt says it. It stays true when a text says it in a way that is not known here.
const NOT_FOUND: &str = "how thick it is was not found";
/// Words that say it beside a number. DICKE is also the end of WANDDICKE and BLECHDICKE.
const SAYS: [&str; 3] = ["THK", "THICK", "DICKE"];
/// A coat or a weld is not the part: SCHICHTDICKE, NAHTDICKE, PLATING THICKNESS.
const OTHER: [&str; 6] = ["SCHICHT", "NAHT", "PLATING", "COAT", "PAINT", "WELD"];
/// Words for a plate: the number behind one is mostly how thick it is (PL 8).
const PLATE: [&str; 3] = ["PLATE", "PL", "BLECH"];
/// These have other numbers too (SHEET 1 OF 2), so only one with a unit counts.
const STUFF: [&str; 3] = ["MATERIAL", "SHEET", "STOCK"];
const UNITS: [&str; 5] = ["MM", "IN", "INCH", "INCHES", "\""];
/// The word before the material, and the stock that a bare number behind it can be for.
const OF_MATERIAL: [&str; 3] = ["MATERIAL", "MATL", "MAT'L"];
const BARE: [&str; 2] = ["SHEET", "STOCK"];
/// A bare number that is so large names an alloy.
const ALLOY: f64 = 100.0;
/// Metal with a temper: T6 behind it is no thickness.
const LIGHT: [&str; 5] = ["AL", "ALU", "ALUM", "ALUMINUM", "ALUMINIUM"];

fn has_digit(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
}

/// A number, but not only that of the note itself (2. PAINT GRAY). No word in it is known, so it can be a size of anything.
pub fn has_a_number(text: &str) -> bool {
    let digit = |c: char| c.is_ascii_digit();
    let behind = text.trim_start_matches(digit);
    let own = behind
        .strip_prefix(['.', ')'])
        .filter(|t| t.starts_with(' '));
    own.unwrap_or(text).contains(digit)
}

/// Does it say how thick something is?
pub fn says_how_thick(text: &str) -> bool {
    let text = text.to_uppercase();
    has_digit(&text) && SAYS.iter().any(|w| text.contains(w))
}

/// Does it say how thick the part is (8 THK)?
pub fn is_thickness(text: &str) -> bool {
    let upper = text.to_uppercase();
    says_how_thick(text) && !OTHER.iter().any(|w| upper.contains(w))
}

/// Its words, numbers and signs, without the blanks. A number can touch its word: 8MM.
pub fn pieces(text: &str) -> Vec<String> {
    let sort = |c: char| match c {
        '0'..='9' | '.' | ',' | '/' => 0,
        c if c.is_alphabetic() => 1,
        _ => 2,
    };
    let mut out: Vec<String> = Vec::new();
    let mut before = None;
    for c in text.chars() {
        let now = (!c.is_whitespace()).then(|| sort(c));
        match out.last_mut() {
            Some(last) if now.is_some() && now == before => last.push(c),
            _ if now.is_some() => out.push(c.into()),
            _ => {}
        }
        before = now;
    }
    out
}

/// PLATE 4711 is the number of a drawing.
pub fn is_size(text: &str) -> bool {
    has_digit(text) && text.chars().take_while(char::is_ascii_digit).count() < 4
}

/// Has it a word for the stock? It only decides which text is named first.
pub fn names_stock(text: &str) -> bool {
    let all = pieces(&text.to_uppercase());
    let is = |w: &&str| PLATE.contains(w) || STUFF.contains(w) || STOCK.contains(w);
    all.iter().any(|w| is(&w.as_str()))
}

/// T=8, T: 8, T 8 or t8. In 6061-T6 and ALUMINUM T6 it is the temper of the metal, which has a capital letter.
fn has_letter(text: &str) -> bool {
    let all = pieces(text);
    let is_light = all
        .iter()
        .any(|w| LIGHT.contains(&w.to_uppercase().as_str()));
    let of_metal = |before: &str| before == "-" || has_digit(before) && !is_size(before);
    let letters = (0..all.len()).filter(|i| ["T", "t"].contains(&all[*i].as_str()));
    letters.into_iter().any(|i| {
        let is = |n: usize| all.get(i + n).is_some_and(|w| is_size(w));
        let has_sign = all.get(i + 1).is_some_and(|w| w == "=" || w == ":");
        let can_be_temper = is_light && all[i] == "T" || i > 0 && of_metal(&all[i - 1]);
        has_sign && is(2) || is(1) && !can_be_temper
    })
}

/// What stands behind the word MATERIAL can give the stock by a bare number: 3 SHEET STEEL. A large one is an alloy (304 PLATE), and
/// so is one that touches a letter (A36 PLATE).
fn has_bare_stock(upper: &str, all: &[&str]) -> bool {
    let Some(behind) = OF_MATERIAL.iter().find_map(|w| upper.split_once(w)) else {
        return false;
    };
    let words = behind
        .1
        .split(|c: char| c.is_whitespace() || ":;()".contains(c));
    let mut numbers = words.filter_map(|w| number(w.trim_end_matches(['.', ','])));
    let is_bare = |n: f64| n > 0.0 && n < ALLOY;
    let is_stock = |w: &&str| PLATE.contains(w) || BARE.contains(w);
    all.iter().any(is_stock) && numbers.any(is_bare)
}

/// Can it say that: T=8, PL 8, 8 MM STEEL PLATE?
fn can_be_thickness(text: &str) -> bool {
    let upper = text.to_uppercase();
    let all = pieces(&upper);
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    let is_plate = |w: &&str| PLATE.contains(w);
    let with_unit = |w: &[&str]| is_size(w[0]) && UNITS.contains(&w[1]);
    has_letter(text)
        || all.windows(2).any(|w| is_plate(&w[0]) && is_size(w[1]))
        || all.iter().any(|w| is_plate(w) || STUFF.contains(w)) && all.windows(2).any(with_unit)
        || has_bare_stock(&upper, &all)
}

/// One of the two.
pub fn speaks_of_it(text: &str) -> bool {
    says_how_thick(text) || can_be_thickness(text)
}

/// The value of the field MATERIAL, when it speaks of it. An aside has it already only when the aside speaks of it by itself:
/// 1/4" STEEL does so only behind the word MATERIAL.
pub fn in_material(material: Option<&String>, asides: &[Aside]) -> Option<String> {
    let text = material.filter(|m| speaks_of_it(&format!("MATERIAL: {m}")))?;
    // Piece by piece: PL 8 does not stand in PL 80.
    let own = pieces(text);
    let mut others = asides.iter().flat_map(|a| a.each.iter().map(|e| &e[0]));
    let has = |o: &str| pieces(o).windows(own.len()).any(|w| *w == own[..]);
    let is_there = others.any(|o| speaks_of_it(o) && has(o));
    (!is_there).then(|| text.clone())
}

/// All of them for a person who typed the thickness: first those that say it for sure, then the material, which has no other row
/// in the report.
pub fn in_order(material: Option<&String>, asides: &[Aside]) -> Vec<String> {
    let notes = asides.iter().flat_map(|a| a.each.iter().map(|e| &e[0]));
    let notes = notes.filter(|t| speaks_of_it(t)).cloned();
    let mut out: Vec<String> = in_material(material, asides)
        .into_iter()
        .chain(notes)
        .collect();
    out.sort_by_key(|t| !is_thickness(t));
    out
}

/// When the thickness is what the part lacks: the texts of the sheet that speak of it. The reason then says so, when one of them
/// is sure to.
pub fn named(reason: &mut String, asides: &[Aside], material: Option<&String>) -> Vec<String> {
    if reason != NOT_FOUND {
        return Vec::new();
    }
    let texts = asides
        .iter()
        .filter(|a| matches!(a.topic, Topic::Notes | Topic::Marks | Topic::TitleBlock));
    let texts = texts.flat_map(|a| a.each.iter().map(|e| &e[0]));
    let texts = texts.filter(|t| speaks_of_it(t)).cloned();
    let texts: Vec<String> = texts.chain(in_material(material, asides)).collect();
    if texts.iter().any(|t| is_thickness(t)) {
        *reason = "the text that says how thick it is was not used".into();
    }
    texts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thickness_is_heard_in_many_ways_of_writing_it() {
        for text in [
            "8 THK",
            ".25 THICK",
            "THICKNESS: 8",
            "DICKE 8",
            "Wanddicke 3 mm",
        ] {
            assert!(is_thickness(text), "{text}");
        }
        for text in [
            "T=8",
            "t = 8",
            "2. T = .25",
            "t8",
            "T: 8",
            "S235 T 8",
            "MATERIAL: 8 PLATE",
            "MATL 3 SHEET STEEL",
            "PLATE 8 MM",
            "PL 8",
            "PL 3/8",
            "Blech 2,5",
            "8MM STEEL PLATE",
            "MATERIAL: 8 MM STEEL PLATE",
            "MATERIAL: 1/4\" STEEL",
            "SHEET STEEL, 3 MM",
        ] {
            assert!(can_be_thickness(text), "{text}");
            assert!(!is_thickness(text), "{text}: it is not sure");
        }
        for text in [
            "SCHICHTDICKE 20 µm",
            "NAHTDICKE 5",
            "PLATING THICKNESS .0002",
        ] {
            assert!(speaks_of_it(text) && !is_thickness(text), "{text}");
        }
        for text in [
            "THICK COAT",
            "1. BREAK SHARP EDGES 0.5 MAX",
            "BREAK SHARP EDGES 0.5 MM",
            "2. ALL HOLES THROUGH",
            "SHEET 1 OF 2",
            "BASE PLATE",
            "PLATE 4711",
            "MATERIAL 1.4301",
            "6061-T6",
            "7075 T651",
            "ALUMINUM T6",
            "MATERIAL: A36 STEEL PLATE",
            "MATERIAL: 304 SHEET",
            "PLATING .0002",
            "ISO 2768-m",
            "",
        ] {
            assert!(!speaks_of_it(text), "{text}");
        }
    }

    #[test]
    fn the_material_is_named_once_and_only_with_a_thickness() {
        let of = |material: &str, note: &str| {
            let asides = [Aside {
                topic: Topic::Notes,
                text: String::new(),
                each: vec![[note.into(), String::new()]],
            }];
            in_material(Some(&material.to_string()), &asides)
        };
        for text in ["PL 8", "STEEL 8 MM", "8 THK"] {
            assert_eq!(of(text, "").as_deref(), Some(text));
        }
        for text in ["S235", "1.4301", "6061-T6 ALUMINUM", "AISI 304"] {
            assert_eq!(of(text, ""), None, "{text}");
        }
        assert_eq!(of("8 MM STEEL PLATE", "MATERIAL: 8 MM STEEL PLATE"), None);
        for other in ["COVER PL 80", "PL 8.5"] {
            assert_eq!(of("PL 8", other).as_deref(), Some("PL 8"), "{other}");
        }
        // Alone, the note does not speak of it: nobody else names it.
        for text in ["1/4\" STEEL", "STEEL 12MM"] {
            assert_eq!(of(text, text).as_deref(), Some(text));
        }
    }

    #[test]
    fn a_sure_text_and_the_material_come_first() {
        let notes = ["T=1", "T=2", "T=3", "T=4", "T=5", "8 THK"];
        let asides = [Aside {
            topic: Topic::Notes,
            text: String::new(),
            each: notes.map(|n| [n.into(), String::new()]).into(),
        }];
        let all = in_order(Some(&"PL 8".to_string()), &asides);
        assert_eq!(all[..3], ["8 THK", "PL 8", "T=1"]);
    }

    #[test]
    fn only_a_part_that_lacks_its_thickness_has_them() {
        let asides = [Aside {
            topic: Topic::TitleBlock,
            text: String::new(),
            each: vec![["PL 8".into(), String::new()]],
        }];
        let steel = Some("STEEL 6 MM".to_string());
        let mut reason = NOT_FOUND.to_string();
        let said = named(&mut reason, &asides, steel.as_ref());
        assert_eq!(said, ["PL 8", "STEEL 6 MM"]);
        assert_eq!(reason, NOT_FOUND);
        let mut other = "no view of a part was found".to_string();
        assert!(named(&mut other, &asides, steel.as_ref()).is_empty());
        let rows = include_str!("reasons.txt").lines();
        let rows = rows.filter(|r| r.contains(&format!("| {NOT_FOUND} |")));
        assert_eq!(rows.count(), 4, "the rows of reasons.txt");
    }
}
