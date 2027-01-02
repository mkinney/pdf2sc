//! The questions about single sizes that the look at the finished part gives. A number can be rounded. And no round of the part explains
//! a chain line of the drawing (#384): the sizes that lead to a place where a hole can be missing are asked about, any other line is
//! only said.
//! Provenance: original code; which lines these are, `plugin/src/build/look_chain.rs` says.

use crate::ask::Question;
use pdf2sc_plugin::build::look_chain::strays;
use pdf2sc_plugin::build::off_line::{AS_ROUNDED_ONES, NO_OTHER, OFF_ITS_LINE};
use pdf2sc_plugin::build::open_notes::BY_THE_LINE;
use pdf2sc_plugin::build::reference::OFF_THE_LINE;
use pdf2sc_plugin::build::rounded::{on_the_part, rounded};
use pdf2sc_plugin::build::sheet::Sheet;
use pdf2sc_plugin::file::Unit;
use serde_json::Value;

/// The question about a size that the plan marks (`rounded` of it), from its whole text.
pub fn in_short(whole: &str) -> &'static str {
    if whole.contains(OFF_THE_LINE) {
        "it does not fit the middle line of its view. Is it right?"
    } else if whole.starts_with(BY_THE_LINE) {
        "does a note say another place?"
    } else if whole.contains(OFF_ITS_LINE) {
        // In the words of the second check, so that the size does not ask it twice.
        "it does not fit the length of its line"
    } else if whole.contains(AS_ROUNDED_ONES) {
        "are the numbers rounded, or is it wrong?"
    } else if whole.contains(NO_OTHER) {
        "no other length says if it is right"
    } else {
        "its chain adds up only nearly. Is it right?"
    }
}

/// What the chain lines say about the part.
pub struct Missing {
    /// The places where a hole can be missing.
    pub places: Vec<String>,
    /// The questions for it, each with the number of its size.
    pub asks: Vec<(usize, Question)>,
    /// What is only said.
    pub remarks: Vec<String>,
}

/// `unit`: how many mm one of the drawing is, and its sign.
pub fn missing(sheet: &Sheet, shots: &[Value], unit: (f64, &str)) -> Missing {
    let (holes, remarks): (Vec<_>, Vec<_>) = strays(sheet, shots, unit)
        .into_iter()
        .partition(|s| !s.sizes.is_empty());
    let mut asks = Vec::new();
    for stray in &holes {
        let whole = format!("On the drawing {}. Look if a hole is missing.", stray.text);
        let ask = Question::new("is a hole missing near it?", whole);
        asks.extend(stray.sizes.iter().map(|i| (*i, ask.clone())));
    }
    Missing {
        places: holes.into_iter().map(|s| s.text).collect(),
        asks,
        remarks: remarks.into_iter().map(|s| s.text).collect(),
    }
}

/// The sizes whose number is not that of the part, and the question about each.
pub fn can_be_rounded(sheet: &Sheet, shots: &[Value], unit: Unit) -> Vec<(usize, Question)> {
    let ask = |(i, mm): (usize, f64)| {
        let its = on_the_part(mm, unit);
        let whole = format!(
            "The number can be rounded: {its}, by the other sizes. To change this place, change those."
        );
        (i, Question::new(format!("rounded? {its}"), whole))
    };
    rounded(sheet, shots).into_iter().map(ask).collect()
}
