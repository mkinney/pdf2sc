//! The signs that this slice can name, and which of them are the same ink in many hands.
//! Provenance: original code. The list of signs follows `tests/signs/SIGNS.tsv`: digits, letters,
//! and the signs that stand beside a number as text. The twins are those of `tests/signs/answers.py` and of the list `TWINS`
//! in `reader/src/scan/text.rs` of pull request #275, put together here.

/// What the readers are taught, in this order. After them comes "no sign".
pub const SIGNS: &str =
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.,-+±/()°'\"#=:;Ø□⌴⌵↧[]&%";

/// Signs that are the same ink in many hands, or differ only in how large they are: when a reader names one of a group, the
/// others are candidates too, and the row has to choose.
const TWINS: [&str; 12] = [
    "0Oo", "1Il", "Ss", "Zz", "Cc", "Vv", "Ww", "Xx", "Uu", "Kk", "Pp", "Yy",
];

/// The others of the group of `c`.
pub fn twins(c: char) -> impl Iterator<Item = char> {
    let groups = TWINS.iter().filter(move |g| g.contains(c));
    groups.flat_map(|g| g.chars()).filter(move |t| *t != c)
}

/// The digit that is the same ink as this letter: between digits the digit is the likelier one.
pub fn digit_for(c: char) -> Option<char> {
    match c {
        'O' | 'o' => Some('0'),
        'I' | 'l' => Some('1'),
        _ => None,
    }
}

/// The digit that this sign is above or below the bar of a fraction, where only digits stand: a slanted stroke is a 1 there.
pub fn digit_at_bar(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        'O' | 'o' => Some('0'),
        'I' | 'l' | '/' | '\'' => Some('1'),
        'Z' | 'z' => Some('2'),
        'S' | 's' => Some('5'),
        'G' | 'b' => Some('6'),
        'B' => Some('8'),
        'g' | 'q' => Some('9'),
        _ => None,
    }
}

/// The capital that is the same ink as this sign: between capitals the capital is the likelier one.
pub fn capital_for(c: char) -> Option<char> {
    match c {
        '0' | 'o' => Some('O'),
        '1' | 'l' => Some('I'),
        c if c.is_ascii_lowercase() && twins(c).any(|t| t == c.to_ascii_uppercase()) => {
            Some(c.to_ascii_uppercase())
        }
        _ => None,
    }
}

/// One of these makes a size, or changes one: a wrong one without a mark is the worst fault.
pub fn of_a_size(c: char) -> bool {
    c.is_ascii_digit() || ".,Ø±°R".contains(c)
}

/// Shapes that a drawing has also where nothing is written, or that are signs of other kinds too: a stroke, a ring, a dash,
/// a dot, a bow, a cross, a corner. One of these alone, with no row around it, is never sure.
pub fn plain(c: char) -> bool {
    "0OoIl1-_.,'\"/()+=:;□CcUuVvLTXx°".contains(c)
}

/// Small marks, which do not make a row by themselves and are put to the row at which they stand.
pub fn small(c: char) -> bool {
    ".,-'\"°=:;_".contains(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sign_stands_once() {
        let all: Vec<char> = SIGNS.chars().collect();
        assert_eq!(all.len(), 86);
        assert!(all.iter().enumerate().all(|(i, c)| !all[..i].contains(c)));
        let known = |c: char| SIGNS.contains(c);
        assert!(TWINS.iter().all(|g| g.chars().all(known)));
    }

    #[test]
    fn twins_know_each_other() {
        assert_eq!(twins('0').collect::<String>(), "Oo");
        assert_eq!(twins('s').collect::<String>(), "S");
        assert_eq!(
            twins('7').count() + twins('5').count() + twins('.').count(),
            0
        );
        assert_eq!(
            (digit_for('O'), digit_for('l'), digit_for('S')),
            (Some('0'), Some('1'), None)
        );
        assert_eq!(
            (capital_for('0'), capital_for('c'), capital_for('a')),
            (Some('O'), Some('C'), None)
        );
    }
}
