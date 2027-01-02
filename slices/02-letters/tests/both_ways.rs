//! What is no fraction is read as if there were no rule of fractions (#620): a page is read both ways, and only a text that has a
//! fraction is taken from the second one. Here on pages with two sizes above and below a short stroke, one of them with a decimal
//! comma that hangs on it or ends close to it.
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::{Found, Page};
use strokes::{Size, in_pixels, read, read_without_fractions, said, sure_numbers};

fn size([over, under]: [&'static str; 2], pen: f64, gap: f64, beyond: f64) -> Size<'static> {
    Size {
        before: "",
        over,
        under,
        behind: "",
        gap,
        beyond,
        pen,
    }
}

fn has_fraction(text: &Found) -> bool {
    text.claim.value().letters.contains('/')
}

/// What is wrong with the two readings of a page beside each other. None: nothing.
fn fault(page: &Page) -> Option<String> {
    let (found, plain) = (read(page), read_without_fractions(page));
    let (with, rest): (Vec<Found>, Vec<Found>) = found.into_iter().partition(has_fraction);
    let same = match with.is_empty() {
        true => rest == plain,
        // What is left of a text that had a part of the fraction is new, and never sure.
        false => sure_numbers(&rest)
            .iter()
            .all(|t| sure_numbers(&plain).contains(t)),
    };
    // No number that is sure without the fractions is gone, but for those inside one.
    let kept = sure_numbers(&plain).into_iter().all(|t| {
        let in_one = with.iter().any(|f| f.claim.value().letters.contains(&t));
        in_one || rest.iter().any(|f| f.claim.value().letters == t)
    });
    let all = || {
        format!(
            "{:?} {:?}, without {:?}",
            said(&with),
            said(&rest),
            said(&plain)
        )
    };
    (!same || !kept).then(all)
}

#[test]
fn a_comma_that_hangs_on_a_short_bar_stays_in_its_number_of_three_digits() {
    for (numbers, pen, gap, beyond, side) in [
        (["12,5", "32"], 0.9, 2.0, 1.0, false),
        (["12,7", "13"], 0.9, 1.8, 2.0, false),
        (["25,4", "38"], 0.9, 1.5, 1.0, false),
        (["16,5", "258"], 1.2, 1.8, 2.0, true),
    ] {
        let found = read(&size(numbers, pen, gap, beyond).page(side));
        let mut sure = sure_numbers(&found);
        sure.sort();
        let mut wanted = numbers;
        wanted.sort();
        assert_eq!(sure, wanted, "{:?}", said(&found));
    }
}

#[test]
fn what_is_no_fraction_is_read_as_without_any_rule_of_fractions() {
    let mut wrong = Vec::new();
    for numbers in [
        ["12,5", "32"],
        ["25,4", "38"],
        ["5,3", "64"],
        ["2,5", "64"],
        ["6,3", "3.2"],
        ["125", "32"],
        ["25", "64"],
    ] {
        for (gap, beyond) in [0.8, 1.2, 1.5, 2.0, 3.0]
            .iter()
            .flat_map(|g| [1.0, 3.0, 12.0].map(|b| (*g, b)))
        {
            for side in [false, true] {
                let drawn = size(numbers, 0.9, gap, beyond).page(side);
                for scale in [None, Some(2.0)] {
                    let page = scale.map_or_else(|| drawn.clone(), |s| in_pixels(&drawn, s));
                    if let Some(fault) = fault(&page) {
                        wrong.push(format!(
                            "{numbers:?} gap {gap} beyond {beyond} side {side} {scale:?}: {fault}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
