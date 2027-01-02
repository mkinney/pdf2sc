//! Sizes from one zero edge (#370): numbers in a row, each at the end of a thin line without arrows, and one of them is 0
//! (zero_rows.rs). Each number says how far its line is from that of the 0. Here each number gets its place; which zero it
//! means is said in zero_meant.rs. The scale is the witness: a number that does not fit keeps its place and is marked in the last step,
//! and the others stay.
//! Provenance: original code; the rules are those of the issue.

use super::assign::{Done, Got};
use super::doubt::Doubt;
use super::join::{Drawn, Item};
use super::pairs::Pair;
use super::reading::Reading;
use super::scale::is_off;
use super::zero_lines::Stub;
use super::zero_meant::{Meant, Zero};
use super::zero_rows::{ONE, Rows};
use std::collections::HashMap;

/// A number with the place that it measures.
pub struct Tie {
    pub item: usize,
    pub got: Got,
    pub fits: bool,
    pub doubt: Option<Doubt>,
}

impl Rows {
    /// The scale that a row without a line at its zero says by itself.
    pub fn scale(&self) -> Option<f64> {
        let mut rows: Vec<usize> = self.numbers.iter().map(|n| n.row).collect();
        rows.dedup();
        rows.into_iter().find_map(|r| Some(self.voted(r, None)?.1))
    }

    /// Each number at its place, with the zero that it fits, or else with the nearest one of its row. New places go into `drawn`.
    pub fn tie(&self, scale: Option<f64>, drawn: &mut Drawn) -> Vec<Tie> {
        drawn.pairs.retain(|d| !d.row);
        // Only of the rows that have no line at their zero.
        let mut voted: HashMap<usize, Option<(f64, f64)>> = HashMap::new();
        for n in &self.numbers {
            if !self.zeros.iter().any(|z| z.0 == n.row) {
                let its = voted.entry(n.row);
                its.or_insert_with(|| self.voted(n.row, scale));
            }
        }
        let meant = scale.map(|by| Meant::new(self, by));
        let mut out = Vec::new();
        for n in &self.numbers {
            let fitting = meant.as_ref().and_then(|meant| {
                let each = n.lines.iter();
                let mut real = each.filter_map(|l| Some((*l, meant.zero_of(n, l)?)));
                let (line, mut zero) = real.next()?;
                // The likelier line, with a mark when it fits at another one as well.
                if real.any(|(l, _)| (l.at - line.at).abs() > ONE) {
                    zero.doubt = Some(Doubt::TwoZeros);
                } else if line.bend {
                    zero.doubt = Some(Doubt::OnlyBend);
                }
                Some((line, zero))
            });
            let own = |l: &Stub| {
                let own = self.zeros.iter().filter(|z| z.0 == n.row && z.1.k == l.k);
                own.map(|z| z.1)
                    .min_by(|a, b| (a.at - l.at).abs().total_cmp(&(b.at - l.at).abs()))
            };
            let placed = || {
                let (at, by) = voted.get(&n.row).copied().flatten()?;
                let line = *n
                    .lines
                    .iter()
                    .find(|l| !is_off(n.value, (l.at - at).abs(), by))?;
                let zero = Zero {
                    at,
                    line: None,
                    doubt: Some(Doubt::ZeroPlaced),
                };
                Some((line, zero))
            };
            let nearest = || {
                let line = *n.lines.first().filter(|l| !l.short)?;
                let zero = own(&line)?;
                let zero = Zero {
                    at: zero.at,
                    line: Some(zero.piece),
                    doubt: None,
                };
                Some((line, zero))
            };
            let found = fitting.or_else(placed).or_else(nearest);
            let Some((line, zero)) = found else { continue };
            let long = (line.at - zero.at).abs();
            if long < ONE {
                continue;
            }
            drawn.pairs.push(place_of(&line, &zero));
            out.push(Tie {
                item: n.item,
                got: Got::at_row(drawn.pairs.len() - 1),
                fits: scale.is_some_and(|by| !is_off(n.value, long, by)),
                doubt: zero.doubt,
            });
        }
        out
    }
}

/// From the line of the zero to that of the number, at one level that both lines reach, near the ends at the numbers.
fn place_of(line: &Stub, zero: &Zero) -> Pair {
    let own = line.piece;
    let both = zero.line.map(|z| [z[0].max(own[0]), z[1].min(own[1])]);
    let [low, high] = both.filter(|b| b[1] - b[0] > ONE).unwrap_or(own);
    let off = 2.0_f64.min((high - low) / 2.0);
    let level = if line.out > 0.0 {
        high - off
    } else {
        low + off
    };
    let point = |at: f64| {
        if line.k == 0 {
            [at, level]
        } else {
            [level, at]
        }
    };
    let sign = (line.at - zero.at).signum();
    let long = (line.at - zero.at).abs();
    Pair {
        p: point(zero.at),
        q: point(line.at),
        way: if line.k == 0 {
            [sign, 0.0]
        } else {
            [0.0, sign]
        },
        long,
        inside: true,
        gap: None,
        texts: Vec::new(),
        from: 0.0,
        to: long,
        shut: [true, true],
        of: [usize::MAX; 2],
        alone: false,
        none: false,
        row: true,
        circle: None,
        not: Vec::new(),
        beside: Vec::new(),
    }
}

/// Behind how many places a number of a row is for. The builder knows these words too (plugin/src/build/given.rs), and so does the page
/// (web/page/judge.js).
const PLACES: &str = " places from the zero";

/// Do these words of a size say only that?
pub fn says_places(word: &str) -> bool {
    let many = word.strip_suffix(PLACES);
    many.is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
}

/// "2X 40" in a row: two places are at 40, and no length of 40 is there twice. What builds a part takes a count for equal lengths, so
/// it stands in the words.
pub fn as_places(main: &mut Reading) {
    if main.count > 1 {
        main.words.insert(0, format!("{}{PLACES}", main.count));
    }
    (main.count, main.counted) = (1, false);
}

/// Puts the rows into what was found at the arrows. A number that stands at arrows and fits there stays there.
pub fn put(ties: Vec<Tie>, items: &mut [Item], done: &mut Done, is_known: bool) {
    for tie in ties {
        let main = &mut items[tie.item].main;
        if tie.fits {
            // In a row the number before an X is a count: nothing there is as wide as it.
            main.either = None;
        }
        main.doubts.extend(tie.doubt);
        if !is_known {
            main.doubt(Doubt::ZeroUnproved);
        }
        done.insert(tie.item, tie.got);
    }
}
