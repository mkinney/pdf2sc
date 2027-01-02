//! The letters of a text made one kind: signs that different programs write in different ways.
//! Provenance: port of `tidy`, `strange` and `readable` in `web/page/read-words.js`, of this repository.

use super::pattern::patterns;

patterns! {
    BOTH_WAYS = new(r"\+ ?/ ?- ?");
    /// One letter for a fraction of an inch: 1½ is 1 1/2.
    ONE_LETTER = new(r"(?<=\d) ?[¼½¾⅛⅜⅝⅞]|[¼½¾⅛⅜⅝⅞]");
}

fn fraction(c: char) -> Option<&'static str> {
    Some(match c {
        '¼' => "1/4",
        '½' => "1/2",
        '¾' => "3/4",
        '⅛' => "1/8",
        '⅜' => "3/8",
        '⅝' => "5/8",
        '⅞' => "7/8",
        _ => return None,
    })
}

/// The signs that stand for a minus: the hyphen, the dashes and the − that CAD programs write (#561). In a pattern they are the last
/// letters of a set.
pub const MINUS: &str = "\u{2010}-\u{2013}\u{2212}-";

pub fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2013}' | '\u{2212}')
}

/// The different letters for one sign become one, and spaces single.
pub fn tidy(text: &str) -> String {
    let one = |c: char| match c {
        '\u{2018}' | '\u{2019}' | '\u{2032}' => '\'',
        '\u{201c}' | '\u{201d}' | '\u{2033}' => '"',
        '\u{2300}' | '\u{2205}' | '\u{f8}' | '\u{3a6}' | '\u{3c6}' | '\u{278}' => 'Ø',
        c if is_minus(c) => '-',
        '\u{ba}' => '°',
        '\u{ff08}' => '(',
        '\u{ff09}' => ')',
        c => c,
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: String = words.join(" ").chars().map(one).collect();
    out = out.replace("''", "\"");
    if out.contains(|c| fraction(c).is_some()) {
        out = ONE_LETTER.replaced(&out, |f| {
            let apart = if f.start() > 0 && f.before().ends_with(|c: char| c.is_ascii_digit()) {
                " "
            } else {
                ""
            };
            let own = f.all().chars().last().and_then(fraction);
            format!("{apart}{}", own.unwrap_or_default())
        });
    }
    if out.contains('+') {
        out = BOTH_WAYS.replaced(&out, |_| "±".into());
    }
    if out.contains("%%") {
        let signs = [
            ("%%c", "Ø"),
            ("%%C", "Ø"),
            ("%%d", "°"),
            ("%%D", "°"),
            ("%%p", "±"),
            ("%%P", "±"),
        ];
        for (from, to) in signs {
            out = out.replace(from, to);
        }
    }
    out.trim().to_string()
}

/// Letter by letter, so that each one keeps its place.
pub fn upper(text: &str) -> String {
    let one = |c: char| {
        let mut up = c.to_uppercase();
        match (up.next(), up.next()) {
            (Some(u), None) => u,
            _ => c,
        }
    };
    text.chars().map(one).collect()
}

fn is_strange(c: char) -> bool {
    matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{fffd}' | '\0'..='\u{8}' | '\u{e}'..='\u{1f}')
}

/// A letter that no person can read here.
pub fn strange(text: &str) -> bool {
    text.chars().any(is_strange)
}

pub fn readable(text: &str) -> String {
    let one = |c: char| if is_strange(c) { '?' } else { c };
    text.chars().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn a_fraction_in_one_letter_is_never_a_part_of_the_number_before_it() {
        for (written, read) in [
            ("½", "1/2"),
            ("2½", "2 1/2"),
            ("2 ¾", "2 3/4"),
            ("Ø⅜", "Ø3/8"),
        ] {
            assert_eq!(tidy(written), read);
        }
    }

    #[test]
    fn the_wide_brackets_of_chinese_texts_are_brackets() {
        assert_eq!(tidy("100（孔距）"), "100(孔距)");
    }
}
