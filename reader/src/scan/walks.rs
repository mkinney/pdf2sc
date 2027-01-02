//! The way along a row of dashes, and how often it is walked (#565). Each dash walks along its row by itself, for where strokes are bent
//! the next one can see another row. But when enough of them were there, the others take what was found: a long row that is refused must
//! not be walked again for each of its dashes.
//! Provenance: original code.

use super::pens::Pens;
use super::rhythm::{Dash, LEAST, Pieces, Row, SHORT, median};

/// So many walks go over one stroke at most, from dashes of one class of length. So all walks together have no more steps than strokes
/// times this times the classes, whatever is drawn.
const MOST: usize = 16;
/// Each class is twice as long as the one before. From the shortest dash to the longest (rhythm.rs) there are five: a row has to be
/// walked from its long dashes too when its short ones came first.
const CLASSES: usize = 5;

/// The dashes that lie in one row, in their order, seen from one of them.
struct Walk {
    dashes: Vec<Dash>,
    /// The longest piece that was passed by as too short for a dash, and the shortest one that was taken.
    passed: f64,
    shortest: f64,
}

impl Walk {
    /// Would a dash of this length take the same pieces?
    fn serves(&self, long: f64) -> bool {
        self.passed < SHORT * long && SHORT * long <= self.shortest
    }
}

/// All walks up to now.
pub struct Walks {
    all: Vec<Walk>,
    /// The walks that went over each stroke, by the class of the dash that they began at.
    over: Vec<[Vec<usize>; CLASSES]>,
    /// The strokes whose row was judged, by themselves or by another dash of it.
    judged: Vec<bool>,
}

fn class(long: f64, cap: f64) -> usize {
    let times = (long / (LEAST * cap)).log2().max(0.0);
    (times as usize).min(CLASSES - 1)
}

impl Walks {
    pub fn of(strokes: usize) -> Self {
        Self {
            all: Vec::new(),
            over: vec![Default::default(); strokes],
            judged: vec![false; strokes],
        }
    }

    /// Notes that this walk goes over a stroke. False: too many did.
    fn steps_on(&mut self, k: usize, class: usize, id: usize) -> bool {
        let over = &mut self.over[k][class];
        let may = over.len() < MOST;
        if may {
            over.push(id);
        }
        may
    }

    /// Walks from this stroke to both sides. None: too many walks went over one of the strokes.
    fn walk(&mut self, all: &Pieces, first: usize) -> Option<usize> {
        let s = &all.strokes[first];
        let (long, ends) = (s.long(), [s.a, s.b]);
        let (class, id) = (class(long, all.cap), self.all.len());
        if !self.steps_on(first, class, id) {
            return None;
        }
        // Until it has come to both ends it serves nobody: half a row is not the whole.
        self.all.push(Walk {
            dashes: Vec::new(),
            passed: f64::MAX,
            shortest: long,
        });
        let mut row = vec![Dash { k: first, ends }];
        let (mut passed, mut shortest) = (0.0_f64, long);
        for _ in 0..2 {
            while let (Some(a), Some(b)) = (row.first(), row.last()) {
                let (next, short) = all.next(a.ends[0], b.ends[1], long);
                passed = passed.max(short);
                let Some(next) = next else {
                    break;
                };
                if !self.steps_on(next.k, class, id) {
                    return None;
                }
                shortest = shortest.min(all.strokes[next.k].long());
                row.push(next);
            }
            row.reverse();
            row.iter_mut().for_each(|d| d.ends.reverse());
        }
        self.all[id] = Walk {
            dashes: row,
            passed,
            shortest,
        };
        Some(id)
    }

    /// The last walk of others over this stroke, when its row was not judged yet.
    fn of_others(&self, first: usize, long: f64) -> Option<usize> {
        if self.judged[first] {
            return None;
        }
        let over = self.over[first].iter().flatten().copied();
        over.filter(|w| self.all[*w].serves(long)).max()
    }

    /// The dashed line that this stroke is a dash of. None: nothing repeats there.
    pub fn look(&mut self, all: &Pieces, first: usize, pens: &Pens) -> Option<Row> {
        let s = &all.strokes[first];
        if !all.can_be(s.long()) {
            return None;
        }
        let id = self.walk(all, first);
        let id = id.or_else(|| self.of_others(first, s.long()))?;
        self.judged[first] = true;
        let walk = &self.all[id];
        let at = walk.dashes.iter().position(|d| d.k == first)?;
        // What has gone into a line since a walk of others parts the row.
        let is_taken = |d: &Dash| !all.free[d.k];
        let (before, after) = walk.dashes.split_at(at);
        let from = before.iter().rposition(is_taken).map_or(0, |k| k + 1);
        let more = after.iter().position(is_taken).unwrap_or(after.len());
        let (mut row, mut at) = (walk.dashes[from..at + more].to_vec(), at - from);
        // Each dash looks along the line in its own direction.
        if row[at].ends != [s.a, s.b] {
            row.reverse();
            row.iter_mut().for_each(|d| d.ends.reverse());
            at = row.len() - 1 - at;
        }
        let long = median(row.iter().map(Dash::long));
        let row = all.even(&row, at)?;
        // The other whole dashes of this pen in it would find the same in this walk.
        let width = pens.width(s.weight);
        for d in row {
            let o = &all.strokes[d.k];
            self.judged[d.k] |= all.is_even(d.long(), long)
                && walk.serves(o.long())
                && pens.width(o.weight) == width;
        }
        all.row(row, &|o| {
            o.weight.is_none() || pens.width(o.weight) == width
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::Sums;
    use crate::scan::lines::{Found, Stroke};
    use crate::scan::pens::drawn;
    use crate::scan::rhythm::STEPS;

    const DASHES: usize = 300;

    /// How many lines come of one row of these dashes, at letters 24 high, and how many strokes were looked at for each of them.
    fn joined(long: impl Fn(usize) -> f64, gap: f64, is_free: bool) -> (usize, usize) {
        let mut x = 0.0;
        let stroke = |k| {
            let a = [x, 50.0];
            x += long(k);
            let b = [x, 50.0];
            x += gap;
            Stroke {
                a,
                b,
                weight: None,
                sums: Sums::default(),
            }
        };
        let found = Found {
            strokes: (0..DASHES).map(stroke).collect(),
            bows: Vec::new(),
            dots: Vec::new(),
            left: 0,
            margin: false,
        };
        STEPS.set(0);
        let lines = drawn(&found, &|_| is_free, &Pens::of(&found), 24.0);
        (lines.len(), STEPS.get() / DASHES)
    }

    /// Walked to its ends for each dash, with a look at all strokes for each step, it took some ten thousand looks and more for each dash.
    #[test]
    fn a_long_row_is_not_walked_for_each_dash() {
        // The rhythm finds nothing more than the small gaps did.
        let (lines, looks) = joined(|_| 30.0, 10.0, false);
        assert!(lines == 1 && looks <= 300, "{lines} lines, {looks} looks");
        // Its wide gaps are not between free ends: each dash stays alone.
        let (lines, looks) = joined(|_| 30.0, 28.0, false);
        assert!(
            lines == DASHES && looks <= 300,
            "{lines} lines, {looks} looks"
        );
        // Free ends, but the gaps are too wide for a line without dots: the row is refused.
        let (lines, looks) = joined(|_| 30.0, 40.0, true);
        assert!(
            lines == DASHES && looks <= 300,
            "{lines} lines, {looks} looks"
        );
    }

    /// Dashes of many lengths each see another row: here the limit holds.
    #[test]
    fn no_row_is_walked_without_end() {
        let long = |k| 12.0 + (k * 37 % DASHES) as f64 * 150.0 / DASHES as f64;
        for (gap, is_free) in [(10.0, false), (28.0, true), (28.0, false), (40.0, true)] {
            let (_, looks) = joined(long, gap, is_free);
            assert!(looks <= 600, "{looks} looks with gaps of {gap}");
        }
    }
}
