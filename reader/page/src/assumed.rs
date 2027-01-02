//! What was assumed about the whole sheet, because no word on it says it (#303). It goes into the work, so that the page, the plugin and
//! the design each say it (docs/decisions/303-assumed-about-the-sheet.md).
//! Provenance: original code; the sentences are after those of `plugin/importer/src`, of this repository.

use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Both, Holes, MainSign, Sizes, Unit, UnitWord};
use serde_json::{Value, json};

/// Letters of all rows of a table together: a text of the file has at most 500.
const ROWS: usize = 300;
/// Letters of the words that state a unit: they can be a whole note.
const WORDS: usize = 100;

/// What says a unit, as the begin of a sentence that ends with the unit: the words of `plugin/importer/src/unit.rs`.
fn sign_says(sign: MainSign) -> &'static str {
    match sign {
        MainSign::OneNumber => "the sizes with one number say",
        MainSign::Sum => "the conversion says",
        MainSign::Round => "the round numbers say",
        MainSign::Note => "a note says",
        MainSign::Title => "the title block says",
        MainSign::Brackets => "the brackets say",
        MainSign::General => "the general tolerance says",
        MainSign::Limits => "the tolerances at the sizes say",
        MainSign::First => "the first numbers say",
    }
}

/// Which unit was taken of a sheet that gives both, by what, and what on the sheet says the other one (decision 201).
fn unit(both: &Both, unit: Unit) -> String {
    let (its, other) = match unit {
        Unit::Mm => ("millimeters", "inches"),
        Unit::Inch => ("inches", "millimeters"),
    };
    let apart = (both.apart * 1000.0).round() / 1000.0;
    let apart = if apart > 0.0 {
        format!("up to {apart} mm apart ({} and {})", both.inch, both.mm)
    } else {
        "and they agree".into()
    };
    let mut out = format!("The sheet gives sizes in both units, {apart}. ");
    out += &match both.by {
        MainSign::First => {
            format!("Nothing says which one counts, so the first numbers were taken: the {its}.")
        }
        by => format!("The {its} were taken: {} {its}.", sign_says(by)),
    };
    for sign in &both.against {
        out += &format!(" But {} {other}: check the unit.", sign_says(*sign));
    }
    if both.mixed {
        out += " Some sizes are round numbers in mm only, and others in inches only.";
    }
    out
}

/// The words that state a unit for the whole sheet, when its scale fits its lines only in the other one (#421).
pub fn stated(sizes: &Sizes) -> Option<&UnitWord> {
    sizes.word.as_ref().filter(|w| w.is_stated)
}

/// That the other unit was taken then: the sentence of `plugin/importer/src/unit.rs`.
fn by_scale(word: &UnitWord, taken: Unit) -> String {
    let [says, its] = [word.unit, taken].map(|unit| match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    });
    let short: String = word.text.chars().take(WORDS).collect();
    let more = if short.len() < word.text.len() {
        "..."
    } else {
        ""
    };
    format!(
        "The sheet says {says}, and its scale fits only {its}: it is taken as {its}. The words are \"{short}{more}\". Check the unit."
    )
}

fn rows(holes: &Holes) -> String {
    let all: Vec<&str> = holes.off.iter().map(|o| o.text.as_str()).collect();
    let all = all.join("; ");
    let short: String = all.chars().take(ROWS).collect();
    let more = if short.len() < all.len() { "..." } else { "" };
    format!(
        "No circle fits this in the table of holes: {short}{more}. Compare the holes of the part with the drawing."
    )
}

/// Each with what it is about, in the words of docs/format.md.
fn list(page: &Page, sizes: &Sizes) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some(which) = page.projection().filter(|_| page.projection_is_drawn()) {
        out.push(("projection", format!(
            "The {which}-angle projection is from the symbol on the sheet. No word on the sheet names it. If the symbol is wrong, the part is mirrored."
        )));
    }
    if let Some((both, its)) = sizes.both.as_ref().zip(sizes.unit) {
        out.push(("unit", unit(both, its)));
    }
    if let Some((word, its)) = stated(sizes).zip(sizes.scale.unit) {
        out.push(("unit", by_scale(word, its)));
    }
    if let Some(holes) = &sizes.holes {
        if holes.radius > 0.0 {
            out.push(("origin", format!(
                "The small circle at \"{}\" is no hole. It marks the origin of the table of holes.",
                holes.said
            )));
        }
        if !holes.off.is_empty() {
            out.push(("holes", rows(holes)));
        }
    }
    // Those with a size too: the work does not save why a size is in doubt.
    if let Some(said) = sizes.flat_said() {
        out.push((
            "rounds",
            format!("{said}. It was taken so. Look whether the drawing means an oval there."),
        ));
    }
    out
}

pub fn all(page: &Page, sizes: &Sizes) -> Vec<Value> {
    let all = list(page, sizes).into_iter();
    all.map(|(about, text)| json!({"about": about, "text": text}))
        .collect()
}

/// The same for the lists of the page, which name the rows of the table by themselves.
pub fn told(page: &Page, sizes: &Sizes) -> Vec<String> {
    let all = list(page, sizes).into_iter();
    all.filter(|(about, _)| *about != "holes")
        .map(|(_, text)| format!("Assumed: {text}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentence is true for each way to the unit: by what it was taken, and what says the other one.
    #[test]
    fn the_unit_of_a_sheet_in_both_says_by_what_and_what_is_against_it() {
        let mut both = Both {
            mm: "120".into(),
            inch: "4.72".into(),
            apart: 0.112,
            by: MainSign::Sum,
            against: vec![MainSign::Note],
            mixed: false,
        };
        let said = unit(&both, Unit::Mm);
        assert!(
            said.contains("up to 0.112 mm apart (4.72 and 120)"),
            "{said}"
        );
        assert!(said.contains("The millimeters were taken: the conversion says millimeters."));
        assert!(
            said.ends_with("But a note says inches: check the unit."),
            "{said}"
        );
        (both.by, both.against) = (MainSign::First, Vec::new());
        let said = unit(&both, Unit::Inch);
        assert!(
            said.ends_with("the first numbers were taken: the inches."),
            "{said}"
        );
        assert!(!said.contains("check the unit"), "{said}");
    }
}
