//! A place that only a middle line gives is a guess as soon as the sheet has a note with a number that nothing has read and used
//! (#383): that number can be about the place. What such a note means is not guessed: no list of words decides that a mark is left out.
//! Provenance: original code.

use super::all_through::is_read;
use super::given::unknown_beside;
use super::num::{plain, sizes_in};
use super::plan::Plan;
use crate::file::{File, Kind};
use crate::short;
use std::collections::BTreeSet;

/// What a size has by which such a place goes. Behind it stands why that is a guess.
pub const BY_THE_LINE: &str = "Only a middle line gives a place that goes by this size";
/// How the same begins for the whole part, before the names of these sizes: the panel has no other place for a mark (`told` of the plan).
pub const CHECK_THESE: &str = "check this: ";
/// So many notes are named with their own words, and so many letters of each.
const NAMED: usize = 6;
const LETTERS: usize = 70;

/// `2. DEBURR` in two: its number in the list, and the note itself.
fn in_list(text: &str) -> Option<(usize, &str)> {
    let (number, own) = text.trim().split_once(['.', ')'])?;
    let is_own = own.is_empty() || own.starts_with(char::is_whitespace);
    let number = number.parse().ok().filter(|n| is_own && *n < 100)?;
    Some((number, own))
}

/// The notes with a number that are not read as something else: a thread, a depth or a chamfer that the builder knows in full, or what
/// the reader knows by its place or as the scale (`of_the_sheet`). Also the words beside a size that the builder does not know.
pub fn open_notes(file: &File) -> Vec<String> {
    let notes = file.dimensions.iter().filter_map(|d| match d.kind {
        Kind::Note if is_read(d, file) => None,
        Kind::Note => d.text.clone(),
        kind => unknown_beside(d.words.as_deref()?, kind),
    });
    let loose = file.texts.iter().enumerate();
    let loose = loose.filter(|(i, _)| !file.of_the_sheet.contains(i));
    let all = notes.chain(loose.map(|(_, t)| t.clone()));
    let all: BTreeSet<String> = all.filter(|t| t.contains(char::is_numeric)).collect();
    // From 1 on and each of them once: then they only count the notes, and a 2 that is a length would be there twice.
    let mut counted: Vec<usize> = all.iter().filter_map(|t| Some(in_list(t)?.0)).collect();
    counted.sort_unstable();
    let is_list = counted.iter().copied().eq(1..=counted.len());
    let own = |t: &String| {
        let note = in_list(t).filter(|_| is_list).map_or(t.as_str(), |n| n.1);
        note.contains(char::is_numeric)
    };
    all.into_iter().filter(own).collect()
}

/// Why a place that only a middle line gives is a guess on this sheet. None: no note can say something else.
fn why(file: &File) -> Option<String> {
    let notes = open_notes(file);
    let named = notes.iter().take(NAMED);
    let named = named.map(|t| format!("\"{}\"", plain(&short(t, LETTERS))));
    let mut named = named.collect::<Vec<_>>().join(", ");
    if notes.len() > NAMED {
        named += &format!(" and {} more", notes.len() - NAMED);
    }
    let said = (!notes.is_empty())
        .then(|| format!("a note with a number can say something else: {named}"));
    // A saved file does not have what the page left out of it.
    let unsaid = file.unread.is_none().then(|| {
        "the file does not say what else stands on the sheet, such as a note with another place"
            .into()
    });
    let all: Vec<String> = said.into_iter().chain(unsaid).collect();
    (!all.is_empty()).then(|| all.join(", and "))
}

/// Marks the sizes by which the places of a middle line go, when a note can say something else. `alone`: the plan by the numbers alone,
/// as if the sheet had no such line. When that is the same part, the line has given nothing.
pub fn marked(file: &File, mut plan: Plan, alone: impl FnOnce() -> Option<Plan>) -> Plan {
    if plan.even.is_empty() {
        return plan;
    }
    let Some(why) = why(file) else {
        return plan;
    };
    if alone().is_some_and(|other| other.steps == plan.steps) {
        return plan;
    }
    let steps = plan.steps.iter().map(|s| s.1.to_string());
    let used: BTreeSet<usize> = steps
        .flat_map(|s| sizes_in(&s).collect::<Vec<_>>())
        .collect();
    let mut its: BTreeSet<usize> = plan.even.intersection(&used).copied().collect();
    if its.is_empty() {
        // The formulas of the part have lost them on the way, and a guess is never without a mark.
        its = used;
    }
    let names: Vec<String> = its.iter().map(|i| format!("{{{i}}}")).collect();
    plan.assumed.push(format!(
        "{CHECK_THESE}{}, because only a middle line gives a place there, and {why}",
        names.join(", ")
    ));
    let text = format!("{BY_THE_LINE}, and {why}");
    plan.rounded
        .extend(its.into_iter().map(|i| (i, text.clone())));
    plan
}
