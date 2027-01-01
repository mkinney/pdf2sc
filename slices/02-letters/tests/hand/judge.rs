//! Is what the reader says about a cut-out right? It knows only the table and the answer.
//! Provenance: original code.

use super::cuts::Cut;
use pdf2sc_letters::{Found, Page, Reader};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Right,
    RightMarked,
    WrongMarked,
    /// Wrong without a mark: the worst fault.
    Wrong,
    Nothing,
}

pub struct Answer {
    /// The texts from the left, without blanks.
    pub letters: String,
    /// The same with the blanks of each text.
    pub spaced: String,
    pub sure: bool,
}

pub fn answer(reader: &Reader, page: &Page) -> Answer {
    let mut texts: Vec<Found> = reader.read(page).expect("a small page is read").texts;
    let left = |f: &Found| f.claim.value().area.left;
    texts.sort_by(|a, b| left(a).total_cmp(&left(b)));
    let spaced: String = texts
        .iter()
        .map(|t| t.claim.value().letters.as_str())
        .collect();
    Answer {
        letters: spaced.replace(' ', ""),
        spaced,
        sure: texts.iter().all(|t| t.claim.is_sure()),
    }
}

/// A ring alone is a 0 or an O and a stroke alone a 1, an I or an l: no eye can tell them apart without their row.
fn same_ink(c: char) -> char {
    match c {
        'O' | 'o' => '0',
        'I' | 'l' => '1',
        c => c,
    }
}

/// How many blanks stand between two digits: `1 3/4` has one.
fn whole_numbers(text: &str) -> usize {
    let c: Vec<char> = text.chars().collect();
    let parts = |w: &&[char]| w[0].is_ascii_digit() && w[1] == ' ' && w[2].is_ascii_digit();
    c.windows(3).filter(parts).count()
}

fn is_bar(c: char) -> bool {
    "-_/|\u{2014}".contains(c)
}

/// A number, a stroke and a number: `1/2`.
pub fn has_fraction(says: &str) -> bool {
    let c: Vec<char> = says.chars().collect();
    c.windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == '/' && w[2].is_ascii_digit())
}

/// The signs without their order: a reader hands on the numbers above and below a level bar as rows of their own, and the next
/// slice puts them together. The bar itself and dashes do not count.
fn loose(text: &str) -> Vec<char> {
    let mut out: Vec<char> = text
        .chars()
        .filter(|c| !is_bar(*c) && *c != ' ')
        .map(same_ink)
        .collect();
    out.sort_unstable();
    out
}

pub fn judge(cut: &Cut, answer: &Answer) -> Verdict {
    let says: String = cut.says.replace(' ', "");
    let known = answer.letters.chars().any(|c| c != '\u{fffd}');
    if !known {
        return Verdict::Nothing;
    }
    // One text that says the fraction has to say it in its order, and a whole number before it apart: `31/4` is no `3 1/4`.
    let in_order = has_fraction(&answer.letters);
    let right = if cut.level == "sign" {
        let mut signs = answer.letters.chars();
        let first = signs.next().map(same_ink);
        signs.next().is_none() && first == says.chars().next().map(same_ink)
    } else if has_fraction(&says) && in_order {
        says == answer.letters && whole_numbers(&cut.says) == whole_numbers(&answer.spaced)
    } else if has_fraction(&says) {
        loose(&says) == loose(&answer.letters)
    } else {
        says == answer.letters
    };
    match (right, answer.sure) {
        (true, true) => Verdict::Right,
        (true, false) => Verdict::RightMarked,
        (false, false) => Verdict::WrongMarked,
        (false, true) => Verdict::Wrong,
    }
}

/// How many signs have to be changed, added or taken away to make one text of the other.
pub fn steps(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// The one word of the list that is nearest to what was read, when at most every third letter differs. Never for a text with a
/// digit: a word may repair a letter, and nothing may repair a number.
pub fn nearest<'a>(read: &str, list: &'a [String]) -> Option<&'a str> {
    let read = read.to_uppercase();
    let mut all: Vec<(usize, &str)> = list
        .iter()
        .map(|w| (steps(&read, &w.to_uppercase()), w.as_str()))
        .collect();
    all.sort_unstable();
    let (best, word) = *all.first()?;
    let alone = all.get(1).is_none_or(|(next, _)| *next > best);
    (alone && best * 3 <= word.chars().count()).then_some(word)
}
