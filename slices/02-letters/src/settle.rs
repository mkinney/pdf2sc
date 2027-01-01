//! What the row decides and a single shape cannot: whether a ring is a zero or an O, a bar a one or an I, and whether a
//! letter is the large or the small one. The witnesses are the signs of the same word that have no twin; where the word
//! has none, those of the row. Where they speak against a shape that was clear, the sign stays unsure.
//! Provenance: original code. That a ring between digits is a zero follows `tests/signs/answers.py`.

use crate::alike::{company, zero_among_letters};
use crate::decimal::{as_digit, in_number};
use crate::judge::Sign;
use crate::net::NONE;
use crate::rings::ring_or_bar;
use crate::signs::{capital_for, digit_for, twins};
use crate::stroke::bar_by_its_neighbours;

/// A letter whose small form is the same ink is the capital from this part of a capital's height on, and the small one
/// below the second number. Between them the height does not say it.
const LARGE: f64 = 0.85;
const SMALL: f64 = 0.75;

/// The signs without a twin that a word or a row has: they say what stands beside them.
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub digits: usize,
    pub capitals: usize,
    pub smalls: usize,
}

impl Seen {
    fn of(signs: &[Sign]) -> Self {
        let mut seen = Self::default();
        for s in signs.iter().filter(|s| s.letter != NONE) {
            let c = s.letter;
            if twins(c).next().is_some() {
                continue;
            }
            seen.digits += usize::from(c.is_ascii_digit() || "Ø±°".contains(c));
            seen.capitals += usize::from(c.is_uppercase() && c != 'Ø');
            seen.smalls += usize::from(c.is_lowercase());
        }
        seen
    }

    pub fn letters(&self) -> usize {
        self.capitals + self.smalls
    }

    fn any(&self) -> bool {
        self.digits + self.letters() > 0
    }
}

/// The small or the large letter that is the same ink as `c`.
fn other_size(c: char) -> Option<char> {
    twins(c).find(|t| t.is_alphabetic() && t.is_uppercase() != c.is_uppercase())
}

pub fn large(c: char) -> char {
    capital_for(c).unwrap_or(c)
}

pub fn small(c: char) -> char {
    let capital = large(c);
    other_size(capital).unwrap_or(capital)
}

/// Letters whose height says whether they are the large or the small one. Not P and Y: the small ones reach below the line and
/// are as high as the large ones.
const BY_HEIGHT: &str = "SsZzCcVvWwXxUu";

/// A letter alone whose small form is the same ink, and no height says which one it is. `tall`: its height, where the height
/// of a capital is known.
pub fn any_size(c: char, tall: Option<f64>) -> bool {
    let said = tall.is_some_and(|t| !(SMALL..LARGE).contains(&t)) && BY_HEIGHT.contains(c);
    digit_for(c).is_none() && c != '0' && other_size(c).is_some() && !said
}

/// A letter whose small form is the same ink: as high as a capital it is the capital, where the row shows how high that
/// is; else as large as the letters beside it; else what the shape said.
fn large_or_small(sign: &mut Sign, seen: Seen, tall: Option<f64>, two_heights: bool) {
    let c = sign.letter;
    let shown = two_heights || seen.digits + seen.capitals > 0;
    let by_height = tall.filter(|_| BY_HEIGHT.contains(c) && shown);
    let wanted = match by_height {
        Some(tall) if tall >= LARGE => Some(large(c)),
        Some(tall) if tall < SMALL && seen.smalls > 0 => Some(small(c)),
        Some(tall) if tall < SMALL && seen.capitals == 0 => Some(small(c)),
        Some(tall) if tall < SMALL => None,
        _ if seen.capitals > 0 && seen.smalls == 0 => Some(large(c)),
        _ if seen.smalls > 0 && seen.capitals == 0 => Some(small(c)),
        // Only how large it is was open, and nothing beside it says so: the shape's own choice stands.
        _ => Some(c),
    };
    match wanted {
        Some(wanted) => sign.take(wanted),
        // Between capitals, and too low for one: it stays open.
        None => sign.open = true,
    }
}

/// A bracket without its partner in the row can be a bar that a hand has bent: it is not sure, and an I is a candidate.
fn brackets(signs: &mut [Sign]) {
    let has = |signs: &[Sign], c: char| signs.iter().any(|s| s.letter == c);
    for (open, close) in [('(', ')'), ('[', ']')] {
        let (opens, closes) = (has(signs, open), has(signs, close));
        for sign in signs
            .iter_mut()
            .filter(|s| s.letter == open || s.letter == close)
        {
            if opens != closes {
                sign.sure = false;
                if !sign.alts.contains(&'I') {
                    sign.alts.push('I');
                }
            }
        }
    }
}

/// `tall`: how high each sign is, in heights of a capital of its row; nothing where the row does not show that height.
pub fn settle(signs: &mut [Sign], breaks: &[bool], tall: &[f64]) {
    brackets(signs);
    let row = Seen::of(signs);
    // A row with high and low signs shows how high a capital is, also without a capital that has no twin.
    // Of a sign alone the height is given only where that of a capital is known.
    let two_heights =
        tall.len() == 1 || tall.iter().any(|t| *t < SMALL) && tall.iter().any(|t| *t >= LARGE);
    let mut first = 0;
    while first < signs.len() {
        let next = (first + 1..signs.len()).find(|i| breaks[*i]);
        let last = next.unwrap_or(signs.len());
        let word = Seen::of(&signs[first..last]);
        let (seen, strong) = match word.any() {
            true => (word, word.digits.max(word.letters()) > 1),
            false => (row, false),
        };
        let numbers = in_number(&signs[first..last]);
        for i in first..last {
            let c = signs[i].letter;
            if twins(c).next().is_none() {
                continue;
            }
            // In a number with a point a ring is a zero and a bar a one (`decimal`).
            if as_digit(&mut signs[first..last], i - first, numbers[i - first]) {
                continue;
            }
            if c.is_ascii_digit() || digit_for(c).is_some() {
                // A point or a comma directly beside it speaks for a digit: "1." and ".0".
                let point = |j: Option<usize>| {
                    let beside = j.and_then(|j| signs.get(j)).map(|s| s.letter);
                    beside.is_some_and(|c| ".,".contains(c))
                };
                let after = point(Some(i + 1)) && !breaks.get(i + 1).copied().unwrap_or(true);
                let before = point(i.checked_sub(1)) && !breaks[i];
                let mut seen = if word.any() || after || before {
                    word
                } else {
                    seen
                };
                seen.digits += usize::from(after) + usize::from(before);
                let from_row = !word.any() && !(after || before);
                let was_open = signs[i].open;
                ring_or_bar(&mut signs[first..last], i - first, seen, strong);
                // What only the row says, and no sign of the word, does not make an open shape sure.
                signs[i].sure &= !(from_row && was_open && row.any());
            } else {
                large_or_small(&mut signs[i], seen, tall.get(i).copied(), two_heights);
            }
        }
        zero_among_letters(&mut signs[first..last]);
        bar_by_its_neighbours(&mut signs[first..last]);
        company(&mut signs[first..last]);
        first = last;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::letters;

    fn sign(letter: char, open: bool) -> Sign {
        Sign {
            letter,
            alts: twins(letter).collect(),
            sure: true,
            open,
            bare: false,
            nothing: false,
        }
    }

    /// The row as it is after the rule: its letters, the signs that stayed open, the signs that are not sure.
    fn read_at(text: &str, open: &str, tall: &[f64]) -> String {
        let mut signs: Vec<Sign> = text
            .chars()
            .filter(|c| *c != ' ')
            .map(|c| sign(c, open.contains(c)))
            .collect();
        let mut breaks = Vec::new();
        text.chars().fold(false, |after_blank, c| {
            if c != ' ' {
                breaks.push(after_blank);
            }
            c == ' '
        });
        settle(&mut signs, &breaks, tall);
        let (letters, _) = letters(&signs, &breaks);
        let open: String = signs.iter().filter(|s| s.open).map(|s| s.letter).collect();
        let unsure: String = signs.iter().filter(|s| !s.sure).map(|s| s.letter).collect();
        format!("{letters}|{open}|{unsure}")
    }

    fn read(text: &str, open: &str) -> String {
        read_at(text, open, &[])
    }

    #[test]
    fn between_digits_a_ring_is_a_zero_and_between_letters_an_o() {
        assert_eq!(read("2O5", "O"), "205||");
        assert_eq!(read("Ø2O", "O"), "Ø20||");
        assert_eq!(read("l2.5", "l"), "12.5||");
        assert_eq!(read("B0LT", "0"), "BOLT||");
        assert_eq!(read("HOLE 2O", "O"), "HOLE 20||", "each word by itself");
        assert_eq!(read("lO.OO", ""), "10.00||", "a number with a point");
        assert_eq!(read("R2.O0", ""), "R2.00||");
        assert_eq!(read("O.D.", ""), "O.D.||");
        // alone, or with both beside it, it stays open: both are handed on
        assert_eq!(read("O", "O"), "O|O|");
        assert_eq!(read("M5O", "O"), "M5O|O|");
        assert_eq!(
            read("lO", "lO"),
            "lO|lO|",
            "two that are both open cannot choose for each other"
        );
    }

    #[test]
    fn a_bar_between_capitals_is_an_i_and_between_small_letters_an_l() {
        assert_eq!(read("TlTLE", "l"), "TITLE||");
        assert_eq!(read("MATERlAL", "l"), "MATERIAL||");
        assert_eq!(read("boIt", "I"), "bolt||");
        assert_eq!(read("DlMENSlONS lN MM", "l"), "DIMENSIONS IN MM||");
        assert_eq!(
            read("l OF l", "l"),
            "I OF I||II",
            "a word without a witness asks the row, and stays unsure"
        );
        assert_eq!(
            read("l.PACK", "l"),
            "l.PACK|l|",
            "a point beside it speaks for a digit, the letters for a letter"
        );
        assert_eq!(read("l.O", "lO"), "1.0||");
    }

    #[test]
    fn a_clear_shape_that_the_word_overrules_is_taken_and_stays_unsure_with_one_witness() {
        assert_eq!(read("B0LT", ""), "BOLT||", "a letter on both sides");
        assert_eq!(read("DWGN0", ""), "DWGNO||O", "`REV0` ends so too");
        assert_eq!(read("N0", ""), "NO||O", "one witness");
        assert_eq!(
            read("20", ""),
            "20||",
            "the same as the shape said: nothing changes"
        );
        assert_eq!(read("10", ""), "10||", "no witness: a clear shape stands");
    }

    #[test]
    fn a_letter_is_as_large_as_the_letters_beside_it() {
        assert_eq!(read("THRu", "u"), "THRU||");
        assert_eq!(read("thrU", "U"), "thru||");
        assert_eq!(
            read("sCALE", ""),
            "SCALE||",
            "also when the shape was clear"
        );
        assert_eq!(
            read("x", "x"),
            "x||",
            "only its size was open: the shape's choice stands"
        );
        assert_eq!(read("b0lt", "0"), "bolt||");
    }

    #[test]
    fn beside_digits_the_height_says_how_large_a_letter_is() {
        assert_eq!(read_at("c7265", "", &[0.98, 1.0, 1.0, 1.0, 1.0]), "C7265||");
        assert_eq!(read_at("5X", "", &[1.0, 0.7]), "5x||");
        assert_eq!(
            read_at("5x", "", &[1.0, 0.8]),
            "5x||",
            "between the two heights the shape's choice stands"
        );
        assert_eq!(
            read_at("AsB", "", &[1.0, 0.7, 1.0]),
            "AsB|s|",
            "too low for a capital between capitals: open"
        );
        assert_eq!(read_at("Scale", "", &[1.0, 0.7, 0.7, 1.0, 0.7]), "Scale||");
    }

    #[test]
    fn a_letter_alone_is_taken_by_its_height_where_that_is_known() {
        assert_eq!(read_at("s", "", &[1.1]), "S||");
        assert_eq!(read_at("S", "", &[0.7]), "s||");
        assert!(any_size('s', None) && any_size('S', Some(0.8)) && any_size('p', Some(1.0)));
        assert!(!any_size('S', Some(1.1)) && !any_size('R', None) && !any_size('0', None));
    }

    #[test]
    fn a_zero_among_letters_that_are_no_witnesses_is_not_sure() {
        assert_eq!(read("0Z", ""), "0Z||0Z", "it can be 02 too");
        assert_eq!(read("OZ", ""), "OZ||", "read as an O it stands");
        assert_eq!(read("10X", ""), "10X||", "a count with its X");
        assert_eq!(read("0", ""), "0||");
        assert_eq!(read("20X", ""), "20X||", "a digit is a witness");
    }

    #[test]
    fn a_ring_before_a_point_behind_a_letter_is_no_sure_zero() {
        // what a drawing writes: the number of a drill or a thread
        assert_eq!(read("NO.10", "O"), "NO.10||O");
        assert_eq!(read("NO.12", "O"), "NO.12||O");
        assert_eq!(read("NO.10-32", "O"), "NO.10-32||O");
        assert_eq!(read("NO.25", "O"), "NO.25||O");
        assert_eq!(read("N0.10", ""), "NO.10||O", "a clear zero neither");
        assert_eq!(read("NO.10", ""), "NO.10||", "the word and the shape agree");
        assert_eq!(read("DO.10", ""), "D0.10||0", "can be both");
        assert_eq!(read("NO.IO", ""), "NO.10||10");
        // a letter that stands before a size
        assert_eq!(read("R0.50", "0"), "R0.50||");
        assert_eq!(read("RO.2", ""), "R0.2||");
        assert_eq!(read("2XO.50", "O"), "2X0.50||");
        assert_eq!(read("MAXO.50", "O"), "MAX0.50||0");
    }

    #[test]
    fn one_letter_does_not_make_a_ring_or_a_bar_a_sure_letter() {
        for (text, open, is) in [
            ("R10", "10", "R10||10"),
            ("M10", "10", "M10||10"),
            ("R1", "1", "R1||1"),
            ("R100", "10", "R100||100"),
            ("RIO", "", "R10||10"),
            ("R10", "", "R10||"),
            ("M10THRU", "10", "M10THRU||10"),
            ("10MM", "10", "10MM||10"),
            ("10mm", "", "10mm||"),
            ("RO", "", "RO||O"),
            ("A1", "1", "AI||I"),
            ("NOTE1", "", "NOTE1||1"),
            ("REV0", "0", "REVO||O"),
            ("REV0", "", "REVO||O"),
            ("R2O", "", "R2O||O"),
            ("NO2", "", "NO2||"),
            ("N02", "", "N02||0"),
            ("CO2", "O", "C02||0"),
            ("N0.2", "", "N0.2||0"),
            ("M1OX1.5", "", "M10X1.5||0"),
            ("A0512", "", "A0512||"),
        ] {
            assert_eq!(read(text, open), is, "{text}, open: {open}");
        }
        for word in [
            "NO", "TO", "IN", "SLOT", "BOLT", "ITEM", "OVERALL", "DIA", "MIN",
        ] {
            assert_eq!(read(word, "OI"), format!("{word}||"));
        }
    }

    #[test]
    fn a_bracket_without_its_partner_is_not_sure() {
        assert_eq!(read("T(TLE", ""), "T(TLE||(");
        assert_eq!(read("(2X)", ""), "(2X)||");
    }

    #[test]
    fn the_taken_twin_keeps_the_other_as_a_candidate() {
        let mut signs = vec![sign('2', false), sign('O', true)];
        settle(&mut signs, &[false, false], &[]);
        assert_eq!(
            (signs[1].letter, signs[1].alts.as_slice()),
            ('0', &['O', 'o'][..])
        );
    }
}
