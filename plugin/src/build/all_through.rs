//! The note ALL HOLES THROUGH of a sheet (#211): it counts for each hole that has no depth of its own, as THRU beside its size does.
//! It saves the question only when nothing else on the sheet could speak against it: when the builder understands every other text,
//! or knows that it can not concern a hole (harmless.rs). One text that it does not understand, and each hole is asked about as
//! without the note. What speaks of a depth against it, unseen.rs looks for, by one rule for the holes with the note and without it.
//! Provenance: original code; the rule is that of issue #211 of this repository.

use super::Given;
use super::chamfer_note;
use super::floors::AS_DEEP;
use super::given::unknown_beside;
use super::harmless::{behind_unless, is_harmless};
use super::num::plain;
use super::threads::{Thread, thread};
use crate::file::{About, Dimension, File, Kind, Unit};
use crate::short;

/// What can stand between ALL HOLES and THROUGH.
const BETWEEN: [&str; 8] = [
    "ARE", "TO", "BE", "GO", "DRILL", "DRILLED", "BORED", "REAMED",
];
const THROUGH: [&str; 3] = ["THRU", "THROUGH", "THRO"];

/// What the note is worth on this sheet.
pub enum Note<'a> {
    None,
    /// It answers for each hole without a depth.
    Counts(&'a str),
    Open(Doubt),
}

/// Why the note is no answer.
pub struct Doubt {
    /// The text that is the reason.
    pub text: String,
    /// The number of its size or note in the file.
    pub at: Option<usize>,
    /// How the list of what is not used names it.
    pub row: String,
}

fn words(text: &str) -> Vec<String> {
    let upper = text.to_uppercase();
    let all = upper.split(|c: char| !c.is_alphanumeric());
    all.filter(|w| !w.is_empty()).map(String::from).collect()
}

/// Such as the one before a note: `2. ALL HOLES THROUGH`.
fn is_number(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
}

/// What stands behind ALL HOLES THROUGH at the beginning of these words.
fn behind(words: &[String]) -> Option<&[String]> {
    let [all, holes, rest @ ..] = words else {
        return None;
    };
    let is_between = |w: &&String| BETWEEN.contains(&w.as_str());
    let [through, rest @ ..] = &rest[rest.iter().take_while(is_between).count()..] else {
        return None;
    };
    let is = all == "ALL" && holes == "HOLES" && THROUGH.contains(&through.as_str());
    is.then_some(rest)
}

/// Whether the whole text is such a note, also with its number: `2. ALL HOLES THROUGH`.
pub fn says_all_through(text: &str) -> bool {
    let words = words(text);
    let from = usize::from(words.first().is_some_and(|w| is_number(w)));
    let rest = &words[from..];
    let rest = behind(behind_unless(rest).unwrap_or(rest));
    rest.is_some_and(|r| r.is_empty() || behind_unless(r).is_some_and(<[String]>::is_empty))
}

/// Whether the note stands in a text that says more, such as ALL HOLES THRU ONE WALL.
fn says_more(text: &str) -> bool {
    let words = words(text);
    !says_all_through(text) && (0..words.len()).any(|i| behind(&words[i..]).is_some())
}

fn is_free(text: &str, file: &File) -> bool {
    says_all_through(text) || is_harmless(text, &file.drawing.title_block)
}

/// Whether the builder has read this note of the file as a size. A depth that it can not use is a question of its own (given.rs).
pub fn is_read(d: &Dimension, file: &File) -> bool {
    match (d.about, d.text.as_deref()) {
        (Some(About::Depth), _) | (_, None) => true,
        (Some(About::Thread), Some(text)) => {
            let unit = file.drawing.unit.unwrap_or(Unit::Mm);
            matches!(thread(text, unit), Thread::Hole(_))
        }
        _ => chamfer_note::note(d).is_some(),
    }
}

/// Whether it knows all that the note says.
fn is_understood(d: &Dimension, file: &File) -> bool {
    let is_free = |t: &str| d.about != Some(About::Thread) && is_free(t, file);
    is_read(d, file) || d.text.as_deref().is_some_and(is_free)
}

/// The first text that is not understood: a note, a loose text or the words beside a size.
fn unknown(file: &File) -> Option<(String, Option<usize>)> {
    let all = || file.dimensions.iter().enumerate();
    let notes = all().filter(|(_, d)| d.kind == Kind::Note && !is_understood(d, file));
    let notes = notes.filter_map(|(i, d)| Some((d.text.clone()?, Some(i))));
    let loose = file.texts.iter().filter(|t| !is_free(t, file));
    let loose = loose.map(|t| (t.clone(), None));
    let beside = all().filter(|(_, d)| d.kind != Kind::Note);
    let beside =
        beside.filter_map(|(i, d)| Some((unknown_beside(d.words.as_deref()?, d.kind)?, Some(i))));
    notes.chain(loose).chain(beside).next()
}

pub fn note(file: &File) -> Note<'_> {
    let notes = file.dimensions.iter().enumerate();
    let notes = notes.filter(|(_, d)| d.kind == Kind::Note);
    let notes = notes.filter_map(|(i, d)| Some((d.text.as_deref()?, Some(i))));
    let loose = file.texts.iter().map(|t| (t.as_str(), None));
    let all: Vec<(&str, Option<usize>)> = notes.chain(loose).collect();
    let open = |text: &str, at, why: &str| {
        let row = format!("\"{}\"{why}", plain(&short(text, 60)));
        let text = text.into();
        Note::Open(Doubt { text, at, row })
    };
    if let Some((text, at)) = all.iter().find(|(t, _)| says_more(t)) {
        return open(text, *at, ", which says more than ALL HOLES THROUGH");
    }
    let Some((text, at)) = all.iter().find(|(t, _)| says_all_through(t)) else {
        return Note::None;
    };
    if let Some((other, at)) = unknown(file) {
        return open(&other, at, ", which can speak against ALL HOLES THROUGH");
    }
    // A saved file does not have what the page left out of it.
    if file.unread.is_none() {
        return open(text, *at, ": the file has no other texts of the sheet");
    }
    Note::Counts(text)
}

/// Why the note answers for none of the holes that were taken as ones that go through. `taken`: what was said about them.
pub fn doubt(file: &File, taken: &[String]) -> Option<Doubt> {
    let is_asked = |t: &String| t.contains(" goes through: ") && !t.ends_with(AS_DEEP);
    match note(file) {
        Note::Open(doubt) if taken.iter().any(is_asked) => Some(doubt),
        _ => None,
    }
}

/// How the text of `assumed` about a hole goes on that is drawn with a floor, on a sheet whose note says that all go through.
pub const HAS_FLOOR: &str = " has a floor: ";

/// `by`: what shows it.
pub fn floor_against(given: &Given, by: &str) -> String {
    let hole = given.name();
    format!(
        "the hole {hole}{HAS_FLOOR}{by} shows it, and the note ALL HOLES THROUGH says something else"
    )
}

/// Whether such a note can be about this size: a round without a depth or another word of its own.
pub fn is_meant(one: &Given) -> bool {
    let round = matches!(one.kind, Kind::Diameter | Kind::Radius);
    round && one.depth.is_none() && !one.wider && one.other.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_note_about_all_holes_counts() {
        for text in [
            "2. ALL HOLES THROUGH",
            "ALL HOLES THRU",
            "all holes thru.",
            "3) ALL HOLES TO BE DRILLED THROUGH",
            "ALL HOLES THRU UNLESS OTHERWISE SPECIFIED",
            "UNLESS OTHERWISE NOTED, ALL HOLES ARE THROUGH",
        ] {
            assert!(says_all_through(text) && !says_more(text), "{text}");
        }
        for (text, more) in [
            ("ALL HOLES THRU EXCEPT \u{d8}8", true),
            ("ALL HOLES THRU UNLESS TAPPED", true),
            ("2. ALL HOLES THRU ONE WALL", true),
            ("IN THE LID ALL HOLES THRU", true),
            ("ALL HOLES NOT THRU", false),
            ("ALL HOLES 5 DEEP", false),
            ("ALL HOLES", false),
            ("HOLES THRU", false),
            ("ALL SLOTS THRU", false),
            ("DRILL THRU", false),
            ("2.", false),
            ("", false),
        ] {
            assert!(!says_all_through(text), "{text}");
            assert_eq!(says_more(text), more, "{text}");
        }
    }
}
