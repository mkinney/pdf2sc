//! Small marks at a fraction with a level bar (#620). A mark of one of the two numbers makes them two sizes: never a sure
//! fraction. A mark of the row, a dash at the height of the bar or a comma at the feet of the row, stays in the text at its
//! place.
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::Found;
use pdf2sc_sheet::Point;
use strokes::{Size, page_of, read, said};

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

/// A 7 whose top stroke stands a little apart from the rest of it: `clear` is the space between the two.
fn seven_apart(lines: Vec<Vec<Point>>, clear: f64, pen: f64) -> Vec<Vec<Point>> {
    let mut out = Vec::new();
    for line in lines {
        match line[..] {
            [a, b, c] if a[1] == b[1] => {
                let down = (clear + pen) / (c[1] - b[1]);
                let from = [0, 1].map(|i| b[i] + down * (c[i] - b[i]));
                out.extend([vec![a, b], vec![from, c]]);
            }
            _ => out.push(line),
        }
    }
    out
}

/// What is left of such a 7 is a 1, and its top stroke is in no text: `1 7/8` was a sure `1 1/8` (#620).
#[test]
fn a_stroke_above_or_below_the_numbers_gives_no_sure_wrong_fraction() {
    let mut wrong = Vec::new();
    for (before, numbers, behind, right) in [
        ("1", ["7", "8"], "", "1 7/8"),
        ("", ["7", "8"], " DRILL", "7/8 DRILL"),
        ("2", ["7", "16"], "", "2 7/16"),
        ("", ["27", "32"], "", "27/32"),
        ("", ["3", "7"], "", "3/7"),
    ] {
        for (clear, gap) in [0.4, 0.6, 1.0, 2.0]
            .iter()
            .flat_map(|c| [1.0, 2.0, 3.0].map(|g| (*c, g)))
        {
            for (pen, side) in [(0.5, false), (0.5, true), (0.9, false), (0.9, true)] {
                let size = Size {
                    pen,
                    gap,
                    ..size(before, numbers, behind, 0)
                };
                let lines = seven_apart(size.lines(), clear, pen);
                let found = read(&page_of(lines, pen, side));
                let bad = |f: &&Found| {
                    let said = &f.claim.value().letters;
                    is_sure(f) && said.contains('/') && said != right
                };
                if found.iter().any(|f| bad(&f)) {
                    let said = said(&found);
                    wrong.push(format!(
                        "{right} clear {clear} gap {gap} pen {pen} side {side}: {said:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
