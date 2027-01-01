//! The sizes of a sheet that stand there in mm and in inches, beside each other in one text or above each other: which numbers are
//! one size, and in which unit the sheet is. Both are judged once, for the whole sheet; what reads the numbers follows it.
//! Provenance: original code; the rule is in docs/decisions/201-ends-and-units.md (#301).

use super::areas::Why;
use super::convert::{Two, Written};
use super::dual_text::{Form, Twin, first_unit};
use super::join::Item;
use super::main_unit::{Main, Pair, Said, Sign, main_unit};
use super::read_texts::item;
use super::run::{Run, over};
use super::twice::may_count;
use super::{Both, Unit, words_of};
use std::collections::HashSet;

/// Numbers above each other without a bracket and without a unit are one size only when so many of them are, and most of the sheet.
const BARE: usize = 3;
/// The same for round brackets, which can hold a count or a size for reference.
const ROUND: usize = 2;
/// So many that agree make one that does not agree a slip.
const FOR_SLIP: usize = 2;
/// How far a slip may be from its size where no bracket and no unit says that both are one.
const BARE_SLIP: f64 = 0.25;

/// How two numbers above each other say that they are one size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Square,
    Round,
    Named,
    Bare,
}

struct Above {
    way: Way,
    /// The runs of the mm and of the inches.
    ids: [usize; 2],
    pair: Pair,
    away: f64,
}

#[derive(Default)]
pub struct Dual {
    /// None: only a few sizes of the sheet have both, or none.
    pub main: Option<Main>,
    pub both: Option<Both>,
    twins: Vec<(usize, Twin)>,
    /// The runs of the mm and of the inches of one size, by the first of their texts.
    above: HashSet<[usize; 2]>,
}

fn agrees(two: &Two) -> bool {
    [Unit::Mm, Unit::Inch].iter().any(|u| two.agrees(*u))
}

fn pair_of(twin: &Twin) -> Option<Pair> {
    let first = twin.first_unit()?;
    let [a, b] = &twin.parts;
    let unit_of = |i: usize| match i {
        0 => first,
        _ => super::main_unit::other(first),
    };
    Some(Pair {
        two: Two::new(a.number, first, b.number),
        in_brackets: twin.inside.map(unit_of),
        first,
        limits: match (a.has_limits, b.has_limits) {
            (true, false) => Some(unit_of(0)),
            (false, true) => Some(unit_of(1)),
            _ => None,
        },
    })
}

/// Can these two be one size, `up` above `down`?
fn above(up: &Item, down: &Item) -> Option<Above> {
    let (r, q) = (&up.run, &down.run);
    let away = r.y - q.y;
    if away < 0.5 * r.size || away > 2.0 * r.size || !r.same_way(q) || over(r, q) < 0.0 {
        return None;
    }
    if up.main.sort != down.main.sort && up.main.signed && down.main.signed {
        return None;
    }
    let (a, b) = (Written::of(&up.main.text)?, Written::of(&down.main.text)?);
    let names = [up.main.unit, down.main.unit];
    let first = first_unit([a, b], names)?;
    let has = |c: char| [r, q].map(|r| r.text.contains(c));
    let (way, inside) = match (has('['), has('(')) {
        ([true, false], _) => (Way::Square, Some(first)),
        ([false, true], _) => (Way::Square, Some(super::main_unit::other(first))),
        ([true, true], _) | (_, [true, true]) => return None,
        (_, [true, false]) => (Way::Round, Some(first)),
        (_, [false, true]) => (Way::Round, Some(super::main_unit::other(first))),
        _ if names.iter().all(Option::is_some) => (Way::Named, None),
        _ => (Way::Bare, None),
    };
    if way == Way::Round && (may_count(&r.text) || may_count(&q.text)) {
        return None;
    }
    let of = |i: &Item| i.main.tolerance.is_some();
    let limits = match (of(up), of(down)) {
        (true, false) => Some(first),
        (false, true) => Some(super::main_unit::other(first)),
        _ => None,
    };
    let two = Two::new(a, first, b);
    let off = (two.mm.value / two.inch.value / super::convert::INCH - 1.0).abs();
    if way == Way::Bare && !agrees(&two) && off > BARE_SLIP {
        return None;
    }
    let ids = match first {
        Unit::Mm => [up.id, down.id],
        Unit::Inch => [down.id, up.id],
    };
    Some(Above {
        way,
        ids,
        pair: Pair {
            two,
            in_brackets: inside,
            first,
            limits,
        },
        away,
    })
}

/// Each number is in one pair at most: first those that agree, then the nearest.
fn all_above(items: &[Item]) -> Vec<Above> {
    let mut found: Vec<Above> = Vec::new();
    for up in items {
        found.extend(items.iter().filter_map(|down| above(up, down)));
    }
    let slip = |a: &Above| !agrees(&a.pair.two);
    found.sort_by(|a, b| {
        let by = slip(a).cmp(&slip(b));
        by.then(a.away.total_cmp(&b.away))
    });
    let mut used = HashSet::new();
    found.retain(|a| {
        let free = a.ids.iter().all(|i| !used.contains(i));
        if free {
            used.extend(a.ids);
        }
        free
    });
    found
}

/// `free`: the runs that can be sizes.
fn find(runs: &[Run], free: &[usize]) -> (Vec<(usize, Twin)>, Vec<Above>, Vec<Item>) {
    let twins = free.iter().filter(|i| runs[**i].frame.is_none());
    let twins = twins.filter_map(|i| Some((*i, Twin::of(&runs[*i])?)));
    let mut twins: Vec<_> = twins.filter(|t| t.1.first_unit().is_some()).collect();
    let good = |form: Form| {
        let all = twins.iter().filter(|t| t.1.form == form);
        all.filter(|t| t.1.agrees()).count()
    };
    let enough = [Form::Square, Form::Round, Form::Bare].map(|f| (f, good(f) >= FOR_SLIP));
    twins.retain(|(_, twin)| {
        let enough = enough.contains(&(twin.form, true));
        // A bar between two numbers says little when it stands there once.
        let is_one = enough || (twin.agrees() && twin.form != Form::Bare);
        // 51 (2) can be two holes of 51, also where each such number is its size converted: it stays a question.
        is_one && !twin.can_count
    });
    let taken: HashSet<usize> = twins.iter().map(|t| t.0).collect();
    let items = free.iter().filter(|i| !taken.contains(i));
    let items = items.filter_map(|i| item(runs, *i, None));
    let items = items.filter(|i| i.main.is_plain() && i.more.is_empty() && !i.main.loose);
    let mut items: Vec<Item> = items.collect();
    let mut pairs = all_above(&items);
    let good = |way: Way| {
        let all = pairs.iter().filter(|a| a.way == way);
        all.filter(|a| agrees(&a.pair.two)).count()
    };
    let rest = items.len().saturating_sub(2 * pairs.len());
    let is_way = [Way::Square, Way::Named, Way::Round, Way::Bare].map(|way| {
        let n = good(way);
        let is = match way {
            Way::Square | Way::Named => true,
            Way::Round => n >= ROUND && n >= rest,
            Way::Bare => n >= BARE && n >= rest,
        };
        (way, is, n >= FOR_SLIP)
    });
    pairs.retain(|a| {
        let slip = !agrees(&a.pair.two);
        let mut ways = is_way.iter().filter(|w| w.0 == a.way);
        ways.any(|(_, is, enough)| *is && (!slip || *enough))
    });
    let taken: HashSet<usize> = pairs.iter().flat_map(|a| a.ids).collect();
    items.retain(|i| !taken.contains(&i.id));
    (twins, pairs, items)
}

/// Is it a sheet with two units, and not one of one unit with a second number at a few places?
fn is_dual(pairs: usize, alone: usize) -> bool {
    pairs > 0 && (pairs >= alone || (pairs >= BARE && 4 * pairs >= alone))
}

fn both(pairs: &[(Pair, [String; 2])], main: &Main) -> Option<Both> {
    let good = pairs.iter().filter(|(p, _)| p.two.agrees(main.unit));
    let far = good.max_by(|a, b| a.0.two.apart().total_cmp(&b.0.two.apart()))?;
    let [mm, inch] = far.1.clone();
    Some(Both {
        mm,
        inch,
        apart: far.0.two.apart(),
        by: main.by,
        against: main.against.clone(),
        mixed: main.mixed,
    })
}

impl Dual {
    /// `others`: why a run is no size. `views`: the runs that look like a table and stand among the lines of a view. `tables`: those
    /// of a table of conversions. `second`: those that only the second reader of a picture saw: their words
    /// do not say the unit, and only speak against it.
    pub fn of(
        runs: &[Run],
        others: &[Option<Why>],
        views: &[usize],
        tables: &HashSet<usize>,
        second: &HashSet<usize>,
    ) -> Self {
        let is_free =
            |i: &usize| (others[*i].is_none() || views.contains(i)) && !tables.contains(i);
        let free: Vec<usize> = (0..runs.len())
            .filter(|i| is_free(i) && !runs[*i].nil && runs[*i].has_digit())
            .collect();
        let (twins, above, rest) = find(runs, &free);
        let mut pairs: Vec<(Pair, [String; 2])> = Vec::new();
        for (_, twin) in &twins {
            if let Some(pair) = pair_of(twin) {
                let [a, b] = twin.parts.clone().map(|p| p.text);
                let texts = if pair.first == Unit::Mm {
                    [a, b]
                } else {
                    [b, a]
                };
                pairs.push((pair, texts));
            }
        }
        for a in &above {
            pairs.push((a.pair, a.ids.map(|i| runs[i].text.clone())));
        }
        let in_brackets = |i: &Item| i.run.text.starts_with(['[', '(']);
        // A number in brackets whose size was not found: then a size alone can have lost its second number too.
        let is_whole = !rest.iter().any(in_brackets);
        let sure = rest.iter().filter(|i| i.main.doubts.is_empty());
        let sure = sure.filter(|i| others[i.id].is_none() && !in_brackets(i));
        let (named, nameless): (Vec<&Item>, Vec<&Item>) = sure.partition(|i| i.main.unit.is_some());
        let good = pairs.iter().filter(|p| agrees(&p.0.two)).count();
        let mut out = Self {
            twins,
            ..Self::default()
        };
        if !is_dual(good, named.len() + nameless.len()) {
            out.twins.retain(|t| t.1.agrees());
            return out;
        }
        let own: HashSet<usize> = above.iter().flat_map(|a| a.ids).collect();
        let is_word = |i: &usize| ![tables, second, &own].iter().any(|s| s.contains(i));
        let words = words_of::words_of(runs, others, (0..runs.len()).filter(is_word));
        let said = Said {
            pairs: pairs.iter().map(|p| p.0).collect(),
            alone: named.iter().filter_map(|i| i.main.unit).collect(),
            nameless: if is_whole { nameless.len() } else { 0 },
            notes: words.notes,
            title: words.title,
            general: words.general,
        };
        out.main = main_unit(&said);
        if let Some(main) = &mut out.main {
            let quiet = second.iter().copied();
            let quiet = quiet.filter(|i| !tables.contains(i) && !own.contains(i));
            let words = words_of::words_of(runs, others, quiet);
            let mut units = words.notes.iter().chain(&words.title);
            if units.any(|u| *u != main.unit) && !main.against.contains(&Sign::Note) {
                main.against.push(Sign::Note);
            }
        }
        let told = out.main.as_ref().filter(|main| !main.is_said(&said));
        out.both = told.and_then(|main| both(&pairs, main));
        let first = |i: usize| runs[i].from.first().copied().unwrap_or(usize::MAX);
        out.above = above.iter().map(|a| a.ids.map(first)).collect();
        out
    }

    /// Writes the texts that have both numbers as they are read in this unit.
    pub fn put(&self, runs: &mut [Run], unit: Unit) {
        for (i, twin) in &self.twins {
            twin.put(&mut runs[*i], unit);
        }
    }

    /// Frees the numbers of these sizes that look like cells of a table, because lines stand around them.
    pub fn free(&self, runs: &[Run], others: &mut [Option<Why>]) {
        let ids: HashSet<usize> = self.above.iter().flatten().copied().collect();
        for (r, why) in runs.iter().zip(others) {
            let is_own = r.from.first().is_some_and(|i| ids.contains(i));
            if is_own && *why == Some(Why::Table) {
                *why = None;
            }
        }
    }

    /// Are these two, the mm and the inches, one size above each other? A callout can have more texts by now.
    pub fn is_one(&self, mm: &Run, inch: &Run) -> bool {
        !self.above.is_empty()
            && mm
                .from
                .iter()
                .any(|a| inch.from.iter().any(|b| self.above.contains(&[*a, *b])))
    }
}
