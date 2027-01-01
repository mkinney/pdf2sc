//! The thickness that a note of the sheet says in words, for a part of one view (#301): `1/4 THK`, `THICKNESS 6 MM`, `1/4" PLATE`.
//! It is taken only with "Build it, and mark each guess", when no size and no typed number says it, when the note has one number
//! and no word that is not known, and when all such notes agree. The part then says "check this" at its thickness. Each note of
//! the sheet is read, also one that the list for the person (thick.rs) leaves out: `MATL 3/16 IN ALUM`. A bare whole number
//! beside a word for stock (`MATL 4 ALUM`, `5 PLATE`) is never taken, and it stops a note that says another thickness. On a sheet
//! in mm a fraction without a unit is inch stock (`1/4 PLATE`), and `.25 STOCK` is as open as a bare whole number.
//! Provenance: original code; the rule is docs/decisions/301-plain-parts.md.

use crate::thick::{in_order, is_thickness};
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_reader::sizes::{Aside, Topic};

/// Words that say it for sure beside a number.
const SURE: [&str; 5] = ["THK", "THICK", "THICKNESS", "DICKE", "DICK"];
/// Words that go with the thickness of the stock: `1/4 PLATE`, `MATL .25 ALUM`.
pub const STOCK: [&str; 11] = [
    "PLATE",
    "PL",
    "STOCK",
    "MATL",
    "MAT",
    "MATERIAL",
    "ALUM",
    "ALUMINUM",
    "ALUMINIUM",
    "STEEL",
    "BRASS",
];
/// It says nothing by itself: `1/4 FLAT STOCK` is stock, and `.25 FLAT` can be a flat on a pin.
const BESIDE: &str = "FLAT";
/// Signs that change nothing about a number. Each other one, such as ± or °, says something that is not known here.
const PLAIN: &str = ":;=.,()-/";
/// mm: two notes that are so close say the same.
const SAME: f64 = 1e-6;
/// mm: what is thinner is a coat (`.0002 THK`) and no part.
const COAT: f64 = 0.01;
/// How an inch is divided. 10/3 is no stock.
const PARTS: [&str; 6] = ["2", "4", "8", "16", "32", "64"];

/// A bare whole number beside a word for stock that is so large names an alloy: 304, 1018, 6061.
const ALLOY: f64 = 100.0;

/// How sure a note is to say the thickness: by a word for it, by a word for stock beside a number with a unit, a point or a
/// fraction, or by such a word beside a bare whole number, which can be an alloy or a count as well. Bare is also a number such as
/// `.25` without a unit on a sheet in mm, beside any word: it is likely inches, and nothing says so.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Word,
    Stock,
    Bare,
}

/// What the notes say together.
#[derive(Clone, Debug, PartialEq)]
pub struct Noted {
    pub mm: f64,
    pub text: String,
    /// It is a fraction without a unit on a sheet in mm, and was taken in inch.
    pub as_inch: bool,
}

/// What one note says.
#[derive(Clone, Copy, Debug)]
struct Said {
    mm: f64,
    by: By,
    as_inch: bool,
}

/// 1/4, .25, 0.25, 6 or 2,5. Both parts of a fraction are whole numbers: in 1.1/4 nobody knows what the 1 is.
pub fn number(text: &str) -> Option<f64> {
    if let Some((over, under)) = text.split_once('/') {
        let (over, under) = (over.parse::<u32>().ok()?, under.parse::<u32>().ok()?);
        return (under > 0).then(|| f64::from(over) / f64::from(under));
    }
    text.replace(',', ".").parse().ok()
}

fn has_digit(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
}

/// The note without its number in the list: `1. 1/4 PLATE`, `2) .25 THK`, `(3) 1/2 THK`. In 1.25 no blank stands behind the point.
fn without_place(text: &str) -> &str {
    let text = text.trim_start();
    let inner = text.strip_prefix('(').unwrap_or(text);
    let rest = inner.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = inner.len() - rest.len();
    let behind = rest.trim_start_matches(['.', ')']);
    let is_place = (1..=2).contains(&digits) && behind.len() < rest.len();
    if is_place && behind.starts_with(char::is_whitespace) {
        behind.trim_start()
    } else {
        text
    }
}

/// Digits with their signs, letters, and each other sign alone. What stands in square brackets is the same size in the other
/// unit, and is left out.
fn pieces(text: &str) -> Vec<String> {
    let text = text.to_uppercase().replace('\u{2019}', "'");
    let text = text.replace("MAT'L", "MATL").replace('\u{2044}', "/");
    let text = text.replace(['\u{201d}', '\u{2033}'], "\"");
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut before) = (false, 3);
    for c in text.chars() {
        inside = (inside || c == '[') && c != ']';
        let sort = match c {
            _ if inside || c == ']' || c.is_whitespace() => 3,
            '0'..='9' | '.' | ',' | '/' => 0,
            c if c.is_alphabetic() => 1,
            _ => 2,
        };
        match out.last_mut() {
            Some(last) if sort < 2 && sort == before => last.push(c),
            _ if sort < 3 => out.push(c.into()),
            _ => {}
        }
        before = sort;
    }
    out
}

/// The thickness, and by what the note says it.
fn said(text: &str, sheet: Option<Unit>) -> Option<Said> {
    let (mut values, mut unit, mut sure, mut stock) = (Vec::new(), None, false, false);
    let mut its = String::new();
    let mut whole: Option<f64> = None;
    let mut all = pieces(without_place(text)).into_iter().peekable();
    while let Some(piece) = all.next() {
        match piece.as_str() {
            p if has_digit(p) => {
                // A point or a comma behind the number belongs to the sentence.
                its = p.trim_end_matches(['.', ',']).to_string();
                let value = number(&its)?;
                // 1 1/2 is one number.
                match whole.take().filter(|_| its.contains('/')) {
                    Some(before) => *values.last_mut()? = before + value,
                    None => values.push(value),
                }
                whole = p.chars().all(|c| c.is_ascii_digit()).then_some(value);
                continue;
            }
            "MM" => unit = Some(Unit::Mm),
            "IN" | "INCH" | "INCHES" | "\"" => unit = Some(Unit::Inch),
            p if SURE.contains(&p) => sure = true,
            p if STOCK.contains(&p) => stock = true,
            BESIDE => {}
            // THK -.010 is a tolerance.
            "-" if all.peek().is_some_and(|next| has_digit(next)) => return None,
            p if p.chars().all(|c| PLAIN.contains(c)) => {}
            _ => return None,
        }
        whole = None;
    }
    let [value] = values[..] else { return None };
    // On a sheet in mm: nobody writes a fraction of a millimeter, and .25 is likely inches too, but that one is asked about.
    let is_open = unit.is_none() && sheet == Some(Unit::Mm);
    let as_inch = is_open && its.contains('/');
    let pointed = is_open && its.starts_with(['.', ',']);
    if as_inch && !PARTS.iter().any(|p| its.ends_with(&format!("/{p}"))) {
        return None;
    }
    let unit_of = if as_inch || pointed {
        Unit::Inch
    } else {
        unit.or(sheet)?
    };
    let mm = value * unit_of.factor();
    // 304 STEEL and 6061 ALUM name an alloy: beside such a word only a number with a unit, a point or a fraction is a size.
    let bare = !its.contains(['.', ',', '/']);
    let by = match (sure, stock) {
        (false, false) => return None,
        _ if pointed => By::Bare,
        (true, _) => By::Word,
        (false, true) if unit.is_some() || !bare => By::Stock,
        (false, true) if value < ALLOY => By::Bare,
        // They say nothing.
        (false, true) => return None,
    };
    (mm >= COAT && mm.is_finite()).then_some(Said { mm, by, as_inch })
}

/// The notes of the sheet and the texts of its title block, each once, and the field MATERIAL behind its word.
fn texts(material: Option<&String>, asides: &[Aside]) -> Vec<(String, String)> {
    let notes = asides
        .iter()
        .filter(|a| matches!(a.topic, Topic::Notes | Topic::TitleBlock));
    let notes = notes.flat_map(|a| a.each.iter().map(|e| (e[0].clone(), e[0].clone())));
    let field = material.map(|m| (m.clone(), format!("MATERIAL {m}")));
    let mut out: Vec<(String, String)> = Vec::new();
    for one in notes.chain(field) {
        if !out.iter().any(|o| o.0 == one.0) {
            out.push(one);
        }
    }
    out
}

/// Whether any words of the sheet speak of a thickness, also when nobody can tell which: those that are named to the person
/// (thick.rs), and those of which `said` knows a number, also one that is never taken (`5 PLATE`).
pub fn speaks(file: &File, asides: &[Aside]) -> bool {
    let material = file.drawing.title_block.material.as_ref();
    is_heard(file.drawing.unit, material, asides)
}

fn is_heard(unit: Option<Unit>, material: Option<&String>, asides: &[Aside]) -> bool {
    let has_number = |(text, read): &(String, String)| {
        let sheet = unit.or(Some(Unit::Mm));
        said(read, sheet).or_else(|| said(text, sheet)).is_some()
    };
    !in_order(material, asides).is_empty() || texts(material, asides).iter().any(has_number)
}

/// The one thickness that the notes of the sheet say. None when a note that speaks of a thickness for sure cannot be read so,
/// when two notes differ, or when a bare number beside a word for stock says another one: then the person says it.
pub fn noted(file: &File, asides: &[Aside]) -> Option<Noted> {
    let material = file.drawing.title_block.material.as_ref();
    of_notes(file.drawing.unit, material, asides)
}

fn of_notes(unit: Option<Unit>, material: Option<&String>, asides: &[Aside]) -> Option<Noted> {
    let every = asides.iter().flat_map(|a| a.each.iter().map(|e| &e[0]));
    if every
        .into_iter()
        .any(|t| is_thickness(t) && said(t, unit).is_none())
    {
        return None;
    }
    let texts = texts(material, asides);
    let all = texts.iter().filter_map(|(text, read)| {
        let its = said(read, unit).or_else(|| said(text, unit))?;
        Some((its, text))
    });
    let all: Vec<(Said, &String)> = all.collect();
    // What a word for the thickness says goes before what the stock says.
    let best = if all.iter().any(|a| a.0.by == By::Word) {
        By::Word
    } else {
        By::Stock
    };
    let (one, text) = *all.iter().find(|a| a.0.by == best)?;
    let agrees = |a: &(Said, &String)| {
        (a.0.by == By::Stock && best == By::Word) || (a.0.mm - one.mm).abs() < SAME
    };
    all.iter().all(agrees).then(|| Noted {
        mm: one.mm,
        text: text.clone(),
        as_inch: one.as_inch,
    })
}

#[cfg(test)]
mod tests;
