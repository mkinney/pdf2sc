//! Other ways to write the note of a thread, put into the usual one (#372): UNC2B is UNC-2B, (H3 TAP) names the tap that cuts it, and
//! THRU (x2) is THRU (2X).
//! The parameter keeps the note as the drawing has it, so the limit number stands in its comment.
//! Provenance: original code; the series and the classes 1 to 3, A outside and B inside:
//! https://en.wikipedia.org/wiki/Unified_Thread_Standard.

use super::counts::{is_count, is_places};
use super::thread_table::{INCH, METRIC};

/// The letters of a series that a class can stand right behind.
const SERIES: [&str; 7] = ["UNC", "UNF", "UNEF", "UNS", "UN", "NC", "NF"];

/// `2B`: a class of the inch threads that exists.
pub fn is_inch_class(word: &str) -> bool {
    matches!(word, "1A" | "2A" | "3A" | "1B" | "2B" | "3B")
}

/// `UNC2B` as its two words. Only the class of a hole: `UNC2A` is a screw, and stays a word that asks.
fn parted(word: &str) -> Option<[&str; 2]> {
    let at = word.find(|c: char| c.is_ascii_digit())?;
    let (series, class) = word.split_at(at);
    let is_series = SERIES.contains(&series.to_uppercase().as_str());
    let up = class.to_uppercase();
    (is_series && is_inch_class(&up) && up.ends_with('B')).then_some([series, class])
}

/// `H3 TAP`: the limit number of a tap. It changes no shape.
fn is_limit(inside: &str) -> bool {
    let up = inside.trim().to_uppercase();
    let number = up.strip_prefix('H').and_then(|n| n.strip_suffix(" TAP"));
    number.is_some_and(|n| (1..=2).contains(&n.len()) && n.chars().all(|c| c.is_ascii_digit()))
}

/// `(x2)` at the end of a note: what stands before it, and the number.
fn behind(note: &str) -> Option<(&str, &str)> {
    let (before, inside) = note.trim_end().strip_suffix(')')?.rsplit_once('(')?;
    let count = inside.trim().strip_prefix(['X', 'x', '\u{d7}'])?;
    let count = count.trim_start();
    is_count(count).then_some((before.trim_end(), count))
}

/// Whether such a number says how many. That of `M12 (x2)` and `M12 TAP (x2)` can be the pitch: so only behind a word that no pitch
/// follows, or when a pitch that a thread of this size has stands there already. As in reader/src/sizes/other_words.rs; a test of the
/// importer (pitches_tests.rs) holds the two against each other.
fn is_sure(before: &str) -> bool {
    let last = before.split_whitespace().last().unwrap_or_default();
    let last = last.trim_end_matches('.').to_uppercase();
    let ends = ["THRU", "THROUGH", "ALL", "DEEP", "DP", "HOLE", "HOLES"];
    ends.contains(&last.as_str()) || has_pitch(before)
}

/// `THRU (x2)` as `THRU (2X)`: how many, in brackets at the end.
pub fn count_first(note: &str) -> String {
    match behind(note).filter(|(before, _)| is_sure(before)) {
        Some((before, count)) => format!("{before} ({count}X)"),
        None => note.into(),
    }
}

/// A number at the start, with a point for its comma, and what stands behind it.
fn decimal(text: &str) -> (String, &str) {
    let own = |(i, c): (usize, char)| {
        digit(c) || matches!(c, '.' | ',') && text[i + 1..].starts_with(digit)
    };
    let end = text.char_indices().find(|its| !own(*its));
    let (number, rest) = text.split_at(end.map_or(text.len(), |(i, _)| i));
    (number.replace(',', "."), rest)
}

/// Whether what stands behind a number leaves it a pitch: it is no length, no fraction and does not say how many.
fn leaves_a_pitch(rest: &str) -> bool {
    let word = rest.trim_start();
    let end = word.find(|c: char| !c.is_ascii_alphabetic());
    let word = &word[..end.unwrap_or(word.len())];
    let long = ["MM", "DEEP", "DP", "DEPTH", "TIEF", "LG", "LONG"];
    !rest.starts_with(['/', '"']) && !long.contains(&word) && !is_places(word)
}

fn digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Whether no word and no number goes on into this place.
fn begins(up: &str, at: usize) -> bool {
    !up[..at].ends_with(|c: char| c.is_alphanumeric() || ".,/".contains(c))
}

/// The first metric thread of a note in capital letters: its size, and the number behind a cross right after it with what follows.
fn metric(up: &str) -> Option<(String, Option<(String, &str)>)> {
    let mut all = up.match_indices('M').map(|(i, _)| i);
    let at = all.find(|i| begins(up, *i) && up[i + 1..].starts_with(digit))?;
    let (size, rest) = decimal(&up[at + 1..]);
    let cross = rest.trim_start().strip_prefix('X');
    Some((size, cross.map(|more| decimal(more.trim_start()))))
}

/// `x1` of `M8 \u{21a7}12 (x1)` once the depth is taken out: it stands right behind the size and looks like a pitch, and in the `note` it did
/// not. It can be how many as well, so nobody can say it.
pub fn moved_cross(note: &str, without_depth: &str) -> Option<String> {
    let own = |text: &str| {
        let up = text.to_uppercase().replace('\u{d7}', "X");
        metric(&up).and_then(|(_, cross)| Some(cross?.0))
    };
    let number = own(without_depth).filter(|n| !n.is_empty())?;
    (own(note).as_ref() != Some(&number)).then(|| format!("x{number}"))
}

/// Whether the note names a thread with a pitch that the table has for this size: `M6x1`, `1/4-20`. `M10-6H` has a class behind it, and
/// `M10x20` a depth or a length.
fn has_pitch(note: &str) -> bool {
    let up = note.to_uppercase().replace('\u{d7}', "X");
    if let Some((size, cross)) = metric(&up) {
        let Some((pitch, rest)) = cross else {
            return false;
        };
        let own = size.parse::<f64>().ok().zip(pitch.parse::<f64>().ok());
        // M8x1x20 has its pitch, and M14x2X says how many.
        let free = match rest.trim_start().strip_prefix('X') {
            Some(more) => more.trim_start().starts_with(|c| digit(c) || c == '.'),
            None => !rest.starts_with(|c: char| c.is_alphabetic()) && leaves_a_pitch(rest),
        };
        return free && METRIC.iter().any(|(d, p, ..)| own == Some((*d, *p)));
    }
    up.match_indices('-').any(|(i, _)| {
        let before = up[..i].trim_end();
        let before = before.strip_suffix('"').unwrap_or(before);
        let start = before.trim_end_matches(|c| digit(c) || c == '/').len();
        let (threads, rest) = decimal(up[i + 1..].trim_start());
        let free = !rest.trim_start().starts_with('X') && leaves_a_pitch(rest);
        let mut table = INCH.iter();
        let mut is = |size: &str| table.any(|(s, t, ..)| *s == size && *t == threads);
        begins(&up, start) && free && is(&before[start..])
    })
}

/// The note without what changes no shape, and with a class that stands alone.
pub fn usual(note: &str) -> String {
    let out = count_first(&without_limit(note));
    let one = |word: &str| parted(word).map_or(word.to_string(), |two| two.join(" "));
    out.split(' ').map(one).collect::<Vec<_>>().join(" ")
}

/// The note without the limit number of its tap.
pub fn without_limit(note: &str) -> String {
    let mut out = String::new();
    let mut rest = note;
    while let Some((before, more)) = rest.split_once('(') {
        out += before;
        match more.split_once(')') {
            Some((inside, behind)) if is_limit(inside) => rest = behind,
            _ => {
                out.push('(');
                rest = more;
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::super::counts::counts;
    use super::super::threads::{Thread, thread};
    use super::usual;
    use crate::file::Unit;

    #[test]
    fn only_what_is_known_is_put_into_the_usual_way() {
        for (note, same) in [
            ("1/4-20 UNC2B THRU", "1/4-20 UNC 2B THRU"),
            ("M6 (H3 TAP) THRU", "M6  THRU"),
            ("1/4-20 UNC9B (H3 PIN)", "1/4-20 UNC9B (H3 PIN)"),
            ("M6 (THRU) (H12 TAP)", "M6 (THRU) "),
            ("M6 (", "M6 ("),
            ("M6 tap thru (x2)", "M6 tap thru (2X)"),
            ("M6x1 (\u{d7}2)", "M6x1 (2X)"),
            ("1/4-20 (H3 TAP) (x2)", "1/4-20 (2X)"),
            // It can be the pitch, or it is not all in brackets at the end.
            ("M12 (x2)", "M12 (x2)"),
            ("M12 TAP (x2)", "M12 TAP (x2)"),
            ("M12 THRU (x1.5)", "M12 THRU (x1.5)"),
            // A class, a depth, a length and a grade are no pitch.
            ("M10X1.5-6H (x2)", "M10X1.5-6H (2X)"),
            ("M10x1,5-6H (x2)", "M10x1,5-6H (2X)"),
            ("M10-6H (x1)", "M10-6H (x1)"),
            ("M14-6H (x2)", "M14-6H (x2)"),
            ("M10-6g (x1)", "M10-6g (x1)"),
            ("M10-4H5H LH (x1)", "M10-4H5H LH (x1)"),
            ("M10x20 (x1)", "M10x20 (x1)"),
            ("M10x12,5 (x1)", "M10x12,5 (x1)"),
            ("M14x2 LG (x1)", "M14x2 LG (x1)"),
            ("M10-8.8 (x1)", "M10-8.8 (x1)"),
            ("M6 THRU (x2) B", "M6 THRU (x2) B"),
        ] {
            assert_eq!(usual(note), same);
        }
    }

    #[test]
    fn the_same_thread_comes_out() {
        let same = thread("1/4-20 UNC-2B THRU", Unit::Inch);
        assert!(matches!(same, Thread::Hole(_)));
        for note in [
            "1/4-20 THRU",
            "1/4-20 UNC2B THRU",
            "1/4-20 UNC-2B (H3 TAP) THRU",
            "1/4-20 Tapped Hole THRU",
        ] {
            assert_eq!(thread(note, Unit::Inch), same, "{note}");
        }
        // How many, before or behind it, and TAP and THRU in either order.
        let same = thread("2X M6X1 THRU", Unit::Mm);
        assert!(matches!(&same, Thread::Hole(tap) if tap.through));
        for note in [
            "TAP THRU M6 (2 places)",
            "M6 tap thru (x2)",
            "M6X1 THRU (x2)",
        ] {
            assert_eq!(thread(note, Unit::Mm), same, "{note}");
            assert_eq!(counts(note), [2], "{note}");
        }
        // A pitch right behind the size stays one, and so does how many behind the depth.
        for note in [
            "M8x1 \u{21a7}12",
            "M8 \u{d7} 1 \u{21a7}12 (2X)",
            "M8x1 \u{21a7}12 (x2)",
        ] {
            let its = thread(note, Unit::Mm);
            let is = matches!(&its, Thread::Hole(tap) if tap.name == "M8x1" && tap.deep.is_some());
            assert!(is, "{note}: {its:?}");
        }
        // The class of a screw glued on, one that does not exist, glued or not, and another word in brackets.
        for note in [
            "1/4-20 UNC2A",
            "1/4-20 UNC9B THRU",
            "1/4-20 UNC-9B THRU",
            "M6 (H3 PIN)",
            // A blind hole, and nobody says how deep. With a depth it is a question too.
            "M6 BOTTOM TAP",
            "BOTTOM TAP M6",
            "M6 BOTTOM TAP 12 DEEP",
            // A pitch or how many, behind a depth.
            "M8 \u{21a7}12 (x1)",
            "M14 \u{21a7}12 (x2)",
            "M8 \u{21a7}12 x1",
            "M8 \u{21a7}12 (x1) LH",
            "M8 x 12 DEEP x 1",
        ] {
            let its = thread(note, Unit::Inch);
            assert!(matches!(its, Thread::Open(..)), "{note}: {its:?}");
        }
    }
}
