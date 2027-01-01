//! Which texts are sizes after all, and which are none, once the lines have their numbers.
//! Provenance: port of `atLines` and the end of `readPage` in `web/page/read.js`, of this repository.

use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::assign::{Done, Got, assign, key};
use super::doubt::Doubt;
use super::ground::Ground;
use super::join::{Drawn, Item, candidates};
use super::pairs::Pair;
use super::read_texts::item;
use super::reading::Sort;
use super::rings::is_bolt_circle;
use super::run::Run;
use super::scale::is_off;
use super::words::is_number;
use super::{Unit, none};
use crate::shapes::Point;
use std::collections::HashSet;

/// Pairs of arrows that have no number yet, and are not only another way to see arrows that have one.
pub fn free_of(pairs: &[Pair], done: &Done) -> HashSet<usize> {
    let used: HashSet<usize> = done.values().filter_map(|g| g.place.pair).collect();
    let is_free = |p: &usize| {
        let d = &pairs[*p];
        let mut all = d.not.iter().chain(&d.beside).chain([p]);
        !all.any(|o| used.contains(o))
    };
    (0..pairs.len()).filter(is_free).collect()
}

/// The score of a number beside its line, with less than its own height between them.
const BESIDE: f64 = 1.2;

/// A number of the title block or the edge that stands exactly at a free dimension line is a size after all. A line between two
/// sizes counts only when the number fits its length.
pub fn at_lines(
    runs: &[Run],
    sheet: &Sheet,
    unit: Option<Unit>,
    drawn: &Drawn,
    ground: &Ground,
    done: &Done,
    per_point: Option<f64>,
) -> Vec<(Item, Got)> {
    let hidden = |i: &usize| {
        sheet.others[*i].is_some_and(|w| {
            !matches!(
                w,
                Why::Frame
                    | Why::Scale
                    | Why::Note
                    | Why::Strange
                    | Why::Second
                    | Why::Joined
                    | Why::Tolerance
                    | Why::Nil
                    | Why::Work(_)
            )
        })
    };
    let own = (0..runs.len())
        .filter(hidden)
        .filter_map(|i| item(runs, i, unit));
    let own: Vec<Item> = own.filter(|i| i.main.is_size() && !i.main.loose).collect();
    let free = free_of(&drawn.pairs, done);
    let list = candidates(&own, Some(&[]), drawn, ground).list;
    let near: Vec<_> = list
        .iter()
        .filter(|c| {
            let value = per_point.zip(own[c.item].main.value);
            let fits = |p: usize| {
                value.is_some_and(|(s, v)| {
                    (drawn.pairs[p].long * s - v).abs() < (0.02 * v).max(1.5 * s)
                })
            };
            // One at the edge may stand as far from a free line of exactly its length as any other number does.
            let why = sheet.others[own[c.item].id];
            let at_edge = matches!(why, Some(Why::Zone | Why::Outside));
            let exact = |p: usize| {
                at_edge
                    && free.contains(&p)
                    && value.is_some_and(|(s, v)| !is_off(v, drawn.pairs[p].long, s))
            };
            let near = c.score < 0.6 || c.score < BESIDE && c.place.pair.is_some_and(exact);
            near && c.place.pair.is_none_or(|p| free.contains(&p) || fits(p))
        })
        .copied()
        .collect();
    let taken: Vec<_> = done.values().map(|g| key(drawn, &g.place)).collect();
    let found = assign(&own, &near, drawn, None, &taken);
    let mut out = Vec::new();
    for (i, got) in found {
        let mut item = own[i].clone();
        let Some(why) = sheet.others[item.id] else {
            continue;
        };
        // The roughness at a leader to a round is no diameter: it stays a surface sign.
        if why == Why::Finish && got.place.circle.is_some() && !item.main.signed {
            continue;
        }
        // Lines that touch each other look like a table. An arrow at both ends and the right length say that this is none.
        let exact = got.place.pair.is_some_and(|p| {
            let value = per_point.zip(item.main.value);
            value.is_some_and(|(s, v)| !is_off(v, drawn.pairs[p].long, s))
        });
        let clear = why == Why::Table
            && exact
            && none::only_line(i, &got.place, got.score, &near, &drawn.pairs);
        if !clear {
            item.main.doubt(Doubt::Where(why.said()));
        }
        out.push((item, got));
    }
    out
}

/// Frees the texts among the lines of a crowded view, which look like a table, before the sizes look for their lines: what says by
/// itself that it is a size, by its sign or its tolerance, and what has no number and can belong to one. Gives those sizes.
pub fn in_views(
    runs: &[Run],
    sheet: &mut Sheet,
    unit: Option<Unit>,
    arrows: &Arrows,
) -> HashSet<usize> {
    let tips: Vec<Point> = arrows.all.iter().map(|a| a.tip).collect();
    let mut out = HashSet::new();
    for i in none::in_views(sheet, &tips, runs) {
        let is_size = item(runs, i, unit).is_some_and(|item| {
            let main = item.main;
            let says = main.signed || main.tolerance.is_some();
            main.is_size() && !main.loose && main.value.is_some() && says
        });
        if is_size {
            out.insert(i);
        }
        if is_size || !runs[i].has_digit() {
            sheet.others[i] = None;
        }
    }
    out
}

/// The sizes with their places. A loose number that has none is a note, and a page full of numbers without one dimension line is
/// a table or a text.
pub struct Placed {
    pub items: Vec<Item>,
    pub got: Vec<Option<Got>>,
}

pub fn place(items: Vec<Item>, done: &Done, head: &[usize], sheet: &mut Sheet) -> Placed {
    // A size below another one in the same callout belongs to the same circle.
    let got_of = |i: usize| {
        let top = head.get(i).copied().unwrap_or(i);
        done.get(&i).copied().or_else(|| {
            let above = done
                .get(&top)
                .filter(|g| top != i && g.place.circle.is_some())?;
            let mut got = *above;
            (got.score, got.next, got.moved, got.pushed) = (0.0, None, false, false);
            (items[i].main.is_round() && !is_bolt_circle(&items[i])).then_some(got)
        })
    };
    let got: Vec<Option<Got>> = (0..items.len()).map(got_of).collect();
    let alone = |i: usize| !done.contains_key(&i) && items[i].main.is_size();
    let many = done.is_empty() && (0..items.len()).filter(|i| alone(*i)).count() > 25;
    let is_kept = |i: usize| {
        let main = &items[i].main;
        // On a page with dimension lines a hole or a radius among other words is a size also without one: BORE Ø20 (PART B).
        let short = items[i].run.text.chars().count() <= 40;
        let hole = !done.is_empty() && main.is_round() && short;
        // So is a text that begins with an angle: 30° +1° -2° -3° stood in the list of the notes, and nobody was asked (#301).
        let angle = main.sort == Sort::Angle && short && is_number(&items[i].run.text);
        !alone(i) || (!many && (!main.loose || hole || angle))
    };
    let kept: Vec<bool> = (0..items.len()).map(is_kept).collect();
    let mut out = Placed {
        items: Vec::new(),
        got: Vec::new(),
    };
    for ((item, got), kept) in items.into_iter().zip(got).zip(kept) {
        if kept {
            out.items.push(item);
            out.got.push(got);
        } else {
            sheet.others[item.id] = Some(if many { Why::Table } else { Why::Note });
        }
    }
    out
}
