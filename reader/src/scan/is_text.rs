//! Whether a row of signs is a text at all, or lines that look like one: dashes, the ends of a hatching, an arrow, the cross of a hole.
//! Provenance: original code.

use super::net::NONE;
use super::text::{LEAST, SURE};

/// So sure is one sign that stands alone and on its side, or it has a doubt.
const SURE_ALONE: f32 = 0.99;
/// A ring of any size reads as one of these: a hole does.
const RINGS: &str = "0OoDQCcGU()°.-|";

/// `signs`: each with how sure it is. `sideways`: the row runs up or down the sheet.
pub fn is_text(signs: &[(char, f32)], sideways: bool) -> bool {
    let read = signs.iter().filter(|s| s.0 != NONE && s.1 >= LEAST);
    let known = read.clone().filter(|s| s.0.is_alphanumeric()).count();
    // A bar alone is a dash of a line, and where most is no sign, nothing is.
    let ring = signs.iter().all(|s| RINGS.contains(s.0));
    // One or two letters on their side are the ends of a hatching.
    let digit = signs.iter().any(|s| s.0.is_ascii_digit());
    let hatched = sideways && !digit && known < 3;
    // One stroke or letter alone, and not sure, is more often the end of a line than a text. A digit stays: 8 at an upright
    // dimension line is a size, and what is less sure of it is a doubt (`sure_for`).
    let stray = matches!(signs, [(c, sure)] if *sure < SURE && !('2'..='9').contains(c));
    // The center cross of a small hole is a stroke between two dashes. A letter there is the old mark of a datum.
    let letter = signs.iter().any(|s| s.0.is_alphabetic());
    let cross = matches!(signs, [('-', _), _, .., ('-', _)]) && !letter;
    // Dashes at an edge that they cross can look like a letter among others that are none.
    let unread = |s: &(char, f32)| s.0 == NONE || s.1 < LEAST;
    let crossed = |s: &(char, f32)| s.0 == '-' || unread(s) || s.1 < SURE;
    let scraps = signs.iter().any(unread) && known == 1 && !digit && signs.iter().all(crossed);
    !(cross || scraps || stray || known == 0 || 2 * read.count() <= signs.len() || ring || hatched)
}

/// How sure a sign of a row of so many has to be, or it gets a doubt. One sign alone on its side can be an arrow or the end of a
/// line that looks like a digit.
pub fn sure_for(signs: usize, sideways: bool) -> f32 {
    if signs == 1 && sideways {
        SURE_ALONE
    } else {
        SURE
    }
}

#[cfg(test)]
mod tests {
    use super::{is_text, sure_for};

    fn sure(text: &str) -> Vec<(char, f32)> {
        text.chars().map(|c| (c, 1.0)).collect()
    }

    #[test]
    fn the_cross_of_a_hole_is_no_text_and_the_mark_of_a_datum_is_one() {
        assert!(!is_text(&sure("-3-"), false));
        assert!(!is_text(&sure("-1-"), true));
        assert!(is_text(&sure("-A-"), false));
        assert!(is_text(&sure("3-4"), false));
    }

    #[test]
    fn dashes_that_cross_an_edge_are_no_word() {
        let row = |sign, sure| [('-', 0.99), ('-', 0.38), (sign, sure)];
        assert!(!is_text(&row('H', 0.8), false));
        // A letter that is sure, and a digit that is not: they stay.
        assert!(is_text(&row('H', 0.999), false));
        assert!(is_text(&row('4', 0.8), false));
    }

    /// It is not dropped in silence: the size is there, with a doubt.
    #[test]
    fn one_digit_on_its_side_stays_and_has_to_be_surer_to_be_without_a_doubt() {
        for sideways in [false, true] {
            assert!(is_text(&[('7', 0.98)], sideways));
            assert!(is_text(&[('8', 0.6)], sideways));
        }
        assert!(0.98 < sure_for(1, true) && 0.995 > sure_for(1, true));
        assert!(0.98 > sure_for(1, false) && 0.98 > sure_for(2, true));
    }

    #[test]
    fn dashes_rings_and_hatching_are_no_text() {
        assert!(!is_text(&sure("|"), false));
        assert!(!is_text(&sure("O"), false));
        assert!(!is_text(&sure("ZZ"), true));
        assert!(is_text(&sure("THRU"), true));
    }
}
