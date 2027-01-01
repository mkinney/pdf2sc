//! The general tolerance of a drawing: what holds for all sizes without one of their own.
//! Provenance: port of `generalOf` in `web/page/read-general.js`, of this repository.

use super::agree::{Common, agreed, is_nothing, together};
use super::areas::Why;
use super::called_basic::settled;
use super::gather::{Finder, LONE_X, NAMED, Said, TABLE, Used, is_strong, is_whole, short};
use super::ground::Ground;
use super::letters::tidy;
use super::limited::{Around, is_of_a_kind};
use super::not_clear::ask_unclear;
use super::rows::Changes;
use super::run::Run;
use super::statement::{For, LONG, Rule, Statement, statement};
use super::unowned::unowned;
use super::untoleranced::note_of;
use super::{Note, Size, Unit};
use std::collections::HashSet;
use std::fmt;

/// Questions that a person gets.
pub(super) const ASKED: usize = 6;

/// Why a text about tolerances is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// It has words that are not known.
    Words,
    Changes,
    /// It is not clear what it is for.
    Alone,
    /// Its value was not found.
    Empty,
    /// A size close by has taken it.
    Beside,
    /// The texts of the sheet do not agree.
    Two,
    /// Words around it can limit it to some sizes.
    Limited,
    /// It names another unit than the rest of the sheet.
    Unit,
    /// It was read from a picture, and a sign of it was not clear.
    Unclear,
}

impl fmt::Display for Open {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Words => "it has words that are not understood",
            Self::Changes => "it stands in the list of changes",
            Self::Alone => "it is not clear which sizes it is for",
            Self::Empty => "no value was found for it",
            Self::Beside => "a size close by has taken it",
            Self::Two => "the sheet says more than one thing",
            Self::Limited => "these words can limit it to some sizes",
            Self::Unit => "the sheet names more than one unit",
            Self::Unclear => "a sign of it was not clear on the picture",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub text: String,
    pub why: Open,
    /// What this side of a sheet that contradicts itself says.
    pub says: Option<Common>,
    /// The texts that stand in it whole, by their number on the page.
    pub(super) from: Vec<usize>,
}

/// What a drawing says about the sizes that have no tolerance of their own. It is only read for sure when it has no questions, and
/// nothing of it is written into a size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct General {
    /// The texts that it was read from.
    pub text: String,
    pub rules: Vec<Rule>,
    pub standard: Option<String>,
    pub unit: Option<Unit>,
    pub in_title: bool,
    /// The texts agree only about the kinds of sizes that this sheet has, and say more.
    pub in_part: bool,
    /// Texts about angles that are not clear, while the rest is.
    pub angles: Vec<String>,
    /// ANGLES ±1° far from each other word about tolerances: taken for all angles, and a person has to look if it is of one place.
    pub alone: Vec<String>,
    /// The note that makes each plain size a basic one, UNTOLERANCED DIMENSIONS ARE BASIC. Then no rule holds, and `text` is what the
    /// sheet says all the same, or empty.
    pub basic: Option<String>,
    pub questions: Vec<Question>,
    /// The texts that it was read from, or that it asks about, by their number on the page.
    pub(super) from: Vec<usize>,
}

impl General {
    /// Does it hold without a question?
    pub fn sure(&self) -> bool {
        self.questions.is_empty() && (self.standard.is_some() || !self.rules.is_empty())
    }
}

/// These are never asked: their numbers belong to a frame, a surface, a scale or a size.
pub(super) fn is_never(why: Why) -> bool {
    matches!(
        why,
        Why::Frame
            | Why::Finish
            | Why::Letter
            | Why::Flag
            | Why::Joined
            | Why::Second
            | Why::Strange
            | Why::Nil
            | Why::Scale
            | Why::Work(_)
    )
}

/// Does it have a length with a ±, and words that are not known: HOLES ±0.1?
pub(super) fn is_value(s: &Statement) -> bool {
    s.unknown > 0 && s.turns.iter().any(|turned| !turned)
}

fn asked(questions: &[Question]) -> Vec<usize> {
    questions.iter().flat_map(|q| q.from.clone()).collect()
}

/// `others`: why a text is no size, so that no size at a line of its own is ever asked here. `units`: those that the drawing names.
/// `sizes`, `notes`: what was read.
pub fn general_of(
    runs: &[Run],
    ground: &Ground,
    others: &[Option<Why>],
    units: &[Unit],
    sizes: &[Size],
    notes: &[Note],
) -> General {
    let Some(note) = note_of(runs, ground, others) else {
        return stated(runs, ground, others, units, sizes, notes, false);
    };
    // Its own words limit no value beside it: they are looked at here, and `is_never` has this reason.
    let mut others = others.to_vec();
    note.from.iter().for_each(|i| others[*i] = Some(Why::Flag));
    let stated = stated(runs, ground, &others, units, sizes, notes, true);
    settled(stated, note)
}

/// What the sheet says about the general tolerance, whatever a note makes of the plain sizes. `noted`: there is such a note, so a
/// tolerance for some sizes only is asked also without a general one that it could limit.
fn stated(
    runs: &[Run],
    ground: &Ground,
    others: &[Option<Why>],
    units: &[Unit],
    sizes: &[Size],
    notes: &[Note],
    noted: bool,
) -> General {
    let is_short = |i: &usize| runs[*i].text.chars().count() < LONG;
    let say = |i: usize| (i, statement(&runs[i].text));
    let is_free = |i: &usize| others[*i].is_some_and(|w| !is_never(w));
    let list: Vec<Said> = (0..runs.len())
        .filter(|i| is_free(i) && is_short(i))
        .filter(|i| runs[*i].frame.is_none() || others[*i] == Some(Why::Title))
        .map(say)
        .collect();
    // Texts that a size close by has taken to itself. They are never used, only asked when nothing else is found.
    let taken = |i: &usize| others[*i] == Some(Why::Joined);
    let all = (0..runs.len()).filter(|i| taken(i) && is_short(i));
    let besides: Vec<Said> = all.map(say).collect();
    let mut finder = Finder::new(runs, others);
    let changes = match list.iter().any(|(_, s)| is_strong(s)) {
        true => Changes::of(runs),
        false => Changes::default(),
    };
    finder.sort(&list, &changes);
    let named = finder.name();
    let is_far =
        |(i, s): &&Said| is_value(s) && is_of_a_kind(&runs[*i].text) && !changes.has(runs, *i);
    let for_some: Vec<usize> = list.iter().filter(is_far).map(|s| s.0).collect();
    if noted {
        // MACH ±1° BEND ±2° without the word angle: no angle is a basic one while that is not clear.
        let of_angles = |(i, s): &&Said| {
            s.unknown > 0
                && !s.turns.is_empty()
                && s.turns.iter().all(|turned| *turned)
                && is_of_a_kind(&runs[*i].text)
                && !changes.has(runs, *i)
        };
        let all = list.iter().filter(of_angles).map(|s| s.0);
        let asked = asked(&finder.questions);
        let new = all.filter(|i| !finder.angles.contains(i) && !asked.contains(i));
        let new: Vec<usize> = new.collect();
        finder.angles.extend(new);
    }
    // ANGLES ±1° alone can speak of one place; near other words about tolerances it is general.
    let own = finder.used.iter().map(|u| (u.id, &u.s));
    let rest = finder.labels.iter().chain(&list).chain(&besides);
    let strong = own.chain(rest.map(|(i, s)| (*i, s)));
    let anchors: HashSet<usize> = strong.filter(|(_, s)| is_strong(s)).map(|a| a.0).collect();
    // Of each text whether it is near one of them.
    let near = |i: usize| anchors.iter().any(|o| finder.away(i, *o) < 25.0);
    let labels: Vec<(usize, Option<For>)> = finder
        .labels
        .iter()
        .filter(|(i, _)| !named.contains(i) && near(*i))
        .map(|(i, s)| (*i, s.label))
        .collect();
    let mut sure_ids: HashSet<usize> = finder
        .used
        .iter()
        .chain(&finder.weak)
        .map(|u| u.id)
        .filter(|i| near(*i))
        .collect();
    // .XXX without a value: it was not found. One letter X can be anything.
    for (i, label) in labels {
        match label {
            Some(For::Decimals(_)) if !LONE_X.is(&tidy(&runs[i].text)) => {
                finder.ask(i, Open::Empty);
            }
            Some(For::Angles) => finder.angles.push(i),
            _ => {}
        }
    }
    let used = std::mem::take(&mut finder.used);
    for u in used.iter().filter(|u| !sure_ids.contains(&u.id)) {
        finder.ask(u.id, Open::Alone);
    }
    let weak = std::mem::take(&mut finder.weak);
    let has_angle = |u: &&Used| u.s.rules.iter().any(|r| r.of == For::Angles);
    // ANGLES ±1° with no other word about tolerances near it is the one of all angles, marked, unless the sheet has another one.
    let is_open = |u: &&Used| u.s.classed && !sure_ids.contains(&u.id);
    let alone: Vec<&Used> = weak.iter().filter(is_open).collect();
    let mut named = used.iter().chain(&weak);
    let mut alone: Vec<usize> = alone.iter().map(|u| u.id).collect();
    if named.any(|u| sure_ids.contains(&u.id) && has_angle(&u)) {
        for i in std::mem::take(&mut alone) {
            finder.ask(i, Open::Alone);
        }
    }
    sure_ids.extend(&alone);
    let sure = used.iter().chain(&weak);
    let sure: Vec<&Used> = sure.filter(|u| sure_ids.contains(&u.id)).collect();
    if sure.is_empty() || sure.iter().any(has_angle) {
        for i in std::mem::take(&mut finder.angles) {
            finder.ask(i, Open::Words);
        }
    }
    let angles = finder.angles.iter().take(3);
    let whole = |i: &&usize| is_whole(&tidy(&runs[**i].text));
    let mut out = General {
        from: angles.clone().filter(whole).copied().collect(),
        angles: angles.map(|i| short(&tidy(&runs[*i].text))).collect(),
        alone: alone.iter().map(|i| short(&tidy(&runs[*i].text))).collect(),
        ..General::default()
    };
    // HOLES ±0.1 says so wherever it stands. With a note about the plain sizes it is asked by itself when there is nothing else that
    // it limits.
    let is_length =
        |u: &&&Used| u.s.standard.is_some() || u.s.rules.iter().any(|r| r.of != For::Angles);
    let has_length = sure.iter().any(|u| is_length(&u));
    if noted {
        let mut known = asked(&finder.questions);
        if !has_length {
            let new = for_some.iter().filter(|i| !known.contains(i)).copied();
            let new: Vec<usize> = new.collect();
            new.iter().for_each(|i| finder.ask(*i, Open::Limited));
            for i in std::mem::take(&mut finder.nameless) {
                finder.ask(i, Open::Alone);
            }
            known = asked(&finder.questions);
        }
        known.extend(used.iter().chain(&weak).flat_map(Used::ids));
        known.extend(&finder.angles);
        for i in unowned(runs, others, sizes, &known) {
            let is_old = changes.has(runs, i);
            finder.ask(i, if is_old { Open::Changes } else { Open::Limited });
        }
    }
    // With such a note only some of them stay, so none is left out here (called_basic.rs).
    let most = if noted { usize::MAX } else { ASKED };
    if sure.is_empty() {
        if finder.questions.is_empty() {
            for (i, _) in finder.labels.clone().iter().filter(|(_, s)| s.speaks) {
                finder.ask(*i, Open::Empty);
            }
        }
        if finder.questions.is_empty() {
            for (i, s) in &besides {
                let text = &runs[*i].text;
                let is_rule = s.speaks || s.standard.is_some() || NAMED.is(text) || TABLE.is(text);
                if is_rule || (s.unless && !s.rules.is_empty()) {
                    finder.ask(*i, Open::Beside);
                }
            }
        }
        out.questions = finder.questions;
        out.questions.truncate(most);
        out.from.extend(asked(&out.questions));
        return out;
    }
    // A value that other words can limit is not taken for all sizes, and no press takes it for them.
    let own: HashSet<usize> = sure
        .iter()
        .flat_map(|u| [Some(u.id), u.name])
        .flatten()
        .collect();
    let can = |i: &usize| others[*i].is_none_or(|w| w == Why::Joined || !is_never(w));
    let values = list.iter().chain(&besides).filter(|(_, s)| is_value(s));
    let around = Around {
        runs,
        ground,
        texts: (0..runs.len())
            .filter(|i| !own.contains(i) && can(i) && is_short(i))
            .collect(),
        values: values.map(|v| v.0).collect(),
        is_size: others.iter().map(Option::is_none).collect(),
    };
    let mut limits: Vec<(usize, &Used)> = Vec::new();
    for u in sure.iter().take(60) {
        let by = [Some(u.id), u.name].into_iter().flatten();
        let by = by.filter_map(|i| around.limit_of(i)).next();
        if let Some(by) = by.filter(|by| !limits.iter().any(|l| l.0 == *by)) {
            limits.push((by, u));
        }
    }
    let beside = limits.len();
    if let Some(u) = sure.iter().find(is_length) {
        let asked = asked(&finder.questions);
        for i in for_some.iter().filter(|i| !asked.contains(i)) {
            if !limits.iter().any(|l| l.0 == *i) {
                limits.push((*i, u));
            }
        }
    }
    let whole = together(sure.iter().map(|u| &u.s));
    let is_open = whole.is_none() && {
        let fair = |u: &&Used| u.s.standard.is_none() && !u.s.rules.iter().any(is_nothing);
        sure.iter().all(fair)
    };
    let rules: Vec<Rule> = sure.iter().flat_map(|u| u.s.rules.clone()).collect();
    let part = is_open.then(|| agreed(&rules, sizes, notes)).flatten();
    out.in_part = part.is_some();
    let clear = whole.or(part.map(|rules| Common {
        rules,
        standard: None,
    }));
    let mut in_units: Vec<Unit> = Vec::new();
    for unit in sure.iter().flat_map(|u| &u.s.units) {
        if !in_units.contains(unit) {
            in_units.push(*unit);
        }
    }
    out.text = finder.words_of(&sure);
    out.unit = in_units.first().copied();
    out.in_title = sure.iter().all(|u| finder.in_title(u.id));
    let mut questions = Vec::new();
    if units.iter().chain(&in_units).any(|u| *u == Unit::Mm)
        && units.iter().chain(&in_units).any(|u| *u == Unit::Inch)
    {
        questions.push(Question {
            text: short(&out.text),
            why: Open::Unit,
            says: None,
            from: finder.whole(&sure, &out.text),
        });
    }
    questions.extend(limits.iter().enumerate().map(|(n, (by, u))| {
        let (one, other) = (finder.words_of(&[u]), tidy(&runs[*by].text));
        let place = if n < beside { "beside it" } else { "elsewhere" };
        let mut from = finder.whole(&[*u], &one);
        from.extend(is_whole(&other).then_some(*by));
        Question {
            text: format!("{}, and {} {}", short(&one), place, short(&other)),
            why: Open::Limited,
            says: None,
            from,
        }
    }));
    match clear {
        Some(common) => (out.rules, out.standard) = (common.rules, common.standard),
        None => questions.extend(finder.sides(&sure, !limits.is_empty())),
    }
    questions.append(&mut finder.questions);
    ask_unclear(&finder, ground, &changes, &sure, &mut questions);
    questions.truncate(most);
    out.from.extend(asked(&questions));
    out.questions = questions;
    if out.sure() {
        out.from.extend(sure.iter().flat_map(|u| u.ids()));
    }
    out
}
