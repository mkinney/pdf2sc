//! Rings on one middle with one leader: it touches the outer one, as of a counterbore, and its note has a size for each. On a sheet
//! whose lines say no scale, nothing else would show that the small size stands at the large ring (#301).
//! Provenance: original code; plane geometry.

use super::assign::Got;
use super::doubt::Doubt;
use super::join::{Drawn, Item, Place, above};
use super::pattern::patterns;
use super::reading::Sort;
use super::run::Run;
use super::scale::is_off;
use crate::shapes::distance;
use std::collections::BTreeMap;

/// Points: rings with middles so near to each other are of one hole.
const MIDDLE: f64 = 0.5;

patterns! {
    /// The circle through the middles of holes, also among other words: ON Ø1.10 B.C.
    BOLTS = any_case(r"\bB\.? ?C\b|\bBOLT CIRCLE");
}

struct Rings<'a> {
    drawn: &'a Drawn,
    /// The one that the leader touches comes first.
    all: Vec<usize>,
}

impl<'a> Rings<'a> {
    fn around(drawn: &'a Drawn, touched: usize) -> Self {
        let own = &drawn.circles[touched];
        let mut all = vec![touched];
        for (i, c) in drawn.circles.iter().enumerate() {
            let twin = |o: &usize| (drawn.circles[*o].radius - c.radius).abs() < 0.3;
            if distance(c.centre, own.centre) < MIDDLE && !all.iter().any(twin) {
                all.push(i);
            }
        }
        Self { drawn, all }
    }

    fn long(&self, item: &Item, ring: usize) -> f64 {
        let place = Place {
            pair: None,
            circle: Some(ring),
            leader: None,
            turn: None,
        };
        self.drawn.length_of(item.main.sort, &place)
    }

    /// The ring that is as large as this size says, at a scale.
    fn of(&self, item: &Item, per_point: f64) -> Option<usize> {
        let value = item.main.value?;
        let away = |ring: &usize| (self.long(item, *ring) * per_point - value).abs();
        let fits = |ring: &&usize| !is_off(value, self.long(item, **ring), per_point);
        let ring = self.all.iter().filter(fits);
        ring.min_by(|a, b| away(a).total_cmp(&away(b))).copied()
    }

    /// A ring for each size, when all have one and two sizes never share it.
    fn each(&self, items: &[&Item], per_point: f64) -> Option<Vec<usize>> {
        let rings: Option<Vec<usize>> = items.iter().map(|i| self.of(i, per_point)).collect();
        let rings = rings?;
        let is_own = |i: usize| {
            (0..i).all(|k| (rings[i] == rings[k]) == (items[i].main.value == items[k].main.value))
        };
        (0..rings.len()).all(is_own).then_some(rings)
    }

    /// Without a scale: the rings are as large to each other as the sizes are, and in one way only.
    fn by_themselves(&self, items: &[&Item]) -> Option<Vec<usize>> {
        let first = items[0];
        if items.iter().all(|i| i.main.value == first.main.value) {
            return None;
        }
        let mut found: Vec<Vec<usize>> = Vec::new();
        for ring in &self.all {
            let per_point = first.main.value? / self.long(first, *ring);
            let way = self.each(items, per_point);
            found.extend(way.filter(|w| !found.contains(w)));
        }
        let [way] = &found[..] else { return None };
        Some(way.clone())
    }
}

/// Whether it is the size of the circle through the middles of holes.
pub fn is_bolt_circle(item: &Item) -> bool {
    item.main.words.iter().any(|w| BOLTS.is(w))
}

/// The holes that a count in the row below their bolt circle is for, `Ø12 THRU`, `EQ SP ON Ø64 B.C.`, `8 PLCS`: there is one
/// circle, and the diameter in the row above it has no count of its own (#475). `i`: the size of the circle.
pub fn holes_above(items: &[Item], i: usize) -> Option<usize> {
    let runs: Vec<&Run> = items.iter().map(|i| &i.run).collect();
    let is = |k: &usize| {
        let main = &items[*k].main;
        main.sort == Sort::Diameter
            && main.is_size()
            && main.count == 1
            && !is_bolt_circle(&items[*k])
    };
    let high = above(&runs)[i].filter(is);
    high.filter(|_| is_bolt_circle(&items[i]))
}

pub fn is_of_a_hole(item: &Item) -> bool {
    // The circle through the middles of holes is none of the rings of one hole, and it asks already.
    item.main.is_plain() && item.main.value.is_some() && !is_bolt_circle(item)
}

/// Gives each size of a note the ring that is as large as it says, and asks where the rings do not tell. `by_words`: the scale that
/// the sheet names, as the true length of a point. Gives for each item how often its note says that the hole is there.
pub fn share(
    items: &mut [Item],
    got: &mut [Option<Got>],
    drawn: &Drawn,
    by_words: Option<f64>,
) -> Vec<u32> {
    let mut times: Vec<u32> = items.iter().map(|i| i.main.count).collect();
    let mut notes: BTreeMap<usize, (usize, Vec<usize>)> = BTreeMap::new();
    for (i, got) in got.iter().enumerate() {
        let place = got.as_ref().map(|g| g.place);
        let at = place.and_then(|p| p.leader.zip(p.circle));
        if let Some((leader, circle)) = at.filter(|_| is_of_a_hole(&items[i])) {
            let note = notes.entry(leader).or_insert((circle, Vec::new()));
            note.1.push(i);
        }
    }
    for (touched, own) in notes.into_values() {
        let rings = Rings::around(drawn, touched);
        let sizes: Vec<&Item> = own.iter().map(|i| &items[*i]).collect();
        let most = sizes.iter().map(|i| i.main.count).max().unwrap_or(1);
        let named = |i: &&Item| by_words.and_then(|s| rings.of(i, s));
        let known: Vec<Option<usize>> = match by_words.and_then(|s| rings.each(&sizes, s)) {
            Some(way) => way.into_iter().map(Some).collect(),
            None => match rings.by_themselves(&sizes) {
                Some(way) => way.into_iter().map(Some).collect(),
                None => sizes.iter().map(named).collect(),
            },
        };
        let alone = own.len() == 1;
        let same = sizes.iter().all(|i| i.main.value == sizes[0].main.value);
        for (i, ring) in own.into_iter().zip(known) {
            times[i] = most;
            let Some(got) = &mut got[i] else { continue };
            match ring {
                Some(ring) => {
                    // Its arrow stands at another ring, and no other size of the note says why.
                    if alone && ring != touched {
                        items[i].main.doubt(Doubt::OtherCircle);
                    }
                    got.place.circle = Some(ring);
                }
                None if !same => items[i].main.doubt(Doubt::WhichCircle),
                None => {}
            }
        }
    }
    times
}
