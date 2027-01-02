//! The second unit of a size, right above or below it: 25.40 over 1.000.
//! Provenance: port of `secondUnit` and `sameTolerance` in `web/page/read-join.js`, of this repository.

use super::convert::{Two, Written};
use super::doubt::Doubt;
use super::dual::Dual;
use super::geometry::round;
use super::ground::Ground;
use super::join::Item;
use super::levels::split;
use super::pattern::{Found, patterns};
use super::reading::Sort;
use super::run::{Run, over};
use super::twice::may_count;
use super::value::{self, Tolerance};
use super::words::read_drawn;
use super::{MainSign, Unit};

patterns! {
    PART = new(r"[.,](\d+)");
}

/// One size of the sheet in both units, as it is written there.
#[derive(Clone, Debug, PartialEq)]
pub struct Both {
    pub mm: String,
    pub inch: String,
    /// How far the two numbers are apart, in mm.
    pub apart: f64,
    /// What says that the unit that was taken is the main one, and what says the other one.
    pub by: MainSign,
    pub against: Vec<MainSign>,
    /// Some sizes are round in mm only, and others in inches only.
    pub mixed: bool,
}

/// How many digits the text of a size has behind its point.
fn digits(item: &Item) -> i32 {
    let part = item.main.text.split(['.', ',']).nth(1);
    let digits = |p: &str| p.chars().take_while(char::is_ascii_digit).count();
    part.map_or(0, |p| digits(p) as i32)
}

/// The most digits that a number of this run has behind its point.
fn finest(r: &Run) -> i32 {
    let limits = r.limits.as_ref().or(r.pair.as_ref());
    let texts = limits.into_iter().flatten().chain([&r.text]);
    let long = |f: Found| f.group(1).map_or(0, |p| p.chars().count() as i32);
    texts.flat_map(|t| PART.all(t)).map(long).max().unwrap_or(0)
}

/// Do the tolerances of both units say the same? Each number is rounded by itself: at most by the last digit that its text has,
/// and never by a third.
pub fn is_same_tolerance(mm: (Option<Tolerance>, &Run), inch: (Option<Tolerance>, &Run)) -> bool {
    let (Some(a), Some(b)) = (mm.0, inch.0) else {
        return true;
    };
    let last = |r: &Run| 10_f64.powi(-finest(r));
    let slip = 0.6 * (25.4 * last(inch.1) + last(mm.1));
    [(a.upper, b.upper), (a.lower, b.lower)]
        .into_iter()
        .all(|(a, b)| {
            let b = 25.4 * b;
            (a - b).abs() <= slip.min(0.34 * a.abs().max(b.abs()) + 1e-9)
        })
}

/// Its number in the unit that stands at it. A size in the other unit than that of the drawing has no value of its own.
fn number_of(i: &Item) -> Option<f64> {
    let bare = |own: Unit| {
        let text = i.main.text.trim_start_matches(['Ø', 'R']);
        let ends = match own {
            Unit::Mm => ["mm", "mm"],
            Unit::Inch => ["in", "\""],
        };
        let number = ends.iter().find_map(|e| text.strip_suffix(e))?;
        value::value(number.trim_end()).ok()
    };
    i.main.value.or_else(|| bare(i.main.unit?))
}

fn can_be_one(i: &Item) -> bool {
    i.more.is_empty() && i.main.is_plain() && number_of(i).is_some_and(|v| v != 0.0)
}

/// Does each of them name its own unit, `a` millimeters and `b` inches?
fn both_named(a: &Item, b: &Item) -> bool {
    (a.main.unit, b.main.unit) == (Some(Unit::Mm), Some(Unit::Inch))
}

/// Are these the same size, `a` in millimeters and `b` in inches? Then whether only its rounded inches say so.
fn is_same(a: &Item, b: &Item, unit: Option<Unit>, ground: &Ground) -> Option<bool> {
    let (mm, inch) = (number_of(a)?, number_of(b)?);
    let (r, q) = (&a.run, &b.run);
    if (r.y - q.y).abs() > 2.0 * r.size || !r.same_way(q) || over(r, q) < 0.0 {
        return None;
    }
    // Square brackets say that it is a second unit: then only the last digit is rounded, .8 [.03].
    let bracket = [r, q].iter().any(|x| x.text.contains(['[', ']']));
    let miss = (mm / 25.4 - inch).abs();
    let named = both_named(a, b);
    if miss > 0.6 * 10_f64.powi(-digits(b)) || (unit.is_none() && !bracket && !named) {
        return None;
    }
    let same_sort = a.main.sort == b.main.sort;
    if !same_sort && a.main.signed && b.main.signed {
        return None;
    }
    // Whole inches and fractions are not rounded: 1" over 40 mm are two sizes.
    if named && digits(b) == 0 && miss > 0.01 * inch {
        return None;
    }
    let (up, down) = if r.y > q.y { (r, q) } else { (q, r) };
    // A dimension line between two numbers without a unit and without a bracket makes them two sizes. A bracket can be drawn.
    let drawn = r.square || q.square;
    if !bracket && !drawn && !named && split(ground, up, down) {
        return None;
    }
    // A small size over its rounded inches, 0.8 over .03, is asked about; not when a dimension line goes between them.
    let rough = !bracket && miss > if named { 0.01 } else { 0.03 } * inch;
    let may =
        unit == Some(Unit::Mm) && inch < 1.0 && digits(b) > digits(a) && digits(b) > 1 && same_sort;
    (!rough || named || may).then_some(rough)
}

/// Is the other number the one that stays, converted?
fn check(main: &mut Item, second: &Item, own: Unit) {
    let both = Written::of(&main.main.text).zip(Written::of(&second.main.text));
    let two = both.map(|(a, b)| Two::new(a, own, b));
    if let Some(two) = two.filter(|two| !two.agrees(own)) {
        main.main.doubt(Doubt::NotTheSame {
            own: main.main.text.clone(),
            other: second.run.text.clone(),
            apart: Some(two.apart()),
        });
    }
}

/// The size that stays covers both, and says what only the other one says.
fn cover(main: &mut Item, second: &Item, is_mm: bool, rough: bool) {
    let text = &second.run.text;
    let r = &second.run;
    let limits = r.limits.as_ref().or(r.pair.as_ref());
    let all: Vec<&str> = [text]
        .into_iter()
        .chain(limits.into_iter().flatten())
        .map(String::as_str)
        .collect();
    let read = &mut main.main;
    if may_count(text) {
        read.doubt(Doubt::MaybeCount(text.clone()));
        read.word(text.clone());
    } else if !read
        .doubts
        .iter()
        .any(|d| matches!(d, Doubt::NotTheSame { .. }))
    {
        let said = if is_mm { "inches" } else { "millimeters" };
        read.told.push(format!(
            "Beside it stands the same size in {said}: {}.",
            all.join(" ")
        ));
    }
    if rough {
        read.doubt(Doubt::Rough(text.clone()));
    }
    let own = &second.main;
    let words = !own.words.is_empty() && own.words != main.main.words;
    let (mm, inch) = if is_mm {
        (&*main, second)
    } else {
        (second, &*main)
    };
    let limits = |i: &Item| i.main.tolerance;
    if !is_same_tolerance((limits(mm), &mm.run), (limits(inch), &inch.run))
        || (own.tolerance.is_some() && main.main.tolerance.is_none())
        || own.count != main.main.count
        || words
    {
        main.main.doubt(Doubt::OtherSays(all.join(" ")));
        main.main.word(text.clone());
    }
    main.main.counted |= second.main.counted;
    main.own = Some(main.run.corners(0.0).map(round));
    let r = &mut main.run;
    (r.x0, r.x1) = (r.x0.min(second.run.x0), r.x1.max(second.run.x1));
    (r.low, r.high) = (r.low.min(second.run.low), r.high.max(second.run.high));
    r.row = None;
    r.from.extend(&second.run.from);
}

/// 4X Ø, THRU and TYP stand at one of the two numbers only, and mean both. The brackets say nothing more: `dual.rs` has looked at
/// all of the sheet.
fn share(main: &mut Item, second: &mut Item) {
    let (own, its) = (&mut main.main, &mut second.main);
    own.doubts.retain(|d| *d != Doubt::SquareBrackets);
    own.reference &= !main.run.text.starts_with('(');
    if !own.signed && its.signed {
        (own.sort, own.signed) = (its.sort, true);
        let sign = if its.sort == Sort::Radius { 'R' } else { 'Ø' };
        own.text.insert(0, sign);
    }
    if !own.counted && its.counted {
        (own.count, own.counted) = (its.count, true);
    }
    if own.words.is_empty() {
        own.words.clone_from(&its.words);
        let means = |d: &Doubt| matches!(d, Doubt::Word(_) | Doubt::Fit(_) | Doubt::Count(_));
        its.doubts
            .iter()
            .filter(|d| means(d))
            .for_each(|d| own.doubt(d.clone()));
    }
    (its.count, its.counted) = (own.count, own.counted);
    if its.words.is_empty() {
        its.words.clone_from(&own.words);
    }
}

/// What it says in its own unit. In that of the drawing a tolerance of the other one is only a word.
fn in_its_unit(i: &Item) -> Item {
    let again = i.main.unit.map(|own| read_drawn(&i.run, Some(own)));
    let again = again.and_then(|reads| Item::of(i.id, i.run.clone(), reads));
    again.unwrap_or_else(|| i.clone())
}

/// A run that is only the second unit of another one.
pub struct Second {
    pub id: usize,
    /// It can also be a count.
    pub may_count: bool,
    /// When each of the two names its own unit, without brackets that say which one is the second.
    pub both: Option<Both>,
    /// The size that it went into, when that one stands in drawn square brackets: the pair says what they are.
    pub in_square: Option<usize>,
}

/// The two numbers as the sheet has them, and how far apart they are.
fn both_of(mm: &Item, inch: &Item) -> Option<Both> {
    let in_brackets = [mm, inch].iter().any(|i| i.run.text.contains(['[', ']']));
    if in_brackets || !both_named(mm, inch) {
        return None;
    }
    Some(Both {
        mm: mm.run.text.clone(),
        inch: inch.run.text.clone(),
        apart: (number_of(mm)? - 25.4 * number_of(inch)?).abs(),
        by: MainSign::First,
        against: Vec::new(),
        mixed: false,
    })
}

/// Takes these runs out of `items`.
pub fn second_units(
    items: &mut Vec<Item>,
    unit: Option<Unit>,
    ground: &Ground,
    dual: &Dual,
) -> Vec<Second> {
    let mut gone = vec![false; items.len()];
    let mut out = Vec::new();
    // Where some sizes name only one unit, it is the one of all: in the other they would have no number of their own.
    let named = |own: Unit| items.iter().filter(|i| i.main.unit == Some(own)).count();
    let more = named(Unit::Mm).cmp(&named(Unit::Inch));
    for i in 0..items.len() {
        for k in 0..items.len() {
            if i == k || gone[i] || gone[k] || !can_be_one(&items[i]) || !can_be_one(&items[k]) {
                continue;
            }
            let is_known = unit.is_some() && dual.is_one(&items[i].run, &items[k].run);
            let same = is_same(&items[i], &items[k], unit, ground);
            // Of a known pair only the names of both units say here that it is one: then its rounded number is asked about.
            let known = same.unwrap_or(false) && both_named(&items[i], &items[k]);
            let Some(rough) = (if is_known { Some(known) } else { same }) else {
                continue;
            };
            // Without a unit the number without brackets is the size, and the two together say its unit. When both name
            // their units, it is the unit that more sizes name, or else that of the one above.
            let (r, q) = (&items[i].run, &items[k].run);
            let in_brackets = |r: &Run| r.text.starts_with('[');
            let first = more.then(r.y.total_cmp(&q.y)).is_gt();
            let first = both_named(&items[i], &items[k]) && !in_brackets(r) && first;
            let bare = if in_brackets(q) || first {
                Unit::Mm
            } else {
                Unit::Inch
            };
            let own = unit.unwrap_or(bare);
            let is_mm = own == Unit::Mm;
            let (main, other) = if is_mm { (i, k) } else { (k, i) };
            gone[other] = true;
            let mut second = in_its_unit(&items[other]);
            out.push(Second {
                id: second.id,
                may_count: may_count(&second.run.text),
                both: both_of(&items[i], &items[k]),
                in_square: items[main].run.square.then_some(items[main].id),
            });
            let main = &mut items[main];
            // The other number says what the bracket before this one is.
            main.run.odd &= !main.run.square;
            if unit.is_none() {
                main.main.unit.get_or_insert(own);
            }
            let said = |i: &Item| (i.main.sort, i.main.count, i.main.words.clone());
            let before = said(main);
            if is_known {
                share(main, &mut second);
            }
            if said(main) == before {
                let more = second.run.from.iter().copied();
                main.twin = more.filter(|t| !main.run.from.contains(t)).collect();
            }
            check(main, &second, own);
            cover(main, &second, is_mm, rough);
        }
    }
    let mut left = gone.into_iter();
    items.retain(|_| !left.next().unwrap_or(false));
    out
}
