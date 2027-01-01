//! The words of other languages on a drawing, as the English ones that every rule knows (#495): 完全贯穿 is THRU ALL. They stand in
//! one table, languages.txt, each with its source. A text with a word that is not there stays as it is, so the word gets its mark:
//! no word is guessed from one that looks like it.
//! Provenance: original code; the sources of the words are in the table. That 4-Ø5 is four holes and C0.5 a chamfer: #495.

use super::letters::tidy;
use super::pattern::{Found, patterns};
use super::run::Run;
use std::borrow::Cow;
use std::sync::LazyLock;

const TABLE: &str = include_str!("languages.txt");

/// English words and short forms that stand in a note beside those of the table.
const ENGLISH: &str = " MM TYP REF MAX MIN THRU ALL DEEP DEPTH DP DIA RAD EQ SP BC PCD CSK CBORE HOLES PLACES PLCS LH RH ";

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Always,
    Count,
    Known,
    Hole,
    Angle,
    NoAngle,
}

#[derive(Debug)]
struct Word {
    word: &'static str,
    english: &'static str,
    when: When,
}

static WORDS: LazyLock<Vec<Word>> = LazyLock::new(|| rows().filter_map(word_of).collect());

patterns! {
    /// How often, as it is written in Asia: 4-Ø5, 4-M6. The sign or the M says that 4-5 is meant as no range.
    /// Only a large M: a small one is the fit of a shaft, 12-m6. And M7 only with its pitch: alone it is a usual fit of a hole, 12-M7.
    DASH_COUNT = new(r"^(?<n>[1-9]\d?) ?- ?(?=[⌴⌵]? ?Ø ?[\d.,]|M(?!7(?!\d|[.,]\d))\d|M7 ?[X×] ?(?:1(?:[.,]0)?|0?[.,]\d+)(?![\d.,]))");
    THREADED = any_case(r"(?<![A-Z])(?:M|G|TR) ?\d|\d ?- ?\d|(?<![A-Z])(?:UN[CFS]?|NPT|THREAD)(?![A-Z])");
    /// The circle on which holes stand: PCD 35, Ø35 PCD.
    CIRCLE_FIRST = any_case(r"(?<before>^|.* )(?:PCD|B\.C\.) ?(?:Ø ?)?(?<d>\d+(?:[.,]\d+)?)$");
    CIRCLE_LAST = any_case(r"^(?:Ø ?)?(?<d>\d+(?:[.,]\d+)?) ?PCD$");
    /// Something like C2 beside a word for a chamfer.
    HAS_LEG = any_case(r"(?<![A-Z])C ?[.,]?\d");
    /// C2 beside a word for a chamfer, 2 x 45°, in a text that has no other number and no sign that changes one: not C1/16, C0.5-1, C2±0.1.
    LEG = any_case(r#"^(?<before>(?:[^\d/⁄±+~"-]*[ :,(])?)(?:(?<n>\d{{1,2}}) ?[X×-] ?)?C ?(?<leg>\d+(?:[.,]\d+)?)(?<after>(?:[ ,)][^\d/⁄±+~"-]*)?)$"#);
    /// C0.5 alone. C2 can be a view, a datum or a zone of the sheet, and what follows decides that.
    LEG_ALONE = any_case(r"^(?:(?<n>\d{{1,2}}) ?[X×-] ?)?C ?(?<leg>\d+[.,]\d+)$");
}

/// The lines of the table up to those that are left out.
fn rows() -> impl Iterator<Item = &'static str> {
    let all = TABLE.lines().take_while(|l| !l.starts_with("[left out]"));
    all.filter(|l| !l.is_empty() && !l.starts_with(['#', '[']))
}

fn word_of(line: &'static str) -> Option<Word> {
    let mut cells = line.split('|').map(str::trim);
    let (word, english) = (cells.next()?, cells.next()?);
    let when = match cells.next()? {
        "always" => When::Always,
        "count" => When::Count,
        "known" => When::Known,
        "hole" => When::Hole,
        "angle" => When::Angle,
        "no angle" => When::NoAngle,
        _ => return None,
    };
    Some(Word {
        word,
        english,
        when,
    })
}

/// A letter of Chinese or Japanese. There is no blank between two words of them.
pub fn is_eastern(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}

/// A part of a text: a row of eastern letters, a word with its digits, or what stands between.
#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Eastern,
    Word,
    Between,
}

fn sort_of(c: char) -> Sort {
    if is_eastern(c) {
        Sort::Eastern
    } else if c != 'Ø' && c.is_alphanumeric() {
        Sort::Word
    } else {
        Sort::Between
    }
}

fn parts(text: &str) -> Vec<(Sort, &str)> {
    let mut out = Vec::new();
    let mut left = text;
    while let Some(sort) = left.chars().next().map(sort_of) {
        let end = left.find(|c| sort_of(c) != sort).unwrap_or(left.len());
        let (part, more) = left.split_at(end);
        out.push((sort, part));
        left = more;
    }
    out
}

/// What decides about the words with a condition.
struct Around {
    round: bool,
    threaded: bool,
    angle: bool,
}

impl Around {
    fn of(text: &str) -> Self {
        let up = text.to_uppercase();
        let mut threads = WORDS.iter().filter(|w| w.english == "THREAD");
        Self {
            round: text.contains('Ø'),
            threaded: THREADED.is(text) || threads.any(|w| up.contains(w.word)),
            angle: text.contains('°'),
        }
    }

    /// `counted`: a number stands before the word.
    fn allows(&self, when: When, counted: bool) -> bool {
        match when {
            When::Always | When::Known => true,
            When::Count => counted,
            When::Hole => self.round && !self.threaded,
            When::Angle => self.angle,
            When::NoAngle => !self.angle,
        }
    }
}

fn find(word: &str) -> Option<&'static Word> {
    let up = word.to_uppercase();
    // The large form of ß is SS: Maßstab is MASSSTAB.
    WORDS.iter().find(|w| w.word == up)
}

/// A row of eastern letters, divided into words of the table, the longest first. None: a part of it is no such word.
fn divided(row: &str, around: &Around) -> Option<String> {
    let mut out = Vec::new();
    let mut left = row;
    while !left.is_empty() {
        let fits = WORDS.iter().filter(|w| left.starts_with(w.word));
        let word = fits.max_by_key(|w| w.word.len())?;
        around.allows(word.when, false).then_some(())?;
        out.push(word.english);
        left = &left[word.word.len()..];
    }
    Some(out.join(" "))
}

/// The text with each word of the table in English. None: nothing is to be changed, or there is a word that nobody knows.
fn all_known(text: &str) -> Option<String> {
    let around = Around::of(text);
    let (mut out, mut is_new, mut counted) = (String::new(), false, false);
    for (sort, part) in parts(text) {
        let has_digit = part.contains(|c: char| c.is_ascii_digit());
        match sort {
            Sort::Eastern => {
                out = format!("{} {} ", out.trim_end(), divided(part, &around)?);
                is_new = true;
            }
            Sort::Word if has_digit || part.chars().count() == 1 => out.push_str(part),
            Sort::Word => match find(part) {
                Some(word) => {
                    around.allows(word.when, counted).then_some(())?;
                    out.push_str(word.english);
                    is_new = true;
                }
                None if ENGLISH.contains(&format!(" {} ", part.to_uppercase())) => {
                    out.push_str(part);
                }
                None => return None,
            },
            Sort::Between => out.extend(part.chars().map(|c| match c {
                '，' => ',',
                '：' => ':',
                c => c,
            })),
        }
        if sort != Sort::Between {
            counted = part.chars().all(|c| c.is_ascii_digit());
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    is_new.then(|| words.join(" ").replace(" ,", ",").replace(" :", ":"))
}

/// The whole text in English, with the leg of its chamfer where it stood. None also when that leg is not understood: then the text
/// keeps its doubt. An English text has no word of the table, so its C1 stays what it is.
fn whole(text: &str) -> Option<String> {
    let known = all_known(text)?;
    let is_chamfer = known.to_uppercase().contains("CHAMFER") && !known.contains('°');
    if !is_chamfer || !HAS_LEG.is(&known) {
        return Some(known);
    }
    let f = LEG.find(&known)?;
    let part = |n: &str| f.named(n).unwrap_or_default();
    Some(format!("{}{}{}", part("before"), leg(&f), part("after")))
}

/// The words that mean the same beside any other word.
fn some_known(text: &str) -> Option<String> {
    let (mut out, mut is_new, mut counted) = (String::new(), false, false);
    for (sort, part) in parts(text) {
        let word = find(part).filter(|w| match w.when {
            When::Always => true,
            When::Count => counted,
            _ => false,
        });
        out.push_str(word.map_or(part, |w| w.english));
        is_new |= word.is_some();
        if sort != Sort::Between {
            counted = part.chars().all(|c| c.is_ascii_digit());
        }
    }
    is_new.then_some(out)
}

/// The same note in the short forms of English: its count before an X, its circle with B.C.
fn short(text: &str) -> Option<String> {
    let named = |f: &Found, n: &str| f.named(n).unwrap_or_default();
    let mut out = DASH_COUNT.replaced(text, |f| format!("{}X ", named(f, "n")));
    if let Some(f) = CIRCLE_LAST.find(&out) {
        out = format!("Ø{} B.C.", named(&f, "d"));
    } else if let Some(f) = CIRCLE_FIRST.find(&out) {
        let before = named(&f, "before");
        let last = before.split_whitespace().last();
        let has_on = last.is_none_or(|w| w.eq_ignore_ascii_case("ON"));
        let on = if has_on { "" } else { "ON " };
        out = format!("{before}{on}Ø{} B.C.", named(&f, "d"));
    }
    (out != text).then_some(out)
}

fn leg(f: &Found) -> String {
    let times = f.named("n").map_or(String::new(), |n| format!("{n}X "));
    format!("{times}{} X 45°", f.named("leg").unwrap_or_default())
}

/// A text of a drawing in the words that the rules know. `text`: with one kind of signs (`letters::tidy`).
pub fn english(text: &str) -> Cow<'_, str> {
    let has_word = text.contains(|c: char| c.is_alphabetic() && c != 'Ø');
    if !has_word && !text.contains('-') {
        return Cow::Borrowed(text);
    }
    let known = whole(text).or_else(|| some_known(text));
    let own = known.as_deref().unwrap_or(text);
    match short(own).or_else(|| known.clone()) {
        Some(new) => Cow::Owned(new),
        None => Cow::Borrowed(text),
    }
}

/// The texts of a page in the words that the rules know. Here a text is changed only when each of its words is known: a name such
/// as "Platte mit Bohrung" stays what it is.
pub fn translate(runs: &mut [Run]) {
    let is_eastern = runs.iter().any(|r| r.text.contains(is_eastern));
    for r in runs.iter_mut().filter(|r| r.frame.is_none()) {
        let said = tidy(&r.text);
        let known = whole(&said);
        let own = known.as_deref().unwrap_or(&said);
        // Beside an unknown word a dash stays a dash too: `english` reads the count, and the word is marked.
        let alone = || LEG_ALONE.find(own).filter(|_| is_eastern);
        let new = short(own).or_else(|| alone().map(|f| leg(&f)));
        let Some(new) = new.or_else(|| known.clone()) else {
            continue;
        };
        r.written = Some(std::mem::replace(&mut r.text, new));
        for p in &mut r.pieces {
            let own = tidy(&p.text);
            p.text = all_known(&own).unwrap_or(own);
        }
    }
}

#[cfg(test)]
#[path = "languages_tests.rs"]
mod tests;
