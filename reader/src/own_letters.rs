//! What a letter means when the PDF does not say it: the font inside the PDF often has a table of its own for that, and a sign of
//! drawings shows it by its shape (#188).
//! Provenance: original code. The table is `cmap` of the OpenType specification
//! (<https://learn.microsoft.com/typography/opentype/spec/cmap>), read by skrifa (MIT or Apache-2.0).

use crate::sign_shape::{MOST_WORK, sign_of};
use hayro_interpret::font::{FontData, OutlineGlyph};
use hayro_interpret::kurbo::BezPath;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// More than any font has: it can have 65535 shapes, and one shape can stand for a few letters.
const MOST_PAIRS: usize = 200_000;
const MOST_FONTS: usize = 64;
const MOST_SIGNS: usize = 4096;

/// One shape for a digit and for something else, such as 0 and O.
const EITHER: char = '\u{fffd}';

/// The fonts that hayro paints with because the PDF names one and does not have it. The number of a shape means nothing in them.
#[derive(Clone, Default)]
pub struct Substitutes(Arc<Mutex<Vec<FontData>>>);

impl Substitutes {
    pub fn add(&self, font: &FontData) {
        if !self.has(font) {
            let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            all.push(Arc::clone(font));
        }
    }

    /// The same bytes at the same place: the PDF can have a copy of its own.
    fn has(&self, font: &FontData) -> bool {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let bytes = |f: &FontData| f.as_ref().as_ref().as_ptr_range();
        all.iter().any(|f| bytes(f) == bytes(font))
    }
}

#[derive(Clone, Default)]
pub struct OwnLetters {
    pub substitutes: Substitutes,
    fonts: HashMap<u128, HashMap<u32, char>>,
    signs: HashMap<(u128, u32), Option<Known>>,
    /// The work on shapes so far.
    done: Cell<usize>,
}

/// What a letter is that the PDF does not name.
#[derive(Clone, Copy)]
pub struct Known {
    pub letter: char,
    /// The table of the font does not say the same: the sizes ask when nothing on the sheet confirms the sign.
    pub only_by_shape: bool,
}

/// A shape as the font has it.
#[derive(Default)]
struct Outline(BezPath);

impl OutlinePen for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((x, y));
    }

    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to((a, b), (x, y));
    }

    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.curve_to((a, b), (c, d), (x, y));
    }

    fn close(&mut self) {
        self.0.close_path();
    }
}

/// Whether the table calls one of the four signs by a letter of a keyboard. Then its other letters are not true either, also that of
/// a sign whose shape is not known here.
fn is_of_signs(font: &FontRef, done: &Cell<usize>) -> bool {
    let (table, shapes) = (font.charmap(), font.outline_glyphs());
    let mut letters = ('!'..='ÿ').filter(|c| !matches!(c, 'Ø' | 'ø'));
    letters.any(|c| {
        let Some(shape) = table.map(c).and_then(|n| shapes.get(n)) else {
            return false;
        };
        let mut outline = Outline::default();
        let how = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
        shape.draw(how, &mut outline).is_ok() && sign_of(&outline.0, done).is_some()
    })
}

/// Whether the table of the font calls this shape by the sign that it is. That for a diameter has a few codes that look alike.
fn is_named(font: &[u8], shape: u32, sign: char) -> bool {
    let Ok(font) = FontRef::new(font) else {
        return false;
    };
    let table = font.charmap();
    let calls = |c: &char| table.map(*c).is_some_and(|n| n.to_u32() == shape);
    let codes = match sign {
        'Ø' => &['Ø', 'ø', '\u{2300}', '\u{2205}'][..],
        _ => &[sign],
    };
    !table.is_symbol() && codes.iter().any(calls)
}

fn both(a: char, b: char) -> char {
    let is_of_number = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
    let is_other_number = a != b && is_of_number(a) && is_of_number(b);
    if a == EITHER || a.is_ascii_digit() != b.is_ascii_digit() || is_other_number {
        EITHER
    } else {
        // Such as a space and one that holds two words together, or A in two alphabets.
        a.min(b)
    }
}

/// The letters of a font by its shapes. The codes of a font of symbols are no letters: there an "n" can be a Ø.
fn letters(font: &[u8], done: &Cell<usize>) -> HashMap<u32, char> {
    let mut out = HashMap::new();
    let Ok(font) = FontRef::new(font) else {
        return out;
    };
    let table = font.charmap();
    // Not looked at to the end is not known either.
    if table.is_symbol() || is_of_signs(&font, done) || done.get() >= MOST_WORK {
        return out;
    }
    for (code, shape) in table.mappings().take(MOST_PAIRS) {
        let private = (0xe000..=0xf8ff).contains(&code) || code >= 0xf_0000;
        let letter = char::from_u32(code).filter(|c| !c.is_control() && !private);
        if let Some(c) = letter.filter(|_| shape.to_u32() != 0) {
            out.entry(shape.to_u32())
                .and_modify(|known| *known = both(*known, c))
                .or_insert(c);
        }
    }
    out
}

impl OwnLetters {
    /// The shape comes first: a font of signs can have a table that calls its Ø an "n".
    pub fn letter(&mut self, glyph: &OutlineGlyph) -> Option<Known> {
        // hayro does not hand out each font.
        let own = glyph.font_data()?;
        if self.substitutes.has(&own.data) {
            return None;
        }
        let (font, shape) = (glyph.identifier().font_key(), glyph.glyph_id().to_u32());
        let sign = match self.signs.get(&(font, shape)) {
            Some(known) => *known,
            None if self.signs.len() >= MOST_SIGNS => None,
            None => {
                let sign = sign_of(&glyph.outline(), &self.done).map(|letter| Known {
                    letter,
                    only_by_shape: !is_named(own.data.as_ref().as_ref(), shape, letter),
                });
                self.signs.insert((font, shape), sign);
                sign
            }
        };
        if sign.is_some() {
            return sign;
        }
        if !self.fonts.contains_key(&font) {
            if self.fonts.len() >= MOST_FONTS {
                return None;
            }
            let own = letters(own.data.as_ref().as_ref(), &self.done);
            self.fonts.insert(font, own);
        }
        let letter = *self.fonts.get(&font)?.get(&shape)?;
        Some(Known {
            letter,
            only_by_shape: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shape_for_a_digit_and_a_letter_is_no_digit() {
        assert_eq!(both('O', '0'), EITHER);
        assert_eq!(both(both('l', '1'), 'I'), EITHER);
        assert_eq!(both('1', '7'), EITHER);
        assert_eq!(both('.', ','), EITHER);
        assert_eq!(both('\u{a0}', ' '), ' ');
    }

    #[test]
    fn what_is_no_font_has_no_letters() {
        let none = |font: &[u8]| letters(font, &Cell::new(0)).is_empty();
        assert!(none(b""));
        assert!(none(b"%!PS-AdobeFont"));
        assert!(none(&[0, 1, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0]));
    }
}
