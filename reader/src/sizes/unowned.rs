//! Tolerances and fits that no size owns: HOLES +0.02/0, ALL HOLES H7, OD ±0.05, a cell of a table (#430). Which sizes such a text is
//! for is not worked out, so there is no list of features here: beside a note that calls the plain sizes basic, each one is asked.
//! Left out is what names another thing than a length: an angle, a hardness, a material, a field of the title block.
//! Provenance: original code; the forms are those of `tests/for_some_sizes.rs`.

use super::Size;
use super::areas::{Why, in_cell};
use super::called_basic::is_plain;
use super::letters::tidy;
use super::limited::{is_field, is_rough};
use super::pattern::{Found, Pattern, patterns};
use super::run::Run;
use super::statement::{For, LONG, statement};
use super::understood::is_understood;
use super::value::plain;
use super::works::work_of;

const N: &str = r"(?:\d+ ?/ ?\d+|\d+[.,]\d+|\d+|[.,]\d+)";
/// Not a number that goes on, or one with a unit that is not of a length.
const OTHER: &str = r"(?![\d.,]* ?(?:°|'|DEG|HR|HB|HV|SHORE|KG|LB|KN|N ?[.·*-]? ?M(?![A-Z])|BAR|PSI|MPA|KPA|HZ|RPM|%))";
/// The letters of a fit with the grades that are in use, of holes and of shafts. M6 alone is a thread, R5 a radius.
const HOLE: &str = r"(?:[ABC] ?(?:9|1[0-3])|[DE] ?(?:[7-9]|1[0-2])|[FG] ?[6-9]|H ?(?:[4-9]|1[0-4])|JS ?(?:[4-9]|1[0-6])|[JKS] ?[6-8]|[NP] ?[6-9]|M ?7|[UXZ] ?[78]|T ?[67])";
const SHAFT: &str = r"(?:[abc] ?(?:9|1[0-3])|[de] ?(?:[6-9]|1[0-2])|[fg] ?[4-9]|h ?(?:[3-9]|1[0-4])|js ?(?:[3-9]|1[0-6])|[jkmnprstuvxyz] ?[4-9])";

/// How much larger or smaller something may be, in words: HOLES 0.02 OVERSIZE, ALLOWANCE 0.05.
const LOOSE: &str = r"(?:\d*[.,]\d+ ?(?:MM |IN\.? )?(?:OVERSIZED?|UNDERSIZED?|LARGER|SMALLER|CLEARANCE|INTERFERENCE)(?![A-Z])|(?<![A-Z])(?:OVERSIZED?|UNDERSIZED?|ALLOWANCE|DEVIATION|VARIATION|CLEARANCE|INTERFERENCE)[ :=]*\d*[.,]\d+)";

patterns! {
    SIGNED = any_case(r"± ?{N}{OTHER}|(?<![A-Za-z\d.,)])\+ ?{N} ?/? ?(?:[+-] ?{N}|0(?![\d.,])){OTHER}|(?<![A-Za-z\d.,)])-(?=[\d ]*[.,/+]){N} ?/? ?(?:[+-] ?{N}|0(?![\d.,])){OTHER}|(?<![\d.,])0(?:[.,]0+)?(?: ?/ ?| )[+-] ?{N}{OTHER}|(?<![A-Za-z\d.,)])(?:\+ ?|-)\d*[.,]\d+{OTHER}|(?<![A-Z])PLUS (?:OR MINUS {N}|{N}.* MINUS {N}|\d*[.,]\d+)|(?<![A-Z])MINUS \d*[.,]\d+");
    FIT = new(r"(?<![A-Za-z.-]|\d,|\d\d\d\d)(?:{HOLE}(?: ?[/-] ?{SHAFT})?|{SHAFT})(?![A-Za-z\d]|[.,]\d)");
    /// The grade alone, a fit in inches, and one in words.
    CLASS = any_case(r"(?<![A-Z\d])(?:IT ?\d{{1,2}}|(?:RC|LC|LT|LN|FN) ?[1-9](?![\d.,]| ?\d*/))(?![A-Z\d])|(?<![A-Z])(?:PRESS|SLIDING|SLIDE|SLIP|CLEARANCE|INTERFERENCE|RUNNING|TRANSITION|LOCATION(?:AL)?|FORCED?|SHRINK|DRIV(?:E|ING)|LOOSE|TIGHT|CLOSE|PUSH)[ -]FITS?(?![A-Z])|(?<![A-Z])(?:LIGHT|MEDIUM|HEAVY) PRESS(?![A-Z])|(?<![A-Z])WITHIN {N}{OTHER}|{LOOSE}");
    MOST = any_case(r#"(?<![A-Za-z\d.,]){N} ?(?:MM|IN\.?|INCH|DIA\.?|")? ?(?:MAX|MIN)(?:IMUM)?(?![A-Z])|(?<![A-Z])(?:MAX|MIN)(?:IMUM)?(?![A-Z])[A-Z .:]{{0,20}}Ø? ?{N}{OTHER}|(?:[<>≤≥]=?|(?<![A-Z])NOT (?:OVER|UNDER|ABOVE|BELOW|TO EXCEED|(?:MORE|LESS|LARGER|SMALLER) THAN)) ?Ø? ?{N}{OTHER}"#);
    PAIR = any_case(r"(?<![A-Za-z\d.,/-])({N}) ?(?:-|/|TO|AND|THRU|\.{{2,3}}) ?({N})(?![\d.,/-]*\d){OTHER}");
    /// The size in front of its tolerance: Ø12, 25.4 DIA, 10 MM.
    OWNER = any_case(r#"(?<![A-Za-z\d.,/])(?:Ø|R|□|SQ)? ?({N}) ?(?:MM|INCH|IN\.?|"|DIA\.?|THK\.?|THICK|DEEP|WIDE|LG\.?|LONG)? ?[(\[]?$"#);
    /// A number behind such a word names a thing: PART 2, VIEW 3.
    NAMED = any_case(r"(?<![A-Z])(?:PARTS?|VIEWS?|SHEETS?|NOTES?|DETAILS?|ITEMS?|POS\.?|NO\.?|FIG\.?|OP\.?|TYPES?|CLASS|HOLES?) ?\d+ ?[(\[]?$");
    /// H7 behind such a word is no fit.
    CALLED = any_case(r"(?<![A-Z])(?:NO\.?|NUMBER|REV\.?|ZONE|SHEET|DETAIL|SEE|DWG\.?|VIEW|SECTION|FINISH)[ :#]*$|√ ?$");
    /// Steels and tempers that are written like a fit.
    METAL = new(r"^(?:H1[0-4]|S7|T[67]|[AD]2|D7)$");
    OF_METAL = any_case(r"(?:STEEL|MATERIAL|MAT'?L|ALLOY|AISI|SAE|GRADE|TEMPER|COND(?:ITION)?\.?|ALUMIN(?:I?UM)|(?<!\d)\d{{4}})[ :,-]*$");
    /// Of the form or the place, not of a size: PROFILE OF ALL SURFACES WITHIN 0.5.
    FORM = any_case(r"PROFILE|FLAT|SQUARE|PARALLEL|PERPENDIC|CONCENTRIC|COAXIAL|RUN-?OUT|STRAIGHT|ROUNDNESS|CIRCULAR|CYLINDRIC|POSITION|SYMMETR|ANGULARITY|(?<![A-Z])(?:T\.?I\.?R|F\.?I\.?M)(?![A-Z])");
    PHONE = any_case(r"(?<![A-Z])(?:TEL|PHONE|FAX|MOBILE)(?![A-Z])|\+\d{{1,3}}[ (-]+\d{{2,4}}[ )-]+\d{{3}}");
    TIME = any_case(r"(?<![A-Z])(?:CURE|BAKE|DRY|SOAK|HOURS?|HRS?|TIME|AGE|TEST|PRESSURE|COAT[A-Z]*|PLATED?|PLATING|REFLOWED)(?![A-Z])");
    /// It speaks of several things: ALL, or a word such as HOLES or PINS.
    SEVERAL = any_case(r"(?<![A-Z])(?:ALL|EACH|EVERY|ALLE|[A-Z]{{2,}}(?<![SUI])S)(?![A-Z])");
    /// So many of them, as a callout says: 4 HOLES, 2X, 3 PLACES.
    COUNTED = any_case(r"(?<![Ø\d.,])(?:\d{{1,3}}|TWO|THREE|FOUR|SIX|EIGHT) ?(?:X(?![A-Z])|(?:[A-Z]+[ -]){{0,2}}[A-Z]{{2,}}S(?![A-Z]))|(?<![A-Z])X ?\d");
    LONE = any_case(r#"^(?:Ø|[A-Z]{{0,2}}) ?({N}) ?(?:MM|IN\.?|")? ?(?:MAX|MIN)(?:IMUM)?\.?$"#);
    /// The first cell of a row of a table: HOLES, OD, Ø. That of a tolerance frame has a symbol, or a number below a shared one.
    KIND = any_case(r"(?<![A-ZÄÖÜß])[A-ZÄÖÜß]{{2}}|^Ø$");
    /// What can stand around a tolerance that fills its cell: (H7), +0.02/0 MM.
    UNIT = any_case(r#"^[ ()\[\].]*(?:MM|IN|INCH|")?[ ()\[\].]*$"#);
    WITHIN = any_case(r"(?<![A-Z])WITHIN(?![A-Z])");
    ONE_LENGTH = any_case(r"(?<![A-Z])LENGTH(?![A-Z])");
    DECIMAL = new(r"^\d*[.,]\d+$");
    NUMBER_OF_NOTE = new(r"^\d{{1,2}}[.)] ");
}

/// How many are looked for: a person does not get so many questions.
const ENOUGH: usize = 12;
/// How far the head of a column can be over a cell, in heights of its letters.
const COLUMN: f64 = 40.0;

/// Does H7 stand here as the name of something else?
fn is_name(m: &Found) -> bool {
    let before = m.before();
    CALLED.is(&before) || (METAL.is(&m.all()) && OF_METAL.is(&before))
}

/// Two numbers that are nearly the same are limits: 12.00-12.02. A range is wider.
fn are_limits(m: &Found) -> bool {
    let (Some(a), Some(b)) = (m.group(1), m.group(2)) else {
        return false;
    };
    let exact = [&a, &b].iter().any(|n| n.contains(['.', ',']));
    let (Some(a), Some(b)) = (plain(&a), plain(&b)) else {
        return false;
    };
    exact && a != b && (a - b).abs() < 0.1 * a.max(b)
}

/// The tolerances and fits in a text (tidy), in the order of their places. Of each: can a number in front of it be its size?
fn values_in(text: &str) -> Vec<(Found, bool)> {
    if PHONE.is(text) || work_of(text).is_some() {
        return Vec::new();
    }
    let all = |p: &Pattern, can: bool| p.all(text).into_iter().map(move |m| (m, can));
    let mut out: Vec<(Found, bool)> = all(&SIGNED, true).collect();
    out.extend(all(&FIT, true).filter(|(m, _)| !is_name(m)));
    out.extend(all(&PAIR, false).filter(|(m, _)| are_limits(m)));
    if !FORM.is(text) {
        out.extend(all(&CLASS, true));
        if !TIME.is(text) && !is_understood(text) && !is_rough(text) {
            out.extend(all(&MOST, false));
        }
    }
    out.sort_by_key(|(m, _)| m.start());
    out
}

struct Texts<'a> {
    runs: &'a [Run],
    sizes: &'a [Size],
    /// The word TOLERANCE without a value: the head of a column.
    heads: Vec<&'a Run>,
}

impl Texts<'_> {
    fn text(&self, i: usize) -> String {
        NUMBER_OF_NOTE.without(&tidy(&self.runs[i].text))
    }

    /// The next text on the left in the same row, or right above.
    fn before(&self, i: usize) -> Option<usize> {
        let r = &self.runs[i];
        let all = || (0..self.runs.len()).filter(|k| *k != i && self.runs[*k].same_way(r));
        let gap = |k: &usize| r.x0 - self.runs[*k].x1;
        let up = |k: &usize| self.runs[*k].y - r.y;
        let left = all().filter(|k| {
            up(k).abs() < 0.5 * r.size && gap(k) > -0.2 * r.size && gap(k) < 15.0 * r.size
        });
        let above = all().filter(|k| {
            let o = &self.runs[*k];
            up(k) > 0.7 * r.size && up(k) < 2.6 * r.size && o.x0 < r.x1 && o.x1 > r.x0
        });
        left.min_by(|a, b| gap(a).total_cmp(&gap(b)))
            .or_else(|| above.min_by(|a, b| up(a).total_cmp(&up(b))))
    }

    /// Is it of a size that is written in front of it? Not when a plain size has the same number: then it can be for that one.
    fn is_owned(&self, before: &str) -> bool {
        let value = OWNER.find(before).filter(|_| !NAMED.is(before));
        let value = value.and_then(|m| plain(&m.group(1)?));
        value.is_some_and(|v| {
            let same = |s: &Size| s.value.is_some_and(|o| (o - v).abs() < 1e-6);
            !self.sizes.iter().any(|s| same(s) && is_plain(s))
        })
    }

    /// R .003 MAX alone is a size with its own limit. It can be the limit of another one that has nearly the same number.
    fn is_itself(&self, i: usize, text: &str) -> bool {
        let Some(own) = LONE.find(text).and_then(|m| plain(&m.group(1)?)) else {
            return false;
        };
        let near = |s: &Size| s.value.is_some_and(|v| (v - own).abs() < 0.1 * own);
        let is_plain_near = self.sizes.iter().any(|s| is_plain(s) && near(s));
        let is_of_several = || self.before(i).is_some_and(|k| SEVERAL.is(&self.text(k)));
        !is_plain_near && !is_of_several()
    }

    fn is_open(&self, i: usize) -> bool {
        let text = self.text(i);
        if self.is_itself(i, &text) {
            return false;
        }
        // What stands right behind another value of a size is of that size too: Ø14 H7 +0.018/0.
        let (mut end, mut owned) = (0, false);
        for (m, can) in values_in(&text) {
            let before = m.before();
            let mut between = before.chars().skip(end);
            let goes_on = end > 0 && between.all(|c| " ()[]/,".contains(c));
            if !goes_on && before.trim().is_empty() {
                let cell = self.before(i).map(|k| self.text(k)).unwrap_or_default();
                // H13 beside MATERIAL is no fit.
                owned = can && (self.is_owned(&cell) || (FIT.is(&m.all()) && is_field(&cell)));
            } else if !goes_on {
                owned = can && self.is_owned(&before);
            }
            end = m.end();
            if !owned {
                return true;
            }
        }
        DECIMAL.is(&text) && self.is_in_column(i)
    }

    /// Is this in a ruled row such as HOLES | ±0.05, which has the lines of a tolerance frame? In a real one the first cell is a symbol
    /// or names a form or a place, and no cell has a ± or is a fit: such a cell counts whatever stands in the first one.
    fn is_in_row(&self, i: usize) -> bool {
        let (first, own) = (tidy(&in_cell(&self.runs[i], self.runs, 0)), self.text(i));
        // SQUARES and CIRCULAR HOLES are features, SQUARENESS is not.
        let is_form = FORM.is(&first) && !SEVERAL.is(&first);
        // FLATNESS | WITHIN 0.05 and POSITION | 0.1 MAX are real ones, in words.
        let is_of_form = || (is_form && WITHIN.is(&own)) || MOST.is(&own);
        let is_whole = |(m, _): &(Found, bool)| UNIT.is(&own.replacen(&m.all(), "", 1));
        let is_sure =
            || own.contains('±') || (!is_of_form() && values_in(&own).iter().any(is_whole));
        let is_kind = || !is_form && (KIND.is(&first) || SEVERAL.is(&own));
        (is_kind() || is_sure()) && !self.is_general(i) && !self.is_called(i, &own)
    }

    /// TOLERANCES | ±0.1, LINEAR | ±0.1 and .XX | ±0.1 are the general tolerance, when no cell has another word. LENGTH can be the name of
    /// one size.
    fn is_general(&self, i: usize) -> bool {
        let r = &self.runs[i];
        let cells = 0..r.frame.as_ref().map_or(0, |f| f.cells());
        let cells: Vec<String> = cells.map(|k| in_cell(r, self.runs, k)).collect();
        let row = tidy(&cells.join(" "));
        let s = statement(&row);
        s.unknown == 0 && s.free.is_none() && !s.rules.is_empty() && !ONE_LENGTH.is(&row)
    }

    /// ZONE | H7 is a place on the sheet, and TEMPER | T6 a metal.
    fn is_called(&self, i: usize, own: &str) -> bool {
        let before = self.before(i).map(|k| self.text(k)).unwrap_or_default();
        match before.to_uppercase().as_str() {
            "ZONE" => FIT.is(own),
            "TEMPER" => METAL.is(own),
            _ => false,
        }
    }

    /// HOLES | TOL 0.05: such a cell is in no other list, so it is asked here.
    fn is_named(&self, i: usize) -> bool {
        let own = self.text(i);
        own.contains(|c: char| c.is_ascii_digit()) && statement(&own).speaks
    }

    /// A bare number below TOLERANCE, in a table. One beside .XX is a general one.
    fn is_in_column(&self, i: usize) -> bool {
        let r = &self.runs[i];
        let is_head = |o: &Run| {
            let up = o.y - r.y;
            let is_over = up > 0.7 * r.size && up < COLUMN * r.size;
            is_over && o.x0 < r.x1 && o.x1 > r.x0 && o.same_way(r)
        };
        let is_general = |k: usize| statement(&self.runs[k].text).label.is_some();
        self.heads.iter().any(|o| is_head(o)) && !self.before(i).is_some_and(is_general)
    }
}

/// How far a text can stand from the size that it is of, in heights of its letters.
const CLOSE: f64 = 4.0;

/// Does a size close by have limits, so that this text can be where they are from?
fn has_given(r: &Run, sizes: &[Size]) -> bool {
    sizes.iter().filter(|s| !is_plain(s)).any(|s| {
        let of = |k: usize, f: fn(f64, f64) -> f64, from: f64| {
            s.corners.iter().map(|c| c[k]).fold(from, f)
        };
        let (low, high) = (f64::INFINITY, f64::NEG_INFINITY);
        let corners = r.corners(CLOSE * r.size);
        let own = |k: usize, f: fn(f64, f64) -> f64, from: f64| {
            corners.iter().map(|c| c[k]).fold(from, f)
        };
        (0..2).all(|k| {
            of(k, f64::min, low) < own(k, f64::max, high)
                && of(k, f64::max, high) > own(k, f64::min, low)
        })
    })
}

/// Can this text say something about other sizes than its own?
fn can(why: Option<Why>, r: &Run, sizes: &[Size]) -> bool {
    let is_wide = || SEVERAL.is(&r.text) && !COUNTED.is(&tidy(&r.text));
    match why {
        None => is_wide(),
        // One that a size has taken, and that gave it no limits, can still be a tolerance.
        Some(Why::Joined) => is_wide() || !has_given(r, sizes),
        // A row of a table can look like one: `is_in_row`.
        Some(Why::Frame) => true,
        Some(Why::Finish | Why::Letter | Why::Flag | Why::Second) => false,
        Some(Why::Nil | Why::Scale | Why::Outside | Why::Zone | Why::Work(_)) => false,
        Some(_) => true,
    }
}

/// The texts with a tolerance or a fit that no size owns, by their number on the page. `taken`: those that are read or asked already.
pub fn unowned(
    runs: &[Run],
    others: &[Option<Why>],
    sizes: &[Size],
    taken: &[usize],
) -> Vec<usize> {
    let is_head = |r: &&Run| {
        let s = statement(&r.text);
        s.speaks && s.label == Some(For::All)
    };
    let texts = Texts {
        runs,
        sizes,
        heads: runs.iter().filter(is_head).collect(),
    };
    let is_free = |i: &usize| {
        let r = &runs[*i];
        !taken.contains(i) && r.text.chars().count() < LONG && can(others[*i], r, sizes)
    };
    let is_asked = |i: &usize| match others[*i] {
        Some(Why::Frame) => texts.is_in_row(*i) && (texts.is_open(*i) || texts.is_named(*i)),
        _ => texts.is_open(*i),
    };
    let all = (0..runs.len()).filter(is_free);
    all.filter(is_asked).take(ENOUGH).collect()
}

#[cfg(test)]
mod tests {
    use super::values_in;

    #[test]
    fn a_value_is_found_with_all_of_its_parts() {
        for (text, all) in [
            ("HOLES +0.02/0", "+0.02/0"),
            ("SHAFTS 0/-0.05", "0/-0.05"),
            ("BORES H8/f7", "H8/f7"),
            ("Ø12 H7 +0.018/0", "H7|+0.018/0"),
            ("HOLES 12.00-12.02", "12.00-12.02"),
            ("HOLES M6", ""),
            ("52 ±2 HRC", ""),
            ("NOTES 1-3", ""),
            ("TOOL STEEL H13", ""),
        ] {
            let found: Vec<String> = values_in(text).iter().map(|(m, _)| m.all()).collect();
            assert_eq!(found.join("|"), all, "{text}");
        }
    }
}
