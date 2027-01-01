//! The same block with its note in English, in Chinese and in German (#495) gives the same part. The sheets are those of
//! tests/sheets/tongues.py. Original code.

use crate::tests::built_from;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/tongues");
const BLOCK: f64 = 70.0 * 45.0 * 30.0;

fn disc(d: f64, high: f64) -> f64 {
    std::f64::consts::PI / 4.0 * d * d * high
}

/// Each language gives the volume `right`, with the ends, the questions and the gaps of the English sheet.
fn same_in_all(sheet: &str, right: f64) {
    let built = ["en", "zh", "de"].map(|tongue| {
        let path = format!("{FOLDER}/{sheet}-{tongue}.pdf");
        built_from(std::fs::read(path).expect("the sheet"))
    });
    for one in &built {
        let volume = one.solid.volume();
        assert!((volume / right - 1.0).abs() < 1e-4, "{volume}, not {right}");
        assert_eq!(one.ends(), built[0].ends());
        let asked = |b: &crate::part::Built| b.params.checks.len();
        assert_eq!(asked(one), asked(&built[0]), "no more questions");
        assert_eq!(one.not, built[0].not, "nothing more is left out");
    }
}

#[test]
fn a_note_at_the_back_does_not_replace_the_one_at_the_front() {
    // Four holes of 6.6, each 12.5 wide for 4 mm from above and 10.5 wide for 5 mm from below.
    let one = disc(12.5, 4.0) + disc(10.5, 5.0) + disc(6.6, 21.0);
    same_in_all("both-faces", BLOCK - 4.0 * one);
}
