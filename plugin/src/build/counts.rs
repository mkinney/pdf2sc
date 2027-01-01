//! How many holes the text of a note about a thread says: `4X M6`, `4 HOLES`, `4-1/4-20`.
//! Provenance: original code.

use super::thread_words::{count_first, without_limit};
use super::threads::number;
use crate::file::File;

/// One sign for all hyphens and dashes.
pub fn hyphens(text: &str) -> String {
    text.replace(
        ['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2212}'],
        "-",
    )
}

/// `4-M6`, `4-#4-40`, `4-1/4-20`: the count and the thread. `4-40` is a thread, and `1-1/4-7` may be one of 1 1/4 inches.
/// `2-1/4-20` could be one of 2 1/4 inches as well: then the drawn hole does not fit 1/4, and nothing is built.
fn dashed(text: &str) -> Option<(&str, &str)> {
    let digits = text.find(|c: char| !c.is_ascii_digit())?;
    let (count, rest) = text.split_at(digits);
    let rest = rest.trim_start().strip_prefix('-')?.trim_start();
    let metric = rest.strip_prefix(['M', 'm']);
    let (size, more) = number(rest);
    let inches = size.contains(['/', '.']) && more.trim_start().starts_with('-') && count != "1";
    let thread = rest.starts_with('#')
        || inches
        || metric.is_some_and(|m| m.starts_with(|c: char| c.is_ascii_digit()));
    (is_count(count) && thread).then_some((count, rest))
}

/// `4X `, `4 HOLES ` before the thread: how many is said by the count of the note already.
pub fn without_count(text: &str) -> &str {
    if let Some((_, rest)) = dashed(text) {
        return rest;
    }
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let count = text.len() - rest.len();
    let word = rest.trim_start();
    let mut marks = ["X", "x", "×"].iter().filter_map(|x| word.strip_prefix(x));
    if (1..=3).contains(&count) {
        if let Some(rest) = marks.next() {
            return rest.trim_start();
        }
        let (first, more) = word.split_once(' ').unwrap_or((word, ""));
        if is_places(first) {
            return more.trim_start();
        }
    }
    text
}

pub fn is_places(word: &str) -> bool {
    let word = word.trim_end_matches('.').to_uppercase();
    matches!(
        word.as_str(),
        "HOLE" | "HOLES" | "PLACE" | "PLACES" | "PL" | "PLC" | "PLCS"
    )
}

pub fn is_count(word: &str) -> bool {
    (1..=3).contains(&word.len()) && word.chars().all(|c| c.is_ascii_digit())
}

/// How many holes the text itself says: `4X`, `4-M6`, `4 HOLES`, `2 PLACES`. More than one number when it is not clear.
pub fn counts(note: &str) -> Vec<u32> {
    let text = count_first(&without_limit(&hyphens(note)))
        .to_uppercase()
        .replace(['(', ')', ',', ';'], " ");
    let text = text.replace('×', "X");
    let words: Vec<&str> = text.split_whitespace().collect();
    let first = dashed(text.trim()).and_then(|(n, _)| n.parse().ok());
    let mut out: Vec<u32> = first.into_iter().collect();
    for (i, word) in words.iter().enumerate() {
        let next = words.get(i + 1);
        // `4 X M6`, but not the pitch in `M8 X 1 X 20`.
        let first = i == 0 && next == Some(&"X");
        let said = match word.strip_suffix('X') {
            Some(n) => n,
            None if first || next.is_some_and(|w| is_places(w)) => word,
            None => continue,
        };
        let n = said.parse().ok().filter(|_| is_count(said));
        out.extend(n.filter(|n| !out.contains(n)));
    }
    out
}

/// Whether the drawing says for how many the size with this number is, also when that is for one.
pub fn is_counted(file: &File, size: usize) -> bool {
    let d = &file.dimensions[size];
    let mut said = d.text.iter().chain(d.words.iter());
    file.counted.contains(&size) || said.any(|t| !counts(t).is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_says_how_many_holes_it_is_for() {
        for (note, n) in [
            ("4X #4-40 UNC-2B THRU", vec![4]),
            ("4 X M6 THRU", vec![4]),
            ("4× M6 THRU", vec![4]),
            ("4 × M6 THRU", vec![4]),
            ("4 HOLES 4-40 THRU", vec![4]),
            ("1/4-20 THRU (4 PLACES)", vec![4]),
            ("4X M6 THRU, 4 PLCS", vec![4]),
            ("M6 tap thru (x2)", vec![2]),
            ("4X M6 THRU (x2)", vec![4, 2]),
            ("M12 (x2)", vec![]),
            ("4X M6 THRU, 2 PLACES", vec![4, 2]),
            ("4-1/4-20 THRU", vec![4]),
            ("2-M6 THRU", vec![2]),
            ("2 \u{2013} M6 THRU", vec![2]),
            ("4-#4-40 THRU, 2 PLACES", vec![4, 2]),
            // A thread of 1 1/4, of 1 and of number 4.
            ("1-1/4-7 THRU", vec![]),
            ("1-8 UNC THRU", vec![]),
            ("4-40 THRU", vec![]),
            ("M8 X 1 THRU", vec![]),
            ("M8 × 1 × 20", vec![]),
            ("M6x1 THRU", vec![]),
        ] {
            assert_eq!(counts(note), n, "{note}");
        }
    }
}
