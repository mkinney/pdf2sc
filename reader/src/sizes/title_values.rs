//! What was found for each field of a title block, and which of it is taken: the only value that stands at its label, when it was read
//! clearly. Two that contradict each other are both offered, however they were read: a doubt puts one behind the others, and drops none.
//! Provenance: port of `web/page/read-title.js`, of this repository; what holds for pictures is original code (#309).

use super::letters::{readable, strange};
use super::pattern::patterns;
use super::rows::{DATE, is_month};
use super::said::scale_of;
use super::title::Field;

pub const NAMES: usize = 0;
pub const NUMBERS: usize = 1;
pub const REVISIONS: usize = 2;
pub const MATERIALS: usize = 3;

/// Letters of a value.
pub const LONG: usize = 200;
/// Values that are offered.
const OFFERED: usize = 5;

patterns! {
    A_NAME = any_case(r"[A-ZÄÖÜ]{{2}}");
    A_NUMBER = new(r"\d");
    A_REVISION = any_case(r"^(?:[A-Z]{{1,2}}|\d{{1,3}}|[A-Z]\d{{1,2}}|\d\.\d)$");
    A_MATERIAL = any_case(r"[A-Z\d]{{2}}");
    /// SEE NOTE 1, AS NOTED, TBD: no value, it stands somewhere else or nowhere yet.
    POINTER = any_case(r"^(?:(?:SEE|SIEHE|REFER TO)(?= |$)|(?:AS )?(?:NOTED|SPECIFIED)\b|(?:AS )?PER (?:NOTES?|LIST|BOM|TABLE)\b|NOTES? ?\d*$|TB[ADC]$|TO BE (?:ADVISED|ANNOUNCED|CONFIRMED|DECIDED|DEFINED|DETERMINED)\b)");
    /// The field is filled in, and says that there is no value.
    EMPTY = any_case(r"^\(?(?:NONE|N/?A|N\.A\.|NIL|NOT APPLICABLE|KEINE?R?|ENTFÄLLT|OHNE)\)?\.?$");
}

/// Can this be a value of the field, whether each of its signs was read or not?
fn is_like(field: usize, t: &str) -> bool {
    let own = match field {
        NAMES => A_NAME.is(t),
        NUMBERS => A_NUMBER.is(t) && t.chars().count() <= 40 && scale_of(t).is_none(),
        REVISIONS => A_REVISION.is(t),
        _ => A_MATERIAL.is(t),
    };
    own && t.chars().count() <= LONG
        && !EMPTY.is(t)
        && !t.contains('±')
        && !DATE.is(t)
        && !is_month(t)
}

pub fn fits(field: usize, t: &str) -> bool {
    is_like(field, t) && !strange(t)
}

/// Could this be a value of the field if its signs were read? Something of it has to be.
fn can_fit(field: usize, unread: &str) -> bool {
    let whole = readable(unread).replace('?', "A");
    unread.contains(char::is_alphanumeric) && is_like(field, &whole)
}

/// Can this text, of which a sign was not read, be the other one?
pub fn can_be(unread: &str, text: &str) -> bool {
    let is_same = |(a, b): (char, char)| a == b || strange(a.encode_utf8(&mut [0; 4]));
    unread.chars().count() == text.chars().count() && unread.chars().zip(text.chars()).all(is_same)
}

/// How a value stands on the sheet.
#[derive(Clone, Copy)]
pub struct Found {
    /// It is the value of this label, and not only near it.
    pub is_sure: bool,
    /// No number of it was unclear on a picture.
    pub is_clear: bool,
}

/// Of each field what was found.
#[derive(Default)]
pub struct Values {
    found: [Vec<(String, Found)>; 4],
    /// Values at their label on a picture, of which a sign was not read.
    unread: [Vec<String>; 4],
    pub says: [Option<String>; 4],
}

impl Values {
    /// `is_picture`: a sign that cannot be read was not clear there. In a PDF it is one of a font without a name for it.
    pub fn add(&mut self, field: usize, text: &str, how: Found, is_picture: bool) {
        if POINTER.is(text) {
            let short = || text.chars().take(60).collect();
            self.says[field].get_or_insert_with(short);
        } else if fits(field, text) {
            self.found[field].push((text.into(), how));
        } else if is_picture && how.is_sure && strange(text) && can_fit(field, text) {
            self.unread[field].push(text.into());
        } else if is_picture && how.is_sure {
            // Specks behind a value do not hide it: REV: 2" .
            let bare = text.trim_end_matches(|c: char| !c.is_alphanumeric());
            if bare != text && fits(field, bare) {
                let is_clear = false;
                self.found[field].push((bare.into(), Found { is_clear, ..how }));
            }
        }
    }

    /// `more`: what else can be offered.
    pub fn field(&mut self, field: usize, more: Vec<String>) -> Field {
        let mut found = std::mem::take(&mut self.found[field]);
        let mut unread = std::mem::take(&mut self.unread[field]);
        unread.retain(|u| !found.iter().any(|(text, _)| can_be(u, text)));
        let mut sure: Vec<&String> = Vec::new();
        for (text, _) in found.iter().filter(|f| f.1.is_sure) {
            if !sure.contains(&text) {
                sure.push(text);
            }
        }
        // Read twice, it was clear when it was so once.
        let is_clear = |one: &String| found.iter().any(|(t, how)| t == one && how.is_clear);
        if let [one] = sure[..]
            && is_clear(one)
            && unread.is_empty()
        {
            return Field {
                text: Some(one.clone()),
                ..Field::default()
            };
        }
        // Alone, a value with a sign that was not read is none.
        if found.is_empty() {
            unread.clear();
        }
        found.sort_by_key(|f| !f.1.is_clear);
        let all = found.into_iter().map(|f| f.0);
        let all = all.chain(unread.iter().map(|u| readable(u))).chain(more);
        let mut others: Vec<String> = Vec::new();
        for text in all {
            if others.len() < OFFERED && !others.contains(&text) {
                others.push(text);
            }
        }
        Field {
            text: None,
            others,
            says: self.says[field].take(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, Found, MATERIALS, REVISIONS, Values};

    /// `*` before a value: a number of it was not clear. `~`: it only stands near the label.
    fn field(all: &[&str], is_picture: bool) -> Field {
        let mut values = Values::default();
        for text in all {
            let how = Found {
                is_sure: !text.starts_with('~'),
                is_clear: !text.starts_with('*'),
            };
            let text = text.trim_start_matches(['*', '~']);
            values.add(MATERIALS, text, how, is_picture);
        }
        values.field(MATERIALS, Vec::new())
    }

    #[test]
    fn two_values_that_differ_are_both_offered_however_they_were_read() {
        for (all, offered) in [
            (["6061-T6", "5052-H32"], ["6061-T6", "5052-H32"]),
            (["6061-T6", "*5052-H32"], ["6061-T6", "5052-H32"]),
            // The clear one first.
            (["*6061-T6", "5052-H32"], ["5052-H32", "6061-T6"]),
            (["*6061-T6", "*5052-H32"], ["6061-T6", "5052-H32"]),
            (["6061-T6", "5\u{fffd}52-H32"], ["6061-T6", "5?52-H32"]),
            (["*6061-T6", "5\u{fffd}52-H32"], ["6061-T6", "5?52-H32"]),
            (["1018", "1\u{fffd}5"], ["1018", "1?5"]),
        ] {
            let field = field(&all, true);
            assert_eq!(field.text, None, "{all:?}");
            assert_eq!(field.others, offered, "{all:?}");
        }
    }

    #[test]
    fn the_same_value_twice_is_sure_when_it_was_clear_once() {
        for all in [
            &["6061-T6", "*6061-T6"][..],
            &["*6061-T6", "6061-T6"],
            &["6061-T6", "60\u{fffd}1-T6"],
            // Of this one nothing was read.
            &["6061-T6", "\u{fffd}\u{fffd}"],
            // What only stands near the label contradicts nothing.
            &["6061-T6", "~5052-H32"],
        ] {
            assert_eq!(field(all, true).text.as_deref(), Some("6061-T6"), "{all:?}");
        }
        assert_eq!(field(&["*6061-T6", "*6061-T6"], true).others, ["6061-T6"]);
    }

    #[test]
    fn specks_behind_a_value_do_not_hide_it() {
        let mut values = Values::default();
        let how = Found {
            is_sure: true,
            is_clear: true,
        };
        for text in ["2\" .", "3", "2\u{fffd}\u{fffd}."] {
            values.add(REVISIONS, text, how, true);
        }
        assert_eq!(values.field(REVISIONS, Vec::new()).others, ["3", "2"]);
    }

    #[test]
    fn a_sign_without_a_name_in_a_pdf_changes_nothing() {
        let all = ["6061-T6", "5\u{fffd}52-H32"];
        assert_eq!(field(&all, false).text.as_deref(), Some("6061-T6"));
        assert_eq!(field(&["5\u{fffd}52-H32"], true), Field::default());
    }
}
