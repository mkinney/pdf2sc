//! Gives each size its place. When two places are as good, the one that fits the scale wins, once it is known.
//! Provenance: port of `assign` and `shifted` in `web/page/read-join.js`, of this repository.

use super::angles::FanId;
use super::join::{Candidate, Drawn, Item, Place};
use super::leaders::Needs;
use super::nearest::Other;
use super::stand::Stand;
use crate::shapes::distance;
use std::collections::{BTreeMap, HashMap, HashSet};

/// What only one size can have: an arrow with its line, a dimension line, or the round line of an angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Arrow(usize),
    Pair(usize),
    Fan(FanId),
}

pub fn key(drawn: &Drawn, place: &Place) -> Key {
    match (place.turn, place.leader, place.pair) {
        (Some(t), _, _) => Key::Fan(t.id),
        (_, Some(l), _) => Key::Arrow(drawn.leaders[l].arrow),
        (_, None, p) => Key::Pair(p.unwrap_or(usize::MAX)),
    }
}

/// The place that a size got. `next`: how well it stands at its second best one.
#[derive(Clone, Copy, Debug)]
pub struct Got {
    pub place: Place,
    pub score: f64,
    bare: f64,
    pub stand: Stand,
    off: bool,
    pub next: Option<f64>,
    /// It also stands at a line that it does not fit.
    pub moved: bool,
    /// It took the line of a number that has none now.
    pub pushed: bool,
    /// Another place that is just as long stands on the same line, and has no number (twin.rs).
    pub twin: bool,
    /// It stands at the end of a bent line, and this one, which has no number, is as near (nearest.rs).
    pub near: Option<Other>,
}

impl Got {
    /// In a row of sizes from one zero (zero_edge.rs): the line ends at this number and at no other one.
    pub fn at_row(pair: usize) -> Self {
        Self {
            place: Place {
                pair: Some(pair),
                circle: None,
                leader: None,
                turn: None,
            },
            score: 0.0,
            bare: 0.0,
            stand: Stand::plain(0.0),
            off: false,
            next: None,
            moved: false,
            pushed: false,
            twin: false,
            near: None,
        }
    }

    /// How well it stands at another place, to be compared with its `score` here, or with `bare` without what a misfit costs.
    fn second(&self, c: &Self) -> [f64; 2] {
        let bare = self.stand.against(&c.stand);
        [bare + c.score - c.bare, bare]
    }
}

/// By the number of the item.
pub type Done = BTreeMap<usize, Got>;

/// The places by who took them; `None`: a size that had it before.
type Taken = HashMap<Key, Option<usize>>;
/// Of each item its places with their scores.
type Ways = BTreeMap<usize, HashMap<Key, f64>>;

/// Is a number clearly not the length of a line? `long`: in points.
pub fn is_misfit(value: f64, long: f64, per_point: f64) -> bool {
    (long * per_point - value).abs() > (0.02 * value).max(1.5 * per_point)
}

/// `before`: the places that are taken already.
pub fn assign(
    items: &[Item],
    list: &[Candidate],
    drawn: &Drawn,
    per_point: Option<f64>,
    before: &[Key],
) -> Done {
    let misfit = |c: &Candidate| {
        let main = &items[c.item].main;
        let scale = per_point.filter(|_| c.place.turn.is_none());
        scale.zip(main.value).is_some_and(|(scale, value)| {
            is_misfit(value, drawn.length_of(main.sort, &c.place), scale)
        })
    };
    let known = |c: &Candidate| per_point.is_some() && items[c.item].main.value.is_some();
    // Where the tip does not say it alone, the number does: it fits this round, and no other one at the tip.
    let is_told = |c: &Candidate| {
        let Some(own) = c.place.leader.map(|l| &drawn.leaders[l]) else {
            return true;
        };
        let others = drawn.leaders.iter().filter(|l| l.arrow == own.arrow);
        let fits = |circle: usize| {
            let place = Place {
                circle: Some(circle),
                ..c.place
            };
            !misfit(&Candidate { place, ..*c })
        };
        let mut others = others.filter(|l| l.circle != own.circle);
        let mut by_number = || known(c) && fits(own.circle) && !others.any(|l| fits(l.circle));
        match own.needs {
            Needs::Nothing => true,
            Needs::Sign => items[c.item].main.signed || by_number(),
            Needs::Number => by_number(),
        }
    };
    // What only looks like a place (none.rs) holds a number that fits it, and is no reason to doubt another one.
    let real = |c: &&Candidate| {
        let none = c.place.pair.is_some_and(|p| drawn.pairs[p].none);
        (!none || (known(c) && !misfit(c))) && is_told(c)
    };
    let mut sorted: Vec<(usize, Got)> = list
        .iter()
        .filter(real)
        .map(|c| {
            let off = misfit(c);
            let got = Got {
                place: c.place,
                score: c.score + if off { 1.5 } else { 0.0 },
                bare: c.score,
                stand: c.stand,
                off,
                next: None,
                moved: false,
                pushed: false,
                twin: false,
                near: None,
            };
            (c.item, got)
        })
        .collect();
    sorted.sort_by(|a, b| a.1.score.total_cmp(&b.1.score));
    let mut done = Done::new();
    let mut taken: Taken = before.iter().map(|k| (*k, None)).collect();
    let mut lost = Vec::new();
    let mut ways = Ways::new();
    for (item, c) in &sorted {
        let k = key(drawn, &c.place);
        ways.entry(*item).or_default().entry(k).or_insert(c.score);
        let is_taken = taken.contains_key(&k);
        match done.get_mut(item) {
            Some(mine) if !is_taken => {
                // The same two ends found in two ways are no second place.
                let both = c.place.turn.zip(mine.place.turn);
                if both.is_none_or(|(a, b)| distance(a.centre, b.centre) > 3.0) {
                    let [next, _] = mine.second(c);
                    mine.next = Some(mine.next.map_or(next, |n| n.min(next)));
                }
            }
            Some(_) => {}
            None if is_taken => lost.push((*item, *c)),
            None => {
                done.insert(*item, *c);
                taken.insert(k, Some(*item));
            }
        }
    }
    let taker = |k: &Key| taken.get(k).copied().flatten();
    // A place that went to another number is a second one all the same when the two could change places: as much worse as that
    // makes both of them together. A number that has no other place to go to is no reason for a doubt.
    for (item, c) in &lost {
        let Some(other) = taker(&key(drawn, &c.place)) else {
            continue;
        };
        let (Some(a), Some(b)) = (done.get(item).copied(), done.get(&other).copied()) else {
            continue;
        };
        let Some(back) = ways[&other].get(&key(drawn, &a.place)) else {
            continue;
        };
        let worse = a.second(c)[0] + back - a.score - b.score;
        for i in [*item, other] {
            if let Some(x) = done.get_mut(&i) {
                let next = x.score + worse;
                x.next = Some(x.next.map_or(next, |n| n.min(next)));
            }
        }
    }
    moved(&mut done, &sorted, drawn, &taker);
    shifted(&mut done, &taken, &ways);
    // The number that it pushed out to another line is as doubtful.
    for (item, c) in &lost {
        let other = taker(&key(drawn, &c.place)).and_then(|o| done.get(&o));
        if other.is_some_and(|o| o.moved)
            && let Some(mine) = done.get_mut(item)
        {
            mine.moved = true;
        }
    }
    done
}

/// The length must not hide that a number stands at another line, which it does not fit: that line may be the wrong one. Only
/// when that line has a number of its own, which fits and stands nowhere better, is the choice clear.
fn moved(
    done: &mut Done,
    sorted: &[(usize, Got)],
    drawn: &Drawn,
    taker: &impl Fn(&Key) -> Option<usize>,
) {
    let mut best: HashMap<usize, f64> = HashMap::new();
    for (item, c) in sorted {
        let least = best.entry(*item).or_insert(c.bare);
        *least = least.min(c.bare);
    }
    for (item, c) in sorted {
        let Some(mine) = done.get(item) else { continue };
        // A narrow place without a number, right beside the line that this one was given to.
        let next = c.place.pair.is_some_and(|p| {
            let d = &drawn.pairs[p];
            let mut all = d.not.iter().chain(&d.beside);
            !d.inside && all.any(|o| Some(*o) == mine.place.pair)
        });
        let own = taker(&key(drawn, &c.place)).is_some_and(|o| {
            done.get(&o)
                .is_some_and(|got| !got.off && got.bare < best[&o] + 0.01)
        });
        let doubt = c.off && !mine.off && (mine.second(c)[1] < mine.bare + 0.25 || next) && !own;
        if doubt && let Some(mine) = done.get_mut(item) {
            mine.moved = true;
        }
    }
}

/// A number that is left without any place, because another one took it: that one may stand at the wrong line, when it has a
/// second one that nobody took. In close rows each number can have taken the line of the one before: all of them are asked.
fn shifted(done: &mut Done, taken: &Taken, ways: &Ways) {
    let near = |item: &usize| -> Vec<Key> {
        let own = ways.get(item).into_iter().flatten();
        own.filter(|(_, score)| **score < 1.0)
            .map(|(k, _)| *k)
            .collect()
    };
    // Those that could go to a free line, at once or when others move on too.
    let mut could: HashSet<usize> = HashSet::new();
    loop {
        let before = could.len();
        for item in done
            .keys()
            .filter(|i| !could.contains(i))
            .copied()
            .collect::<Vec<_>>()
        {
            let free = |k: &Key| match taken.get(k) {
                None => true,
                Some(o) => o.is_some_and(|o| o != item && could.contains(&o)),
            };
            if near(&item).iter().any(free) {
                could.insert(item);
            }
        }
        if could.len() == before {
            break;
        }
    }
    let mut open: Vec<usize> = ways
        .keys()
        .filter(|i| !done.contains_key(i))
        .copied()
        .collect();
    while let Some(item) = open.pop() {
        for k in near(&item) {
            let Some(taker) = taken.get(&k).copied().flatten() else {
                continue;
            };
            if let Some(got) = done
                .get_mut(&taker)
                .filter(|g| could.contains(&taker) && !g.pushed)
            {
                got.pushed = true;
                open.push(taker);
            }
        }
    }
}
