//! What the reader sees in the texts of a row, as things that can be compared with the table: each with whether it has a mark.
//! Provenance: original code.

use crate::table::{Kind, Place, Row, Sheet, number};
use pdf2sc_reader::sizes::{
    About, Doubt, Meaning, Note, Size, Unit, Word, meaning, {self as sizes},
};
use pdf2sc_reader::{Refusal, Text};

/// The height of the letters, the width of one, and the way from one row to the next, in points.
const HIGH: f64 = 10.0;
const WIDE: f64 = 6.0;
const ROW: f64 = 14.0;

/// How sure the reader is of a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Taken,
    Marked,
    /// It gives no value.
    Asked,
}

#[derive(Debug)]
pub enum What {
    Size {
        kind: Kind,
        value: Option<f64>,
        count: u32,
        tolerance: Option<[f64; 2]>,
        reference: bool,
        basic: bool,
        /// Its text and the words that go into its name.
        words: String,
    },
    Thread {
        text: String,
        count: u32,
    },
    Depth(Vec<f64>),
    /// A chamfer, or the hole for a screw.
    Other(String),
}

#[derive(Debug)]
pub struct Thing {
    pub what: What,
    pub level: Level,
}

pub struct Seen {
    pub things: Vec<Thing>,
    /// Numbers among other words: sizes only when they stand at a line.
    pub loose: Vec<Thing>,
    /// What is listed as a note and used for nothing.
    pub left: Vec<String>,
    pub all: Meaning,
}

pub fn unit_of(sheet: Sheet) -> Option<Unit> {
    match sheet {
        Sheet::Inch => Some(Unit::Inch),
        Sheet::Mm => Some(Unit::Mm),
        Sheet::Unknown => None,
    }
}

/// The texts at simple places, and nothing else on the sheet.
fn placed(row: &Row) -> Vec<Text> {
    let (x, y) = (400.0, 450.0);
    let (mut top, mut low, mut end) = (y, y, x);
    let mut out = Vec::new();
    for (place, text) in &row.texts {
        let width = WIDE * text.chars().count() as f64;
        let at = match place {
            Place::First => [x, y],
            Place::Below => [x, low + ROW],
            Place::Above => [x, top - ROW],
            Place::Behind => [end + 1.2 * HIGH, y],
            Place::Over => [end + 0.3 * HIGH, y - 0.55 * HIGH],
            Place::Under => [end + 0.3 * HIGH, y + 0.55 * HIGH],
        };
        match place {
            Place::First | Place::Behind => end = at[0] + width,
            Place::Below => low = at[1],
            Place::Above => top = at[1],
            Place::Over | Place::Under => {}
        }
        out.push(Text {
            text: text.clone(),
            at,
            along: [1.0, 0.0],
            width,
            height: HIGH,
            unsure: false,
            parts: Vec::new(),
            by_shape: Vec::new(),
            unclear: Vec::new(),
        });
    }
    out
}

/// All numbers of a text, in the way of this test and not in that of the reader.
pub fn numbers(text: &str) -> Vec<f64> {
    let is_part = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/');
    let words = text.split(|c: char| !is_part(c));
    let bare = words.map(|w| w.trim_end_matches(['.', ',', '/']));
    bare.filter_map(number).collect()
}

fn size(s: &Size) -> Thing {
    // Without a drawing no size stands at a line: this doubt is none of the text.
    let marked = s.doubts.iter().any(|d| *d != Doubt::NotJoined);
    Thing {
        level: match s.value {
            None => Level::Asked,
            Some(_) if marked => Level::Marked,
            Some(_) => Level::Taken,
        },
        what: What::Size {
            kind: match s.kind {
                sizes::Kind::Length => Kind::Length,
                sizes::Kind::Diameter => Kind::Diameter,
                sizes::Kind::Radius => Kind::Radius,
                sizes::Kind::Angle => Kind::Angle,
            },
            value: s.value,
            count: s.count,
            tolerance: s.tolerance.map(|t| [t.upper, t.lower]),
            reference: s.reference,
            basic: s.basic || s.doubts.contains(&Doubt::Word(Word::Basic)),
            words: format!("{} {}", s.text, s.words.join(" ")),
        },
    }
}

fn note(n: &Note) -> Thing {
    Thing {
        level: match n.doubts.is_empty() {
            true => Level::Taken,
            false => Level::Marked,
        },
        what: match n.about {
            About::Thread => What::Thread {
                text: n.text.clone(),
                count: n.count,
            },
            About::Depth => What::Depth(numbers(&n.text)),
            About::Other => What::Other(n.text.clone()),
        },
    }
}

pub fn seen(row: &Row) -> Result<Seen, Refusal> {
    let all = meaning(placed(row), unit_of(row.sheet))?;
    let sizes = all.sizes.sizes.iter().map(size);
    Ok(Seen {
        things: sizes.chain(all.sizes.notes.iter().map(note)).collect(),
        loose: all.loose.iter().map(size).collect(),
        left: all.sizes.left.iter().map(|l| l.text.clone()).collect(),
        all,
    })
}
