//! Which rows right below each other are no callout, because more than one line leads to them.
//! Provenance: port of `apart` in `web/page/read-join.js`, of this repository; the rule for rows with limits is original code (#561).

use super::ground::Ground;
use super::join::{Drawn, Item, Leader, ROOM, at_leader, at_pair};
use super::pairs::Pair;
use super::run::Run;
use std::collections::HashSet;

/// The leaders that end at an end of this row, by their arrows.
pub fn leaders_at(r: &Run, leaders: &[Leader]) -> HashSet<usize> {
    let at = |l: &&Leader| {
        let [x, y] = r.local(l.path[l.path.len() - 1]);
        y > r.low - 0.1 * r.size
            && y < r.high + 0.1 * r.size
            && (x - r.x0).abs().min((x - r.x1).abs()) < 1.1 * r.size
    };
    leaders.iter().filter(at).map(|l| l.arrow).collect()
}

/// Holes named one below the other, each by a leader of its own, are no callout: the leader of a row ends at an end of this
/// row and of no other one (#48). Two limits above each other make a row higher and the room to the next one smaller: when the
/// numbers by themselves stand too far apart for a callout, it is none when one line ends at the lower row and another one at a row
/// above it (#561). The only leader of a callout can end at each of its rows. Gives the rows that were parted for their limits: their
/// lines do not have to end at an end of the row, so `leaders_at` alone does not know that they have one of their own.
pub fn part(
    up: &mut [Option<usize>],
    items: &[Item],
    drawn: &Drawn,
    ground: &Ground,
) -> HashSet<usize> {
    let mut by_limits = HashSet::new();
    let leaders = &drawn.leaders;
    // Does something end at this row, nearer than at the other one?
    let has_own = |r: &Run, other: &Run| {
        let is_nearer =
            |a: Option<f64>, b: Option<f64>| a.is_some_and(|a| b.is_none_or(|b| a + 0.1 < b));
        let at = |r: &Run, d: &Pair| Some(at_pair(r, d, ground, &drawn.arrows)?.score);
        let mut rounds = drawn.pairs.iter().filter(|d| d.circle.is_some());
        let mut ends = leaders.iter().map(|l| &l.path);
        ends.any(|p| is_nearer(at_leader(r, p), at_leader(other, p)))
            || rounds.any(|d| is_nearer(at(r, d), at(other, d)))
    };
    // `over`: the rows above this one, the nearest first.
    let is_apart = |low: &Run, over: &[&Run]| {
        let high = over[0];
        let room = (high.y - 0.1 * high.size) - (low.y + 0.8 * low.size);
        (low.limits.is_some() || high.limits.is_some())
            && room > ROOM * low.size
            && has_own(low, high)
            && over.iter().any(|r| has_own(r, low))
    };
    for low in 0..items.len() {
        let Some(high) = up[low].filter(|h| *h < items.len()) else {
            continue;
        };
        let both = [&items[low], &items[high]];
        if both.iter().any(|i| !i.main.signed || !i.main.is_round()) {
            continue;
        }
        let [a, b] = both.map(|i| leaders_at(&i.run, leaders));
        let each_own = !a.is_empty() && !b.is_empty() && a.is_disjoint(&b);
        let next = |i: &usize| up[*i].filter(|h| *h < items.len());
        let over = std::iter::successors(Some(high), next).map(|i| &items[i].run);
        if each_own {
            up[low] = None;
        } else if is_apart(&both[0].run, &over.collect::<Vec<_>>()) {
            up[low] = None;
            by_limits.insert(low);
        }
    }
    by_limits
}
