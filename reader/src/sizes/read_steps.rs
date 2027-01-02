//! Two larger steps of reading a page, which `read.rs` calls: the places at which a size can stand, and which text stands at which
//! place. They were in read.rs and are unchanged. The third one, the unit that a drawing names, is in named.rs.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::angles::fans_of;
use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::assign::{Done, Got, assign, key};
use super::depth::depths_at_lines;
use super::doubt::Doubt;
use super::geometry::middle;
use super::ground::Ground;
use super::join::{Candidate, Candidates, Drawn, Item, Leader, candidates};
use super::leaders::{circles_at, circles_of, leaders_of};
use super::nearest::nearest;
use super::pairs::pairs_of;
use super::places::at_lines;
use super::run::Run;
use super::scale::{Lines, is_off, lengths_say};
use super::swapped::swapped;
use super::twin::twins;
use super::zero_edge::{self, Tie};
use super::zero_rows::Rows;
use super::{Unit, none};
use crate::shapes::distance;
use std::collections::HashSet;

pub fn drawn_of(ground: &Ground, arrows: Arrows, runs: &[Run], sheet: &Sheet) -> Drawn {
    let mut found = pairs_of(ground, &arrows, runs);
    none::no_places(&mut found, sheet);
    let circles = circles_of(ground, &HashSet::new());
    for d in &mut found.pairs {
        let centre = middle(d.p, d.q);
        d.circle = circles.iter().position(|c| {
            c.sweep > 1.0
                && (c.radius - d.long / 2.0).abs() < 0.4
                && distance(c.centre, centre) < 0.4
        });
    }
    let mut all = Vec::new();
    for arrow in found.left {
        let a = &arrows.all[arrow];
        for at in circles_at(ground, a, &circles) {
            let paths = leaders_of(ground, &arrows.ends, a).into_iter();
            all.extend(paths.map(|path| Leader {
                arrow,
                path,
                circle: at.circle,
                needs: at.needs,
            }));
        }
    }
    Drawn {
        fans: fans_of(ground, &arrows),
        arrows,
        pairs: found.pairs,
        open: found.open,
        leaders: all,
        circles,
    }
}

/// Which text stands at which place, and what the lengths of the lines say.
pub struct Joined {
    pub items: Vec<Item>,
    pub done: Done,
    pub head: Vec<usize>,
    pub callouts: Vec<super::note_count::Callout>,
    pub lines: Option<Lines>,
}

/// The numbers at the arrows and those of the rows from a zero, first without the scale and then with it.
fn in_rows(
    items: &mut Vec<Item>,
    sheet: &mut Sheet,
    list: &[Candidate],
    rows: &Rows,
    drawn: &mut Drawn,
) -> (Done, Option<Lines>) {
    let without = |ties: &[Tie]| -> Vec<Candidate> {
        let is_free = |c: &&Candidate| !ties.iter().any(|t| t.item == c.item);
        list.iter().filter(is_free).copied().collect()
    };
    let mut ties = rows.tie(rows.scale(), drawn);
    let mut done = assign(items, &without(&ties), drawn, None, &[]);
    done.extend(ties.iter().map(|t| (t.item, t.got)));
    let lines = lengths_say(items, &done, drawn);
    let Some(scale) = lines.as_ref().map(|l| l.per_point) else {
        rows.close(items, sheet, &mut ties);
        done.retain(|i, _| *i < rows.before);
        zero_edge::put(ties, items, &mut done, false);
        return (done, lines);
    };
    let mut ties = rows.tie(Some(scale), drawn);
    let at_arrows = assign(items, list, drawn, Some(scale), &[]);
    let fits = |i: usize, got: &Got| {
        let long = drawn.length_of(items[i].main.sort, &got.place);
        items[i].main.value.is_some_and(|v| !is_off(v, long, scale))
    };
    // What stands at arrows and fits there stays there.
    ties.retain(|t| !at_arrows.get(&t.item).is_some_and(|g| fits(t.item, g)));
    rows.close(items, sheet, &mut ties);
    done = assign(items, &without(&ties), drawn, Some(scale), &[]);
    zero_edge::put(ties, items, &mut done, true);
    let lines = lengths_say(items, &done, drawn).or(lines);
    (done, lines)
}

/// `behind`: the sizes among the lines of a crowded view, and those that only the second reader of a picture saw, by their text. The
/// others find their lines and the scale first. Not so in the rows from a zero edge: there all numbers are tied together (`in_rows`).
pub fn join(
    mut items: Vec<Item>,
    behind: &HashSet<usize>,
    runs: &[Run],
    sheet: &mut Sheet,
    drawn: &mut Drawn,
    ground: &Ground,
    unit: Option<Unit>,
) -> Joined {
    let rows = Rows::new(&mut items, runs, sheet, (ground, &drawn.arrows), unit);
    let notes: Vec<&Run> = (0..runs.len())
        .filter(|i| sheet.others[*i] == Some(Why::Note))
        .map(|i| &runs[i])
        .collect();
    let Candidates {
        list,
        head,
        callouts,
    } = candidates(&items[..rows.before], Some(&notes), drawn, ground);
    let is_late = |c: &Candidate| behind.contains(&items[c.item].id);
    let (late, list): (Vec<_>, Vec<_>) = list.into_iter().partition(is_late);
    let (mut done, lines) = in_rows(&mut items, sheet, &list, &rows, drawn);
    let drawn = &*drawn;
    let per_point = lines.as_ref().map(|l| l.per_point);
    let late: Vec<_> = late
        .into_iter()
        .filter(|c| !done.contains_key(&c.item))
        .collect();
    let before: Vec<_> = done.values().map(|got| key(drawn, &got.place)).collect();
    done.extend(assign(&items, &late, drawn, per_point, &before));
    for (item, got) in at_lines(runs, sheet, unit, drawn, ground, &done, per_point) {
        sheet.others[item.id] = None;
        done.insert(items.len(), got);
        items.push(item);
    }
    depths_at_lines(&mut items, unit, drawn, ground, &mut done, per_point);
    if let Some(scale) = per_point {
        twins(&mut done, &items, drawn, scale);
        let all: Vec<Candidate> = list.iter().chain(&late).copied().collect();
        for [a, b] in swapped(&done, &items, &all, drawn, scale) {
            for (i, other) in [(a, b), (b, a)] {
                let text = items[other].main.text.clone();
                items[i].main.doubt(Doubt::Swapped(text));
            }
        }
    }
    nearest(&mut done, &items, drawn, ground, per_point);
    Joined {
        items,
        done,
        head,
        callouts,
        lines,
    }
}
