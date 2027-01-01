//! How often a hole is there holds for every row of its note (#534): `2X Ø9 THRU` over `⌴ Ø14 ↧6` are two holes and two counterbores.
//! Only a row that says that it is of the same hole takes the count, and one with a count of its own keeps it.
//! Provenance: original code.

use super::doubt::{Doubt, Taken};
use super::join::Item;
use super::pattern::patterns;
use super::reading::{About, Reading, Sort};
use super::rings::is_of_a_hole;
use super::unsaid::{shown, text_of};
use std::collections::HashMap;

patterns! {
    THROUGH = any_case(r"\b(?:THRU|THROUGH|DURCH)\b");
    DRILLED = any_case(r"\bDRILL(?:ED)?\b");
    REAMED = any_case(r"\bREAM(?:ED)?\b");
}

/// How the wall of a hole is made. Two rows that say it in the same way are two holes.
#[derive(Clone, Copy, PartialEq)]
enum Made {
    Drilled,
    Reamed,
    Cut,
}

/// What a row of a note says about a hole.
struct Row {
    made: Option<Made>,
    through: bool,
    /// A counterbore or a countersink.
    wider: bool,
    deep: bool,
    /// A depth by itself, without a diameter.
    only_deep: bool,
    value: Option<f64>,
}

fn is_counted(read: &Reading) -> bool {
    read.counted || read.count > 1
}

impl Row {
    /// None: this row is about no hole, or about the circle through the middles of holes.
    fn of(item: &Item) -> Option<Self> {
        let main = &item.main;
        let only_deep = main.sort == Sort::Note(About::Depth);
        let thread = main.sort == Sort::Note(About::Thread);
        let hole = main.sort == Sort::Diameter && is_of_a_hole(item) && !main.reference;
        if !(hole || thread || only_deep) {
            return None;
        }
        let text = text_of(&item.run);
        let named = |w: &String| w == "counterbore" || w == "countersink";
        let about_depth = |r: &Reading| r.sort == Sort::Note(About::Depth);
        let made = [
            (thread, Made::Cut),
            (REAMED.is(&text), Made::Reamed),
            (DRILLED.is(&text), Made::Drilled),
        ];
        Some(Self {
            made: made.into_iter().find(|m| m.0).map(|m| m.1),
            through: THROUGH.is(&text),
            wider: main.words.iter().any(named),
            deep: item.more.iter().any(about_depth),
            only_deep,
            value: main.value,
        })
    }

    /// Does this row say more about the hole of `head`, and not name another hole?
    fn is_of(&self, head: &Self) -> bool {
        if self.wider || self.only_deep {
            return true;
        }
        if self.made.is_some() && head.made.is_some() {
            return self.made != head.made;
        }
        if self.made == Some(Made::Cut) {
            return true;
        }
        let wide = self.value.zip(head.value);
        let wider = wide.is_none_or(|(own, its)| own > its);
        // A wider one with its depth is a counterbore also without the word. A narrower one goes on where the first one ends.
        (self.deep && wider) || (self.through && !head.through && !wider)
    }
}

/// The doubt of a count that stood in a row of its own goes with the count.
fn doubts_of_count(head: &Reading) -> Vec<Doubt> {
    let of_count = |d: &&Doubt| matches!(d, Doubt::Taken(_, Taken::Count));
    head.doubts.iter().filter(of_count).cloned().collect()
}

/// `callouts`: the texts of each note by their `Item::id`, from the top down. Each size has the texts beside it already: a count
/// of its own can be one of them.
pub fn hand_down(items: &mut [Item], callouts: &[Vec<usize>]) {
    let places: HashMap<usize, usize> = items
        .iter()
        .enumerate()
        .map(|(i, item)| (item.id, i))
        .collect();
    for callout in callouts {
        let rows: Vec<usize> = callout
            .iter()
            .filter_map(|id| places.get(id).copied())
            .collect();
        let mut head: Option<(usize, Row)> = None;
        // A row that counts otherwise stood between: for what comes below it, nobody can tell.
        let mut unlike = false;
        for i in rows {
            let Some(row) = Row::of(&items[i]) else {
                continue;
            };
            let Some((top, _)) = head.as_ref().filter(|(_, top)| row.is_of(top)) else {
                (head, unlike) = (Some((i, row)), false);
                continue;
            };
            let first = &items[*top].main;
            let unclear = first.doubts.iter().any(|d| matches!(d, Doubt::Count(_)));
            if !is_counted(first) || unclear {
                continue;
            }
            let (count, doubts) = (first.count, doubts_of_count(first));
            let said = Doubt::TimesToo(shown(&first.text), count);
            let own = &items[i].main;
            if is_counted(own) {
                if own.count != count {
                    unlike = true;
                    items[i].main.doubt(said);
                }
            } else if !unlike {
                (items[i].main.count, items[i].main.counted) = (count, true);
                // Whether it is there so often too is answered now.
                let reads = std::iter::once(&mut items[i].main).chain(&mut items[i].more);
                reads.for_each(|r| r.doubts.retain(|d| *d != said));
                doubts.iter().for_each(|d| items[i].heed(d));
            }
        }
    }
}
