//! Other words for the same thing: DIAMETER for DIA, THROUGH for THRU, TWO HOLES for 2 HOLES, C'BORE for ⌴, DEPTH 12 for ↧12. A text
//! is put into the form that the patterns of a size know, and no number of it changes. The words of other languages: languages.rs.
//! Provenance: original code (#311); the words and their short forms: en.wikipedia.org/wiki/
//! Engineering_drawing_abbreviations_and_symbols, as named in `tests/meaning/README.md`.

use super::callouts::is_harmless;
use super::languages::english;
use super::measure::NUMBER;
use super::pattern::{Found, Pattern, patterns};
use super::threads::CUT;

/// How often, before a size.
const TIMES: &str = r"(?<n>(?:\d{1,3} ?[X×] ?)?)";
pub(super) const BORE: &str = r"(?:C['’ ]?BORE[DS]?|COUNTER[ -]?BORE[DS]?)";
pub(super) const SINK: &str = r"(?:CSK|C['’ ]?SINK|COUNTER[ -]?S[IU]NK)";

patterns! {
    CUTTING = any_case(r"^{CUT}(?: ?(?:AND|&|\+) ?{CUT})*$");
    THRU = any_case(r"\bTHROUGH\b|\bTHRU\.");
    /// (THRU), - THRU and , THRU.
    THRU_APART = any_case(r"(?<=[\d°]) ?(?:- ?|, ?)?\(?\bTHRU\b(?<all> ALL)?\)?");
    THRU_FIRST = any_case(r"^THRU (?<a>{TIMES}Ø.*)$");
    DIAMETER = any_case(r"\bDIAM(?:ETER)?\b\.?");
    OUTSIDE = any_case(r"(?<=\d) ?\b[OI]\.? ?D\b\.?|^O\.? ?D\b\.?(?= ?[\d.,])|^I\.? ?D\b\.?(?= ?(?:\d*[.,/]\d|\d+[ -]\d+/))");
    RADIUS_FIRST = any_case(r"^(?:TRUE )?(?:RADIUS|RAD\.?|R(?= ?[\d.,])) ?(?=[\d.,])");
    RADIUS_LAST = any_case(r"(?<=\d) ?(?:RADIUS\b|R\.)(?= |$)");
    DEGREES = any_case(r"(?<=\d) ?DEGREES?\b");
    INCHES = any_case(r"(?<=\d) ?INCHES\b");
    MM_POINT = any_case(r"(?<=\d) ?MM\.(?= |$)");
    REF_FIRST = any_case(r"^REF\.? (?<a>[Ø\dR.,].*)$");
    REF_APART = any_case(r" ?\(REF\.?\)$");
    IN_WORDS = any_case(r"\b(?<w>TWO|THREE|FOUR|FIVE|SIX|SEVEN|EIGHT|NINE|TEN|TWELVE)(?= (?:HOLES|PLACES|PLCS)\b)");
    /// 4 PL behind a size is 4 PLACES; 1/4 PL alone is a plate.
    PLACES = any_case(r"(?<=[\dA-Z.)] )(?<open>\(?)(?<n>\d{{1,2}}) ?PL\b\.?(?=\)?$)");
    CORNERS = any_case(r"(?<=[\dA-Z.)] )(?<n>\d{{1,2}}) CORNERS$");
    COUNT_APART = any_case(r"(?<=[\dA-Z.]) ?- (?=\d{{1,3}} (?:HOLES|PLACES|PLCS)\b)");
    BORE_FIRST = any_case(r"^{TIMES}{BORE}\b[ :]*(?=[ØD\d.,])");
    BORE_BEHIND = any_case(r"^{TIMES}(?:Ø ?)?(?<d>{NUMBER})(?: ?DIA\b\.?)? ?{BORE}\b[ ,:]*(?<a>.*)$");
    SINK_ANGLE = any_case(r"^{TIMES}(?:{SINK} ?(?<w>{NUMBER}) ?°|(?<v>{NUMBER}) ?° ?{SINK})(?: ?[X×]| TO)? ?(?:Ø ?)?(?<d>{NUMBER})(?: ?DIA\b\.?)?$");
    SINK_FIRST = any_case(r"^{TIMES}{SINK}\b[ :]*(?=[ØD\d.,])");
    SINK_BEHIND = any_case(r"^{TIMES}(?:Ø ?)?(?<d>{NUMBER})(?: ?DIA\b\.?)? ?{SINK}\b[ ,:]*(?<a>.*)$");
    TURN = new(r"^\d+(?:[.,]\d+)? ?°$");
    /// The word before its number, behind one number and no more: in .5 X .25 DEEP .03 R the depth is .25.
    DEPTH_FIRST = any_case(r"^(?<a>{TIMES}[⌴⌵]?(?:Ø ?)?{NUMBER}(?: ?DIA\b\.?)?|(?:\d{{1,3}} ?[X×] ?)?M\d[\dX×.,]*(?: THREAD)?|)[ ,]*(?:[X×] ?)?\b(?:DEEP|DEPTH|DP)\b[.:]? ?(?=[.,]?\d)");
    DEPTH_APART = any_case(r"(?<=[\dA-Z]), (?=↧|(?:[X×] ?)?[\d.,/ -]+ ?(?:DEEP|DP|DEPTH)\b)");
    /// What a length is called.
    NAME = any_case(r"^(?:THK\.?|THICK(?:NESS)?:?|LG\.?|LONG|LENGTH:?|WIDE|WIDTH:?|HIGH|HEIGHT:?|OVERALL|C TO C|WALL)$");
    /// HOLES SPACED 10 APART: the 10 is from hole to hole. A word before the number is joined to one behind it by three points.
    SPACING = any_case(r"\b(?:APART|SPACING)\b|\bSPACED(?: AT)?(?: \.\.\.|$)");
}

/// `with`: $n stands for the group n.
fn put(text: &str, all: &[(&Pattern, &str)]) -> String {
    let one = |f: &Found, with: &str| {
        let named = |out: String, name: &str| match out.contains(&format!("${name}")) {
            true => out.replace(&format!("${name}"), &f.named(name).unwrap_or_default()),
            false => out,
        };
        ["all", "open", "n", "a", "d", "w", "v"]
            .iter()
            .fold(with.to_string(), |out, name| named(out, name))
    };
    all.iter().fold(text.to_string(), |out, (pattern, with)| {
        pattern.replaced(&out, |f| one(f, with))
    })
}

fn number_of(word: &str) -> &'static str {
    const ALL: [(&str, &str); 10] = [
        ("TWO", "2"),
        ("THREE", "3"),
        ("FOUR", "4"),
        ("FIVE", "5"),
        ("SIX", "6"),
        ("SEVEN", "7"),
        ("EIGHT", "8"),
        ("NINE", "9"),
        ("TEN", "10"),
        ("TWELVE", "12"),
    ];
    let up = word.to_uppercase();
    ALL.iter().find(|a| a.0 == up).map_or("", |a| a.1)
}

/// The text with the words that the patterns know. `text`: with single blanks (`letters::tidy`).
pub fn plain(text: &str) -> String {
    let text = &*english(text);
    let letters = |c: char| c.is_alphabetic() && c != 'Ø';
    let is_wordy = text.chars().zip(text.chars().skip(1));
    let mut is_wordy =
        is_wordy.filter(|(a, b)| letters(*a) && (letters(*b) || *b == '.' || *b == '\''));
    if is_wordy.next().is_none() || !text.contains(|c: char| c.is_ascii_digit()) {
        return text.into();
    }
    let mut out = text.to_string();
    out = IN_WORDS.replaced(&out, |f| number_of(&f.all()).into());
    out = put(
        &out,
        &[
            (&THRU, "THRU"),
            (&THRU_APART, " THRU$all"),
            (&THRU_FIRST, "$a THRU"),
            (&DIAMETER, "DIA"),
            (&OUTSIDE, " DIA"),
            (&RADIUS_FIRST, "R"),
            (&RADIUS_LAST, " R"),
            (&DEGREES, "°"),
            (&INCHES, " INCH"),
            (&MM_POINT, " mm"),
            (&REF_FIRST, "$a REF"),
            (&REF_APART, " REF"),
            (&PLACES, "$open$n PLCS"),
            (&CORNERS, "$n PLACES"),
            (&COUNT_APART, " "),
        ],
    );
    out = put(
        &out,
        &[
            (&BORE_FIRST, "$n⌴"),
            (&BORE_BEHIND, "$n⌴Ø$d $a"),
            (&SINK_ANGLE, "$n⌵Ø$d X $w$v°"),
            (&SINK_FIRST, "$n⌵"),
            (&SINK_BEHIND, "$n⌵Ø$d $a"),
        ],
    );
    out = put(&out, &[(&DEPTH_FIRST, "$a ↧"), (&DEPTH_APART, " ")]);
    out.trim().to_string()
}

/// Does this word of a size say nothing that a person has to look at? DRILL makes a round hole, and THK is what a length is called.
pub fn says_no_more(word: &str) -> bool {
    let made = CUTTING.is(word) || word.eq_ignore_ascii_case("HOLE");
    is_harmless(word) || made || TURN.is(word) || is_name(word)
}

pub fn is_name(word: &str) -> bool {
    NAME.is(word)
}

/// Does it say how far apart things are? Such a number is no diameter, also when its leader points at a hole.
pub fn is_spacing(word: &str) -> bool {
    SPACING.is(word)
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn the_same_thing_in_other_words() {
        for (written, read) in [
            (".500 DIAMETER", ".500 DIA"),
            ("DIAM. .500", "DIA .500"),
            ("1.25 I.D.", "1.25 DIA"),
            ("RADIUS 3", "R3"),
            ("1/16 RADIUS", "1/16 R"),
            ("Ø6 THROUGH", "Ø6 THRU"),
            ("Ø6 (THRU ALL)", "Ø6 THRU ALL"),
            ("THRU Ø6", "Ø6 THRU"),
            ("FOUR HOLES Ø.250", "4 HOLES Ø.250"),
            (".500 (2 PL)", ".500 (2 PLCS)"),
            ("45 DEGREES", "45°"),
            ("REF 1.500", "1.500 REF"),
            (".250 DIA - 4 HOLES", ".250 DIA 4 HOLES"),
        ] {
            assert_eq!(plain(written), read, "{written}");
        }
    }

    #[test]
    fn what_says_something_else_stays() {
        for text in [
            "1/4 PL",
            "ID 1234",
            "FULL RADIUS",
            "0.6 rad",
            "Ø.500",
            "M6 TAP",
            "1/4 PLATE",
            "SEE NOTE 3",
        ] {
            assert_eq!(plain(text), text);
        }
    }

    #[test]
    fn a_bore_has_its_sign() {
        for (written, read) in [
            ("C'BORE Ø.500 X .25 DEEP", "⌴Ø.500 X .25 DEEP"),
            (".500 COUNTERBORE", "⌴Ø.500"),
            ("CSK 82° X .500", "⌵Ø.500 X 82°"),
            ("82° CSK TO .500 DIA", "⌵Ø.500 X 82°"),
            ("2X CSK Ø.500 X 82°", "2X ⌵Ø.500 X 82°"),
        ] {
            assert_eq!(plain(written), read, "{written}");
        }
        for text in [
            "CSK FOR 1/4 FHCS",
            ".266 DRILL .438 C'BORE",
            "CSK FAR SIDE 2",
        ] {
            assert_eq!(plain(text), text);
        }
    }

    #[test]
    fn a_depth_has_its_sign() {
        assert_eq!(plain("Ø.250 DEEP .75"), "Ø.250 ↧.75");
        assert_eq!(plain("Ø.406 X DEPTH 1/2"), "Ø.406 ↧1/2");
        assert_eq!(plain("DEPTH 12"), "↧12");
        assert_eq!(plain("Ø6 12 TIEF"), "Ø6 12 DEEP");
        for text in ["Ø.5 X .25 DEEP .03 R", "CASE DEPTH .030", "TAP DEPTH .5"] {
            assert_eq!(plain(text), text);
        }
    }
}
