//! Letters that are drawn by the same outline are the same letter on the whole sheet: where one of them was read as another sign than the
//! others, none of them is sure.
//! Provenance: original code.

use crate::scan::net::NONE;
use crate::scan::sheet::Doubtful;
use crate::scan::text::{Said, is_twin};
use crate::shape::Shape;
use crate::shapes::{Point, distance};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Of the height of the letter: two corners of the same outline are not farther apart. A file rounds them.
const SLIP: f64 = 0.015;

/// Places from the corner of the box, in parts of its longer side, in the order of the file.
fn form(shape: &Shape, turned: f64) -> Vec<Point> {
    let (sin, cos) = (-turned).sin_cos();
    let on = |p: &Point| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1]];
    let all: Vec<Point> = shape.rings.iter().flatten().map(on).collect();
    let [x0, y0, x1, y1] = crate::shape::area_of(all.iter());
    let long = (x1 - x0).max(y1 - y0).max(1e-9);
    all.iter()
        .map(|p| [(p[0] - x0) / long, (p[1] - y0) / long])
        .collect()
}

/// The number of its outline for each shape: those with the same number are drawn alike, as they stand in their own units.
pub fn outlines(shapes: &[Shape]) -> Vec<usize> {
    let mut known: HashMap<Vec<usize>, Vec<(Vec<Point>, usize)>> = HashMap::new();
    let mut count = 0;
    let own = |shape: &Shape| {
        let form = form(shape, shape.turned);
        let of = known
            .entry(shape.rings.iter().map(Vec::len).collect())
            .or_default();
        let same = |other: &Vec<Point>| {
            let mut both = form.iter().zip(other);
            both.all(|(p, q)| distance(*p, *q) < SLIP)
        };
        if let Some((_, n)) = of.iter().find(|(other, _)| same(other)) {
            return *n;
        }
        count += 1;
        of.push((form, count));
        count
    };
    shapes.iter().map(own).collect()
}

/// One letter of a row.
struct Place {
    row: usize,
    /// Which sign of the row it is.
    sign: usize,
    c: char,
}

/// Which sign of this row stands at this place along it.
pub fn sign_at(s: &Said, at: Point) -> Option<usize> {
    let [a, b] = s.way.map(|n| n as f64);
    let along = a * (at[0] - s.at[0]) + b * (at[1] - s.at[1]);
    s.ends.iter().position(|end| *end >= along)
}

/// The pieces that are a part of a sign only. A dot of a colon is drawn as a point is, and a bar of ± as a minus: that says nothing.
pub fn in_pieces(said: &[Said], middle: impl Fn(u16) -> Option<Point>) -> HashSet<u16> {
    let mut out = HashSet::new();
    for s in said {
        let mut signs: HashMap<usize, Vec<u16>> = HashMap::new();
        for id in &s.ids {
            if let Some(sign) = middle(*id).and_then(|at| sign_at(s, at)) {
                signs.entry(sign).or_default().push(*id);
            }
        }
        out.extend(signs.into_values().filter(|ids| ids.len() > 1).flatten());
    }
    out
}

/// One look at each outline. Where it was read as two signs, each letter of it is the one that most looks say, and has a doubt. Where it
/// was always the same sign and one look was sure, the others are as sure: it is the same letter. `known`: the outline of the piece with
/// this number, and where the middle of it lies.
pub fn compared(said: &mut [Said], known: impl Fn(u16) -> Option<(usize, Point)>) {
    let mut seen: BTreeMap<usize, Vec<Place>> = BTreeMap::new();
    for (row, s) in said.iter().enumerate() {
        for (outline, at) in s.ids.iter().filter_map(|id| known(*id)) {
            let sign = sign_at(s, at).and_then(|k| Some((k, s.text.chars().nth(k)?)));
            if let Some((sign, c)) = sign.filter(|(_, c)| *c != NONE && *c != ' ') {
                seen.entry(outline)
                    .or_default()
                    .push(Place { row, sign, c });
            }
        }
    }
    for all in seen.values() {
        let is_one = all.iter().all(|p| is_twin(p.c, all[0].c));
        let is_doubtful = |p: &Place| {
            let s = &said[p.row];
            (s.unsure.iter()).any(|d| sign_at(s, d.at) == Some(p.sign))
        };
        if is_one && all.iter().all(is_doubtful) {
            continue;
        }
        // The sign that most of the looks say, a sure one counted twice.
        let votes = |c: char| {
            let same = all.iter().filter(|p| is_twin(p.c, c));
            same.map(|p| if is_doubtful(p) { 1 } else { 2 })
                .sum::<usize>()
        };
        let best = all.iter().map(|p| p.c).max_by_key(|c| votes(*c));
        for p in all {
            let s = &mut said[p.row];
            if is_one {
                let places: Vec<bool> = (s.unsure.iter())
                    .map(|d| sign_at(s, d.at) == Some(p.sign))
                    .collect();
                let mut places = places.into_iter();
                s.unsure.retain(|_| !places.next().unwrap_or(false));
            } else {
                let at = s.place_of(p.sign);
                let sign = best.filter(|c| !is_twin(*c, p.c)).unwrap_or(p.c);
                let other = all.iter().map(|o| o.c).find(|c| !is_twin(*c, sign));
                s.text = (s.text.chars().enumerate())
                    .map(|(k, c)| if k == p.sign { sign } else { c })
                    .collect();
                s.unsure.push(Doubtful {
                    at,
                    sign,
                    other,
                    lost: false,
                    second: false,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters ten pixels wide; the pieces have the numbers from `id` on.
    fn row(text: &str, id: u16, unsure: &[usize]) -> Said {
        let count = text.chars().count();
        let mut out = Said {
            text: text.into(),
            unsure: Vec::new(),
            way: [1, 0],
            at: [0.0, 0.0],
            long: 10.0 * count as f64,
            cap: 14.0,
            ids: (id..).take(count).collect(),
            ends: (1..=count).map(|n| 10.0 * n as f64).collect(),
        };
        for k in unsure {
            out.unsure.push(Doubtful {
                at: out.place_of(*k),
                sign: text.chars().nth(*k).unwrap(),
                other: None,
                lost: false,
                second: false,
            });
        }
        out
    }

    /// The pieces 1, 2, ... of a row stand one behind the other; `outline`: that of each piece.
    fn all(said: &mut [Said], outline: &[usize]) {
        compared(said, |id| {
            let k = usize::from(id) % 10;
            let of = outline[usize::from(id) / 10 * 2 + k];
            Some((of, [10.0 * k as f64 + 5.0, 0.0]))
        });
    }

    #[test]
    fn one_outline_that_was_read_as_two_signs_is_sure_nowhere() {
        let mut said = [row("41", 0, &[]), row("47", 10, &[]), row("42", 20, &[])];
        // The second letter of the first two rows is one outline.
        all(&mut said, &[1, 2, 1, 2, 1, 3]);
        assert!(said[..2].iter().all(|s| s.unsure.len() == 1));
        assert_eq!(said[0].text, said[1].text);
        assert!(said[2].unsure.is_empty() && said[2].text == "42");
    }

    #[test]
    fn a_sure_look_at_an_outline_counts_for_all_of_it() {
        let mut said = [row("47", 0, &[1]), row("17", 10, &[])];
        all(&mut said, &[1, 2, 3, 2]);
        assert!(said.iter().all(|s| s.unsure.is_empty()));
    }
}
