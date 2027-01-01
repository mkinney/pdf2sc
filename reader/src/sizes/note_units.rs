//! A note at a hole with each size in two units: Ø.35[9] ↧.47[12], ⌴Ø14 (.551) ↧6 (.236), CSK Ø.71[18] X 90° (#418). Of each two
//! numbers the one in the unit of the sheet is read, and the other one is told beside it. Which unit that is, is not decided here.
//! Provenance: original code; the rule for a size alone is in twice.rs, and which number of the note is which in note_places.rs.

use super::Unit;
use super::doubt::Doubt;
use super::measure::{NUMBER, SIGN, UNIT, ZERO, limits_form, unit_of};
use super::note_places::{Place, places};
use super::pattern::{Found, patterns};
use super::reading::{Reading, Sort};
use super::run::Run;
use super::twice::{Same, may_count, said, same};
use super::value::value;

/// A number with its unit and its limits.
fn part(name: &str) -> String {
    let limits = limits_form();
    format!(r"(?<{name}>{NUMBER})(?: ?(?<{name}u>{UNIT})(?![A-Z]))?(?: ?(?<{name}t>{limits}))?")
}

patterns! {
    /// Not the 20 of 1/4-20, and no digit of a longer number.
    PAIR = any_case(r"(?<![\d.,/⁄'±+-] ?){} ?(?<open>[\[(]) ?{SIGN}? ?{} ?[\])]", part("a"), part("b"));
    /// What says that more than one number belongs to the text: a depth, a counterbore, a countersink, an angle, a chamfer, (4 PLCS).
    NOTE = any_case(r"[↧⌴⌵°]|\( ?\d\d?\d? ?(?:[X×]|PLACES?|PLCS?|HOLES?|TIMES) ?\)|\b(?:DEEP|DEPTH|DP|TIEF|CSK|CHAM(?:FER)?|CHFR|SENKUNG)\b|BORE|SINK");
    /// Limits behind both numbers: nobody knows in which unit they are.
    LIMITS = new(r"^ ?(?:{}|[±+-] ?[\d.,]|{ZERO} ?[+-])", limits_form());
    /// A number, and the word that makes it a depth.
    IS_DEEP = any_case(r"^{NUMBER} ?(?:{UNIT} ?)?(?:DEEP|DEPTH|DP)\b");
    ENDS_WHOLE = new(r"(?<![\d.,/⁄])\d+[ -]?$");
    BEGINS_FRACTION = new(r"^[ -]?\d+ ?[/⁄] ?\d");
}

/// Two numbers of the note that are one size.
struct Pair {
    /// The number that counts, as it stands in the text now.
    own: String,
    /// The number beside it, and the same with its unit and its limits.
    other: String,
    told: String,
    doubt: Option<Doubt>,
}

/// A number of the note that has no second one.
struct Alone {
    place: Place,
    /// It is not clear in which unit it is. Without that it asks only as the first size of the note.
    is_open: bool,
}

/// The note with one number for each size.
pub struct Settled {
    pub text: String,
    pairs: Vec<(Place, Pair)>,
    alone: Vec<Alone>,
    /// That of the sheet, else that of the first number.
    unit: Unit,
    /// Does the sheet say it?
    is_said: bool,
}

/// Is a number without a second one written like the other numbers of the note, and not like those that count? The 14 of Ø14 ↧.24 [6]
/// on a sheet in inches, and the .24 of Ø14 [.55] ↧.24 on one in mm.
fn is_like_other(number: &str, pairs: &[Pair], unit: Unit) -> bool {
    if number.starts_with(['.', ',']) || number.contains('/') {
        return unit == Unit::Mm;
    }
    let digits = |text: &str| {
        let number = text.split(' ').next().unwrap_or_default();
        number.rsplit_once(['.', ',']).map_or(0, |(_, d)| d.len())
    };
    let own = digits(number);
    let off = |text: &str| digits(text).abs_diff(own);
    pairs.iter().any(|p| {
        let both = value(number).ok().zip(value(&p.other).ok());
        let nearer = off(&p.other).cmp(&off(&p.own));
        match unit {
            // 19.05 beside .25 [6.35] is more than the mm there: no inches, however it is written.
            Unit::Inch => nearer.is_lt() || both.is_some_and(|(own, other)| own >= other),
            // 0.24 beside 14.0 [.551] is less than the inches. A depth of 0.5 mm can be so too: only when the digits do not say it.
            Unit::Mm => {
                nearer.is_lt() || (nearer.is_eq() && both.is_some_and(|(own, other)| own <= other))
            }
        }
    })
}

/// The number called `n` with its unit and its limits.
fn whole(f: &Found, n: &str) -> String {
    let more = ["u", "t"].map(|m| f.named(&format!("{n}{m}")));
    let more = more.into_iter().flatten().map(|m| format!(" {m}"));
    f.named(n).unwrap_or_default() + &more.collect::<String>()
}

/// `own`, `other`: which of the two counts.
fn pair(f: &Found, two: &Same, own: &str, other: &str) -> Pair {
    let text = |n: &str| f.named(n).unwrap_or_default();
    let round = format!("({})", text("b"));
    let limits = [own, other].map(|n| f.named(&format!("{n}t")));
    let doubt = if !two.agrees {
        Some(Doubt::NotTheSame {
            own: text(own),
            other: text(other),
            apart: Some(two.apart),
        })
    } else if text("open") == "(" && may_count(&round) {
        Some(Doubt::MaybeCount(round))
    } else {
        let is_same = match &limits {
            [_, None] => true,
            [None, Some(_)] => false,
            [Some(mine), Some(its)] => two.same_limits(mine, its, own == "a"),
        };
        (!is_same).then(|| Doubt::OtherSays(whole(f, other)))
    };
    Pair {
        own: text(own),
        other: text(other),
        told: whole(f, other),
        doubt,
    }
}

/// Puts the next piece behind the note as it is so far, and never makes one number of two: Ø1 [25.4] 1/2 [12.7] is no 1 1/2. The
/// word of a depth says what the second one is, else it asks. `is_behind`: the note ends with a number that stays. `next`: the
/// number that stays behind the piece, with the rest of the text.
fn put(out: &mut String, is_behind: bool, piece: &str, next: Option<&str>) {
    let is_one = |a: &str, b: &str| ENDS_WHOLE.is(a) && BEGINS_FRACTION.is(b);
    let between = |next: &str| if IS_DEEP.is(next) { " X " } else { ", " };
    let blank = [' ', '-'];
    if is_behind && is_one(out, piece) {
        let piece = piece.trim_start_matches(blank);
        *out += between(piece);
        *out += piece;
        return;
    }
    *out += piece;
    let Some(next) = next else { return };
    if (is_behind && piece.trim().is_empty()) || is_one(out, next) {
        out.truncate(out.trim_end_matches(blank).len());
        *out += between(next);
    }
}

/// None: the text is no such note, or not all of it is clear. Then it is read as before, which asks.
pub fn settle(text: &str, unit: Option<Unit>) -> Option<Settled> {
    if !text.contains(['[', '(']) {
        return None;
    }
    let all = PAIR.all(text);
    let is_note = all.len() > 1 || (all.len() == 1 && NOTE.is(text));
    if !is_note {
        return None;
    }
    let letters: Vec<char> = text.chars().collect();
    let (mut out, mut at) = (String::new(), 0);
    // Where each number that stays stands in `out`.
    let (mut pairs, mut spots) = (Vec::new(), Vec::new());
    let (mut is_open, mut set) = (false, unit);
    for f in &all {
        let names = ["au", "bu"].map(|n| f.named(n).and_then(|u| unit_of(&u)));
        let two = same(&f.named("a")?, &f.named("b")?, names)?;
        // Round brackets say many things: they hold a second unit only when it is the same size.
        if !two.agrees && f.named("open")? == "(" {
            return None;
        }
        // Without a unit of the sheet all sizes of the note are in that of its first number.
        let is_first = *set.get_or_insert(two.first) == two.first;
        if !is_first && LIMITS.is(&f.after()) {
            return None;
        }
        // The order was turned, or nothing but the sum says that the brackets hold a second unit: then no number alone is sure.
        is_open |= !is_first || f.named("open")? == "(";
        let (own, other) = if is_first { ("a", "b") } else { ("b", "a") };
        let (piece, mine): (String, _) = (letters[at..f.start()].iter().collect(), whole(f, own));
        let next = format!("{mine}{}", f.after());
        put(&mut out, !pairs.is_empty(), &piece, Some(&next));
        spots.push(out.chars().count());
        out += &mine;
        at = f.end();
        // .24[6]DEEP
        if letters.get(at).is_some_and(|c| c.is_alphanumeric()) {
            out.push(' ');
        }
        pairs.push(pair(f, &two, own, other));
    }
    let rest: String = letters[at..].iter().collect();
    put(&mut out, true, &rest, None);
    // 9 [.354] [.36]: a third number.
    if PAIR.is(&out) {
        return None;
    }
    let own = set?;
    let kept = spots.into_iter().zip(pairs.iter().map(|p| p.own.as_str()));
    let (kept, alone) = places(&out, &kept.collect::<Vec<_>>());
    let alone = alone.into_iter().map(|place| Alone {
        is_open: is_open || is_like_other(&place.number, &pairs, own),
        place,
    });
    Some(Settled {
        text: out,
        alone: alone.collect(),
        pairs: kept.into_iter().zip(pairs).collect(),
        unit: own,
        is_said: unit.is_some(),
    })
}

/// The same run with one number for each size. `whole`: its text with what stands behind it.
pub fn in_one_unit(r: &Run, whole: &str, unit: Option<Unit>) -> Option<(Run, Settled)> {
    if r.limits.is_some() || r.pair.is_some() || r.second.is_some() {
        return None;
    }
    let note = settle(whole, unit)?;
    let mut own = r.clone();
    (own.text, own.after) = (note.text.clone(), None);
    Some((own, note))
}

impl Settled {
    /// Says at each size what stood beside it, and asks at each one that had nothing beside it and can be in the other unit.
    pub fn tell(self, reads: &mut [Reading]) {
        for (place, pair) in self.pairs {
            for i in place.among(reads).unwrap_or_else(|| vec![0]) {
                let Some(read) = reads.get_mut(i) else {
                    return;
                };
                if matches!(pair.doubt, None | Some(Doubt::OtherSays(_))) {
                    read.told.push(said(&pair.told));
                }
                // Two numbers that do not agree say no unit.
                let is_unit = self.is_said || !matches!(pair.doubt, Some(Doubt::NotTheSame { .. }));
                if let Some(doubt) = &pair.doubt {
                    read.doubt(doubt.clone());
                }
                if is_unit && read.is_size() && read.sort != Sort::Angle && read.unit.is_none() {
                    read.unit = Some(self.unit);
                }
            }
        }
        for one in self.alone {
            let is_count = reads
                .iter()
                .any(|r| r.count.to_string() == one.place.number);
            let at = one.place.among(reads);
            for i in at.unwrap_or_else(|| if is_count { vec![] } else { vec![0] }) {
                // The brackets of its note are of another size. So the first size asks also when its digits say nothing.
                let is_first = i == 0 && one.place.is_first;
                if let Some(read) = reads.get_mut(i)
                    && (one.is_open || (is_first && read.is_size()))
                {
                    read.doubt(Doubt::DepthUnit);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "note_units_tests.rs"]
mod tests;
