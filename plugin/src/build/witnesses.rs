//! What two views say about each other (#360): each sign is a witness with a weight, above 0 when it speaks for one part and below 0 when it
//! speaks against it. together.rs weighs them. The weights stand in docs/decisions/360-one-or-several.md.
//! Provenance: original code; plane geometry. The signs are those that issue #360 names: views of one part stand in line, an edge goes on
//! from one into the next, a third view is as deep as the second, and no length is given twice.

use super::Given;
use super::frame::from_line;
use super::heaps::{Heap, line_up};
use super::meets::{NOTHING, wider};
use super::page::{Arc, Bounds, Group, Line, P, bounds, dist, near, way_of};
use super::views::{belong, owners};
use crate::file::Kind;

/// Two views begin and end at the same places, one beside the other. A round one can stand on the middle alone.
const IN_LINE: i32 = 3;
const ON_THE_MIDDLE: i32 = 2;
/// Two views have a side of one length and stand out of line.
const AS_LONG: i32 = 1;
/// Two or more inner edges and middles of the one go on in the other; one; none, though both have some.
const GO_ON: i32 = 2;
const ONE_GOES_ON: i32 = 1;
const NONE_GOES_ON: i32 = -3;
/// The side that both have in common has its length at one of them; at both.
const SIZE_ONCE: i32 = 1;
const SIZE_TWICE: i32 = -3;
/// A sign that weighs so much against one part is a doubt, whatever else is there.
const STRONG: i32 = -3;
/// The view above or below is as deep as the one beside; it is not.
const AS_DEEP: i32 = 2;
const NOT_AS_DEEP: i32 = -1;
/// More lines than this in one view are not looked through one by one.
const LINES: usize = 200;
/// Chains of loose ends are not longer.
const ROUNDS: usize = 40;
/// Points: two places that are one, and what is so near to an end is no inner place.
const SAME: f64 = 1.0;
const INNER: f64 = 2.0;
/// Without its loose ends a view is still so large, or the ends were a piece of it.
const MOST_OF_IT: f64 = 0.7;

/// One sign, in words, and its weight: above 0 for one part, below 0 against it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub text: String,
    pub weight: i32,
}

/// Two views, by their numbers from 0.
pub(super) struct Pair {
    pub of: [usize; 2],
    /// Along which way of the paper they are in line, 0 for x.
    pub in_line: Option<usize>,
    pub witnesses: Vec<Witness>,
}

pub(super) struct Seen<'a> {
    heap: &'a Heap,
    /// Its box without what ends at nothing, such as the rest of a size.
    whole: Bounds,
    /// Where its edges and the middles of its rounds are along x and y, without its ends and its middle.
    inner: [Vec<f64>; 2],
    /// The same with its hidden lines and middle lines.
    all: [Vec<f64>; 2],
}

/// The box of what goes around in a view: loose ends are taken away until each end meets something.
pub fn without_ends(heap: &Heap) -> Bounds {
    let mut lines: Vec<Line> = heap.lines.clone();
    let mut arcs: Vec<Arc> = heap.arcs.clone();
    if lines.len() + arcs.len() > LINES {
        return heap.bounds;
    }
    for _ in 0..ROUNDS {
        let from_arcs = arcs.iter().flat_map(Arc::pieces);
        let pieces: Vec<Line> = lines.iter().copied().chain(from_arcs).collect();
        let meets = |p: &P, own: usize| {
            let on = |l: &Line| from_line(*p, *l) < SAME;
            pieces.iter().filter(|l| on(l)).count() > own
        };
        let before = lines.len() + arcs.len();
        lines.retain(|(a, b)| dist(*a, *b) < SAME || meets(a, 1) && meets(b, 1));
        arcs.retain(|c| {
            // Near its end an arc has one or two of its own pieces.
            let own = |p: &P| {
                c.pieces()
                    .iter()
                    .filter(|l| from_line(*p, **l) < SAME)
                    .count()
            };
            c.whole() || c.ends().iter().all(|p| meets(p, own(p)))
        });
        if lines.len() + arcs.len() == before {
            break;
        }
    }
    let straight = lines.iter().map(|l| bounds(&[l.0, l.1]));
    let round = arcs.iter().map(|c| bounds(&c.extremes()));
    let b = straight.chain(round).fold(NOTHING, wider);
    let long = |b: &Bounds, k: usize| b[k + 2] - b[k];
    let is_most = (0..2).all(|k| long(&b, k) > MOST_OF_IT * long(&heap.bounds, k));
    if is_most { b } else { heap.bounds }
}

/// Where along x (`k` 0) or y lines cross the way, and where rounds have their middle and their ends.
fn places<'a>(
    k: usize,
    lines: impl Iterator<Item = &'a Line>,
    arcs: impl Iterator<Item = &'a Arc>,
) -> Vec<f64> {
    let across = |(a, b): &&Line| (a[k] - b[k]).abs() < 0.3 && (a[1 - k] - b[1 - k]).abs() > INNER;
    let mut out: Vec<f64> = lines.filter(across).map(|l| l.0[k]).collect();
    for c in arcs {
        out.push(c.centre[k]);
        out.extend(c.extremes().iter().map(|p| p[k]));
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| near(*a, *b, SAME));
    out
}

impl<'a> Seen<'a> {
    pub fn new(heap: &'a Heap, groups: &[Group]) -> Self {
        let whole = without_ends(heap);
        let holds = |p: &P| (0..2).all(|k| whole[k] - SAME < p[k] && p[k] < whole[k + 2] + SAME);
        let hidden = || groups.iter().filter(|g| g.dash || g.chain);
        let dashed: Vec<Line> = hidden()
            .flat_map(|g| &g.lines)
            .filter(|l| holds(&[(l.0[0] + l.1[0]) / 2.0, (l.0[1] + l.1[1]) / 2.0]))
            .take(LINES)
            .copied()
            .collect();
        let rounds: Vec<Arc> = hidden()
            .flat_map(|g| &g.arcs)
            .filter(|c| holds(&c.centre))
            .take(LINES)
            .copied()
            .collect();
        let inside = |k: usize, all: Vec<f64>| -> Vec<f64> {
            let [low, high] = [whole[k], whole[k + 2]];
            // The middle of two equal lengths is always one place, whatever is there.
            let is_inner = |v: &f64| {
                low + INNER < *v && *v < high - INNER && !near(*v, (low + high) / 2.0, SAME)
            };
            all.into_iter().filter(is_inner).collect()
        };
        let inner = [0, 1].map(|k| inside(k, places(k, heap.lines.iter(), heap.arcs.iter())));
        let all = [0, 1].map(|k| {
            inside(
                k,
                places(
                    k,
                    heap.lines.iter().chain(&dashed),
                    heap.arcs.iter().chain(&rounds),
                ),
            )
        });
        Seen {
            heap,
            whole,
            inner,
            all,
        }
    }

    fn long(&self, k: usize) -> f64 {
        self.whole[k + 2] - self.whole[k]
    }
}

/// Along which way two views are in line, and how much that says.
fn in_line(a: &Seen<'_>, b: &Seen<'_>) -> Option<(usize, i32)> {
    for (p, q) in [(a.heap.bounds, b.heap.bounds), (a.whole, b.whole)] {
        if line_up(&p, &q) {
            let same = |k: &usize| {
                near(p[*k], q[*k], SAME)
                    && near(p[k + 2], q[k + 2], SAME)
                    && (p[3 - k] < q[1 - k] || q[3 - k] < p[1 - k])
            };
            return (0..2).find(same).map(|k| (k, IN_LINE));
        }
    }
    let (p, q) = (a.heap.bounds, b.heap.bounds);
    let on = |k: &usize| {
        near(p[*k] + p[k + 2], q[*k] + q[k + 2], 2.0 * SAME)
            && (p[3 - k] < q[1 - k] || q[3 - k] < p[1 - k])
    };
    belong(a.heap, b.heap)
        .then(|| (0..2).find(on))
        .flatten()
        .map(|k| (k, ON_THE_MIDDLE))
}

/// Whether a size is the length of this box along x or y.
fn is_whole(s: &Given, k: usize, whole: &Bounds) -> bool {
    let &[p, q] = s.points.as_slice() else {
        return false;
    };
    let (low, high) = (p[k].min(q[k]), p[k].max(q[k]));
    s.kind == Kind::Length
        && way_of(p, q) == k
        && near(low, whole[k], SAME)
        && near(high, whole[k + 2], SAME)
}

/// Whether the length of a whole side stands at this view: along x or y.
pub(super) fn has_length(
    view: usize,
    k: usize,
    seen: &[Seen<'_>],
    shapes: &[Heap],
    sizes: &[Given],
) -> bool {
    let whole = seen[view].whole;
    sizes
        .iter()
        .any(|s| is_whole(s, k, &whole) && owners(s, shapes) == [view])
}

pub(super) fn say(text: String, weight: i32) -> Witness {
    Witness { text, weight }
}

impl Pair {
    pub fn new(of: [usize; 2], seen: &[Seen<'_>], shapes: &[Heap], sizes: &[Given]) -> Self {
        let [a, b] = of.map(|i| &seen[i]);
        let mut out = Pair {
            of,
            in_line: None,
            witnesses: Vec::new(),
        };
        let these = format!("views {} and {}", of[0] + 1, of[1] + 1);
        let Some((k, weight)) = in_line(a, b) else {
            let as_long = (0..2).any(|k| near(a.long(k), b.long(k), SAME));
            if as_long {
                let text = format!("{these} have a side of one length, but stand out of line");
                out.witnesses.push(say(text, AS_LONG));
            }
            return out;
        };
        out.in_line = Some(k);
        let what = if weight == IN_LINE {
            "begin and end at the same places"
        } else {
            "stand on one middle"
        };
        out.witnesses.push(say(format!("{these} {what}"), weight));
        // How many places of the one are in the other too. In one of them they can be hidden.
        let go_on = |a: &Seen<'_>, b: &Seen<'_>| {
            let there = |v: &&f64| b.all[k].iter().any(|w| near(**v, *w, SAME));
            a.inner[k].iter().filter(there).count()
        };
        let n = go_on(a, b).max(go_on(b, a));
        let both = !a.inner[k].is_empty() && !b.inner[k].is_empty();
        match n {
            0 if both => out.witnesses.push(say(
                format!("no inner edge or middle of {these} goes on from one into the other"),
                NONE_GOES_ON,
            )),
            0 => {}
            1 => out.witnesses.push(say(
                format!("one inner edge or middle goes on between {these}"),
                ONE_GOES_ON,
            )),
            n => out.witnesses.push(say(
                format!("{n} inner edges and middles go on between {these}"),
                GO_ON,
            )),
        }
        // Between two plates the length of the one can stand nearer to the other: what counts is that it is there twice.
        let at_these = |s: &&Given| {
            let its = owners(s, shapes);
            is_whole(s, k, &a.whole) && !its.is_empty() && its.iter().all(|i| of.contains(i))
        };
        let is_twice = weight == IN_LINE && sizes.iter().filter(at_these).count() > 1;
        match of.map(|i| has_length(i, k, seen, shapes, sizes)) {
            [one, other] if is_twice || one && other => {
                let text = format!("{these} each have the length of the side that they share");
                out.witnesses.push(say(text, SIZE_TWICE));
            }
            [false, false] => {}
            _ => out.witnesses.push(say(
                format!("of {these} only one has the length of the side that they share"),
                SIZE_ONCE,
            )),
        }
        out
    }

    pub fn sum(&self) -> i32 {
        self.witnesses.iter().map(|w| w.weight).sum()
    }

    /// One strong sign says that they are of two parts. No other sign outvotes it.
    pub fn is_doubted(&self) -> bool {
        self.witnesses.iter().any(|w| w.weight <= STRONG)
    }

    fn other(&self, i: usize) -> Option<usize> {
        match self.of {
            [a, b] if a == i => Some(b),
            [a, b] if b == i => Some(a),
            _ => None,
        }
    }
}

/// A view above or below another one is as deep as the one beside that.
pub(super) fn depths(pairs: &mut [Pair], seen: &[Seen<'_>]) {
    for (front, _) in seen.iter().enumerate() {
        let on = |pairs: &[Pair], k: usize| -> Vec<(usize, usize)> {
            let mine = pairs
                .iter()
                .enumerate()
                .filter(|(_, p)| p.in_line == Some(k));
            mine.filter_map(|(n, p)| Some((n, p.other(front)?)))
                .collect()
        };
        for (n, above) in on(pairs, 0) {
            for (m, beside) in on(pairs, 1) {
                let is_same = near(seen[above].long(1), seen[beside].long(0), 1.5 * SAME);
                let (word, weight) = if is_same {
                    ("as", AS_DEEP)
                } else {
                    ("not as", NOT_AS_DEEP)
                };
                let text = format!(
                    "view {} is {word} deep as view {} shows",
                    above + 1,
                    beside + 1
                );
                for i in [n, m] {
                    let its = &mut pairs[i].witnesses;
                    if !its
                        .iter()
                        .any(|w| w.weight == weight && w.text.contains(" deep as view "))
                    {
                        its.push(say(text.clone(), weight));
                    }
                }
            }
        }
    }
}
