//! The 110 sheets of the count, each with its number: those that the repository keeps, and made-up ones, which `tests/sheets/make.py`
//! writes into `target/sheets/lines` (it gives the same bytes each time). All of them are made up.
//! Provenance: original code.

use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Sheet {
    pub number: usize,
    pub name: String,
    pub pdf: Vec<u8>,
}

const ALL: usize = 110;
/// For the short count. Half of them are kept, half are made.
const SHORT: [usize; 20] = [
    1, 2, 3, 6, 8, 9, 12, 13, 15, 25, 26, 31, 36, 41, 50, 59, 68, 77, 90, 104,
];
const KEPT: [&str; 25] = [
    "drawings/01-plate",
    "drawings/02-bracket",
    "drawings/03-shaft",
    "drawings/04-tolerances",
    "drawings/05-angles",
    "drawings/06-turned",
    "drawings/07-printed-smaller",
    "drawings/08-details",
    "drawings/09-lying",
    "drawings/10-two-units",
    "drawings/11-no-scale",
    "drawings/12-crowded",
    "drawings/13-apart",
    "drawings/14-words",
    "drawings/15-shop-sheet",
    "drawings/16-sign-apart",
    "drawings/17-letter-for-sign",
    "drawings/18-both-units",
    "drawings/19-parts-list",
    "drawings/20-small-fractions",
    "made/clean",
    "made/missing",
    "made/not-adding-up",
    "full/full-14-0-0",
    "full/full-6-2-0",
];
const PARTS: [&str; 13] = [
    "washer", "bushing", "pin", "plate", "bracket", "block", "shaft", "flange", "slotted", "step",
    "clamp", "cover", "post",
];
/// Not `lines`, whose letters are lines too, nor `strokes`, whose dashes are lines of their own: there the PDF does not say what is true.
const STYLES: [&str; 17] = [
    "tidy",
    "marks",
    "no-unit",
    "angle",
    "colour",
    "hand",
    "section",
    "detail",
    "broken",
    "filled",
    "count",
    "missing",
    "contradicting",
    "table",
    "one-pen",
    "large-arrows",
    "zero-edge",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A made-up sheet, or none when this part cannot have this style.
fn made(part: &str, style: &str, seed: usize) -> Option<PathBuf> {
    let folder = root().join("target/sheets/lines");
    let path = folder.join(format!("{part}-{style}-{seed}.pdf"));
    if !path.exists() {
        let mut make = Command::new("python3");
        make.arg("-I").arg(root().join("tests/sheets/make.py"));
        make.args([part, style, "--seed", &seed.to_string(), "--out"]);
        let out = make.arg(&folder).output().expect("python3 is needed");
        let said = String::from_utf8_lossy(&out.stderr);
        let unfit = said.contains("has nothing for the style");
        assert!(out.status.success() || unfit, "{part} {style}: {said}");
    }
    path.exists().then_some(path)
}

/// The sheets with their numbers, from 1. `full`: all, else the 20 of the short count.
pub fn all(full: bool) -> Vec<Sheet> {
    let wanted = |number: &usize| full || SHORT.contains(number);
    let kept = KEPT
        .iter()
        .map(|name| root().join(format!("tests/{name}.pdf")));
    // Each style with one part after the other, as long as sheets are needed.
    let pairs = (0..PARTS.len()).flat_map(|round| {
        STYLES
            .iter()
            .enumerate()
            .map(move |(k, style)| (PARTS[(round + 3 * k) % PARTS.len()], *style, round))
    });
    let made = pairs.filter_map(|(part, style, seed)| made(part, style, seed));
    let numbered = (1..=ALL).zip(kept.chain(made));
    numbered
        .filter(|(number, _)| wanted(number))
        .map(|(number, path)| Sheet {
            number,
            name: format!(
                "{number:03} {}",
                path.file_stem().unwrap().to_string_lossy()
            ),
            pdf: std::fs::read(&path).unwrap(),
        })
        .collect()
}
