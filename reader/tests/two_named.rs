//! Sheets that name two units, in any meaning: what is read there is never surer than by the rule that each word counts, and never the
//! other unit (#46, unit_rule.rs). A note that is broken at each of its words stands on one sheet with each kind of title block. What the
//! older rule said stands in two_named.txt: it was written by the code of `main` before #352, not by this code. Original code.
//!
//! To write it anew, at a commit with the older rule:  PRINT_UNITS=1 cargo test -p pdf2sc-reader --test two_named -- --nocapture

mod common;

use common::drawn::length;
use common::{text, with};
use pdf2sc_reader::sizes::{Sure, Unit, sheet_facts, unit_that_fits};

const BEFORE: &str = include_str!("two_named.txt");

// At 1:2, one inch is 36 points. At 2:1, 12.5 mm are 70.87 points.
const INCHES: [(&str, f64); 3] = [("4.50", 162.0), ("2.50", 90.0), ("1.25", 45.0)];
const MM: [(&str, f64); 3] = [("22.5", 127.56), ("12.5", 70.87), ("7.5", 42.52)];
const TORQUE: &str = "TIGHTEN SCREWS TO 25 POUND-INCHES";
const PLATING: &str = "PLATING THICKNESS 0.005 MILLIMETERS";

/// What is taken, as one letter: mm is M when it is sure, m with a mark and n when it is asked; inches are I, i and j. A question
/// without a unit is a.
fn said(rows: [(&str, f64); 3], notes: &[&str], title: [&str; 2]) -> char {
    let rows = rows.iter().enumerate();
    let rows = rows.map(|(i, (n, long))| length(n, 60.0, 340.0 - 60.0 * i as f64, *long));
    let notes = notes.iter().enumerate();
    let notes = notes.map(|(i, n)| text(n, 60.0, 80.0 - 12.0 * i as f64));
    let cells = title.iter().zip([360.0, 480.0]);
    let cells = cells.filter(|(words, _)| !words.is_empty());
    let cells = cells.map(|(words, x)| text(words, x, 60.0));
    let all: String = rows.chain(notes).chain(cells).collect();
    let page = with(&all).read().unwrap();
    let sizes = page.sizes().unwrap();
    let fact = sheet_facts(&page, &sizes).unit;
    // Of two units the importer takes the one that fits, when the reader takes none.
    let value = fact.value.or_else(|| unit_that_fits(&page, &sizes)?.value);
    match (value.map(|v| v.unit), fact.sure) {
        (Some(Unit::Mm), Sure::Sure) => 'M',
        (Some(Unit::Mm), Sure::Marked) => 'm',
        (Some(Unit::Mm), _) => 'n',
        (Some(Unit::Inch), Sure::Sure) => 'I',
        (Some(Unit::Inch), Sure::Marked) => 'i',
        (Some(Unit::Inch), _) => 'j',
        (None, _) => 'a',
    }
}

/// The note in one, two or three lines, broken at each of its blanks.
fn broken(note: &str) -> Vec<Vec<String>> {
    let words: Vec<&str> = note.split(' ').collect();
    let mut all = Vec::new();
    for i in 0..words.len() {
        for j in i..words.len() {
            let parts = [&words[..i], &words[i..j], &words[j..]];
            let parts = parts.iter().filter(|part| !part.is_empty());
            all.push(parts.map(|part| part.join(" ")).collect());
        }
    }
    all
}

// No list knows a GRUBBLE.
const NOTES: [&str; 7] = [
    "3. PLATING THICKNESS 0.005 @.",
    "SCREW SIZES ARE IN @.",
    "SCREW SIZES : @",
    "GRUBBLE WIDTHS ARE @",
    "GRUBBLE WIDTH IS 0.25 @, THEN POLISH.",
    "COAT 0.005 @ AND POLISH",
    "BORES GIVEN @.",
];

/// The title blocks of a sheet, each in two cells, and whether it names a unit.
fn titles(unit: Unit) -> [([&'static str; 2], bool); 9] {
    let (short, system) = match unit {
        Unit::Mm => (["MM", "MM.", "UNITS: MM", "DIMENSIONS ARE IN MM"], "METRIC"),
        Unit::Inch => (
            ["IN", "IN.", "UNITS: IN", "DIMENSIONS ARE IN INCHES"],
            "DECIMAL INCH",
        ),
    };
    [
        (["", ""], false),
        (["UNITS:", ""], false),
        (["DIMENSIONS ARE IN", ""], false),
        (["UNITS:", short[0]], true),
        (["UNITS:", system], true),
        ([system, ""], true),
        (["DIMENSIONS ARE IN", short[1]], true),
        ([short[2], ""], true),
        ([short[3], ""], true),
    ]
}

/// A line for each title block, with and without an amount in the unit of the sheet: a word for each note, a letter for each way to
/// break it.
fn table() -> Vec<String> {
    let mut out = Vec::new();
    for (own, rows, amount, word) in [
        (Unit::Inch, INCHES, TORQUE, "MILLIMETERS"),
        (Unit::Inch, INCHES, TORQUE, "\\(MM\\)"),
        (Unit::Mm, MM, PLATING, "INCHES"),
        (Unit::Mm, MM, PLATING, "\\(INCHES\\)"),
    ] {
        for (title, is_named) in titles(own) {
            for amount in [Some(amount), None] {
                // One unit only.
                if amount.is_none() && !is_named {
                    continue;
                }
                let of = |note: &str| -> String {
                    let all = broken(&note.replace('@', word)).into_iter();
                    let all = all.map(|lines| {
                        let lines = lines.iter().map(String::as_str);
                        let notes: Vec<&str> = amount.into_iter().chain(lines).collect();
                        said(rows, &notes, title)
                    });
                    all.collect()
                };
                let letters: Vec<String> = NOTES.iter().map(|n| of(n)).collect();
                let also = if amount.is_some() {
                    "amount"
                } else {
                    "no amount"
                };
                let word = word.replace('\\', "");
                out.push(format!(
                    "{own}, note in {word}, {also}, {} / {}: {}",
                    title[0],
                    title[1],
                    letters.join(" ")
                ));
            }
        }
    }
    out
}

/// The unit, and how much is asked about it.
fn meaning(letter: char) -> (Option<Unit>, usize) {
    for (unit, letters) in [(Unit::Mm, "Mmn"), (Unit::Inch, "Iij")] {
        if let Some(at) = letters.find(letter) {
            return (Some(unit), at);
        }
    }
    (None, 2)
}

#[test]
fn a_broken_note_never_makes_a_unit_surer_beside_any_title_block() {
    let now = table();
    if std::env::var_os("PRINT_UNITS").is_some() {
        now.iter().for_each(|line| println!("{line}"));
        return;
    }
    let before: Vec<&str> = BEFORE.lines().collect();
    assert_eq!(now.len(), before.len());
    let mut wrong = Vec::new();
    for (now, before) in now.iter().zip(before) {
        assert_eq!(
            now.rsplit_once(": ").map(|n| n.0),
            before.rsplit_once(": ").map(|b| b.0)
        );
        assert_eq!(now.len(), before.len(), "{now}");
        let is_kept = |(a, b): (char, char)| {
            let ((unit, asks), (old, asked)) = (meaning(a), meaning(b));
            unit == old && asks >= asked
        };
        if !now
            .chars()
            .zip(before.chars())
            .filter(|(a, _)| a.is_alphabetic())
            .all(is_kept)
        {
            wrong.push(format!("{now}\n  before: {before}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The sheets of the reviews of #352 and #542, where a broken note took the unit of the sheet: the older rule takes inches there, and
/// asks.
#[test]
fn a_line_that_waits_for_a_unit_does_not_vouch_for_the_one_of_a_note() {
    let coat = ["3. PLATING THICKNESS 0.005", "MILLIMETERS."];
    for title in [
        ["UNITS:", "IN"],
        ["UNITS:", "DECIMAL INCH"],
        ["UNITS:", ""],
        ["DIMENSIONS ARE IN", "IN."],
    ] {
        let notes = [TORQUE, coat[0], coat[1]];
        assert_eq!(said(INCHES, &notes, title), 'j', "{title:?}");
    }
    for notes in [
        ["BORES", "GIVEN MILLIMETERS."],
        ["BORES", "SHOWN MILLIMETERS."],
        ["BORES", "VALUES MILLIMETERS."],
        ["GRUBBLE WIDTHS", "ARE MILLIMETERS."],
        ["COAT 0.005", "MILLIMETERS AND POLISH"],
        ["SCREW THREADS ARE", "METRIC"],
        ["SCREW SIZES ARE IN", "MILLIMETERS."],
    ] {
        let notes = [TORQUE, notes[0], notes[1]];
        assert_eq!(said(INCHES, &notes, ["", ""]), 'j', "{notes:?}");
    }
    let notes = [PLATING, "SHIM THICKNESS 0.002", "INCHES."];
    for title in [["UNITS:", "M"], ["UNITS:", "MM"], ["UNITS:", ""]] {
        let it = said(MM, &notes, title);
        assert!("na".contains(it), "{title:?}: {it}");
    }
}
