//! Which way the views of a sheet stand.
//! Provenance: port of `projection` in `web/page/linework.js`, of this repository; the symbol is new here, and so are the short
//! forms 1ST ANGLE and 3RD ANGLE and the German name with its number (#311).

use super::symbol::{is_like_first, symbol};
use crate::Page;

const WAYS: [&str; 2] = ["third", "first"];

/// The ways that one text names: THIRD ANGLE, 3RD ANGLE, THIRD-ANGLE, PROJEKTIONSMETHODE 3, PROJECTION METHOD 3. FIRST ARTICLE and
/// ANGLE 30° name none: the two words have to stand side by side.
fn ways_of(text: &str) -> Vec<&'static str> {
    let text = text.to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let of = |word: &str| match word {
        "third" | "3rd" | "3" => Some(WAYS[0]),
        "first" | "1st" | "1" => Some(WAYS[1]),
        _ => None,
    };
    let is_number = |word: &str| word.len() == 1;
    let two = words.windows(2).filter_map(|w| match w {
        [way, "angle"] if !is_number(way) => of(way),
        ["projektionsmethode", n] if is_number(n) => of(n),
        _ => None,
    });
    let three = words.windows(3).filter_map(|w| match w {
        ["projection", "method", n] if is_number(n) => of(n),
        _ => None,
    });
    let joined = words.iter().filter_map(|w| {
        w.strip_suffix("angle")
            .filter(|w| !is_number(w))
            .and_then(of)
    });
    two.chain(three).chain(joined).collect()
}

impl Page {
    /// The texts that name the third angle, and those that name the first.
    pub fn projections(&self) -> [Vec<String>; 2] {
        WAYS.map(|which| {
            let texts = self.texts.iter().map(|t| t.text.trim());
            let named = texts.filter(|t| ways_of(t).contains(&which));
            named.map(str::to_string).collect()
        })
    }

    /// Which way its views stand, `third` or `first`, when its texts name one of them and not both. A word wins over a drawn
    /// symbol, which only counts when no word names either.
    pub fn projection(&self) -> Option<&'static str> {
        let [third, first] = self.projections().map(|texts| !texts.is_empty());
        match [third, first] {
            [true, false] => Some("third"),
            [false, true] => Some("first"),
            [true, true] => None,
            [false, false] => symbol(self),
        }
    }

    /// Can the sheet be in first angle, though `projection` gives no answer: its words name both, or no word names either and something
    /// is drawn like the symbol for the first angle that `symbol` does not accept?
    pub fn doubts_projection(&self) -> bool {
        match self.projections().map(|texts| !texts.is_empty()) {
            [true, true] => true,
            [false, false] => symbol(self).is_none() && is_like_first(self),
            _ => false,
        }
    }

    /// Is a drawn symbol all that says it, and no word?
    pub fn projection_is_drawn(&self) -> bool {
        self.projections().iter().all(Vec::is_empty) && symbol(self).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::ways_of;

    #[test]
    fn a_way_is_named_by_two_words_side_by_side() {
        for text in [
            "THIRD ANGLE PROJECTION",
            "3RD ANGLE",
            "Third-angle proj.",
            "PROJEKTIONSMETHODE 3",
            "PROJECTION METHOD: THIRD ANGLE",
            "THIRDANGLE",
        ] {
            assert_eq!(ways_of(text), ["third"], "{text}");
        }
        for text in [
            "FIRST ANGLE",
            "1ST ANGLE PROJECTION",
            "Projektionsmethode 1",
        ] {
            assert_eq!(ways_of(text), ["first"], "{text}");
        }
        for text in [
            "FIRST ARTICLE INSPECTION",
            "ANGLE 30°",
            "THIRD REVISION",
            "ANGLES ±1°",
            "3 ANGLE CUTS",
            "1 ANGLE",
            "TEST METHOD 3",
        ] {
            assert!(ways_of(text).is_empty(), "{text}");
        }
        assert_eq!(ways_of("FIRST ANGLE / THIRD ANGLE").len(), 2);
    }
}
