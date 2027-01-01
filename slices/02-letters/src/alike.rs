//! Letters and digits that look alike and are not the same ink: S and 5, B and 8, Z and 2, G and 6. Such a letter among digits, or
//! such a digit among letters, stands where the other one is written: it is not sure, and the other one is its candidate.
//! A D and a ring are the same ink in lettering by hand: between digits it is a 0, in a word of drawings a D, alone it is both.
//! And two equal signs with a dash between them (`8-8`) are the name of a section more often than a number.
//! Provenance: original code.

use crate::form::{after, bar, before, known, letter, note_begins, ring, size_begins};
use crate::judge::Sign;
use crate::signs::{digit_for, twins};

fn digit_like_it(c: char) -> Option<char> {
    match c {
        'S' | 's' => Some('5'),
        'B' => Some('8'),
        'Z' | 'z' => Some('2'),
        'G' => Some('6'),
        _ => None,
    }
}

fn letter_like_it(c: char) -> Option<char> {
    match c {
        '5' => Some('S'),
        '8' => Some('B'),
        '2' => Some('Z'),
        '6' => Some('G'),
        '0' => Some('O'),
        '1' => Some('I'),
        _ => None,
    }
}

/// The sign is not sure, and `other` is the first of its candidates.
pub fn doubtful(sign: &mut Sign, other: char) {
    sign.sure = false;
    sign.alts.retain(|c| *c != other);
    if sign.letter != other {
        sign.alts.insert(0, other);
    }
}

/// A letter in a word of digits alone. Two forms vouch for the letter: the class of a thread (`2B`), and the number of a
/// drawing (`B1299`), which has three digits or more behind it.
fn letter_among_digits(word: &[Sign], i: usize) -> bool {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || ".,".contains(c));
    let touches = digit(before(word, i)) || digit(after(word, i));
    let other = |j: usize| {
        let c = word[j].letter;
        let of_size = |c: char| "RMXx".contains(c) && size_begins(word, j + 1);
        j == i || !(letter(c) || digit_for(c).is_some()) || of_size(c)
    };
    let alone = (0..word.len()).all(other);
    let digits = |some: &[Sign]| some.iter().all(|s| s.letter.is_ascii_digit());
    let class = word[i].letter == 'B'
        && i + 1 == word.len()
        && matches!(before(word, i), Some('1'..='3'))
        && before(word, i - 1).is_none_or(|c| c == '-');
    let number = i == 0 && word.len() > 3 && digits(&word[1..]);
    touches && alone && !class && !number
}

/// The only digit in a word of letters: between two of them, or at an end with two of them or more beside it.
fn digit_among_letters(word: &[Sign], i: usize) -> bool {
    let is = |c: Option<char>| c.is_some_and(|c| letter(c) || digit_for(c).is_some());
    let only = word.iter().filter(|s| s.letter.is_ascii_digit()).count() == 1;
    let (left, right) = (is(before(word, i)), is(after(word, i)));
    let two_left = left && i > 1 && is(before(word, i - 1));
    let two_right = right && is(after(word, i + 1));
    let sized = size_begins(word, i) || note_begins(word, i + 1) || known(word, i);
    let edge = i == 0 && two_right || i + 1 == word.len() && two_left;
    only && !sized && (left && right || edge)
}

/// A ring that was read as a zero in a word of letters alone, where each of them is the same ink large and small (`OZ`, `OX`):
/// they are no witnesses for how large a letter is, but none of them is a digit either. The zero is not sure, and an O is a
/// candidate. A bar beside it (`10X`) can be a one, so the word is left as it is.
pub fn zero_among_letters(word: &mut [Sign]) {
    let letter = |s: &Sign| twins(s.letter).next().is_some() && s.letter.is_alphabetic();
    let only = |s: &Sign| letter(s) && digit_for(s.letter).is_none();
    let mut zeros = (0..word.len()).filter(|i| word[*i].letter == '0');
    if let (Some(at), None) = (zeros.next(), zeros.next()) {
        let others = word.iter().enumerate().filter(|(i, _)| *i != at);
        if word.len() > 1 && others.map(|(_, s)| s).all(only) {
            doubtful(&mut word[at], 'O');
        }
    }
}

/// Words of drawings with a D that can be taken for a ring.
const WITH_D: [&str; 11] = [
    "DIA",
    "DIAM",
    "DIM",
    "DIMENSIONS",
    "DRILL",
    "DEEP",
    "DEPTH",
    "DETAIL",
    "DATE",
    "AND",
    "STD",
];

/// A D between two digits is a 0, and a ring in a word of the list a D. Both stay doubtful.
fn rings_and_d(word: &mut [Sign]) {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    for i in 0..word.len() {
        // `.D5` and `1.D5`, and not the `O.D.5` of a diameter.
        let point = i == 1 || i > 1 && digit(before(word, i - 1));
        let point = point && matches!(before(word, i), Some('.' | ','));
        let between = (digit(before(word, i)) || point) && digit(after(word, i));
        if word[i].letter == 'D' && between {
            word[i].take('0');
            doubtful(&mut word[i], 'D');
        }
    }
    let as_ring = |c: char| match c {
        c if ring(c) || c == 'D' => 'O',
        c if bar(c) => 'I',
        c => c.to_ascii_uppercase(),
    };
    let same = |listed: &&&str| {
        let own = word.iter().map(|s| as_ring(s.letter));
        own.eq(listed.chars().map(as_ring))
    };
    let Some(listed) = WITH_D.iter().find(same) else {
        return;
    };
    for (sign, c) in word.iter_mut().zip(listed.chars()) {
        if c == 'D' && ring(sign.letter) {
            let was = sign.letter;
            sign.take('D');
            doubtful(sign, was);
        }
    }
}

/// A D or a ring alone: no neighbour says which of the two it is.
pub fn ring_or_d(sign: &mut Sign) {
    match sign.letter {
        'D' => doubtful(sign, '0'),
        c if ring(c) && !sign.alts.contains(&'D') => sign.alts.push('D'),
        _ => {}
    }
}

/// Marks what stands in the wrong company in this word. After `settle`, so that rings and bars are what the word says.
pub fn company(word: &mut [Sign]) {
    rings_and_d(word);
    if let [a, dash, b] = word
        && a.letter == b.letter
        && dash.letter == '-'
        && let Some(other) = letter_like_it(a.letter)
    {
        doubtful(a, other);
        doubtful(b, other);
        return;
    }
    let mut wrong = Vec::new();
    for (i, sign) in word.iter().enumerate() {
        let c = sign.letter;
        match (digit_like_it(c), letter_like_it(c)) {
            (Some(digit), _) if letter_among_digits(word, i) => wrong.push((i, digit)),
            (_, Some(other)) if !"01".contains(c) && digit_among_letters(word, i) => {
                wrong.push((i, other))
            }
            _ => {}
        }
    }
    for (i, other) in wrong {
        doubtful(&mut word[i], other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The signs of the word that are not sure, each with its first candidate.
    fn marked(text: &str) -> String {
        let sign = |letter| Sign {
            letter,
            alts: Vec::new(),
            sure: true,
            open: false,
            bare: false,
            nothing: false,
        };
        let mut word: Vec<Sign> = text.chars().map(sign).collect();
        company(&mut word);
        let not_sure = word.iter().filter(|s| !s.sure);
        not_sure.flat_map(|s| [s.letter, s.alts[0]]).collect()
    }

    #[test]
    fn a_letter_among_digits_is_not_sure() {
        for (text, wrong) in [
            ("Ø1S", "S5"),
            ("R2S", "S5"),
            ("2.S", "S5"),
            ("B.5", "B8"),
            ("1B7", "B8"),
            ("4Z", "Z2"),
            ("G6", "G6"),
            ("2XR1.S", "S5"),
        ] {
            assert_eq!(marked(text), wrong, "{text}");
        }
        for text in ["2B", "20-2B", "B1299", "G4244", "SLOT", "THRU", "B", "B-B"] {
            assert_eq!(marked(text), "", "{text}");
        }
    }

    #[test]
    fn a_d_and_a_ring_are_told_apart_by_what_stands_beside_them() {
        for (text, is) in [
            ("1.D5", "0D"),
            (".D5", "0D"),
            ("2D0", "0D"),
            ("0IA", "D0"),
            ("ORILL", "DO"),
            ("DIA", ""),
            ("O.D.5", ""),
            ("1.5D", ""),
            ("OVER", ""),
        ] {
            assert_eq!(marked(text), is, "{text}");
        }
    }

    #[test]
    fn a_digit_among_letters_is_not_sure() {
        for (text, wrong) in [
            ("5LOT", "5S"),
            ("8OLT", "8B"),
            ("HOLE5", "5S"),
            ("BA5E", "5S"),
            ("2INC", "2Z"),
            ("ED6E", "6G"),
        ] {
            assert_eq!(marked(text), wrong, "{text}");
        }
        for text in [
            "5MM", "6DRILL", "M6THRU", "R5", "2X", "Ø8THRU", "UNC-2A", "DIA.5",
        ] {
            assert_eq!(marked(text), "", "{text}");
        }
    }

    #[test]
    fn two_equal_signs_and_a_dash_are_a_section() {
        assert_eq!(marked("8-8"), "8B8B");
        assert_eq!(marked("1-1"), "1I1I");
        assert_eq!(marked("7-7"), "");
        assert_eq!(marked("8-32"), "");
    }
}
