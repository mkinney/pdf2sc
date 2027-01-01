//! The words and numbers in the text of a size that no part of it says: they were read and left out. And how a text is shown.
//! Provenance: port of `unsaid`, `pieces`, `shown` and `textOf` in `web/page/read-beside.js`, of this repository.

use super::ground::Ground;
use super::join::Item;
use super::kinds::is_conversion;
use super::letters::{readable, tidy, upper};
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::run::Run;
use super::synonyms::plain;
use super::value;

const SHOWN: usize = 120;

patterns! {
    /// The X of 3XR5 is a sign of its own.
    PIECE = new(r"\d*[.,]?\d+|(?<=\d)X(?=S?[RØ])|(?<=\d )X(?=S?[RØ])|\p{{L}}+|[^\s\p{{L}}\d.,;:()\[\]+±\-/⁄×]");
    /// Said by its kind, or in words.
    KNOWN = new(r"^[XØ⌴⌵□]$");
    /// What its kind, its count and its unit say without the words: Ø for DIA, 4 x for 4 HOLES.
    SAID = new(r#"^(?:DIA|RAD|S?R|SØ?|REF|DEG|MM|IN|INCH|"|°|HOLES?|PLACES?|PLCS?)$"#);
    NO_SPACE = new(r"[\s°]");
}

/// All that a run holds, also what stands above, below or behind it.
pub fn text_of(r: &Run) -> String {
    let limits = r.limits.iter().flatten();
    let pair = r.pair.iter().map(|p| &p[1]);
    let all = [&r.text].into_iter().chain(limits).chain(pair);
    let all = all.chain(&r.after).chain(&r.second);
    let all: Vec<&str> = all.map(String::as_str).collect();
    all.join(" ")
}

pub fn shown(text: &str) -> String {
    let own: String = text.chars().take(SHOWN).collect();
    let more = if own.len() < text.len() { "..." } else { "" };
    readable(&own) + more
}

fn pieces(text: &str) -> Vec<String> {
    let all = PIECE.all(&upper(&plain(&tidy(&readable(text)))));
    let mut all: Vec<String> = all.iter().map(Found::all).collect();
    all.retain(|t| !KNOWN.is(t));
    // 007 and 7.0 are one number here.
    for t in &mut all {
        if let Some(n) = value::plain(t) {
            *t = n.to_string();
        }
    }
    all
}

fn says(m: &Reading) -> Vec<String> {
    // What a size is in the other unit stands nowhere in its text (kinds.rs).
    let limits = m.written.or(m.tolerance);
    let limits = limits.into_iter().flat_map(|t| [t.upper, t.lower]);
    let told = m.told.iter().filter(|t| !is_conversion(t));
    let all = [m.text.clone(), m.count.to_string()].into_iter();
    let all = all
        .chain(m.words.iter().cloned())
        .chain(m.doubts.iter().map(ToString::to_string))
        .chain(told.cloned())
        .chain(limits.map(|l| l.to_string()));
    all.flat_map(|t| pieces(&t)).collect()
}

/// First the texts of the page that went into the run and are not in its text. `own`: is this text of the page in no other run?
pub fn unsaid(item: &Item, ground: &Ground, own: impl Fn(usize) -> bool) -> Vec<String> {
    let r = &item.run;
    // Before it was cut (level.rs). A sign for degrees can be drawn in the middle of a text: (70 ).
    // And as the sheet has it, in its own language.
    let all = [Some(text_of(r)), r.whole.clone(), r.written.clone()];
    let mut whole = NO_SPACE.without(&all.into_iter().flatten().collect::<Vec<_>>().join("|"));
    let mut gone: Vec<&str> = r
        .from
        .iter()
        .filter(|i| own(**i))
        .map(|i| ground.texts[*i].text.as_str())
        .collect();
    gone.sort_by_key(|t| std::cmp::Reverse(t.chars().count()));
    gone.retain(|t| {
        let bare = NO_SPACE.without(t);
        let there = whole.contains(&bare);
        whole = whole.replacen(&bare, " ", 1);
        !there
    });
    let mut out: Vec<String> = gone.into_iter().map(readable).collect();
    let reads = [&item.main].into_iter().chain(&item.more);
    let mut said: Vec<String> = reads.flat_map(says).collect();
    for t in pieces(&text_of(r)) {
        if let Some(i) = said.iter().position(|s| *s == t) {
            said.swap_remove(i);
        } else if !SAID.is(&t) {
            out.push(t);
        }
    }
    out
}
