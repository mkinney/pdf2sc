//! What the check of slice 11 says about the part, as questions at its sizes and as rows of the report, and the one kind of doubt that
//! it may take away: whether a number is right, where other sizes of the sheet say the same number in another way; as a trial of #319 also
//! where its own line proves it (slices/11-check/src/own_line.rs).
//! Provenance: original code. Decision: docs/decisions/319-check-slice.md.

use crate::again::Again;
use crate::ask::Question;
use pdf2sc_check::check::words;
use pdf2sc_check::given::Size;
use pdf2sc_check::own_line::Known;
use pdf2sc_check::part::plain;
use pdf2sc_check::seam::{close_by, proved, proved_by_line};
use pdf2sc_check::verdict::{Finding, Verdict, Weight};
use pdf2sc_sheet::{Claim, Raised, Slice, What};
use std::collections::BTreeMap;

type Doubts = BTreeMap<usize, Vec<Question>>;

/// The question at the size that a finding is about.
fn short(finding: &Finding) -> &'static str {
    match finding {
        Finding::NoPlace { .. } => "the part has nothing where it stands",
        Finding::NotBy { .. } => "the part does not go by it",
        Finding::Contradict { .. } => "it does not agree with other sizes",
        Finding::Nothing { .. } | Finding::NotItsOwn { .. } | Finding::Another { .. } => {
            "does it belong to another place?"
        }
        Finding::Off { .. } => "it does not fit the length of its line",
        Finding::Unproved { .. } => "no line shows how long it is. Is it right?",
        Finding::NoNumber { .. } => "it is a letter without a number",
        Finding::Aslant { .. } => "it runs aslant, and was not compared",
        Finding::NotLaid { .. } => "its view was not compared. Is it right?",
        _ => "look at it",
    }
}

/// What is said with this weight: each finding with its sentence.
fn said(its: &Again, weight: Weight) -> impl Iterator<Item = (&Finding, String)> {
    let sentence = |f: &Finding| {
        let alone = Verdict {
            findings: vec![f.clone()],
            exact: its.verdict.exact,
        };
        words(&its.given, &alone).concat()
    };
    let all = its.verdict.of(weight);
    all.map(move |f| (f, sentence(f)))
}

/// A sentence of the check with each size as the sheet writes it, also where it names the other unit.
fn as_written(its: &Again, text: &str) -> String {
    let one = |word: &str| {
        let bare = word.trim_end_matches(['.', ':', ',', ')']);
        let is = |s: &&Size| {
            let other = !s.words.is_empty() && !s.words.contains(bare);
            other && s.value.is_some_and(|v| plain(v) == bare)
        };
        let size = its.given.sizes.iter().find(is);
        size.map_or(word.into(), |s| {
            format!("{}{}", s.words, &word[bare.len()..])
        })
    };
    text.split(' ').map(one).collect::<Vec<_>>().join(" ")
}

/// The row for a finding, short enough to be read whole.
fn row(finding: &Finding, text: &str) -> String {
    match finding {
        Finding::OneWidth => "All its lines are equally wide: not each one was compared".into(),
        Finding::CannotDraw => "The part has a shape that was not compared in full".into(),
        _ => {
            let first = text.split(". ").next().unwrap_or(text);
            let bare = match (first.find(" (of "), first.find(") ")) {
                (Some(from), Some(to)) if from < to => [&first[..from], &first[to + 1..]].concat(),
                _ => first.into(),
            };
            let bare = bare.replace(" on the sheet", "");
            bare.trim_end_matches('.').into()
        }
    }
}

fn rows(its: &Again, weight: Weight, which: impl Fn(&Finding) -> bool) -> Vec<[String; 2]> {
    let all = said(its, weight).filter(|(f, _)| which(f));
    all.map(|(f, text)| {
        let text = as_written(its, &text);
        [row(f, &text), text]
    })
    .collect()
}

/// Where the part and the sheet differ, or two sizes of the sheet: the row, and all of it.
pub fn differs(its: &Again) -> Vec<[String; 2]> {
    rows(its, Weight::Ask, |_| true)
}

/// What could not be shown, and stands at no size.
pub fn unproved(its: &Again) -> Vec<[String; 2]> {
    rows(its, Weight::Mark, |f| {
        (0..its.taken.len()).all(|n| !f.is_at(n))
    })
}

/// Closes what is asked about the number of this size, when other sizes say it too and nobody doubts those: why, for each.
fn answered(its: &Again, n: usize, doubts: &mut Doubts) -> Vec<String> {
    let i = its.taken[n];
    let own = |w: usize| {
        let all = doubts.get(&its.taken[w]).into_iter().flatten();
        all.filter(|q| !q.of_all && !q.mild)
    };
    let is_doubted = |w: usize| own(w).next().is_some();
    let with = its.verdict.others_say(n).unwrap_or_default();
    let is_said = !with.is_empty() && !with.iter().any(|w| is_doubted(*w));
    let by_others = is_said
        .then(|| proved(&its.given, &its.verdict, n))
        .flatten();
    // Its line may be the wrong one when anything else is asked about it.
    let only_number = own(n).all(|q| q.of_number);
    let known = Known {
        is_doubted: &is_doubted,
        is_by_fit: &|w| its.by_fit.contains(&w),
    };
    let by_line = || proved_by_line(&its.given, &its.verdict, n, &known, &its.fine);
    let why = by_others.or_else(|| only_number.then(by_line).flatten());
    if why.is_none() {
        return Vec::new();
    }
    let Some(all) = doubts.remove(&i) else {
        return Vec::new();
    };
    let mut claim = Claim::only(());
    claim.inherit(all.into_iter().map(|q| Raised {
        by: Slice::Letters,
        what: What::Doubt(q),
    }));
    let is_number = |r: &Raised<Question>| matches!(&r.what, What::Doubt(q) if q.of_number);
    let mut closed = Vec::new();
    close_by(&mut claim, why, is_number, &mut closed);
    let open = claim.into_parts().2.into_iter();
    let open: Vec<Question> = open
        .filter_map(|r| match r.what {
            What::Doubt(q) => Some(q),
            What::Narrow => None,
        })
        .collect();
    if !open.is_empty() {
        doubts.insert(i, open);
    }
    let why = |c: &pdf2sc_sheet::Closed<Question>| match &c.doubt().what {
        What::Doubt(q) => format!("Answered: \"{}\", for {}.", q.whole, c.by_what()),
        What::Narrow => String::new(),
    };
    closed.iter().map(why).collect()
}

/// That the lines are too coarse to show a last digit is so on each sheet with rounded sizes, most of all in thousandths of an inch.
/// It speaks against no size, so it only keeps the check from answering a doubt there (`seam::proved`), and is no new question.
fn is_silent(finding: &Finding) -> bool {
    matches!(finding, Finding::Coarse { .. })
}

/// Puts the marks of the check to its sizes, and takes the doubts away that it may close. Comes back with why, by the number of the
/// size in the file.
pub fn marks(its: &Again, doubts: &mut Doubts) -> Vec<(usize, String)> {
    let mut closed = Vec::new();
    for (n, i) in its.taken.iter().enumerate() {
        let why = answered(its, n, doubts);
        closed.extend(why.into_iter().map(|why| (*i, why)));
    }
    for (finding, whole) in said(its, Weight::Ask).chain(said(its, Weight::Mark)) {
        for (n, i) in its
            .taken
            .iter()
            .enumerate()
            .filter(|(n, _)| finding.is_at(*n))
        {
            let (all, ask) = (doubts.entry(*i).or_default(), short(finding));
            // The reader or the builder can have asked just this.
            if !is_silent(finding)
                && !its.without.contains(&n)
                && all.iter().all(|q| q.short != ask)
            {
                all.push(Question::new(ask, as_written(its, &whole)));
            }
        }
    }
    doubts.retain(|_, all| !all.is_empty());
    closed
}
