//! What a note about a chamfer says: `2 X 45°`, `C2` or `2 X 2` (#104), and for how many edges. Another angle and other words are
//! none. Which edges it is for, chamfers.rs says.
//! Provenance: original code.

use super::counts::is_places;
use crate::file::{About, Dimension, Kind};
use crate::number::{LEAST, decimal_of};

/// What the note says.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// The length of a leg.
    pub text: String,
    pub value: f64,
    pub count: Option<u32>,
    pub typical: bool,
    /// `2X 45°`: the number can be the length, or how many edges have 45°.
    pub either: bool,
    /// `2 X 2`: it can be two sizes, of an undercut or a pocket.
    pub pair: bool,
    /// `.06 X .060`: which of the two says how many decimals it has?
    pub unlike: bool,
}

impl Said {
    /// It gives a size, and says nothing about how many have it.
    pub fn is_plain(&self) -> bool {
        self.count.is_none() && !(self.typical || self.either || self.pair)
    }

    pub fn is_same(&self, other: &Said) -> bool {
        self.is_plain() && other.is_plain() && self.value == other.value
    }
}

/// Why a [`Said::pair`] is not sure, in the words of the page (web/page/read-words.js).
pub const TWO_SIZES: &str = "It can be a chamfer, or two sizes.";

/// `4X`, `4 X`, `4 PLACES`, and CHAMFER, which says nothing new. None for anything else.
fn count_in(text: &str) -> Option<(Option<u32>, bool)> {
    let (mut count, mut typical) = (None, false);
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        match word.trim_end_matches('.') {
            "CHAMFER" | "CHAMFERS" | "CHAM" => continue,
            "TYP" | "TYPICAL" => {
                typical = true;
                continue;
            }
            _ => {}
        }
        let digits = word.strip_suffix('X').unwrap_or(word);
        let marked = digits != word || words.next_if(|w| *w == "X" || is_places(w)).is_some();
        let n = digits
            .parse()
            .ok()
            .filter(|n| marked && (1..100).contains(n))?;
        if count.replace(n).is_some() {
            return None;
        }
    }
    Some((count, typical))
}

/// `45.00°` as `45°`: a CAD program writes its angles with as many decimals as it was told to (#469).
fn plain_angle(text: &str) -> String {
    let Some((before, behind)) = text.split_once("45.") else {
        return text.into();
    };
    let more = behind.trim_start_matches('0');
    let is_whole = more.len() < behind.len() && more.starts_with('°');
    let is_own = !before.ends_with(|c: char| c.is_ascii_digit() || c == '.');
    if is_whole && is_own {
        format!("{before}45{more}")
    } else {
        text.into()
    }
}

/// `C2`, `C 2` and `2 X 2` as `2 X 45°`, and for the last of them whether its two numbers have other decimals. Any other text
/// stays as it is.
fn with_angle(text: String) -> (String, Option<bool>) {
    if text.contains("45°") {
        return (text, None);
    }
    let decimals = |n: &str| n.split_once('.').map_or(0, |(_, behind)| behind.len());
    let is_digit = |c: char| c.is_ascii_digit() || c == '.';
    // The number that a text begins with, and what follows, when that is apart from it.
    let number = |t: &str| {
        let (n, more) = t.split_at(t.find(|c| !is_digit(c)).unwrap_or(t.len()));
        let apart = more.is_empty() || more.starts_with(char::is_whitespace);
        apart.then(|| (n.to_string(), more.to_string()))
    };
    let after_c = |(i, _): (usize, &str)| {
        let before = &text[..i];
        let (n, more) = number(text[i + 1..].trim_start())?;
        let starts = before.is_empty() || before.ends_with(char::is_whitespace);
        (starts && decimal_of(&n).is_some()).then(|| format!("{before}{n} X 45°{more}"))
    };
    let twice = || {
        let (before, after) = text.rsplit_once('X')?;
        let (second, more) = number(after.trim_start())?;
        let first = before.trim_end();
        let first = &first[first.trim_end_matches(is_digit).len()..];
        let leg = decimal_of(first)?;
        let blank = &after[..after.len() - after.trim_start().len()];
        let unlike = decimals(first) != decimals(&second);
        (decimal_of(&second) == Some(leg)).then(|| (format!("{before}X{blank}45°{more}"), unlike))
    };
    if let Some(short) = text.match_indices('C').find_map(after_c) {
        return (short, None);
    }
    twice().map_or((text, None), |(both, unlike)| (both, Some(unlike)))
}

/// What a note of the file says about a chamfer, when it is about one.
pub fn note(d: &Dimension) -> Option<Said> {
    let about = matches!(d.about, None | Some(About::Other));
    let text = d.text.as_deref().filter(|_| about && d.kind == Kind::Note);
    text.and_then(said)
}

/// Reads the note; None when it is about something else or says more than this.
pub fn said(text: &str) -> Option<Said> {
    let text = text.to_uppercase().replace('×', "X").replace(',', ".");
    let text = plain_angle(&text.replace(" DEG", "°").replace("45 °", "45°"));
    let (text, twice) = with_angle(text);
    let (before, after) = text.split_once("45°")?;
    let number = before.trim_end().strip_suffix('X')?;
    // A count stands close to its X and away from what it counts. `2x45°` and `2 X 45°` are lengths.
    let as_count =
        before.ends_with(char::is_whitespace) && number.ends_with(|c: char| c.is_ascii_digit());
    let leg = number.trim_end();
    let start = leg.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    let (own, typical) = count_in(start)?;
    let (more, also) = count_in(after)?;
    let leg = &leg[start.len()..];
    if own.is_some() && more.is_some() {
        return None;
    }
    Some(Said {
        text: leg.into(),
        value: decimal_of(leg).filter(|v| *v >= LEAST)?,
        count: own.or(more),
        typical: typical || also,
        either: as_count && own.or(more).is_none() && leg.chars().all(|c| c.is_ascii_digit()),
        pair: twice.is_some() && !text.contains("CHAM"),
        unlike: twice == Some(true),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_about_a_chamfer_says_how_long_and_how_many() {
        for (text, leg, count, typical) in [
            ("2 X 45°", "2", None, false),
            (".030 X 45° TYP", ".030", None, true),
            ("2X 0.5 x 45°", "0.5", Some(2), false),
            ("2 X 1 X 45°", "1", Some(2), false),
            ("1,5×45°", "1.5", None, false),
            (".06 X 45° CHAMFER 4 PLACES", ".06", Some(4), false),
            ("4 PLCS 1 X 45 DEG", "1", Some(4), false),
            ("C2", "2", None, false),
            ("c 0,5 typ", "0.5", None, true),
            ("4X C1.5", "1.5", Some(4), false),
            ("CHAM C2 4 PLACES", "2", Some(4), false),
            ("2 X 2", "2", None, false),
            (".06×.060 TYP", ".06", None, true),
            ("2X 1 x 1", "1", Some(2), false),
            ("2 X 2 X 2", "2", Some(2), false),
            ("3 X 45.000° 4 PLACES", "3", Some(4), false),
            ("1 X 45.0 DEG", "1", None, false),
        ] {
            let got = said(text).unwrap();
            assert_eq!(
                (got.text.as_str(), got.count, got.typical),
                (leg, count, typical),
                "{text}"
            );
        }
        for (text, either) in [
            ("2X 45°", true),
            ("2X 45° TYP", true),
            ("2 X 45°", false),
            ("2X45°", false),
            (".5X 45°", false),
            ("2X 1X 45°", false),
            ("2X 45° 4 PLACES", false),
            ("2X 2", true),
            ("2 X 2", false),
            ("2X2", false),
            ("C2", false),
        ] {
            assert_eq!(said(text).unwrap().either, either, "{text}");
        }
        for (text, pair) in [
            ("2 X 2", true),
            ("4X .25 X .25 TYP", true),
            ("CHAMFER 2 X 2", false),
            ("2 X 45°", false),
            ("C2", false),
        ] {
            let got = said(text).map(|s| s.pair);
            assert_eq!(got, Some(pair), "{text}");
        }
        for (text, unlike) in [(".06×.060", true), (".06 X .06", false), ("2 X 2.0", true)] {
            assert_eq!(said(text).unwrap().unlike, unlike, "{text}");
        }
        for text in [
            "2 X 30°",
            "45°",
            "X 45°",
            "1 1/2 X 45°",
            "2 X 45° BOTH ENDS",
            "2X 1 X 45° 4 PLACES",
            "M6 X 45°",
            "2 X 45.50°",
            "2 X 145.00°",
            "2 X 45.°",
            "BREAK EDGES 0.2 X 45° MAX",
            "C",
            "C2 STEEL",
            "SEC C2",
            "4X 2X C2",
            "2 X 3",
            "2 X 2 DEEP",
            "2 X 2°",
            "M2 X 2",
            "1/2 X 2",
        ] {
            assert_eq!(said(text), None, "{text}");
        }
    }
}
