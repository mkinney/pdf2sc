//! Numbers below each other with a short line between each two, as in a column of a table, are no fractions (#620): each line has
//! the form of a bar, and only the next line on the other side of a number tells them apart.
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::Page;
use strokes::{in_pixels, lines, page_of, read, read_without_fractions, said, sure_numbers, wide};

/// How high a digit is drawn.
const HIGH: f64 = 10.0;

/// A column of numbers. `gap`: the clear space between a number and a line. `beyond`: how far the lines reach beyond the widest
/// number on each side. `outer`: a line stands above the first number and below the last one too.
fn column(numbers: &[&str], [pen, gap, beyond]: [f64; 3], outer: bool, on_its_side: bool) -> Page {
    let most = numbers.iter().map(|n| wide(n)).fold(0.0, f64::max);
    let (left, right) = (20.0, 20.0 + most + 2.0 * beyond);
    let step = HIGH + 2.0 * (gap + pen);
    let line = |i: usize| 20.0 + step * i as f64;
    let mut all = Vec::new();
    for (i, number) in numbers.iter().enumerate() {
        let x = (left + right - wide(number)) / 2.0;
        all.extend(lines(number, [x, line(i) + pen + gap]));
    }
    let inner = 1..numbers.len();
    let drawn = if outer { 0..numbers.len() + 1 } else { inner };
    all.extend(drawn.map(|i| vec![[left, line(i)], [right, line(i)]]));
    page_of(all, pen, on_its_side)
}

#[test]
fn a_column_of_numbers_with_lines_between_them_has_each_number() {
    for numbers in [
        ["1", "2", "3", "4"],
        ["5", "6", "7", "8"],
        ["13", "14", "15", "16"],
    ] {
        for outer in [false, true] {
            let found = read(&column(&numbers, [0.9, 4.0, 6.0], outer, false));
            let mut all = said(&found);
            all.sort();
            assert_eq!(all, numbers, "outer lines: {outer}");
            // The stroke of a 1 alone has a doubt, with and without the rules of fractions.
            let mut sure = sure_numbers(&found);
            sure.sort();
            let wanted = numbers.iter().filter(|n| **n != "1");
            assert!(sure.iter().eq(wanted), "outer lines {outer}: {sure:?}");
        }
    }
}

#[test]
fn a_column_is_read_as_without_any_rule_of_fractions() {
    let columns: [&[&str]; 8] = [
        &["1", "2"],
        &["7", "8"],
        &["15", "16"],
        &["1", "2", "3"],
        &["3", "4", "8"],
        &["13", "16", "32"],
        &["5", "6", "7", "8"],
        &["13", "14", "15", "16"],
    ];
    let mut wrong = Vec::new();
    for numbers in columns {
        for outer in [false, true] {
            // Two numbers at one line alone are the same ink as a fraction.
            if numbers.len() == 2 && !outer {
                continue;
            }
            for (gap, beyond) in [1.0, 2.0, 4.0, 5.0]
                .iter()
                .flat_map(|g| [1.0, 6.0].map(|b| (*g, b)))
            {
                for side in [false, true] {
                    let drawn = column(numbers, [0.9, gap, beyond], outer, side);
                    for scale in [None, Some(2.0)] {
                        let page = scale.map_or_else(|| drawn.clone(), |s| in_pixels(&drawn, s));
                        let (found, plain) = (read(&page), read_without_fractions(&page));
                        if found != plain {
                            wrong.push(format!(
                                "{numbers:?} outer {outer} gap {gap} beyond {beyond} side {side} {scale:?}: {:?}, without {:?}",
                                said(&found),
                                said(&plain)
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
