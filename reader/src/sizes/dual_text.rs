//! One text that has a size in both units: 4.500 [114.30], [114.30] 4.500, 4X Ø.250 (6.35) THRU, 120 / 4.724.
//! Provenance: original code; the forms are those of the made-up sheets in tests/charts/units/both (#301).

use super::Unit;
use super::areas::Why;
use super::convert::{Two, Written};
use super::letters::tidy;
use super::measure::{NUMBER, SIGN, UNIT, limits_form, unit_of};
use super::pattern::{Found, patterns};
use super::run::{Piece, Run};
use super::unsaid::text_of;

/// A number with its unit and its limits. `a` and `b` say which of the two it is.
fn part(name: &str) -> String {
    let limits = limits_form();
    format!(
        r"(?<{name}>(?<{name}n>{NUMBER})(?: ?(?<{name}u>{UNIT})(?![A-Z]))?(?<{name}t> ?{limits}(?: ?(?<{name}v>{UNIT})(?![A-Z]))?)?)"
    )
}

/// What stands before both numbers: how often, and the sign.
fn head() -> String {
    format!(r"^(?<head>(?:\d{{1,3}} ?[X×] ?)?(?:{SIGN} ?)?)")
}

/// Behind them only words and how often: of a hole with its depth nobody knows here in which unit the depth is.
const TAIL: &str =
    r"(?<tail>(?:[ ,]+(?:[^\[\]()\d↧⌴⌵]|\d{1,3}(?: ?[X×]| (?:PLACES?|PLCS?|HOLES?|TIMES)))+)?)$";

patterns! {
    BEHIND = any_case(r"{}{} ?(?<open>[\[(]) ?{SIGN}? ?{} ?[\])]{TAIL}", head(), part("a"), part("b"));
    BEFORE = any_case(r"{}(?<open>[\[(]) ?{} ?[\])] ?{SIGN}? ?{}{TAIL}", head(), part("a"), part("b"));
    BESIDE = any_case(r"{}{} [/⁄] {}{TAIL}", head(), part("a"), part("b"));
    WHOLE = new(r"^\d+$");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Square,
    Round,
    /// Nothing says that it is a second unit.
    Bare,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub text: String,
    pub number: Written,
    pub unit: Option<Unit>,
    pub has_limits: bool,
}

#[derive(Clone, Debug)]
pub struct Twin {
    head: String,
    tail: String,
    pub parts: [Part; 2],
    pub form: Form,
    /// Which of the two stands in the brackets.
    pub inside: Option<usize>,
    /// It can also be a count, 51 (2).
    pub can_count: bool,
}

fn part_of(f: &Found, name: &str) -> Option<Part> {
    let at = |end: &str| f.named(&format!("{name}{end}"));
    let unit = at("u").or_else(|| at("v"));
    Some(Part {
        text: at("")?.trim().to_string(),
        number: Written::of(&at("n")?)?,
        unit: unit.and_then(|u| unit_of(&u)),
        has_limits: at("t").is_some(),
    })
}

/// In which unit is the first one of two numbers? By their names, or by the sum; with a slip in one of them, by how large they are.
pub fn first_unit([a, b]: [Written; 2], names: [Option<Unit>; 2]) -> Option<Unit> {
    let other = |u: Unit| match u {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    };
    let is_near = |own: &Unit| Two::new(a, *own, b).is_near();
    match names {
        [Some(a), Some(b)] if a == b => None,
        [Some(a), _] => Some(a).filter(is_near),
        [None, Some(b)] => Some(other(b)).filter(is_near),
        [None, None] => {
            let ways = [Unit::Inch, Unit::Mm];
            let near = ways.into_iter().filter(is_near);
            near.min_by(|x, y| {
                let off = |own: &Unit| {
                    let two = Two::new(a, *own, b);
                    (two.mm.value / two.inch.value / super::convert::INCH)
                        .ln()
                        .abs()
                };
                off(x).total_cmp(&off(y))
            })
        }
    }
}

impl Twin {
    pub fn of(r: &Run) -> Option<Self> {
        if r.pair.is_some() {
            return None;
        }
        let whole = r.after.as_ref().map(|a| format!("{} {a}", r.text));
        let text = tidy(whole.as_ref().unwrap_or(&r.text));
        if !text.contains(['[', '(', '/', '⁄']) {
            return None;
        }
        let found = [(&*BEHIND, Some(1)), (&*BEFORE, Some(0)), (&*BESIDE, None)];
        let (f, inside) = found
            .into_iter()
            .find_map(|(p, inside)| Some((p.find(&text)?, inside)))?;
        let form = match f.named("open").as_deref() {
            Some("[") => Form::Square,
            Some(_) => Form::Round,
            None => Form::Bare,
        };
        let parts = [part_of(&f, "a")?, part_of(&f, "b")?];
        let is_whole = |i: usize| WHOLE.is(&parts[i].text);
        let can_count = form == Form::Round && inside.is_some_and(is_whole);
        Some(Self {
            head: f.named("head").unwrap_or_default(),
            tail: f.named("tail").unwrap_or_default(),
            parts,
            form,
            inside,
            can_count,
        })
    }

    pub fn agrees(&self) -> bool {
        let [a, b] = &self.parts;
        let two = self.first_unit().map(|u| Two::new(a.number, u, b.number));
        two.is_some_and(|two| two.agrees(Unit::Mm) || two.agrees(Unit::Inch))
    }

    pub fn first_unit(&self) -> Option<Unit> {
        let [a, b] = &self.parts;
        first_unit([a.number, b.number], [a.unit, b.unit])
    }

    /// Writes the run as a person reads it on a sheet in this unit: this number is the size, with what stands before and behind
    /// both, and the other one is told beside it.
    pub fn put(&self, r: &mut Run, unit: Unit) {
        let Some(first) = self.first_unit() else {
            return;
        };
        let main = usize::from(first != unit);
        let [own, other] = [main, 1 - main].map(|i| &self.parts[i]);
        let mut said = match self.form {
            Form::Square if self.inside == Some(1 - main) => format!("[{}]", other.text),
            Form::Round if self.inside == Some(1 - main) => format!("({})", other.text),
            _ => other.text.clone(),
        };
        // What was in the text is still known: nothing of it gets lost (unsaid.rs).
        r.whole = r.whole.take().or_else(|| Some(text_of(r)));
        r.text = format!("{}{}{}", self.head, own.text, self.tail);
        // Limits above each other stand behind the first number.
        if main == 1
            && let Some([a, b]) = r.limits.take()
        {
            said += &format!(" {a} {b}");
        }
        r.after = None;
        r.second = Some(said);
    }
}

/// Two sizes side by side can stand so near that they are one row of letters: 69.85 (2.750) 44.45 (1.750). Each piece of such a
/// row becomes a run of its own; the new ones come last.
pub fn part_rows(runs: &mut Vec<Run>, others: &mut Vec<Option<Why>>) {
    for i in 0..runs.len() {
        let r = &runs[i];
        // Ø9 [.354] ↧12.5 [.492] is one note: the sign between them says what the second one is (#418).
        let is_note = r.text.contains(['↧', '⌴', '⌵']);
        let plain = r.pieces.len() > 1 && r.limits.is_none() && r.after.is_none() && !is_note;
        if others[i].is_some() || !plain {
            continue;
        }
        let of = |p: &Piece| Run {
            text: p.text.clone(),
            x0: p.x0,
            x1: p.x1,
            size: p.size,
            from: p.from.clone(),
            pieces: Vec::new(),
            ..r.clone()
        };
        let mut parts: Vec<Run> = r.pieces.iter().map(of).collect();
        if !parts
            .iter()
            .all(|p| Twin::of(p).is_some_and(|t| t.agrees()))
        {
            continue;
        }
        let more = parts.split_off(1);
        others.extend(more.iter().map(|_| None));
        runs.splice(i..=i, parts);
        runs.extend(more);
    }
}

#[cfg(test)]
mod tests {
    use super::{Form, Twin, Unit};
    use crate::sizes::run::Run;

    fn twin(text: &str) -> Option<Twin> {
        Twin::of(&Run::plain(text))
    }

    #[test]
    fn it_finds_both_numbers_in_each_form() {
        for (text, unit, own, other) in [
            ("4.500 [114.30]", Unit::Inch, "4.500", "[114.30]"),
            ("4.500 [114.30]", Unit::Mm, "114.30", "4.500"),
            ("[22.28] .877 THRU", Unit::Inch, ".877 THRU", "[22.28]"),
            ("4X Ø[7.19] .283", Unit::Inch, "4X Ø.283", "[7.19]"),
            ("4X Ø[7.19] .283", Unit::Mm, "4X Ø7.19", ".283"),
            ("120 / 4.724", Unit::Inch, "4.724", "120"),
            ("2.00in (50.8mm)", Unit::Mm, "50.8mm", "2.00in"),
            ("5/8 [15.9]", Unit::Mm, "15.9", "5/8"),
            (
                "4.500 ±.005 [114.30 ±0.13]",
                Unit::Inch,
                "4.500 ±.005",
                "[114.30 ±0.13]",
            ),
        ] {
            let mut run = Run::plain(text);
            let twin = twin(text).unwrap_or_else(|| panic!("{text}"));
            twin.put(&mut run, unit);
            assert_eq!(
                (run.text.as_str(), run.second.as_deref()),
                (own, Some(other)),
                "{text}"
            );
        }
    }

    #[test]
    fn what_is_no_second_unit_stays_as_it_is() {
        for text in [
            "1/2",
            "630/620",
            "Ø9 [.35] ↧ 1.2 [30.5]",
            "Ø9 (.354) ↧ 12",
            "NOTE [1]",
        ] {
            assert!(twin(text).is_none(), "{text}");
        }
        let count = twin("51 (2)").expect("two numbers");
        assert!(count.can_count);
        let same = twin("30.0 (30.0)").expect("two numbers");
        assert_eq!((same.form, same.first_unit()), (Form::Round, None));
    }
}
