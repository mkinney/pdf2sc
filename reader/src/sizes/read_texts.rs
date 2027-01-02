//! The first two of the five steps of reading a page (read.rs): its texts with the sheet around the part, and what each text says
//! with the unit. Moved out of read.rs.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::areas::{Why, sheet_of};
use super::arrows::{Arrows, arrows_of};
use super::bare_ends::bare_ends;
use super::budget::Budget;
use super::callouts::callouts;
use super::doubt::Doubt;
use super::dual_text::part_rows;
use super::glued::spaced;
use super::ground::Ground;
use super::guard::unknown_beside;
use super::inspected::Numbered;
use super::inspection;
use super::join::Item;
use super::kinds;
use super::letters::strange;
use super::named::named;
use super::pairs::pairs_of;
use super::places::in_views;
use super::run::{Run, runs_of};
use super::seams::{Seen, Statements, Taken, Texts};
use super::second::second_units;
use super::two_lines::apart;
use super::unclear::has_second;
use super::unit_rule::Heard;
use super::words::read_drawn;
use super::words_of::conversions;
use super::works::set_aside;
use super::{By, Unit, none};
use crate::Page;
use crate::shapes::Point;
use std::collections::HashSet;

pub fn item(runs: &[Run], id: usize, unit: Option<Unit>) -> Option<Item> {
    Item::of(id, runs[id].clone(), read_drawn(&runs[id], unit))
}

/// What the free texts say when the drawing has this unit.
pub fn take(runs: &[Run], others: &[Option<Why>], unit: Option<Unit>) -> Vec<Item> {
    let free = (0..runs.len()).filter(|i| others[*i].is_none() && !runs[*i].nil);
    free.filter_map(|i| item(runs, i, unit)).collect()
}

/// The texts of the page as they are without the numbers that an inspector put on it (#366).
/// `bare`: the ends of dimension lines with nothing there, when they are known.
fn without_numbers(
    page: &Page,
    known: &HashSet<usize>,
    bare: &[[Point; 2]],
) -> (Vec<Run>, Ground, Vec<Numbered>) {
    let fresh = || {
        let mut ground = Ground::without(page, known);
        ground.bare.extend(bare);
        ground
    };
    let mut ground = fresh();
    let found = inspection::found(&ground);
    if !found.is_empty() {
        let numbered = inspection::take(&found, &mut ground);
        let runs = runs_of(&mut ground);
        if !inspection::is_named(&found, &runs) {
            return (runs, ground, numbered);
        }
        ground = fresh();
    }
    (runs_of(&mut ground), ground, Vec::new())
}

/// The same with the ends of dimension lines that have nothing there (bare_ends.rs), and all arrows. Two numbers with such a line
/// between them are no limits of one size, so the texts are put together once more when there is one.
fn with_bare_ends(
    page: &Page,
    known: &HashSet<usize>,
) -> (Vec<Run>, Ground, Vec<Numbered>, Arrows) {
    let mut all = without_numbers(page, known, &[]);
    let mut arrows = arrows_of(&all.1);
    if !page.scanned {
        let first = bare_ends(&all.1, &all.0, &arrows);
        if !first.is_empty() {
            let many = all.1.lines.len();
            all = without_numbers(page, known, &first);
            // The arrows name their lines by number: not the same when the circles of an inspection went in one of the two only.
            if all.1.lines.len() != many {
                all.1.bare.clear();
                arrows = arrows_of(&all.1);
            }
            all.1.bare = bare_ends(&all.1, &all.0, &arrows);
            arrows = arrows_of(&all.1);
        }
    }
    (all.0, all.1, all.2, arrows)
}

/// Step 1 (slice 3): the texts of a page as a person sees them, and which of them belong to the sheet and not to the part.
/// `known`: the texts of the page that something else has read. One page at a time in a thread: the limit on work is one counter
/// for each thread, and only `sizes_of` says that it was reached, so what the steps show before that can be incomplete.
pub fn texts_of<'a>(page: &'a Page, known: &HashSet<usize>) -> Texts<'a> {
    let budget = Budget::begin();
    let (mut runs, ground, numbered, arrows) = with_bare_ends(page, known);
    apart(&mut runs);
    if page.scanned {
        runs.iter_mut().for_each(|r| r.text = spaced(&r.text));
    }
    let unknown = unknown_beside(&ground, &arrows, &runs);
    let tips: Vec<_> = arrows.all.iter().map(|a| a.tip).collect();
    let mut sheet = sheet_of(&ground, &runs, &arrows);
    set_aside(&runs, &mut sheet.others);
    let boxed = |why: &Option<Why>| matches!(why, Some(Why::Table | Why::Zone | Why::Outside));
    if sheet.others.iter().any(boxed) {
        none::keep_balloons(&mut sheet, &tips, &runs);
        none::no_cells(&pairs_of(&ground, &arrows, &runs).pairs, &mut sheet);
    }
    part_rows(&mut runs, &mut sheet.others);
    let tables = conversions(&runs);
    for i in &tables {
        sheet.others[*i] = Some(Why::Table);
    }
    let seen = Seen {
        page,
        budget,
        ground,
        runs,
        sheet,
        unknown,
        numbered,
    };
    Texts {
        seen,
        arrows,
        tables,
    }
}

/// Step 2 (slice 4): what each free text says. `chosen`: the unit that a person chose. The numbers are read in it, whatever the
/// drawing names.
pub fn statements_of(texts: Texts<'_>, chosen: Option<Unit>) -> Statements<'_> {
    statements_as(texts, chosen, Try::default())
}

/// A page that is read once more (tries.rs).
#[derive(Clone, Copy, Default)]
pub struct Try {
    /// The unit of the sizes that name none, when nothing on the sheet says it.
    pub unit: Option<Unit>,
    /// Without the only word that names a unit (unit_word.rs).
    pub is_deaf: bool,
    /// The unit of the general tolerance, when the words name the other one.
    pub against: Option<Unit>,
    /// Which words name the unit.
    pub heard: Heard,
}

pub(super) fn statements_as(texts: Texts<'_>, chosen: Option<Unit>, tried: Try) -> Statements<'_> {
    let Texts {
        mut seen,
        arrows,
        tables,
    } = texts;
    let tips: Vec<_> = arrows.all.iter().map(|a| a.tip).collect();
    let views = none::in_views(&seen.sheet, &tips, &seen.runs);
    let mut named = named(
        &seen.runs,
        &seen.sheet.others,
        &views,
        &tables,
        &seen.ground,
        tried,
        seen.page.scanned,
    );
    if let Some(unit) = tried.unit {
        named.unit.get_or_insert((unit, By::Sizes));
        named.units = vec![unit];
    }
    let by = named.unit.map(|n| n.0);
    let unit = chosen.or(by);
    if let Some(unit) = unit {
        named.dual.put(&mut seen.runs, unit);
    }
    named.dual.free(&seen.runs, &mut seen.sheet.others);
    let crowded = in_views(&seen.runs, &mut seen.sheet, unit, &arrows);
    callouts(&mut seen.runs, &mut seen.sheet.others, &seen.ground, unit);
    // The texts of the sheet come first, then those without a size, then loose numbers: in a crowd, the first ones find room in
    // the name of a size.
    let is_of_sheet: Vec<bool> = seen.sheet.others.iter().map(Option::is_some).collect();
    let mut items = take(&seen.runs, &seen.sheet.others, unit);
    for item in items.iter_mut().filter(|i| crowded.contains(&i.id)) {
        item.main
            .doubt(Doubt::Where("among many lines, as in a table"));
    }
    let taken: HashSet<usize> = items.iter().map(|i| i.id).collect();
    for (i, r) in seen.runs.iter().enumerate() {
        if seen.sheet.others[i].is_none() && !taken.contains(&i) {
            let odd = strange(&r.text);
            seen.sheet.others[i] = Some(if odd { Why::Strange } else { Why::Note });
        }
    }
    let is_text: Vec<bool> = seen.sheet.others.iter().map(Option::is_some).collect();
    let second = second_units(&mut items, unit, &seen.ground, &named.dual);
    let taken = Taken {
        unit,
        own: unit.filter(|unit| by.is_none_or(|by| by == *unit)),
        is_chosen: chosen.is_some(),
        is_both: named.dual.main.is_some() || second.len() > items.len() / 2,
    };
    if let Some(own) = taken.own {
        kinds::own_signs(&mut items, own);
    }
    for s in second {
        let why = if s.may_count {
            Why::Joined
        } else {
            Why::Second
        };
        seen.sheet.others[s.id] = Some(why);
        seen.unknown.is_second(&seen.runs[s.id]);
        if let Some(main) = s.in_square {
            seen.unknown.is_second(&seen.runs[main]);
        }
    }
    let mut late = crowded;
    let is_late = |i: &usize| has_second(&seen.runs[*i], &seen.ground);
    late.extend((0..seen.runs.len()).filter(is_late));
    Statements {
        seen,
        arrows,
        named,
        taken,
        late,
        is_of_sheet,
        is_text,
        items,
    }
}
