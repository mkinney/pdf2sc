//! A text of the sheet where there is no room for all of it: cut, but never without its number. The rules judge the whole text (#469).
//! Provenance: original code.

use crate::thick::{is_size, names_stock, speaks_of_it};
use std::collections::BTreeSet;

const GAP: &str = "...";

fn has_digit(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
}

/// These words of the text, with a sign where others are left out.
fn joined(words: &[&str], kept: &BTreeSet<usize>) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut next = 0;
    for i in kept {
        if *i > next {
            out.push(GAP);
        }
        out.push(words[*i]);
        next = i + 1;
    }
    if next < words.len() {
        out.push(GAP);
    }
    out.join(" ")
}

/// Its words with a number, those that can be a size of the stock first. The number of the note itself is the last one.
fn numbers(words: &[&str]) -> Vec<usize> {
    let mut all: Vec<usize> = (0..words.len()).filter(|i| has_digit(words[*i])).collect();
    all.sort_by_cached_key(|i| {
        let word = words[*i].trim_start_matches(|c: char| !c.is_alphanumeric() && c != '.');
        let is_place = *i == 0 && word.ends_with(['.', ')']);
        let near = words[i.saturating_sub(2)..(i + 3).min(words.len())].join(" ");
        let can_be = is_size(word) && !word.starts_with(char::is_alphabetic);
        (
            is_place,
            !can_be,
            !speaks_of_it(&near) && !names_stock(&near),
        )
    });
    all
}

/// Around the first digit, for a text without blanks.
fn around(text: &str, max: usize) -> String {
    let at = text.chars().position(|c| c.is_ascii_digit()).unwrap_or(0);
    let wide = max.saturating_sub(2 * GAP.len());
    let own: String = text
        .chars()
        .skip(at.saturating_sub(wide / 2))
        .take(wide)
        .collect();
    format!("{GAP}{own}{GAP}")
}

/// The text in no more than `max` letters: its numbers with the words beside them, and as much of its beginning as there is room for.
pub fn brief(text: &str, max: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let whole = words.join(" ");
    if whole.chars().count() <= max {
        return whole;
    }
    let mut kept = BTreeSet::new();
    let add = |kept: &mut BTreeSet<usize>, i: usize| {
        let is_new = i < words.len() && kept.insert(i);
        let fits = !is_new || joined(&words, kept).chars().count() <= max;
        if !fits {
            kept.remove(&i);
        }
        fits
    };
    let numbers = numbers(&words);
    for i in &numbers {
        // Without its number, the words beside it say nothing.
        if !add(&mut kept, *i) {
            break;
        }
        add(&mut kept, i + 1);
        add(&mut kept, i.saturating_sub(1));
    }
    if numbers.is_empty() || !kept.is_empty() {
        for i in 0..words.len() {
            if !add(&mut kept, i) {
                break;
            }
        }
    }
    if kept.is_empty() {
        return around(&whole, max);
    }
    joined(&words, &kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &str = "MATERIAL SHALL BE HOT ROLLED, CERTIFIED PER THE PURCHASE ORDER, FREE OF SCALE AND RUST, AND STORED INDOORS BEFORE ANY WORK BEGINS, ";

    #[test]
    fn what_is_cut_still_has_its_number() {
        for end in ["10 THK", "10 PLATE", "10 HRS", "3/8 HRS", ".25 STOCK"] {
            for max in [24, 90, 120] {
                let got = brief(&format!("{LONG}{end}"), max);
                assert!(got.ends_with(end), "{got}");
                assert!(got.chars().count() <= max, "{got}");
                let got = brief(&format!("{end}, {LONG}"), max);
                assert!(got.starts_with(end), "{got}");
            }
        }
        let got = brief(&format!("{LONG}10 THK"), 90);
        assert!(got.starts_with("MATERIAL SHALL BE HOT"), "{got}");
    }

    #[test]
    fn of_many_numbers_the_one_of_the_stock_stays() {
        let text = format!("3. PER A36 AND FORM 12345 OF 2026, {LONG}10 THK, SEE 4 AND 5");
        let got = brief(&text, 24);
        assert!(got.contains("10 THK"), "{got}");
    }

    #[test]
    fn a_short_text_is_whole_and_one_without_blanks_or_numbers_is_cut() {
        assert_eq!(brief("10  PLATE HOT ROLLED", 24), "10 PLATE HOT ROLLED");
        let end = "x".repeat(50);
        let got = brief(&format!("{}10{end}", "\u{677f}".repeat(200)), 24);
        assert!(got.contains("10") && got.chars().count() <= 24, "{got}");
        assert_eq!(brief(LONG, 24), "MATERIAL SHALL BE ...");
        let got = brief(&"x".repeat(200), 24);
        assert!(got.chars().count() <= 24, "{got}");
    }
}
