//! One thought in each row of the report (#211): a text of several sentences becomes several rows, many sizes with one question
//! become one, and a text that is still too long is cut off with "…", with all of it under Details.
//! Provenance: original code.

use crate::params::Check;
use std::collections::HashSet;

/// So many sizes with the same question are one row.
const MANY: usize = 3;

/// With a large letter at its beginning.
pub fn large(text: &str) -> String {
    let mut all = text.chars();
    all.next()
        .map_or(String::new(), |c| c.to_uppercase().chain(all).collect())
}

/// Cuts behind each of these signs that a space follows, and `next` allows it. Never inside of a text of the drawing.
fn cut_at(text: &str, signs: &[char], next: fn(char) -> bool) -> Vec<String> {
    let all: Vec<char> = text.chars().collect();
    let (mut out, mut from, mut quoted) = (Vec::new(), 0, false);
    for (i, c) in all.iter().enumerate() {
        quoted ^= *c == '"';
        let ends = all.get(i + 1) == Some(&' ') && all.get(i + 2).is_some_and(|c| next(*c));
        if signs.contains(c) && ends && !quoted {
            out.push(all[from..=i].iter().collect());
            from = i + 2;
        }
    }
    out.push(all[from.min(all.len())..].iter().collect());
    out
}

/// `On the sheet are 2: view 1 at the left` is what is there, and the first one of them.
fn views_apart(text: &str) -> Vec<String> {
    match text.split_once(": view ") {
        Some((what, first)) => vec![what.into(), format!("view {first}")],
        None => vec![text.into()],
    }
}

/// The sentences of a text, and of one that is longer than a row the parts between its semicolons.
pub fn thoughts(text: &str, most: usize) -> Vec<String> {
    let begins = |c: char| c.is_uppercase() || c.is_ascii_digit() || c == '"';
    let mut out = Vec::new();
    for one in cut_at(text, &['.', '?', '!'], begins) {
        if one.chars().count() <= most {
            out.push(one);
        } else {
            let parts = cut_at(&one, &[';'], |_| true);
            out.extend(parts.iter().flat_map(|t| views_apart(t)));
        }
    }
    let bare = out.iter().map(|t| large(t.trim_matches([' ', '.', ';'])));
    bare.filter(|t| !t.is_empty()).collect()
}

/// The same with these words before the first one, when there is room for them.
pub fn behind_words(words: &str, text: &str, most: usize) -> Vec<String> {
    let mut out = thoughts(text, most);
    if let Some(first) = out.first_mut() {
        let whole = format!("{words}{first}");
        if whole.chars().count() <= most {
            *first = whole;
        }
    }
    out
}

/// A row of at most so many letters. What is longer is cut off with "…", between two words where that is possible: a text of the
/// drawing in it when there is one, so that what is said about it stays.
fn cut(text: &str, most: usize) -> String {
    let all: Vec<char> = text.chars().collect();
    if all.len() <= most {
        return text.into();
    }
    let marks = [
        all.iter().position(|c| *c == '"'),
        all.iter().rposition(|c| *c == '"'),
    ];
    if let [Some(from), Some(to)] = marks {
        let around = from + 1 + all.len() - to;
        if to > from && around <= most / 2 + 8 && from + 1 < to {
            let [before, its, after] = [&all[..=from], &all[from + 1..to], &all[to..]];
            let its: String = its.iter().collect();
            let its = cut(&its, most - around);
            return [String::from_iter(before), its, String::from_iter(after)].concat();
        }
    }
    let room = most - 2;
    let space = all[..=room].iter().rposition(|c| *c == ' ');
    let at = space.filter(|i| *i > room / 2).unwrap_or(room);
    let row: String = all[..at].iter().collect();
    format!("{row} \u{2026}")
}

/// In pieces of at most so many letters, between two parts of a list or two words where that is possible.
pub fn pieces(text: &str, most: usize) -> Vec<String> {
    let mut rest: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    while rest.len() > most {
        let part = &rest[..most];
        let at = part.windows(2).rposition(|w| w == [',', ' ']);
        let at = at.or_else(|| part.iter().rposition(|c| *c == ' '));
        let next = rest.split_off(at.map_or(most, |i| i + 1));
        out.push(String::from_iter(&rest).trim().to_string());
        rest = next;
    }
    out.push(String::from_iter(&rest).trim().to_string());
    out
}

/// The same, cut at another place when that row is there already: SolidCraft makes one row with a number of two that are equal, and
/// two long notes that only begin alike are not the same.
pub fn row(
    text: &str,
    most: usize,
    severity: &'static str,
    there: &mut HashSet<(&'static str, String)>,
) -> String {
    let mut out = cut(text, most);
    if out != text {
        let mut others = (most / 2..=most).rev().map(|most| cut(text, most));
        let is_new = |r: &String| !there.contains(&(severity, r.clone()));
        out = others.find(is_new).unwrap_or(out);
    }
    there.insert((severity, out.clone()));
    out
}

/// Each size once: a person looks up 25 equal ones as one.
pub fn listed(all: impl Iterator<Item = String>) -> String {
    let mut out: Vec<(String, usize)> = Vec::new();
    for size in all {
        match out.iter_mut().find(|(s, _)| *s == size) {
            Some((_, n)) => *n += 1,
            None => out.push((size, 1)),
        }
    }
    let one = |(size, n): (String, usize)| match n {
        1 => size,
        n => format!("{size} ({n} times)"),
    };
    out.into_iter().map(one).collect::<Vec<_>>().join(", ")
}

/// The rows about the doubtful sizes, and what stands behind each. Many with one question are one row, and behind it stands which
/// ones they are.
pub fn asked(checks: &[Check], most: usize) -> Vec<[String; 2]> {
    let mut groups: Vec<(&str, Vec<&Check>)> = Vec::new();
    for c in checks {
        match groups.iter_mut().find(|(ask, _)| *ask == c.ask) {
            Some((_, all)) => all.push(c),
            None => groups.push((&c.ask, vec![c])),
        }
    }
    let mut out = Vec::new();
    for (ask, all) in groups {
        if all.len() < MANY {
            let one = |c: &&Check| {
                [
                    c.row(),
                    format!("In Parameters it is {}. {}", c.name, c.whole),
                ]
            };
            out.extend(all.iter().map(one));
            continue;
        }
        let sizes = listed(all.iter().map(|c| c.size.clone()));
        let named = format!("Check {sizes}: {ask}");
        let row = if named.chars().count() <= most {
            named
        } else {
            format!("Check {} sizes: {ask}", all.len())
        };
        let names = all.iter().map(|c| format!("{} ({})", c.name, c.size));
        let names: Vec<String> = names.collect();
        // One reason for all stands here too. Else there are too many to read, and each is in the comment of its size.
        let whole = &all[0].whole;
        let why = if all.iter().all(|c| c.whole == *whole) {
            whole
        } else {
            "The comment of each one there has its reason."
        };
        let more = format!("In Parameters they are {}. {why}", names.join(", "));
        out.push([row, more]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sentence_is_a_row() {
        let text =
            "one view has a step. The view from the right. The edge says 10.5 mm: leave it empty";
        let is = [
            "One view has a step",
            "The view from the right",
            "The edge says 10.5 mm: leave it empty",
        ];
        assert_eq!(thoughts(text, 68), is);
        // A text of the drawing is not taken apart, and a long sentence is, at its semicolons.
        let quoted = "on the drawing stands \"NOTE 1. DRILL THRU. SEE B\"";
        assert_eq!(thoughts(quoted, 68).len(), 1);
        let long = "for mm: numbers are written as mm are (\"1,5\"); tolerances are those of mm; the scale fits";
        let is = [
            "For mm: numbers are written as mm are (\"1,5\")",
            "Tolerances are those of mm",
            "The scale fits",
        ];
        assert_eq!(thoughts(long, 68), is);
        let wide = "all lines of this sheet are equally wide; a line of a size can be taken for an edge; <12> in the front view";
        assert_eq!(thoughts(wide, 68).len(), 3);
        assert!(thoughts("", 68).is_empty());
        let rows = behind_words("Look here: ", "a step. It is there", 68);
        assert_eq!(rows, ["Look here: A step", "It is there"]);
    }

    #[test]
    fn a_long_text_is_one_row_and_two_that_begin_alike_are_two() {
        let begin = "ALL SURFACES OF THIS PART ARE TO BE CLEANED AND PAINTED BY THE SHOP IN";
        let mut there = HashSet::new();
        let ends = ["RED", "BLUE", "A COLOR THAT THE CUSTOMER SAYS"];
        let rows = ends.map(|end| row(&format!("{begin} {end}"), 68, "info", &mut there));
        assert!(rows.iter().all(|r| r.chars().count() <= 68), "{rows:?}");
        assert!(rows.iter().all(|r| r.ends_with(" \u{2026}")), "{rows:?}");
        assert_eq!(there.len(), 3, "{rows:?}");
        // One that is there twice as a whole is counted by SolidCraft, and that is right.
        for _ in 0..2 {
            assert_eq!(row("short", 68, "info", &mut there), "short");
        }
        assert_eq!(cut(&"x".repeat(200), 68).chars().count(), 68);
        // What is said about a text stays.
        let asks = format!("The text \"{begin}\": is it a size?");
        let short = cut(&asks, 68);
        assert!(short.ends_with(" \u{2026}\": is it a size?"), "{short}");
        assert!(short.chars().count() <= 68, "{short}");
    }

    #[test]
    fn many_sizes_with_one_question_are_one_row_with_their_count() {
        let check = |n: usize, ask: &str| Check {
            size: format!("{n}.25 mm"),
            name: format!("hole_{n}"),
            ask: ask.into(),
            whole: "Nobody knows.".into(),
        };
        let measured = "measured from the upper edge of the front view";
        let mut all: Vec<Check> = (0..25).map(|n| check(n, measured)).collect();
        all.push(check(30, "is it in the middle?"));
        let rows = asked(&all, 68);
        assert_eq!(rows.len(), 2, "{rows:#?}");
        assert_eq!(rows[0][0], format!("Check 25 sizes: {measured}"));
        assert!((0..25).all(|n| rows[0][1].contains(&format!("hole_{n} ({n}.25 mm)"))));
        assert!(rows[0][1].ends_with(" Nobody knows."));
        assert_eq!(rows[1][0], "Check 30.25 mm: is it in the middle?");
        all[3].whole = "Somebody knows.".into();
        assert!(asked(&all, 68)[0][1].ends_with("has its reason."));
        // A few that fit into the row are named in it.
        let few: Vec<Check> = (1..4).map(|n| check(n, "does it go through?")).collect();
        let row = "Check 1.25 mm, 2.25 mm, 3.25 mm: does it go through?";
        assert_eq!(asked(&few, 68)[0][0], row);
    }

    #[test]
    fn equal_sizes_stand_in_a_list_once() {
        let all = ["20 mm", "\u{d8}4 mm", "20 mm"].map(String::from);
        assert_eq!(listed(all.into_iter()), "20 mm (2 times), \u{d8}4 mm");
    }
}
