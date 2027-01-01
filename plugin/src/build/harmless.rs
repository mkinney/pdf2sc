//! Whether a text of the sheet is of a kind that can not concern a hole: the title block, the scale, the unit, tolerances, the
//! material, the finish, the edges, the number of a note. Each word of it has to be known here: one that is not costs a question,
//! and a wrong guess would cost a wrong part. So a word that can count, narrow, exclude or place something (ONE, ONLY, NOT, EXCEPT,
//! SIDE, PLACES) or that names a hole never comes into these lists.
//! Provenance: original code; the words are those of the drawings in tests/ and of the lists in `reader/src/sizes`.

use crate::file::TitleBlock;

/// The whole text.
const ALONE: &str = "|NOTE|NOTES|TITLE|NAME|PART NAME|PART NO|PART NUMBER|DWG NO|DRAWING NO|DRAWING NUMBER|ITEM|QTY|QUANTITY\
    |DESCRIPTION|REVISIONS|DATE|DRAWN|DRAWN BY|CHECKED|CHECKED BY|APPROVED|APPROVED BY|COMPANY|MM|INCH|INCHES|MILLIMETERS\
    |MILLIMETRES|NONE|THIRD ANGLE|FIRST ANGLE|NTS|NOT TO SCALE|DRAWING NOT TO SCALE|DO NOT SCALE|DO NOT SCALE DRAWING\
    |ARE BASIC|DO NOT SCALE THE DRAWING|DO NOT SCALE THIS DRAWING|FULL SIZE|FULL SCALE|HALF SIZE|HALF SCALE|";
/// What a text is about. Without one of these, words and numbers say nothing for sure: `8 MAX` can be a depth.
const TOPICS: &str = " TOLERANCE TOLERANCES TOL UNTOLERANCED NON-TOLERANCED DIMENSION DIMENSIONS DIMS UNITS ANGLES SCALE SHEET PAGE REV REVISION MATERIAL \
    WEIGHT FINISH ROUGHNESS ANODIZE ANODISE BREAK DEBURR BURR BURRS PROJECTION ISO ASME ANSI ";
/// What can stand beside a topic.
const BESIDE: &str = " ALL ARE IS IN TO OF AND OR PER THE MM INCH INCHES MILLIMETERS MILLIMETRES KG LB LBS UM RA SHARP EDGE EDGES \
    CORNERS REMOVE MAX MAXIMUM MIN MINIMUM GENERAL OVER DECIMAL DECIMALS FRACTIONS FRACTIONAL ANGULAR LINEAR DEG DEGREES SURFACE \
    DRAWING BASIC BSC SHALL BE INTERPRET THIRD FIRST ANGLE DIN Y14.5 Y14.5M X XX XXX XXXX M F MK FH MH FK A0 A1 A2 A3 A4 BLACK CLEAR STEEL \
    STAINLESS ALUMINUM ALUMINIUM BRASS ";

const SPECIFIED: [&str; 5] = ["SPECIFIED", "NOTED", "STATED", "SHOWN", "INDICATED"];

fn has(list: &str, word: &str) -> bool {
    list.contains(&format!(" {word} "))
}

/// In capital letters, its words with one blank between them, without the signs that stand between words.
fn plain(text: &str) -> Vec<String> {
    let upper = text.to_uppercase();
    let words = upper.split(|c: char| c.is_whitespace() || ",;:()|".contains(c));
    let words = words.map(|w| {
        // The point of `.01` is one of a number.
        let w = w.trim_end_matches('.');
        if is_number(w) {
            w
        } else {
            w.trim_start_matches('.')
        }
    });
    words.filter(|w| !w.is_empty()).map(String::from).collect()
}

fn is_number(word: &str) -> bool {
    let sign = |c: char| c.is_ascii_digit() || ".,/+-\u{b1}\u{b0}'\"%".contains(c);
    word.chars().all(sign) && word.contains(|c: char| c.is_ascii_digit())
}

/// Without the number of a note: `2. `, `3) `, or that number alone.
fn without_number(text: &str) -> &str {
    let text = text.trim();
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let is_short = (1..3).contains(&(text.len() - rest.len()));
    match rest.strip_prefix(['.', ')']) {
        Some(more) if is_short && (more.is_empty() || more.starts_with(' ')) => more.trim(),
        _ => text,
    }
}

/// What stands behind UNLESS OTHERWISE SPECIFIED. These words take nothing out: a hole with a depth keeps it anyway.
pub fn behind_unless(words: &[String]) -> Option<&[String]> {
    match words {
        [a, b, c, rest @ ..] if a == "UNLESS" && b == "OTHERWISE" => {
            SPECIFIED.contains(&c.as_str()).then_some(rest)
        }
        _ => None,
    }
}

/// `1:2`
fn is_ratio(text: &str) -> bool {
    let side = |s: &str| {
        let digits = |c: char| c.is_ascii_digit() || c == '.';
        s.chars().all(digits) && s.contains(|c: char| c.is_ascii_digit())
    };
    text.split_once(':')
        .is_some_and(|(a, b)| side(a.trim()) && side(b.trim()))
}

fn is_year(word: &str) -> bool {
    let century = word.starts_with("19") || word.starts_with("20");
    century && word.len() == 4 && word.chars().all(|c| c.is_ascii_digit())
}

/// `2026-12-24`, `24/12/2026`
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split(['-', '.', '/']).collect();
    let short = |p: &&&str| (1..3).contains(&p.len()) && p.chars().all(|c| c.is_ascii_digit());
    let years = parts.iter().filter(|p| is_year(p)).count();
    parts.len() == 3 && years == 1 && parts.iter().filter(short).count() == 2
}

/// SECTION A-A, VIEW B
fn is_caption(words: &[String]) -> bool {
    let is = |w: &str| ["SECTION", "VIEW", "DETAIL"].contains(&w);
    let letter = |w: &str| w.len() == 1 && w.chars().all(char::is_alphabetic);
    match words {
        [what, name] => is(what) && name.split('-').all(letter) && name.len() < 4,
        _ => false,
    }
}

/// DRAWN BY J. DOE, BY J. DOE 2026: only with the first letter of a name or with a year, as in `reader/src/sizes/idle.rs`. BY HAND
/// FILING says how something is made.
fn is_who(text: &str, words: &[String]) -> bool {
    let from = usize::from(
        words
            .first()
            .is_some_and(|w| ["DRAWN", "CHECKED", "APPROVED", "DESIGNED"].contains(&w.as_str())),
    );
    let [by, name @ ..] = &words[from..] else {
        return false;
    };
    let initial = name.first().is_some_and(|w| w.chars().count() == 1);
    let is_name = initial && name.len() == 2 && text.contains(". ");
    let dated = name.last().is_some_and(|w| is_year(w)) && (2..6).contains(&name.len());
    by == "BY" && (is_name || dated)
}

/// A text without a number that needs a topic, or with one, of which each word is known.
fn is_known(words: &[String]) -> bool {
    let (mut topic, mut off, mut number) = (false, false, false);
    for word in words {
        if is_number(word) {
            let is_off = word.starts_with('\u{b1}') || word.starts_with("+/-");
            off |= is_off;
            number |= !is_off;
            continue;
        }
        topic |= has(TOPICS, word);
        let known = |w: &str| has(TOPICS, w) || has(BESIDE, w) || is_number(w);
        if !known(word) && !word.split(['-', '/']).all(known) {
            return false;
        }
    }
    topic || off && !number
}

/// The value of a field of the title block, alone or behind its label.
fn without_field(words: &[String], title: &TitleBlock) -> Option<usize> {
    let fields = [
        &title.part_name,
        &title.drawing_number,
        &title.revision,
        &title.material,
        &title.scale,
    ];
    let values = fields.into_iter().flatten().map(|v| plain(v));
    let mut ends = values.filter(|v| !v.is_empty() && words.ends_with(v));
    ends.next().map(|v| words.len() - v.len())
}

pub fn is_harmless(text: &str, title: &TitleBlock) -> bool {
    let text = without_number(text);
    let all = plain(text);
    let is_label = |label: usize| label == 0 || is_known(&all[..label]);
    if without_field(&all, title).is_some_and(is_label) {
        return true;
    }
    let mut words = all.as_slice();
    if let [first, rest @ ..] = words
        && first == "NOTES"
    {
        words = rest;
    }
    words = behind_unless(words).unwrap_or(words);
    let whole = words.join(" ");
    // The names of zones, views and datums, and the numbers of zones and notes.
    let letter = |w: &str| w.chars().count() == 1 && w.chars().all(char::is_alphabetic);
    let short = whole.len() < 3 && whole.chars().all(|c| c.is_ascii_digit());
    words.is_empty()
        || short
        || letter(&whole)
        || ALONE.contains(&format!("|{whole}|"))
        || is_ratio(text)
        || is_date(text)
        || is_caption(words)
        || is_who(text, words)
        || is_known(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title() -> TitleBlock {
        TitleBlock {
            part_name: Some("Base Plate".into()),
            drawing_number: Some("4471-02".into()),
            revision: Some("C".into()),
            material: Some("6061-T6".into()),
            scale: Some("1:1".into()),
        }
    }

    #[test]
    fn what_can_not_concern_a_hole_is_known() {
        for text in [
            "TITLE",
            "BASE PLATE",
            "4471-02",
            "REV C",
            "MATERIAL: 6061-T6",
            "MATERIAL STEEL",
            "SCALE 1:2",
            "2:1",
            "DIMENSIONS IN",
            "ALL DIMENSIONS ARE IN MM.",
            "UNLESS OTHERWISE SPECIFIED DIMENSIONS ARE IN MM",
            "NOTES: UNLESS OTHERWISE SPECIFIED",
            "UNITS: IN",
            "TOLERANCES \u{b1}0.3",
            ".XX \u{b1}.01",
            "\u{b1}0.3",
            "ANGLES \u{b1}0.5\u{b0}",
            "ISO 2768-mK",
            "UNTOLERANCED DIMENSIONS ARE BASIC",
            "4. ALL UNTOLERANCED DIMENSIONS SHALL BE BASIC PER ASME Y14.5-2009.",
            "ALL UNTOLERANCED",
            "ARE BASIC",
            "INTERPRET PER ASME Y14.5",
            "1. BREAK SHARP EDGES 0.5 MAX",
            "REMOVE ALL BURRS AND BREAK ALL SHARP EDGES",
            "3) DEBURR",
            "FINISH ALL OVER",
            "DO NOT SCALE DRAWING",
            "THIRD ANGLE PROJECTION",
            "SECTION A-A",
            "DRAWN BY J. DOE",
            "BY A SCRIPT 2026",
            "2026-12-24",
            "SHEET 1 OF 2",
            "2.",
            "4",
            "B",
        ] {
            assert!(is_harmless(text, &title()), "{text}");
        }
    }

    #[test]
    fn a_word_or_a_number_that_is_not_known_is_none() {
        for text in [
            "WITH THE EXCEPTION OF \u{d8}8",
            "\u{d8}8 HOLE EXCEPTED",
            "ONE WALL ONLY",
            "BREAK SHARP EDGES, NOT \u{d8}8",
            "BREAK SHARP EDGES ON ONE SIDE",
            "TOLERANCES \u{b1}.01 EXCEPT HOLES",
            "UNLESS TAPPED",
            "8 BASIC",
            "BASIC DEPTH 8",
            "UNTOLERANCED DIMENSIONS LOCATING HOLES ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC EXCEPT HOLES",
            "DO NOT SCALE DRAWING, \u{d8}8 FRONT WALL",
            "\u{d8}8",
            "8 MAX",
            "12.5",
            "8 \u{b1}.1",
            "STEEL",
            "ALL",
            "2 PLACES",
            "SEE NOTE 3",
            "BY HAND FILING",
            "BASE PLATE BOTTOM",
            "SECTION TWO",
        ] {
            assert!(!is_harmless(text, &title()), "{text}");
        }
    }
}
