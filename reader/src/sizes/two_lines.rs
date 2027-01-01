//! A hole and its counterbore or countersink in one line of text, as people write it at home: Ø5 THRU ⌴Ø9 ↧6, or
//! Ø.19 THRU C'BORE Ø.38 X .25 DEEP (#301). A drawing by the book has them in two lines, and all that follows reads two lines:
//! so the line is taken apart here, the second part as if it stood below the first.
//! Provenance: original code; the rule is docs/decisions/301-plain-parts.md.

use super::languages::translate;
use super::letters::tidy;
use super::measure::NUMBER;
use super::pattern::patterns;
use super::run::Run;
use super::synonyms::{BORE, SINK};
use super::value::value;

patterns! {
    /// Where the second part begins: at its sign, at its word, or at the number before its word.
    /// The number can have the one of the other unit behind it, .55 [14] C'BORE (#418).
    SECOND = any_case(r#"(?<s>[⌴⌵]) ?|(?:(?:Ø ?)?(?<d>{NUMBER}(?: ?(?:MM|IN|INCH|"))?{OTHER})(?: ?DIA\b\.?)? ?)?(?:(?<b>{BORE})|(?<k>{SINK}))\b[ ,:]*"#);
    /// Behind the word: a size of its own, also with its angle first. Not a depth, and no number that can be one.
    ITS_OWN = any_case(r"^(?:{NUMBER} ?(?:°|DEG\b\.?) ?(?:(?:[X×]|TO\b) ?)?)?(?:Ø ?{NUMBER}|{NUMBER}{OTHER}(?: ?DIA\b|(?: ?[X×,] ?| ){NUMBER}{OTHER} ?(?:°|DEEP|DEPTH|DP\b)| ?↧))");
    FIRST = new(r"{NUMBER}");
    /// A bare number behind the word.
    BARE = any_case(r"^({NUMBER})(?![\d.,/⁄]){OTHER}(?! ?[\[(]| ?(?:°|DEG\b|DEEP|DEPTH|DP\b))");
}

/// A number in brackets behind another one. A whole one in round brackets can be a count.
const OTHER: &str =
    r#"(?: ?(?:\[[\d.,/ ]+(?:MM|INCH|IN|")?\]|\(\d*[.,]\d+ ?(?:MM|INCH|IN|")?\)))?"#;

/// Is the number `wide` before the word the hole, since the word has a size of its own behind it: Ø.201 [5.11] CSK Ø.385 [9.78] X 82°?
/// Only with a second number in brackets: without one, Ø.201 CSK Ø.385 X 82° stays the question that it was. A bare number behind the
/// word is its size too, when it is the larger one: a depth is less.
fn is_of_hole(wide: &str, after: &str) -> bool {
    let of = |t: &str| value(&FIRST.find(t)?.all()).ok();
    let bare = || of(&BARE.find(after)?.group(1)?).zip(of(wide));
    let is_larger = || bare().is_some_and(|(behind, before)| behind > before);
    wide.contains(['[', '(']) && (ITS_OWN.is(after) || is_larger())
}

/// How far the second line stands below the first, in heights of its letters.
const BELOW: f64 = 1.25;

/// The two parts, when the text has the sign or the word of a counterbore or countersink behind the size of a hole. The second
/// one begins with its sign, as a line of its own does.
fn parts(text: &str) -> Option<[String; 2]> {
    let said = tidy(text);
    let second = SECOND.find(&said)?;
    let is_bore = second.named("b").is_some() || second.named("s").is_some_and(|s| s == "⌴");
    let sign = if is_bore { '⌴' } else { '⌵' };
    let wide = second.named("d");
    let word = ["b", "k"].into_iter().find_map(|n| second.span_of(n));
    // Then the first part goes up to the word.
    let up_to = word.filter(|_| {
        let wide = wide.as_deref();
        wide.is_some_and(|wide| is_of_hole(wide, &second.after()))
    });
    let bore = match wide.filter(|_| up_to.is_none()) {
        // 9 CBORE 6 DEEP: the depth comes behind an X, as in ⌴Ø9 X 6 DEEP.
        Some(wide)
            if second
                .after()
                .starts_with(|c: char| c.is_ascii_digit() || c == '.') =>
        {
            format!("{sign}Ø{wide} X {}", second.after())
        }
        Some(wide) => format!("{sign}Ø{wide} {}", second.after()),
        None => format!("{sign}{}", second.after()),
    };
    let has_digit = |t: &str| t.contains(|c: char| c.is_ascii_digit());
    let hole = up_to.map_or_else(
        || second.before(),
        |(word, _)| said.chars().take(word).collect(),
    );
    let hole = hole.trim_end_matches([' ', ',', ';']);
    // 4X ⌴Ø9 begins with its sign: nothing stands before it but how many there are. And three bare numbers in one line,
    // 5 DRILL 9 CBORE 6 DEEP, stay a question (tests/meaning/forms.txt): the first part says by Ø or THRU that it is the hole.
    let is_hole = hole.contains('Ø') || hole.to_uppercase().contains("THRU");
    (has_digit(hole) && has_digit(&bore) && is_hole)
        .then(|| [hole.to_string(), bore.trim().to_string()])
}

/// Each such run as two. The new ones come last, so the numbers of the others stay. Words of other languages come first, since
/// they can name the counterbore.
pub fn apart(runs: &mut Vec<Run>) {
    translate(runs);
    for i in 0..runs.len() {
        let r = &runs[i];
        let is_plain = r.limits.is_none() && r.pair.is_none() && r.frame.is_none();
        let Some([hole, bore]) = parts(&r.text).filter(|_| is_plain && r.size > 0.0) else {
            continue;
        };
        let down = BELOW * r.size;
        let share = bore.chars().count() as f64 / r.text.chars().count().max(1) as f64;
        let below = Run {
            text: bore,
            x1: r.x0 + (r.x1 - r.x0) * share.min(1.0),
            y: r.y - down,
            low: r.low - down,
            high: r.high - down,
            pieces: Vec::new(),
            ..r.clone()
        };
        runs[i].text = hole;
        runs[i].pieces.clear();
        runs[i].x1 -= (runs[i].x1 - runs[i].x0) * share.min(0.9);
        runs.push(below);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_and_its_counterbore_in_one_line_are_two_lines() {
        for (text, hole, bore) in [
            ("Ø5 THRU ⌴Ø9 ↧6", "Ø5 THRU", "⌴Ø9 ↧6"),
            ("2X Ø5 THRU ⌴Ø9 ↧6", "2X Ø5 THRU", "⌴Ø9 ↧6"),
            (
                "Ø.1875 THRU C'BORE Ø.375 X .250 DEEP",
                "Ø.1875 THRU",
                "⌴Ø.375 X .250 DEEP",
            ),
            (
                "0.1875\" DRILL THRU, 0.375\" CBORE 0.25\" DEEP",
                "0.1875\" DRILL THRU",
                "⌴Ø0.375\" X 0.25\" DEEP",
            ),
            (
                "5 DRILL THRU, 9 CBORE 6 DEEP",
                "5 DRILL THRU",
                "⌴Ø9 X 6 DEEP",
            ),
            ("Ø6 THRU CSK Ø12 X 90°", "Ø6 THRU", "⌵Ø12 X 90°"),
            (
                "Ø.35[9] THRU Ø.55[14] C'BORE X .24[6] DEEP",
                "Ø.35[9] THRU",
                "⌴Ø.55[14] X .24[6] DEEP",
            ),
            (
                "Ø9 (.354) THRU 14 (.551) CBORE",
                "Ø9 (.354) THRU",
                "⌴Ø14 (.551)",
            ),
            // The word has a size of its own behind it: the number before it is the hole.
            (
                "Ø.201 [5.11] CSK Ø.385 [9.78] X 82°",
                "Ø.201 [5.11]",
                "⌵Ø.385 [9.78] X 82°",
            ),
            (
                "4X Ø.201 [5.11] CSK .385 [9.78] X 82°",
                "4X Ø.201 [5.11]",
                "⌵.385 [9.78] X 82°",
            ),
            (
                "Ø.201 [5.11] CSK 82° X Ø.385 [9.78]",
                "Ø.201 [5.11]",
                "⌵82° X Ø.385 [9.78]",
            ),
            (
                "Ø.257 [6.53] C'BORE Ø.4375 [11.11] X .25 [6.35] DEEP",
                "Ø.257 [6.53]",
                "⌴Ø.4375 [11.11] X .25 [6.35] DEEP",
            ),
            (
                "Ø.257 [6.53] C'BORE .4375 [11.11] X .25 [6.35] DEEP",
                "Ø.257 [6.53]",
                "⌴.4375 [11.11] X .25 [6.35] DEEP",
            ),
            (
                "Ø.257 [6.53] C'BORE .4375 [11.11]",
                "Ø.257 [6.53]",
                "⌴.4375 [11.11]",
            ),
            // It has none: a depth or an angle is no diameter.
            (
                "Ø9 [.354] Ø14 [.551] C'BORE X 6 [.236] DEEP",
                "Ø9 [.354]",
                "⌴Ø14 [.551] X 6 [.236] DEEP",
            ),
            (
                "Ø9 [.354] Ø18 [.709] CSK X 90°",
                "Ø9 [.354]",
                "⌵Ø18 [.709] X 90°",
            ),
        ] {
            let got = parts(text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(got, [hole, bore], "{text}");
        }
        for text in [
            "⌴Ø9 ↧6",
            "4X ⌴Ø9",
            "Ø5 THRU",
            "SEE NOTE 4 ⌴",
            "5 DRILL 9 CBORE 6 DEEP",
            "Ø14 [.551] C'BORE X 6 [.236] DEEP",
            "Ø14 [.551] C'BORE 6 [.236] DEEP",
            "Ø14 [.551] C'BORE 6 [.236]",
            "Ø14 C'BORE 6",
            // Without a second number it is a question, as before.
            "Ø.201 CSK Ø.385 X 82°",
            "Ø18 [.709] CSK 90°",
        ] {
            assert_eq!(parts(text), None, "{text}");
        }
    }
}
