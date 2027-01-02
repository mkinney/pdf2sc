//! How often a hole is there holds for every row of its note (#534): `2X Ø9 THRU` over `⌴ Ø14 ↧6` are two holes and two counterbores.
//! Only a row that is a further step of the same hole, and can be it by its size, takes the count: each hole goes through once. One with
//! a count of its own keeps it. One that can be of another hole asks: a second one that goes through, or one with another leader.
//! Provenance: original code. Which drill fits a thread: pitches.rs. How much a reamer takes away: "Fundamentals of Machine Tools", TC
//! 9-524, US Department of the Army, October 1996, page 4-24, https://archive.org/details/tc9-524, read 2027-01-01: 1/64 in for machine
//! reamers from 1/2 to 1 in, less for smaller ones, and more for larger ones, without a number.

use super::Unit;
use super::doubt::{Doubt, Taken};
use super::join::{Item, Leader};
use super::languages::english;
use super::letters::{tidy, upper};
use super::parted::leaders_at;
use super::pattern::patterns;
use super::pitches::{Width, width};
use super::reading::{About, Reading, Sort};
use super::rings::is_of_a_hole;
use super::unsaid::{shown, text_of};
use std::collections::{HashMap, HashSet};

patterns! {
    THROUGH = any_case(r"\b(?:THRU|THROUGH)\b");
    DRILLED = any_case(r"\bDRILL(?:ED)?\b");
    REAMED = any_case(r"\bREAM(?:ED)?\b");
    BORED = any_case(r"\bBORED?\b");
}

/// What a reamer takes away at most, and the largest one for which that is known, in inches.
const ALLOWANCE: f64 = 1.0 / 64.0;
const LARGEST: f64 = 1.0;

/// How the wall of a hole is made.
#[derive(Clone, Copy, PartialEq)]
enum Made {
    Drilled,
    Reamed,
    Cut,
}

/// What a row of a note says about a hole.
struct Row {
    made: Option<Made>,
    /// With the word BORE, and no counterbore.
    bored: bool,
    through: bool,
    /// A counterbore or a countersink.
    wider: bool,
    deep: bool,
    /// A depth by itself, without a diameter.
    only_deep: bool,
    /// Its diameter, in the unit of the sheet.
    value: Option<f64>,
    unit: Option<Unit>,
    /// Of a thread.
    width: Option<Width>,
}

fn is_counted(read: &Reading) -> bool {
    read.counted || read.count > 1
}

impl Row {
    /// None: this row is about no hole, or about the circle through the middles of holes.
    fn of(item: &Item, unit: Option<Unit>) -> Option<Self> {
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
        let wider = main.words.iter().any(named);
        Some(Self {
            made: made.into_iter().find(|m| m.0).map(|m| m.1),
            bored: !wider && BORED.is(&text),
            through: THROUGH.is(&english(&tidy(&text))),
            wider,
            deep: item.more.iter().any(about_depth),
            only_deep,
            value: main.value.filter(|_| hole),
            unit: unit.or(main.unit),
            width: thread.then(|| width(&upper(&tidy(&text)))).flatten(),
        })
    }

    /// A thread or a reamer: it is cut into the drill of its hole.
    fn is_finish(&self) -> bool {
        matches!(self.made, Some(Made::Cut | Made::Reamed))
    }

    /// Whether this row and that one are a thread or a reamer and its drill, by their sizes.
    fn fits(&self, other: &Self) -> bool {
        let is = |drill: &Self, finish: &Self| match finish.made {
            _ if drill.is_finish() => false,
            Some(Made::Cut) => drill.is_drill_of(finish),
            Some(Made::Reamed) => drill.is_before_reamer(finish),
            _ => false,
        };
        is(self, other) || is(other, self)
    }

    /// Whether this row can be the one of its hole that goes through, whatever word it has: one that does not say where it ends, and a
    /// drill where the hole has a thread or a reamer. Those two go with their drill.
    fn is_wall(&self, hole: &[Self]) -> bool {
        let is_drill = |f: &Self| f.is_finish() && (self.made.is_some() || self.fits(f));
        let goes_through = self.through || !self.deep || hole.iter().any(is_drill);
        !self.wider && !self.only_deep && (self.is_finish() || goes_through)
    }

    /// Whether this is the second row that goes through, or is made as one above it. `hole`: those above it, and this row. A hole has one
    /// such row, and a thread or a reamer that it fits. A thread can make two drills of two rows above it.
    fn is_second(&self, hole: &[Self]) -> bool {
        let (is_wall, above) = (self.is_wall(hole), &hole[..hole.len() - 1]);
        let is_hole = |row: &Self| !row.wider && !row.only_deep;
        let is_made_as = |row: &Self| {
            let same = self.made.is_some() && self.made == row.made;
            is_hole(self) && is_hole(row) && (same || (self.bored && row.bored))
        };
        let is_drill = |row: &&Self| row.is_wall(hole) && !row.is_finish();
        let is_odd = |row: &Self| {
            let pair = self.is_finish() || row.is_finish();
            pair && row.is_wall(hole) && !(self.fits(row) && self.is_of(row))
        };
        let two = hole.iter().filter(is_drill).count() > 1;
        above.iter().any(is_made_as) || (is_wall && (two || above.iter().any(is_odd)))
    }

    /// Whether one of the two is the counterbore or countersink of a hole and not wider than the other one, which goes through.
    fn is_too_narrow(&self, hole: &[Self]) -> bool {
        let is_bad = |row: &Self| match (self.is_wall(hole), row.is_wall(hole)) {
            _ if self.only_deep || row.only_deep => false,
            (false, true) => !self.is_of(row),
            (true, false) => !row.is_of(self),
            _ => false,
        };
        hole[..hole.len() - 1].iter().any(is_bad)
    }

    /// Does this row say more about the hole of `head`, and can both be one hole by their sizes?
    fn is_of(&self, head: &Self) -> bool {
        let is_cut = |row: &Self| row.made == Some(Made::Cut);
        // A wider one with its depth is a counterbore also without the word.
        let is_bore = |row: &Self| row.wider || (row.deep && row.made.is_none());
        let goes_on = self.through && !head.through;
        match (is_cut(self), is_cut(head)) {
            _ if self.only_deep => true,
            (true, true) => false,
            (true, false) => {
                let is_above = head.wider || (is_bore(head) && goes_on);
                head.is_drill_of(self) || (is_above && head.is_around(self))
            }
            (false, true) => {
                let says = self.made == Some(Made::Drilled) || self.deep || goes_on;
                (!self.wider && says && self.is_drill_of(head))
                    || (is_bore(self) && self.is_around(head))
            }
            (false, false) => self.is_of_round(head, goes_on),
        }
    }

    /// The same for two diameters.
    fn is_of_round(&self, head: &Self, goes_on: bool) -> bool {
        let Some((own, its)) = self.value.zip(head.value) else {
            return false;
        };
        if self.wider {
            // Below a counterbore it can be a narrower one.
            return own > its || (head.wider && own < its);
        }
        if self.made.is_some() && head.made.is_some() {
            return match self.made {
                Some(Made::Reamed) => head.is_before_reamer(self),
                _ => self.is_before_reamer(head),
            };
        }
        if head.made == Some(Made::Reamed) && !head.deep && own <= its {
            return goes_on && self.is_before_reamer(head);
        }
        // A narrower one goes on where the first one ends.
        (self.deep && own > its) || (goes_on && own <= its)
    }

    /// The diameter in this unit. Where nobody knows the unit of the sheet, it is taken to be this one.
    fn value_in(&self, unit: Unit) -> Option<f64> {
        let by = match (self.unit, unit) {
            (Some(Unit::Mm), Unit::Inch) => 1.0 / 25.4,
            (Some(Unit::Inch), Unit::Mm) => 25.4,
            _ => 1.0,
        };
        self.value.map(|v| v * by)
    }

    fn is_drill_of(&self, thread: &Self) -> bool {
        let its = thread.width.as_ref().filter(|_| !self.wider);
        let fits = |w: &Width| self.value_in(w.unit).is_some_and(|d| w.is_its_drill(d));
        self.made != Some(Made::Reamed) && its.is_some_and(fits)
    }

    /// Whether this one is wider than the thread, as its counterbore or countersink is.
    fn is_around(&self, thread: &Self) -> bool {
        let is = |w: &Width| self.value_in(w.unit).is_some_and(|d| d > w.outside);
        thread.width.as_ref().is_some_and(is)
    }

    /// Whether this drill is the one before that reamer. Where nobody knows the unit, nobody can tell.
    fn is_before_reamer(&self, reamer: &Self) -> bool {
        let both = [self, reamer].map(|r| r.unit.and_then(|_| r.value_in(Unit::Inch)));
        let [Some(drill), Some(reamer)] = both else {
            return false;
        };
        let away = reamer - drill;
        // 25.4 mm are not quite 1 in for a computer.
        away > 0.0 && away <= ALLOWANCE && reamer <= LARGEST + 1e-9
    }
}

/// The texts of a note from the top down, each by its `Item::id`, and whether it has another leader than those above it.
pub type Callout = Vec<(usize, bool)>;

/// The notes with more than one row. `tops`: for each item, which text its note begins with. A row with another leader than the rows
/// above it can begin another note, as in a list of holes. The only leader of a note is that of all its rows, at whichever it ends.
/// `parted`: the rows with limits that have a line of their own (parted.rs).
pub fn callouts(
    items: &[Item],
    tops: &[usize],
    leaders: &[Leader],
    parted: &HashSet<usize>,
) -> Vec<Callout> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| items[*b].run.y.total_cmp(&items[*a].run.y));
    let mut all: Vec<(Callout, HashSet<usize>)> = Vec::new();
    let mut places: HashMap<usize, usize> = HashMap::new();
    for i in order {
        let own = leaders_at(&items[i].run, leaders);
        let at = *places.entry(tops[i]).or_insert(all.len());
        if at == all.len() {
            all.push((Vec::new(), HashSet::new()));
        }
        let (rows, above) = &mut all[at];
        let has_another = !own.is_empty() && !above.is_empty() && own.is_disjoint(above);
        let is_other = has_another || parted.contains(&i);
        if is_other {
            above.clear();
        }
        rows.push((items[i].id, is_other));
        above.extend(own);
    }
    let rows = all.into_iter().map(|one| one.0);
    rows.filter(|rows| rows.len() > 1).collect()
}

/// The doubt of a count that stood in a row of its own goes with the count.
fn doubts_of_count(head: &Reading) -> Vec<Doubt> {
    let of_count = |d: &&Doubt| matches!(d, Doubt::Taken(_, Taken::Count));
    head.doubts.iter().filter(of_count).cloned().collect()
}

/// Each size has the texts beside it already: a count of its own can be one of them. `unit`: of the sheet.
pub fn hand_down(items: &mut [Item], callouts: &[Callout], unit: Option<Unit>) {
    let places: HashMap<usize, usize> = items
        .iter()
        .enumerate()
        .map(|(i, item)| (item.id, i))
        .collect();
    for callout in callouts {
        let place = |(id, is_other): &(usize, bool)| Some((*places.get(id)?, *is_other));
        let rows: Vec<(usize, bool)> = callout.iter().filter_map(place).collect();
        // The place of the first row of a hole, and all its rows so far.
        let mut hole: (usize, Vec<Row>) = (0, Vec::new());
        // A row that counts otherwise stood between: for what comes below it, nobody can tell.
        let mut unlike = false;
        // So can nobody when this row, or one above it, can be of another hole: by its leader, or since it goes through too.
        let mut apart = false;
        for (i, is_other) in rows {
            apart |= is_other;
            let Some(row) = Row::of(&items[i], unit) else {
                continue;
            };
            let is_of = hole.1.first().is_some_and(|head| row.is_of(head));
            hole.1.push(row);
            let row = &hole.1[hole.1.len() - 1];
            let is_second = row.is_second(&hole.1);
            // With a count or a leader of its own the second one begins another hole, and nobody has to ask.
            let has_its_own = is_counted(&items[i].main);
            let is_next = (is_other && (has_its_own || is_second)) || (is_second && has_its_own);
            if !(is_of || is_second) || is_next {
                (hole.0, unlike, apart) = (i, false, false);
                hole.1.drain(..hole.1.len() - 1);
                continue;
            }
            apart |= is_second || row.is_too_narrow(&hole.1);
            if row.only_deep
                && let [.., above, _] = &mut hole.1[..]
            {
                above.deep = true;
            }
            let first = &items[hole.0].main;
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
            } else if apart {
                items[i].main.doubt(said);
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
