//! What stands beside a size as a text of its own. The rule: EVERY text near a size that was not taken in full makes that size
//! doubtful, whatever its words are. Only what is then done with the text depends on its words.
//! Provenance: port of `beside`, `join` and `apartFrom` in `web/page/read-beside.js`, of this repository.

use super::Unit;
use super::areas::Why;
use super::doubt::{Doubt, Taken};
use super::further::{Around, Callout, MOST, Spot, apart, extent, space, spot};
use super::geometry::{box_of, round};
use super::ground::Ground;
use super::join::Item;
use super::near::Near;
use super::one_side::one_side;
use super::pattern::patterns;
use super::reading::Sort;
use super::rings::holes_above;
use super::run::Run;
use super::title::is_label;
use super::unclear::is_of_second;
use super::unsaid::{shown, text_of, unsaid};
use super::value::{Measure, tolerance};
use super::words::{Mark, mark_of};
use crate::Comment;
use crate::shapes::Point;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Letters that go into the name of a size.
const NAME: usize = 60;

patterns! {
    REFERENCE = any_case(r"\bREF\b");
    THROUGH = any_case(r"\bTHRU\b");
    /// 3X 45° can be a chamfer or an angle that is there three times.
    ANGLES = any_case(r"^(\d{{1,3}}) ?[X×] ?[\d.,]+ ?°");
    NOT_NUMBER = new(r"^[ØR]|°$");
}

/// The size takes a text beside it: its tolerance, its count, or a word that nobody knows for sure.
fn join(item: &mut Item, text: &str, mark: Option<&Mark>, unit: Option<Unit>) {
    let single = item.more.is_empty();
    let main = &mut item.main;
    match mark {
        // Behind a hole and its depth, a tolerance can be the one of the depth.
        Some(Mark::Tolerance(limits))
            if single && main.tolerance.is_none() && main.value.is_some() =>
        {
            let measure = match unit {
                _ if main.sort == Sort::Angle => Some(Measure::Degree),
                Some(Unit::Mm) => Some(Measure::Mm),
                Some(Unit::Inch) => Some(Measure::Inch),
                None => None,
            };
            let taken = Doubt::Taken(text.into(), Taken::Tolerance);
            if let Some(both) = tolerance(limits, measure) {
                main.tolerance = Some(both);
                return main.doubt(taken);
            }
            // One limit alone: 1.21 and -.02 below it. It asks for a look in any case.
            let number = NOT_NUMBER.without(&main.text);
            let side = one_side(&number, main.value, limits, false).filter(|_| !main.halves);
            if let Some(side) = side.filter(|s| s.tolerance.is_some()) {
                main.tolerance = side.tolerance;
                main.one_side = Some(text.into());
                main.doubt(taken);
                return main.doubt(Doubt::OneLimit(side.said));
            }
        }
        Some(Mark::Count(n)) if main.count == 1 => {
            (main.count, main.counted) = (*n, true);
            if THROUGH.is(text) {
                main.word("THRU");
            }
            return item.heed(&Doubt::Taken(text.into(), Taken::Count));
        }
        Some(Mark::Word(word)) if REFERENCE.is(word) => main.reference = true,
        _ => {}
    }
    item.main.word(text);
    item.heed(&Doubt::Near(shown(text)));
}

/// A second tolerance near a size that has only one limit: which of them belong together is not known, and none is taken.
fn apart_from(item: &mut Item, text: &str) {
    if let Some(one) = item.main.one_side.take() {
        item.heed(&Doubt::TwoSides(format!("{one} is written, and {text}")));
        item.main.word(one);
        item.main.tolerance = None;
        item.main.halves = true;
    }
}

/// What the texts around the sizes are.
pub struct Texts<'a> {
    pub runs: &'a [Run],
    /// Their places in the order in which they are looked at.
    pub order: &'a [usize],
    pub comments: &'a [Comment],
    pub ground: &'a Ground,
    pub unit: Option<Unit>,
    /// The texts that the sheet itself shows to be no part of any size (own.rs): no size asks because of them.
    pub own: &'a HashSet<usize>,
}

/// The sizes, and how many texts are near each: only the first ones are named.
struct Sizes<'a> {
    items: &'a mut [Item],
    more: Vec<usize>,
}

impl Sizes<'_> {
    fn named(&mut self, i: usize, doubt: &Doubt) {
        self.more[i] += 1;
        if self.more[i] <= MOST {
            self.items[i].heed(doubt);
        }
    }

    /// As `named`, but another size of the sheet says nothing about the depths and threads in this one.
    fn named_by(&mut self, i: usize, doubt: &Doubt, is_item: bool) {
        self.more[i] += 1;
        if self.more[i] <= MOST {
            match is_item {
                true => self.items[i].main.doubt(doubt.clone()),
                false => self.items[i].heed(doubt),
            }
        }
    }

    /// The words and numbers of each size that no part of it says.
    fn left(&mut self, texts: &Texts, others: &[Option<Why>]) {
        let mut runs: HashMap<usize, usize> = HashMap::new();
        let all = self.items.iter().map(|i| &i.run.from);
        let free = texts.runs.iter().zip(others).filter(|(_, w)| w.is_some());
        for i in all.chain(free.map(|(r, _)| &r.from)).flatten() {
            *runs.entry(*i).or_default() += 1;
        }
        for item in self.items.iter_mut() {
            let left = unsaid(item, texts.ground, |i| runs.get(&i) == Some(&1)).join(" ");
            if !left.is_empty() {
                item.heed(&Doubt::Left(left.clone()));
                item.main.word(left);
            }
        }
    }
}

/// A free text, or a size that is no certain one, with the sizes near it.
struct Near2 {
    /// The nearest first.
    close: Vec<(usize, f64)>,
    clear: bool,
}

fn near_of(o: &Spot, sizes: &[Spot], places: &Near<usize>, largest: f64) -> Near2 {
    let area = box_of(&o.r.corners(3.0 * largest.max(o.r.size)));
    let here = places.within(area).into_iter();
    let mut close: Vec<(usize, f64)> = here
        .filter(|i| o.item != Some(*i))
        .map(|i| (i, apart(o, &sizes[i], 1.5)))
        .filter(|(_, away)| *away <= 1.0)
        .collect();
    close.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    let clear = match close[..] {
        [] => false,
        [_] => true,
        [a, b, ..] => b.1 - a.1 >= 0.25,
    };
    Near2 { close, clear }
}

/// `stray`: is this item no certain size, so that it can say something about another one? `others`: why a run is no size; that of a
/// text which a size has taken becomes `Joined`, and that of a tolerance without a size `Tolerance`.
pub fn beside(items: &mut [Item], stray: &[bool], others: &mut [Option<Why>], texts: &Texts) {
    let before: Vec<Run> = items.iter().map(|i| i.run.clone()).collect();
    let mut spots = Vec::new();
    let mut of = Vec::new();
    for i in texts.order.iter().copied() {
        let r = &texts.runs[i];
        let why =
            others[i].filter(|w| !matches!(w, Why::Second | Why::Frame | Why::Nil | Why::Work(_)));
        if let Some(why) = why.filter(|_| !texts.own.contains(&i)) {
            let away = matches!(
                why,
                Why::Title | Why::Table | Why::Zone | Why::Outside | Why::Scale
            );
            spots.push(spot(r, away, None));
            of.push(i);
        }
    }
    let free = spots.len();
    for (i, r) in before.iter().enumerate() {
        if stray[i] || !items[i].main.is_size() {
            spots.push(spot(r, false, Some(i)));
        }
    }
    let around = Around::new(&spots, Near::new(&texts.ground.work));
    let own: Vec<Spot> = before
        .iter()
        .enumerate()
        .map(|(i, r)| spot(r, false, Some(i)))
        .collect();
    let mut sizes = Sizes {
        more: vec![0; items.len()],
        items,
    };
    sizes.left(texts, others);
    // Of each text the sizes to whose callout it belongs without being near the number, and all those of a note.
    let mut on: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut at_note: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, s) in own.iter().enumerate() {
        if !sizes.items[i].main.is_size() {
            continue;
        }
        let Callout {
            direct,
            further,
            crowd,
        } = around.of(s);
        if crowd {
            sizes.items[i].heed(&Doubt::Crowd);
        }
        for n in direct.union(&further) {
            if spots[*n].item.is_some() {
                at_note.entry(*n).or_default().push(i);
            }
        }
        for n in further {
            on.entry(n).or_default().push(i);
        }
    }
    // A thread or another note of the callout that is there more often than the size says.
    for (n, at) in at_note {
        let Some(note) = spots[n].item.map(|i| &sizes.items[i].main) else {
            continue;
        };
        let angles = || ANGLES.find(&note.text)?.group(1)?.parse().ok();
        let times = match note.count {
            _ if note.is_size() => 1,
            1 => angles().unwrap_or(1),
            n => n,
        };
        let doubt = Doubt::TimesToo(shown(&note.text), times);
        for i in at {
            if times > 1 && sizes.items[i].main.count != times {
                sizes.named(i, &doubt);
            }
        }
    }
    let mut places = Near::new(&texts.ground.work);
    let mut largest = 0.0_f64;
    for (i, r) in before.iter().enumerate() {
        places.add(i, box_of(&r.corners(0.0)));
        largest = largest.max(r.size);
    }
    for (n, o) in spots.iter().enumerate() {
        if o.item.is_some_and(|i| !stray[i]) {
            continue;
        }
        let text = text_of(o.r);
        let mark = mark_of(&text).filter(|_| n < free && !o.r.lone);
        let run = of.get(n).copied();
        let is_free = run.is_some_and(|i| others[i] == Some(Why::Note));
        let Near2 { close, clear } = near_of(o, &own, &places, largest);
        let first = close.first().copied();
        // A text at the edge, in a table and so on goes to a size only when its meaning is known and it is very near.
        let may = is_free || (mark.is_some() && first.is_some_and(|f| f.1 <= 0.5));
        let is_limit = matches!(mark, Some(Mark::Tolerance(_)));
        if is_limit {
            for (i, _) in &close {
                apart_from(&mut sizes.items[*i], &shown(&text));
            }
        }
        let taker = first.map(|f| f.0).filter(|i| {
            let item = &sizes.items[*i];
            may && clear
                && item.main.is_size()
                && o.r.same_way(own[*i].r)
                && item.main.name_with(&text) <= NAME
        });
        // A count below a bolt circle is for the holes above it.
        let counts = matches!(mark, Some(Mark::Count(_)));
        let holes = taker.filter(|_| counts);
        let taker = holes.and_then(|i| holes_above(sizes.items, i)).or(taker);
        if let (Some(i), Some(run)) = (taker, run) {
            join(&mut sizes.items[i], &text, mark.as_ref(), texts.unit);
            // A number that only the second reader of a picture saw takes no field from the title block: MATERIAL: 1018 near it is
            // still read there.
            if !(is_label(&text) && is_of_second(own[i].r, texts.ground)) {
                others[run] = Some(Why::Joined);
            }
        }
        let more = on.get(&n).into_iter().flatten().copied();
        let all = close.iter().map(|c| c.0).chain(more);
        for i in all.filter(|i| Some(*i) != taker) {
            if o.item.is_some() || taker.is_some() || !may || clear {
                sizes.named_by(i, &Doubt::Near(shown(&text)), o.item.is_some());
                continue;
            }
            sizes.named(i, &Doubt::NearBoth(shown(&text)));
            if text.chars().count() <= NAME && sizes.items[i].main.is_size() {
                sizes.items[i].main.word(format!("{text}?"));
            }
        }
        if let Some(run) = run.filter(|_| is_limit && is_free && taker.is_none()) {
            others[run] = Some(Why::Tolerance);
        }
    }
    around_file(&mut sizes, &own, others, texts);
    for (i, n) in sizes.more.iter().enumerate() {
        if *n > MOST {
            sizes.items[i].heed(&Doubt::MoreTexts(n - MOST));
        }
    }
}

/// Each tolerance frame once, and not for each of its cells.
fn frames(runs: &[Run], others: &[Option<Why>]) -> Vec<Run> {
    let framed = |(r, why): (&Run, &Option<Why>)| {
        let f = r.frame.clone().filter(|_| *why == Some(Why::Frame))?;
        Some(Run {
            x0: f.x0(),
            x1: f.x1(),
            low: f.low,
            high: f.high,
            ..r.clone()
        })
    };
    let mut frames: Vec<Run> = Vec::new();
    for f in runs.iter().zip(others).filter_map(framed) {
        let is_same = |o: &Run| {
            let away = [o.x0 - f.x0, o.low - f.low, o.x1 - f.x1];
            o.same_way(&f) && away.iter().all(|d| d.abs() < 1.0)
        };
        if !frames.iter().any(is_same) {
            frames.push(f);
        }
    }
    frames
}

/// A tolerance frame hangs below its size, or stands behind it, up to as far away as any other text.
fn is_framed(s: &Spot, f: &Run) -> bool {
    apart(&spot(f, false, None), s, 1.6) <= 1.0
}

/// The first corner of each tolerance frame, with the middle of each size that it stands at.
pub fn at_frames(items: &[Item], runs: &[Run], others: &[Option<Why>]) -> Vec<(Point, Point)> {
    let frames = frames(runs, others);
    let mut out = Vec::new();
    for item in items {
        let own = spot(&item.run, false, None);
        let near = frames.iter().filter(|f| is_framed(&own, f));
        out.extend(near.map(|f| (f.corner(f.x0, f.low), round(item.run.middle()))));
    }
    out
}

/// Tolerance frames, comments, and texts that can be hidden ones.
fn around_file(sizes: &mut Sizes, own: &[Spot], others: &[Option<Why>], texts: &Texts) {
    let frames = frames(texts.runs, others);
    for (i, s) in own.iter().enumerate() {
        for _ in frames.iter().filter(|f| is_framed(s, f)) {
            sizes.named(i, &Doubt::Frame);
        }
        let em = s.r.size;
        for c in texts.comments {
            let on = c.corners.map(|p| s.r.local(p));
            let [along, across] = space(box_of(&on), extent(s.r));
            if along / (3.0 * em) + across / (1.5 * em) <= 1.0 {
                sizes.named(i, &Doubt::Comment(shown(&c.text)));
            }
        }
        // A text that may be a hidden one makes the size that it is in doubtful.
        for t in s.r.from.iter().map(|t| &texts.ground.texts[*t]) {
            if t.unsure {
                sizes.items[i].heed(&Doubt::Hidden(shown(&t.text)));
            }
            if t.is_mixed() {
                sizes.items[i].heed(&Doubt::TwoHeights(shown(&t.text)));
            }
        }
    }
}
