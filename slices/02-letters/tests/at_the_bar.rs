//! Small marks at a fraction with a level bar (#620). A mark of one of the two numbers makes them two sizes: never a sure
//! fraction. A mark of the row, a dash at the height of the bar or a comma at the feet of the row, stays in the text at its
//! place.
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::Found;
use strokes::{Size, read, said};

/// The clear space between the bar and the digits, in tenths: digits are 100 high, the pen is 9 wide.
const GAPS: [u32; 10] = [3, 5, 8, 11, 14, 17, 20, 23, 30, 40];

fn size<'a>(before: &'a str, [over, under]: [&'a str; 2], behind: &'a str, gap: u32) -> Size<'a> {
    Size {
        before,
        over,
        under,
        behind,
        gap: f64::from(gap) / 10.0,
        beyond: 1.5,
        pen: 0.9,
    }
}

/// Each gap, level and on its side.
fn each() -> impl Iterator<Item = (u32, bool)> {
    GAPS.iter().flat_map(|gap| [(*gap, false), (*gap, true)])
}

fn is_sure(found: &Found) -> bool {
    found.claim.doubts().is_empty()
}

#[test]
fn a_comma_that_reaches_the_bar_gives_no_sure_fraction() {
    let mut wrong = Vec::new();
    for numbers in [["2,5", "64"], ["1,5", "32"], [",5", "8"], ["5,", "8"]] {
        for (gap, side) in each() {
            let found = read(&size("", numbers, "", gap).page(side));
            let bad = |f: &&Found| is_sure(f) && f.claim.value().letters.contains('/');
            if found.iter().any(|f| bad(&f)) {
                let said = said(&found);
                wrong.push(format!("{numbers:?} gap {gap} side {side}: {said:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_mark_of_the_row_stays_in_the_text_with_the_fraction() {
    let mut wrong = Vec::new();
    for (before, numbers, behind, wanted) in [
        ("", ["3", "4"], ", DRILL", "3/4, DRILL"),
        ("", ["3", "4"], ". DRILL", "3/4. DRILL"),
        ("1-", ["3", "4"], "", "1-3/4"),
        ("2-", ["15", "16"], "", "2-15/16"),
        ("", ["3", "4"], "-16", "3/4-16"),
        ("", ["15", "16"], "-16", "15/16-16"),
    ] {
        for (gap, side) in each() {
            // Closer, the foot of a 1 is one piece with the bar.
            if numbers[0] == "15" && gap < 8 {
                continue;
            }
            let found = read(&size(before, numbers, behind, gap).page(side));
            if said(&found) != [wanted] {
                let said = said(&found);
                wrong.push(format!("{wanted} gap {gap} side {side}: {said:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_fraction_without_such_a_mark_has_no_doubt() {
    let mut wrong = Vec::new();
    for (gap, side) in each() {
        let found = read(&size("1", ["3", "4"], " DRILL", gap).page(side));
        if said(&found) != ["1 3/4 DRILL"] || !found.iter().all(is_sure) {
            let said = said(&found);
            wrong.push(format!("gap {gap} side {side}: {said:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
