//! Words in the texts of a sheet: those of a title block, and the cell with the number of the sheet.
//! Provenance: port of `TITLE` and `sheetNumber` in `web/page/read-sheet.js`, of this repository.

use super::areas::Sheet;
use super::geometry::{Area, box_of, holds};
use super::ground::Ground;
use super::letters::upper;
use super::run::Run;
use crate::shapes::Point;

const TITLE: [&str; 41] = [
    "TITLE",
    "DWG",
    "DRAWING NO",
    "DRAWING NUMBER",
    "SCALE",
    "SHEET",
    "REV",
    "REVISION",
    "MATERIAL",
    "DRAWN",
    "CHECKED",
    "APPROVED",
    "DATE",
    "FINISH",
    "SIZE",
    "TOLERANCE",
    "TOLERANCES",
    "UNLESS OTHERWISE",
    "PART NO",
    "PART NUMBER",
    "PART NAME",
    "NAME",
    "WEIGHT",
    "PROJECTION",
    "DESIGNED",
    "DIMENSIONS IN",
    "DIMENSIONS ARE IN",
    "QTY",
    "COMPANY",
    "SCHOOL",
    "WERKSTOFF",
    "BENENNUNG",
    "BEZEICHNUNG",
    "MASSSTAB",
    "MAßSTAB",
    "BLATT",
    "ZEICHNUNGSNUMMER",
    "ZEICHNUNGSNR",
    "ZEICHNUNGSNAME",
    "ZEICHNUNGSNO",
    "ZEICHNUNGSNUMBER",
];

fn is_letter(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Where these words stand in a text of capital letters, with no other letter right beside them: from and to, in bytes.
pub fn places(text: &str, phrase: &str) -> Vec<(usize, usize)> {
    let all = text.match_indices(phrase).map(|(i, p)| (i, i + p.len()));
    all.filter(|(from, to)| {
        !text[..*from].ends_with(is_letter) && !text[*to..].starts_with(is_letter)
    })
    .collect()
}

pub fn has_phrase(text: &str, phrase: &str) -> bool {
    !places(text, phrase).is_empty()
}

/// Does it have a word of a title block?
pub fn is_title(text: &str) -> bool {
    let up = upper(text);
    TITLE.iter().any(|w| has_phrase(&up, w))
}

/// Does this place stand in the sheet's own cell? Lines go around that cell on all four sides, and it holds the word SHEET or
/// PAGE, no other word of a title block and no second number. In every other case the pair stays a scale: where the words
/// stand and how far away says nothing.
pub fn sheet_number(ground: &Ground, runs: &[Run], sheet: &Sheet, at: Point, far: f64) -> bool {
    let mut cell: Area = [
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::INFINITY,
    ];
    let whole = [-far, -far, ground.width + far, ground.height + far];
    for (_, line) in ground.lines_in(whole) {
        let b = box_of(&line.map(|p| sheet.up(p)));
        for i in [0, 1] {
            // Upright lines are the sides, level ones the floor and the ceiling.
            if b[i + 2] - b[i] > 0.4 || b[1 - i] > at[1 - i] || b[3 - i] < at[1 - i] {
                continue;
            }
            if b[i] < at[i] {
                cell[i] = cell[i].max(b[i]);
            } else {
                cell[i + 2] = cell[i + 2].min(b[i]);
            }
        }
    }
    if !cell.iter().all(|v| v.is_finite()) {
        return false;
    }
    let inside: Vec<String> = runs
        .iter()
        .filter(|r| holds(cell, sheet.up(r.middle()), 0.0))
        .map(|r| upper(&r.text))
        .collect();
    let digit = |c: char| c.is_ascii_digit();
    let words: Vec<&String> = inside
        .iter()
        .filter(|t| !t.trim_start_matches('(').starts_with(digit))
        .collect();
    inside.len() - words.len() == 1
        && words
            .iter()
            .any(|t| has_phrase(t, "SHEET") || has_phrase(t, "PAGE"))
        && !words.iter().any(|t| {
            t.contains(digit)
                || has_phrase(t, "SCALE")
                || is_title(&t.replace("SHEET", "").replace("REV", ""))
        })
}
