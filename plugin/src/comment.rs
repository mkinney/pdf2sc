//! What the plugin writes into a parameter's comment: which mark of which page of which drawing it is
//! from, its text, its tolerance and what was doubtful. By this a second run finds the parameter again,
//! also when the person has renamed it. What a person writes before or behind it stays.
//! Provenance: original code.

use crate::build::given::is_reference;
use crate::file::Tolerance;
use crate::general::Role;
use crate::kept::{Kept, Size};
use std::ops::Range;

const START: &str = "[pdf2sc ";
/// How much of the drawing's hash stands in the mark.
pub const HASH: usize = 12;

pub struct Mark<'a> {
    /// `#` and the key of the dimension; or its id, from a file without keys.
    pub who: &'a str,
    pub hash: &'a str,
    pub page: u32,
    /// What stands in it for the person.
    pub facts: &'a str,
    /// The whole mark, from its [ to its ].
    pub text: &'a str,
}

impl Mark<'_> {
    pub fn key(&self) -> Option<&str> {
        self.who.strip_prefix('#')
    }

    pub fn id(&self) -> Option<&str> {
        (!self.who.starts_with('#')).then_some(self.who)
    }
}

/// Where the parts of a mark stand in its comment.
#[derive(Clone)]
pub struct Noted {
    who: Range<usize>,
    hash: Range<usize>,
    page: u32,
    facts: Range<usize>,
    text: Range<usize>,
}

impl Noted {
    /// The mark in the comment that it was found in.
    pub fn read<'a>(&self, comment: &'a str) -> Mark<'a> {
        let part = |r: &Range<usize>| comment.get(r.clone()).unwrap_or("");
        Mark {
            who: part(&self.who),
            hash: part(&self.hash),
            page: self.page,
            facts: part(&self.facts).trim(),
            text: part(&self.text),
        }
    }
}

/// The first mark in a comment.
pub fn locate(comment: &str) -> Option<Noted> {
    let start = comment.find(START)?;
    let end = start + comment[start..].find(']')?;
    let from = start + START.len();
    let colon = from + comment.get(from..end)?.find(':')?;
    let who = from..from + comment[from..colon].find(' ')?;
    let hash = who.end + 1..who.end + 1 + comment[who.end + 1..colon].find(" p")?;
    let page = comment[hash.end + 2..colon].parse().ok()?;
    let (facts, text) = (colon + 1..end, start..end + 1);
    (hash.len() == HASH).then_some(Noted {
        who,
        hash,
        page,
        facts,
        text,
    })
}

pub fn find(comment: &str) -> Option<Mark<'_>> {
    Some(locate(comment)?.read(comment))
}

/// `comment` with `mark` in the place of the old one, or alone.
pub fn put(comment: &str, mark: &str) -> String {
    match find(comment) {
        Some(old) => comment.replacen(old.text, mark, 1),
        None if comment.trim().is_empty() => mark.into(),
        None => format!("{} {mark}", comment.trim_end()),
    }
}

/// A number as short as it can be without becoming another one: a very small one has no row of zeros.
fn digits(n: f64) -> String {
    if n == 0.0 {
        "0".into()
    } else if n.abs() < 1e-6 {
        format!("{n:e}")
    } else {
        n.to_string()
    }
}

/// `±0.1`, `+0.2 -0.1`: the two differences, in the unit of the size.
pub fn tolerance(t: Tolerance) -> String {
    if t.upper == -t.lower {
        return format!("±{}", digits(t.upper.abs()));
    }
    let sign = |n: f64| format!("{}{}", if n > 0.0 { "+" } else { "" }, digits(n));
    format!("{} {}", sign(t.upper), sign(t.lower))
}

/// The mark of a size.
pub fn mark(size: &Size, kept: &Kept) -> String {
    let unit = size.unit.map_or("", |u| u.sign());
    let text = size.text.as_deref().unwrap_or("");
    let mut facts = vec![size.called().to_string()];
    if let Some(beside) = &size.beside {
        facts.push(format!("with \"{beside}\" beside it"));
    }
    if let Some(words) = &size.words {
        facts.push(format!("named \"{words}\""));
    }
    if let Some(tap) = size.tap.as_ref().filter(|t| t.assumed) {
        facts.push(format!("the usual drill for {}, assumed", tap.name));
    }
    facts.push(if let Some(tap) = &size.tap {
        format!("on the drawing \"{}\"", tap.note)
    } else if size.half {
        format!("half of a width on the drawing, as {text}")
    } else if size.measured {
        format!("measured from the lines of the drawing as {text}")
    } else if size.placed {
        format!("on the drawing \"{text}\"")
    } else {
        format!("without a place on the drawing, given as \"{text}\"")
    });
    let its = size.tolerance.map(|t| format!("{} {unit}", tolerance(t)));
    match (size.role, its) {
        (None, Some(its)) => facts.push(format!("tolerance {its}")),
        (Some(role), Some(its)) => {
            let what = match role {
                Role::Basic => "a basic size",
                Role::Reference => "only for reference",
            };
            facts.push(format!("{what}: its tolerance {its} does not count"));
        }
        (Some(Role::Basic), None) => facts.push("a basic size, without a tolerance".into()),
        // Else the words beside it say so.
        (Some(Role::Reference), None) if !size.beside.as_deref().is_some_and(is_reference) => {
            facts.push("only for reference, without a tolerance".into());
        }
        _ => {}
    }
    let general = size.general.as_ref().zip(size.unit);
    facts.extend(general.and_then(|(g, unit)| g.text(unit)));
    if size.count > 1 {
        facts.push(format!("{} times", size.count));
    }
    if let Some(first) = &size.first {
        facts.push(first.clone());
    }
    if size.doubtful {
        facts.push("marked as doubtful".into());
    }
    if let Some(measured) = &size.misfit {
        facts.push(format!("does not fit its marks, which measure {measured}"));
    }
    if !kept.drawing.is_empty() {
        facts.push(format!("from {}", kept.drawing));
    }
    let facts = facts.join(", ").replace('[', "(").replace(']', ")");
    let who = size
        .key
        .as_ref()
        .map_or_else(|| size.id.clone(), |k| format!("#{k}"));
    format!("{START}{who} {} p{}: {facts}]", kept.hash, kept.page)
}
