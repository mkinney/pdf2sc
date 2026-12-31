//! A hole and its counterbore or countersink in one line of text, as people write it at home: Ø5 THRU ⌴Ø9 ↧6, or
//! Ø.19 THRU C'BORE Ø.38 X .25 DEEP (#301). A drawing by the book has them in two lines, and all that follows reads two lines:
//! so the line is taken apart here, the second part as if it stood below the first.
//! Provenance: original code; the rule is docs/decisions/301-plain-parts.md.

use super::letters::tidy;
use super::measure::NUMBER;
use super::pattern::patterns;
use super::run::Run;
use super::synonyms::{BORE, SINK};

patterns! {
    /// Where the second part begins: at its sign, at its word, or at the number before its word.
    SECOND = any_case(r#"(?<s>[⌴⌵]) ?|(?:(?:Ø ?)?(?<d>{NUMBER}(?: ?(?:MM|IN|INCH|"))?)(?: ?DIA\b\.?)? ?)?(?:(?<b>{BORE})|{SINK})\b[ ,:]*"#);
    /// The hole and the word, when the diameter behind it is a text of its own.
    TORN = any_case(r"\d.* (?:{BORE}|{SINK})[ :]*$");
    WIDE = new(r"^Ø ?[\d.,]");
}

/// Letters: so near to each other two texts of one row are one note.
const NEAR: f64 = 0.8;

/// Some programs write a sign such as Ø as lines, so what stands before it and behind it are two texts (#379). `Ø6 THRU CSK` and
/// `Ø12 X 90°` on one row are one note again.
fn joined(runs: &mut Vec<Run>) {
    let is_plain = |r: &Run| r.limits.is_none() && r.pair.is_none() && r.frame.is_none();
    let is_same = |a: f64, b: f64, size: f64| (a - b).abs() < 0.1 * size;
    let torn: Vec<String> = runs
        .iter()
        .filter(|r| is_plain(r) && TORN.is(&r.text))
        .map(|r| r.text.clone())
        .collect();
    for text in torn {
        let Some(i) = runs.iter().position(|r| is_plain(r) && r.text == text) else {
            continue;
        };
        let r = &runs[i];
        let follows = |o: &Run| {
            let row = is_same(o.y, r.y, r.size) && is_same(o.size, r.size, r.size);
            let turned = (o.along[0] - r.along[0]).abs() + (o.along[1] - r.along[1]).abs();
            row && turned < 0.01 && (o.x0 - r.x1).abs() < NEAR * r.size && WIDE.is(&o.text)
        };
        let Some(j) = runs.iter().position(|o| is_plain(o) && follows(o)) else {
            continue;
        };
        let behind = runs[j].clone();
        let r = &mut runs[i];
        r.text = format!("{} {}", r.text, behind.text);
        r.x1 = behind.x1;
        r.from.extend(behind.from);
        r.pieces.clear();
        runs.remove(j);
    }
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
    let bore = match second.named("d") {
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
    let hole = second.before();
    let hole = hole.trim_end_matches([' ', ',', ';']);
    // 4X ⌴Ø9 begins with its sign: nothing stands before it but how many there are. And three bare numbers in one line,
    // 5 DRILL 9 CBORE 6 DEEP, stay a question (tests/meaning/forms.txt): the first part says by Ø or THRU that it is the hole.
    let is_hole = hole.contains('Ø') || hole.to_uppercase().contains("THRU");
    (has_digit(hole) && has_digit(&bore) && is_hole)
        .then(|| [hole.to_string(), bore.trim().to_string()])
}

/// Each such run as two. The new ones come last, so the numbers of the others stay.
pub fn apart(runs: &mut Vec<Run>) {
    joined(runs);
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
        ] {
            assert_eq!(parts(text), None, "{text}");
        }
    }

    #[test]
    fn a_note_that_a_drawn_sign_tears_is_one_note() {
        let at = |text: &str, x0: f64, x1: f64, y: f64| Run {
            x0,
            x1,
            y,
            size: 10.0,
            ..Run::plain(text)
        };
        let said = |runs: &[Run]| -> Vec<String> { runs.iter().map(|r| r.text.clone()).collect() };
        let mut runs = vec![
            at("Ø6 THRU CSK", 0.0, 60.0, 0.0),
            at("Ø12 X 90°", 61.0, 100.0, 0.0),
        ];
        apart(&mut runs);
        assert_eq!(said(&runs), ["Ø6 THRU", "⌵Ø12 X 90°"]);
        // On another row, far away, or without the word they are two notes.
        for (first, x, y) in [
            ("Ø6 THRU CSK", 61.0, 12.0),
            ("Ø6 THRU CSK", 90.0, 0.0),
            ("Ø6 THRU", 61.0, 0.0),
        ] {
            let mut runs = vec![at(first, 0.0, 60.0, 0.0), at("Ø12 X 90°", x, x + 40.0, y)];
            apart(&mut runs);
            assert_eq!(said(&runs), [first, "Ø12 X 90°"]);
        }
    }
}
