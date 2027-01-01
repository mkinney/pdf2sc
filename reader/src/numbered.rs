//! Letters of a font that has no table for what they mean. The PDF then only has the number of each shape in the font, and a copy
//! of its text is nonsense, though a person reads it. Most fonts of Windows have their shapes in one order: the letters and digits
//! as in ASCII, 29 lower. That it is this order is never taken: the letters of the font have to spell words of a drawing with it.
//! Provenance: original code. The order is what the own tables of 44 installed TrueType fonts say (Arial, Times New Roman, Verdana and
//! others). In none of 83 fonts did the digits have it and the letters not, or the other way round.

use crate::sight::Text;
use std::collections::BTreeSet;

/// Until the whole page is read, a letter stands for its font and the number of its shape. `of_file` keeps these free.
const FIRST: u32 = 0xf_0000;
const SHAPES: u32 = 0x200;
const FONTS: usize = 64;

const UNKNOWN: char = '\u{fffd}';

/// So many different ones prove the order: a wrong one spells no word of five letters by chance, and never two.
const PROOF: usize = 2;
#[rustfmt::skip]
const WORDS: [&str; 30] = [
    "ANGLE", "APPROVED", "CHECKED", "DEPTH", "DESCRIPTION", "DETAIL", "DIMENSION", "DIMENSIONS", "DRAWING", "DRAWN",
    "FINISH", "HOLES", "INCHES", "ISOMETRIC", "MATERIAL", "MILLIMETERS", "MILLIMETRES", "NUMBER", "OTHERWISE", "PROJECTION",
    "REVISION", "SCALE", "SECTION", "SHEET", "SPECIFIED", "SURFACE", "THREAD", "TITLE", "TOLERANCES", "WEIGHT",
];

/// The fonts of a page that have no such table.
#[derive(Clone, Default)]
pub struct Numbered {
    fonts: Vec<u128>,
}

fn letter(shape: u32) -> char {
    match shape {
        3..=97 => char::from_u32(shape + 29).unwrap_or(UNKNOWN),
        131 => '°',
        145 => 'Ø',
        147 => '±',
        161 => 'ø',
        _ => UNKNOWN,
    }
}

/// The font of such a letter, and the number of its shape.
fn split(c: char) -> Option<(usize, u32)> {
    let n = u32::from(c).checked_sub(FIRST)?;
    Some(((n / SHAPES) as usize, n % SHAPES)).filter(|n| n.0 < FONTS)
}

/// A letter that the file itself gives. One that would stand for a shape here has no meaning outside of its own font.
pub fn of_file(c: char) -> char {
    if split(c).is_some() { UNKNOWN } else { c }
}

impl Numbered {
    /// What stands for this shape until all of the page is read.
    pub fn add(&mut self, font: u128, shape: u32) -> char {
        let known = self.fonts.iter().position(|f| *f == font);
        let at = known.unwrap_or(self.fonts.len());
        if at >= FONTS || shape >= SHAPES {
            return UNKNOWN;
        }
        if known.is_none() {
            self.fonts.push(font);
        }
        char::from_u32(FIRST + at as u32 * SHAPES + shape).unwrap_or(UNKNOWN)
    }

    /// Writes the letters of each font whose order is proven, and the sign for an unknown one for those of the others.
    pub fn finish(self, texts: &mut Vec<Text>) {
        if self.fonts.is_empty() {
            return;
        }
        let spelled = |font: usize| {
            let own = |c| split(c).filter(|n| n.0 == font);
            let mut found: BTreeSet<&str> = BTreeSet::new();
            for text in texts.iter() {
                let letters = text
                    .text
                    .chars()
                    .map(|c| own(c).map_or(' ', |n| letter(n.1)));
                let said = letters.collect::<String>().to_uppercase();
                let all = said.split(|c: char| !c.is_alphabetic());
                found.extend(all.filter_map(|a| WORDS.iter().find(|w| **w == a)));
            }
            found.len() >= PROOF
        };
        let proven: Vec<bool> = (0..self.fonts.len()).map(spelled).collect();
        let read = |c: char| match split(c) {
            None => c,
            Some((font, shape)) if proven.get(font) == Some(&true) => letter(shape),
            Some(_) => UNKNOWN,
        };
        for text in texts.iter_mut() {
            let whole: String = text.text.chars().map(read).collect();
            text.text = whole.trim_end().to_string();
            for part in &mut text.parts {
                part.text = part.text.chars().map(read).collect();
            }
        }
        texts.retain(|t| !t.text.trim().is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Texts in one font without a table, each letter by its number: 29 less than in ASCII, and `more`.
    fn read(font: &mut Numbered, texts: &[&str], more: u32) -> Vec<Text> {
        let one = |said: &&str| Text {
            text: (said.chars())
                .map(|c| font.add(7, u32::from(c) - 29 + more))
                .collect(),
            at: [0.0; 2],
            along: [1.0, 0.0],
            width: 10.0,
            height: 10.0,
            unsure: false,
            parts: Vec::new(),
            by_shape: Vec::new(),
            unclear: Vec::new(),
        };
        texts.iter().map(one).collect()
    }

    fn finished(texts: &[&str], more: u32) -> Vec<String> {
        let mut font = Numbered::default();
        let mut all = read(&mut font, texts, more);
        font.finish(&mut all);
        all.into_iter().map(|t| t.text).collect()
    }

    #[test]
    fn two_words_of_a_drawing_prove_the_order() {
        let sheet = ["SCALE 1:2", "Section A-A", "42.70"];
        assert_eq!(finished(&sheet, 0), sheet);
    }

    #[test]
    fn without_that_proof_no_letter_is_guessed() {
        let unknown = |texts: &[&str], more| {
            let all = finished(texts, more).concat();
            all.chars().all(|c| c == UNKNOWN)
        };
        // One word, the same one twice, and an order that is one off.
        assert!(unknown(&["SCALE", "42.70"], 0));
        assert!(unknown(&["SCALE", "SCALE", "42.70"], 0));
        assert!(unknown(&["SCALE", "SECTION", "42.70"], 1));
    }

    #[test]
    fn a_letter_of_the_file_is_never_one_of_these() {
        let mut font = Numbered::default();
        assert_eq!(of_file(font.add(7, 36)), UNKNOWN);
        assert_eq!(['A', 'Ø', '\u{e000}'].map(of_file), ['A', 'Ø', '\u{e000}']);
    }

    #[test]
    fn a_font_says_nothing_about_another_one() {
        let mut font = Numbered::default();
        let mut all = read(&mut font, &["SCALE", "SECTION"], 0);
        let other = font.add(8, 20);
        all[0].text.push(other);
        font.finish(&mut all);
        assert_eq!(all[0].text, format!("SCALE{UNKNOWN}"));
        assert_eq!(letter(145), 'Ø');
    }
}
