//! UNTOLERANCED DIMENSIONS ARE BASIC: a note that makes each plain size an exact one, so that no general tolerance holds for any of
//! them, also not the one of the title block (#430). Only its usual forms are known. Another sentence that calls sizes without a
//! box basic is asked, and one about the sizes in boxes says nothing here. A line right at the note that can say for which sizes it is
//! leaves it open, by the rule for a general tolerance (limited.rs). What the note does to the sizes: called_basic.rs.
//! Provenance: original code; the rule is number 83 of docs/standards/RULES.md, with its source.

use super::areas::Why;
use super::gather::short;
use super::general::{Open, is_never, is_value};
use super::ground::Ground;
use super::letters::tidy;
use super::limited::{Around, is_of_a_kind};
use super::pattern::patterns;
use super::rows::{Changes, goes_on};
use super::run::Run;
use super::statement::{LONG, statement};
use super::understood::is_understood;
use std::collections::HashSet;

const OTHERWISE: &str = "UNLESS OTHERWISE (?:SPECIFIED|NOTED|STATED|SHOWN|INDICATED)";
const PLAIN: &str = "(?:UN-?TOLERANCED|NON-?TOLERANCED)";
const SIZES: &str = "(?:DIMENSIONS?|DIMS?|SIZES?)";
const YEAR: &str = r"(?:19|20)\d\d";

patterns! {
    BASIC = any_case(r"(?<![A-Z])(?:BASIC|BSC)(?![A-Z])");
    /// The whole sentence, and nothing else in it.
    KNOWN = any_case(r"^(?:{OTHERWISE}[,:]? )?(?:ALL )?{PLAIN} {SIZES}(?: ON THIS (?:DRAWING|SHEET))? (?:(?:ARE|IS|TO BE|ARE TO BE|SHALL BE) )?(?:BASIC|BSC)(?: {SIZES})?(?:,? {OTHERWISE})?(?: (?:PER|IAW) (?:ASME|ANSI) ?Y ?14\.5(?:\.\d)?M?(?: ?- ?{YEAR})?)?$");
    /// Another one that calls sizes basic, and not only those that are marked.
    CALLS = any_case(r"(?:{PLAIN}|WITHOUT (?:AN? |ANY )?(?:[A-Z]+ )?TOL|(?:^|(?<![A-Z])ALL (?:OTHER )?){SIZES}(?![A-Z])).*(?<![A-Z])(?:BASIC|BSC)(?![A-Z])");
    /// It speaks of the sizes in boxes or with BSC, of those that the sheet does not show, or takes the basic ones out.
    MARKED = any_case(r"(?<![A-Z])(?:BOX(?:ES|ED)?|FRAMED?|RECTANGLES?|ENCLOSED|MARKED|LABELL?ED|IDENTIFIED|DESIGNATED|NOT SHOWN|(?:EXCEPT|EXCLUDING|OTHER THAN|APPLY TO) BASIC)(?![A-Z])");
    NUMBERED = new(r"^\d{{1,2}}[.)] ");
    NUMBER = new(r"^\d{{1,2}}[.)]?$");
    /// A point inside of a sentence.
    SHORTENED = any_case(r"(?<![A-Z])(DIMS?|BSC|TOLS?)\.");
    SENTENCE = new(r"[.;] +");
    /// A line that goes on, and can say that only some sizes are meant.
    GOES_ON = any_case(r"^\(?(?:ON|FOR|OF|AT|TO|FROM|ONLY|BETWEEN|EXCEPT|EXCLUDING|BUT|AND|OR|WHEN|WHERE|IF|IN|WITH|WITHIN|RELATIVE|UNLESS|THAT|WHICH|APPLIES)(?![A-Z])");
    COMMA = new(r",$");
}

/// Sentences that are looked at, and lines of a note on each side of the one with the word.
const MOST: usize = 20;
const LINES: usize = 3;
/// How far two lines of one note are apart, in heights of their letters, and how much larger the letters of one can be.
const NEXT: f64 = 2.6;
const ALIKE: f64 = 1.3;

/// What such a note says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    Basic,
    Open(Open),
}

/// Such a note, with its texts by their number on the page.
#[derive(Clone, Debug)]
pub struct Note {
    pub says: Says,
    pub text: String,
    pub from: Vec<usize>,
}

/// The sentences of a text, without the number of the note and without the point behind them.
pub fn sentences(text: &str) -> Vec<String> {
    let text = SHORTENED.replaced(&NUMBERED.without(&tidy(text)), |m| {
        m.group(1).unwrap_or_default()
    });
    let text = SENTENCE.replaced(&text, |_| "\n".into());
    let all = text.lines().map(|s| s.trim_end_matches(['.', ' ']));
    all.filter(|s| !s.is_empty()).map(String::from).collect()
}

/// Can this sentence, right before or behind the note in one text, say for which sizes it is? The number of a note begins another one.
fn can_limit(said: &str) -> bool {
    !NUMBER.is(said) && !is_understood(said)
}

/// HOLES ±0.05, as a sentence of the same text.
fn is_for_some(said: &str) -> bool {
    is_of_a_kind(said) && is_value(&statement(said))
}

/// The texts of the sheet, each with the number of its note, also where that is a text of its own.
struct Lines<'a> {
    runs: Vec<Run>,
    /// Those that are only such a number.
    numbers: HashSet<usize>,
    others: &'a [Option<Why>],
    ground: &'a Ground,
}

impl<'a> Lines<'a> {
    fn new(runs: &[Run], others: &'a [Option<Why>], ground: &'a Ground) -> Self {
        let mut all = runs.to_vec();
        let mut numbers = HashSet::new();
        for (n, o) in runs.iter().enumerate() {
            let number = o.text.trim();
            if !NUMBER.is(number) {
                continue;
            }
            for (i, r) in runs.iter().enumerate() {
                let gap = r.x0 - o.x1;
                let is_its = (o.y - r.y).abs() < 0.5 * r.size
                    && gap > -0.2 * r.size
                    && gap < 5.0 * r.size
                    && o.same_way(r);
                if i != n && is_its && !NUMBERED.is(&tidy(&all[i].text)) {
                    let number = number.trim_end_matches(['.', ')']);
                    all[i].text = format!("{number}. {}", r.text.trim());
                    numbers.insert(n);
                }
            }
        }
        Self {
            runs: all,
            numbers,
            others,
            ground,
        }
    }

    fn text(&self, i: usize) -> String {
        tidy(&self.runs[i].text)
    }

    /// Does a note begin here?
    fn is_first(&self, i: usize) -> bool {
        NUMBERED.is(&self.text(i))
    }

    fn ends(&self, i: usize) -> bool {
        self.text(i).ends_with('.')
    }

    fn next(&self, i: usize, up: bool) -> Option<usize> {
        let r = &self.runs[i];
        let gap = |k: &usize| {
            let down = r.y - self.runs[*k].y;
            if up { -down } else { down }
        };
        let is_next = |k: &usize| {
            let o = &self.runs[*k];
            let times = o.size / r.size;
            gap(k) > 0.7 * r.size
                && gap(k) < NEXT * r.size
                && o.x0 < r.x1
                && o.x1 > r.x0
                && times.max(1.0 / times) < ALIKE
                && o.same_way(r)
        };
        let all = (0..self.runs.len()).filter(is_next);
        all.min_by(|a, b| gap(a).total_cmp(&gap(b)))
    }

    /// The lines of the note around this one, from its number to its point, and which of them this one is.
    fn around(&self, i: usize) -> (Vec<usize>, usize) {
        let mut all = vec![i];
        while all.len() <= LINES && !self.is_first(all[0]) {
            match self.next(all[0], true).filter(|k| !self.ends(*k)) {
                Some(k) => all.insert(0, k),
                None => break,
            }
        }
        let at = all.len() - 1;
        for _ in 0..LINES {
            let last = all[all.len() - 1];
            match self.next(last, false).filter(|k| !self.is_first(*k)) {
                Some(k) if !self.ends(last) => all.push(k),
                _ => break,
            }
        }
        (all, at)
    }

    fn joined(&self, lines: &[usize]) -> String {
        let all: Vec<String> = lines.iter().map(|i| self.text(*i)).collect();
        all.join(" ").chars().take(LONG).collect()
    }

    /// A line right at the note that can say for which sizes it is, as at a general tolerance (#73).
    fn limit_of(&self, note: &[usize]) -> Option<usize> {
        let (first, last) = (*note.first()?, *note.last()?);
        let can = |k: &usize| {
            !note.contains(k)
                && !self.numbers.contains(k)
                && self.others[*k].is_none_or(|w| w == Why::Joined || !is_never(w))
                && self.runs[*k].text.chars().count() < LONG
        };
        let mut around = Around {
            runs: &self.runs,
            ground: self.ground,
            texts: (0..self.runs.len()).filter(can).collect(),
            // HOLES ±0.1 is looked for on the whole sheet (general.rs).
            values: Vec::new(),
            is_size: self.others.iter().map(Option::is_none).collect(),
        };
        around.limit_of(first).or_else(|| {
            // What stands over the note was looked at from its first line.
            let r = &self.runs[last];
            around
                .texts
                .retain(|k| self.runs[*k].y < r.y + 0.5 * r.size);
            around.limit_of(last)
        })
    }

    /// What the note around this line says about the plain sizes. None: nothing.
    fn note(&self, i: usize) -> Option<Note> {
        let (all, at) = self.around(i);
        let parts = (0..=at).flat_map(|a| (at..all.len()).map(move |b| (a, b)));
        let mut parts: Vec<(usize, usize)> = parts.collect();
        parts.sort_by_key(|(a, b)| b - a);
        let note = |says, (a, b): (usize, usize)| Note {
            says,
            text: self.joined(&all[a..=b]),
            from: all[a..=b].to_vec(),
        };
        let behind = |b: usize| all.get(b + 1).map(|k| self.text(*k));
        // The longest one first: the next line can have the rest of the sentence.
        for (a, b) in parts.iter().rev().copied() {
            let said = sentences(&self.joined(&all[a..=b]));
            let Some(n) = said.iter().position(|s| KNOWN.is(s)) else {
                continue;
            };
            let after = said.get(n + 1).cloned().or_else(|| behind(b));
            // EXCEPT HOLES can also stand below it in larger letters.
            let goes_on = after.is_some_and(|t| GOES_ON.is(&t)) || goes_on(all[b], &self.runs);
            let over = (n == 0 && a > 0).then(|| self.text(all[a - 1]));
            let before = n.checked_sub(1).and_then(|k| said.get(k));
            let is_limited = goes_on
                || over.is_some_and(|t| COMMA.is(&t))
                || before
                    .into_iter()
                    .chain(said.get(n + 1))
                    .any(|s| can_limit(s))
                || said.iter().any(|s| is_for_some(s));
            let mut out = note(Says::Basic, (a, b));
            if let Some(by) = self.limit_of(&out.from) {
                let more = short(&self.text(by));
                (out.says, out.text) = (
                    Says::Open(Open::Limited),
                    format!("{}, and beside it {more}", out.text),
                );
            } else if is_limited {
                out.says = Says::Open(Open::Limited);
            }
            return Some(out);
        }
        let calls = |(a, b): &(usize, usize)| {
            let more = behind(*b).filter(|t| GOES_ON.is(t)).unwrap_or_default();
            let said = sentences(&self.joined(&all[*a..=*b]));
            let mut said = said.iter().filter(|s| CALLS.is(s));
            said.any(|s| !MARKED.is(&format!("{s} {more}")))
        };
        let found = parts.iter().copied().find(calls)?;
        Some(note(Says::Open(Open::Words), found))
    }
}

/// The notes of the sheet that call its plain sizes basic, as one. `others`: why a text is no size.
pub fn note_of(runs: &[Run], ground: &Ground, others: &[Option<Why>]) -> Option<Note> {
    let can = |i: &usize| {
        let not = [Why::Outside, Why::Frame, Why::Scale];
        others[*i].is_some_and(|w| !not.contains(&w))
            && runs[*i].size > 0.0
            && runs[*i].text.chars().count() < LONG
            && BASIC.is(&runs[*i].text)
    };
    let all: Vec<usize> = (0..runs.len()).filter(can).take(MOST).collect();
    if all.is_empty() {
        return None;
    }
    let (lines, changes) = (Lines::new(runs, others, ground), Changes::of(runs));
    let mut out: Option<Note> = None;
    for i in all {
        let Some(mut note) = lines.note(i) else {
            continue;
        };
        if changes.has(runs, i) {
            note.says = Says::Open(Open::Changes);
        }
        out = Some(match out {
            None => note,
            Some(mut first) => {
                first.from.extend(&note.from);
                // One that is not clear leaves all of it open.
                if first.says == Says::Basic && note.says != Says::Basic {
                    (first.says, first.text) = (note.says, note.text);
                }
                first
            }
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{CALLS, KNOWN, MARKED, sentences};

    fn is_known(text: &str) -> bool {
        sentences(text).iter().any(|s| KNOWN.is(s))
    }

    fn is_asked(text: &str) -> bool {
        let all = sentences(text);
        !is_known(text) && all.iter().any(|s| CALLS.is(s) && !MARKED.is(s))
    }

    #[test]
    fn the_usual_forms_are_known() {
        for text in [
            "UNTOLERANCED DIMENSIONS ARE BASIC",
            "3. ALL UNTOLERANCED DIMENSIONS ARE BASIC.",
            "Untoleranced dims. are basic",
            "UNTOLERANCED DIMENSIONS BASIC",
            "NON-TOLERANCED DIMENSIONS SHALL BE BASIC",
            "UNLESS OTHERWISE SPECIFIED, UNTOLERANCED DIMENSIONS ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC PER ASME Y14.5-2009.",
            "DIMENSIONS ARE IN MM. UNTOLERANCED DIMENSIONS ARE BASIC. BREAK EDGES.",
        ] {
            assert!(is_known(text), "{text}");
        }
    }

    #[test]
    fn another_sentence_about_plain_sizes_is_asked() {
        for text in [
            "SIZES WITHOUT A TOLERANCE ARE BASIC",
            "ALL DIMENSIONS BASIC UNLESS TOLERANCED",
            "ALL DIMENSIONS ARE BASIC",
            "UNTOLERANCED DIMENSIONS LOCATING HOLES ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE NOT BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC EXCEPT HOLES",
        ] {
            assert!(is_asked(text), "{text}");
        }
    }

    #[test]
    fn a_sentence_about_marked_sizes_says_nothing_here() {
        for text in [
            "BASIC DIMENSIONS ARE IN BOXES",
            "DIMENSIONS IN BOXES ARE BASIC",
            "ALL DIMENSIONS MARKED BSC ARE BASIC",
            "TOLERANCES DO NOT APPLY TO BASIC DIMENSIONS",
            "UNTOLERANCED DIMENSIONS ±0.1",
            "BASIC DIMENSIONS PER CAD MODEL",
        ] {
            assert!(!is_known(text) && !is_asked(text), "{text}");
        }
    }
}
