//! What is asked about the general tolerance of a picture, because a sign of it was not clear or not read (#309).
//! Provenance: original code; the rule is docs/decisions/309-letters-slice.md, "Where it is used".

use super::areas::Why;
use super::gather::{Finder, NAMED, Used, short};
use super::general::{Open, Question};
use super::ground::Ground;
use super::letters::{readable, tidy};
use super::rows::Changes;
use super::statement::{LONG, statement};
use super::title_values::can_be;
use super::unclear::doubts_of;

/// Adds these questions to the others: the one about what was taken comes first. `sure`: the texts that the tolerance is taken from.
pub fn ask_unclear(
    finder: &Finder,
    ground: &Ground,
    changes: &Changes,
    sure: &[&Used],
    questions: &mut Vec<Question>,
) {
    let runs = finder.runs;
    // In the name of a standard each letter counts, in a row of values only what can change a number.
    let is_unclear = |u: &&&Used| {
        let its = u.ids().into_iter();
        let mut its = its.flat_map(|i| doubts_of(&runs[i], runs, ground));
        its.any(|d| u.s.standard.is_some() || d.is_of_number())
    };
    let unclear: Vec<&Used> = sure.iter().filter(is_unclear).copied().collect();
    if !unclear.is_empty() {
        let text = finder.words_of(&unclear);
        let one = Question {
            text: short(&text),
            why: Open::Unclear,
            says: None,
            from: finder.whole(&unclear, &text),
        };
        questions.insert(0, one);
    }
    // On a picture a rule with a sign that was not read can say something else than the one that is taken.
    let is_short = |i: &usize| runs[*i].text.chars().count() < LONG;
    let unread = |i: &usize| {
        let text = tidy(&runs[*i].text);
        let s = statement(&readable(&text));
        let is_rule = s.speaks || !s.rules.is_empty() || NAMED.is(&text);
        let is_same = || (sure.iter()).any(|u| can_be(&text, &tidy(&runs[u.id].text)));
        ground.pictured && finder.others[*i] == Some(Why::Strange) && is_rule && !is_same()
    };
    let unread = (0..runs.len()).filter(|i| is_short(i) && unread(i) && !changes.has(runs, *i));
    questions.extend(unread.map(|i| Question {
        text: short(&readable(&tidy(&runs[i].text))),
        why: Open::Unclear,
        says: None,
        from: vec![i],
    }));
}
