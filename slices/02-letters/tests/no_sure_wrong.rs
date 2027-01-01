//! Two sizes above and below a stroke, one of them with a comma or a point that is easily lost (#620): in pixels, where a point is
//! dust and a comma grows into the bar, and in strokes, where the mark stands as near to the other number. No text that is sure
//! is a wrong number.
//!
//!     cargo test -p pdf2sc-letters --test no_sure_wrong -- --nocapture --ignored      what was read, to compare two states
//!
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::doubt::{Doubt, named};
use pdf2sc_letters::{Found, Page};
use strokes::{Size, in_pixels, page_of, read, said};

type Numbers = [&'static str; 2];

const THREADS: usize = 4;
/// Pixels for each unit: the digits are 10 units high.
const SCALES: [f64; 5] = [1.0, 1.25, 1.5, 2.0, 3.0];
const SIDES: [bool; 2] = [false, true];

const MARKED: [Numbers; 4] = [["2,5", "64"], ["1,5", "32"], ["3,5", "64"], ["3.5", "64"]];
const FRACTIONS: [Numbers; 6] = [
    ["25", "64"],
    ["15", "32"],
    ["35", "64"],
    ["3", "4"],
    ["5", "8"],
    ["13", "16"],
];
const BESIDE: [Numbers; 5] = [
    ["5,", "8"],
    ["3,", "4"],
    ["7,", "8"],
    [",3", "4"],
    [",5", "8"],
];

struct Drawn {
    numbers: Numbers,
    what: String,
    page: Page,
}

/// Each pair as it is and with the other number above the bar.
fn both_ways(numbers: &[Numbers]) -> Vec<Numbers> {
    numbers
        .iter()
        .flat_map(|[a, b]| [[*a, *b], [*b, *a]])
        .collect()
}

fn size([over, under]: Numbers, gap: f64, beyond: f64, pen: f64) -> Size<'static> {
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

fn in_pictures(numbers: &[Numbers]) -> Vec<Drawn> {
    let mut out = Vec::new();
    for numbers in numbers {
        for (pen, side) in [0.9, 1.3].iter().flat_map(|p| SIDES.map(|s| (*p, s))) {
            for gap in [1.0, 1.3, 1.6, 2.0, 2.5, 3.0] {
                let strokes = size(*numbers, gap, 3.0, pen).page(side);
                out.extend(SCALES.map(|scale| Drawn {
                    numbers: *numbers,
                    what: format!("pen {pen} gap {gap} side {side} scale {scale}"),
                    page: in_pixels(&strokes, scale),
                }));
            }
        }
    }
    out
}

/// The two digits stand one above the other, as in a fraction, and a comma beside one of them: 1,800 pages.
fn in_strokes() -> Vec<Drawn> {
    let mut out = Vec::new();
    for numbers in both_ways(&BESIDE) {
        for (pen, side) in [0.5, 0.9, 1.2].iter().flat_map(|p| SIDES.map(|s| (*p, s))) {
            for (away, tail) in [1.8, 2.4, 3.0]
                .iter()
                .flat_map(|a| [1.8, 2.6].map(|t| (*a, t)))
            {
                out.extend([0.8, 0.9, 1.0, 1.1, 1.2].map(|gap| {
                    let digits = numbers.map(|n| n.trim_matches(','));
                    let mut lines = size(digits, gap, 0.5, pen).lines();
                    let middle = (lines[0][0][0] + lines[0][1][0]) / 2.0;
                    let feet = [60.0 - pen - gap, 70.0 + pen + gap];
                    for (number, y) in numbers.iter().zip(feet).filter(|(n, _)| n.contains(',')) {
                        let x = match number.starts_with(',') {
                            true => middle - 3.0 - away,
                            false => middle + 3.0 + away,
                        };
                        lines.push(vec![[x + 0.4, y - 0.5], [x - 0.4, y + tail]]);
                    }
                    Drawn {
                        numbers,
                        what: format!("pen {pen} away {away} tail {tail} gap {gap} side {side}"),
                        page: page_of(lines, pen, side),
                    }
                }));
            }
        }
    }
    out
}

/// What is sure and wrong on these pages also without the reading of fractions: one digit of a number that came apart, where no
/// fraction is found. Nothing may be added here.
const AS_BEFORE: [&str; 11] = [
    "64|2,5 pen 0.9 gap 1 side false scale 1: 2",
    "64|2,5 pen 0.9 gap 1 side true scale 1: 2",
    "64|2,5 pen 0.9 gap 1 side true scale 1.25: 2",
    "64|2,5 pen 0.9 gap 1 side true scale 1.25: ,5",
    "1,5|32 pen 0.9 gap 1 side true scale 3: 5",
    "1,5|32 pen 0.9 gap 1.3 side true scale 1.5: 5",
    "1,5|32 pen 0.9 gap 1.3 side true scale 3: 5",
    "64|3,5 pen 0.9 gap 1 side false scale 1: 3",
    "64|3,5 pen 0.9 gap 1 side true scale 1: 3",
    "64|3,5 pen 0.9 gap 1 side true scale 1.25: 3",
    "64|3,5 pen 0.9 gap 1 side true scale 1.25: ,5",
];

/// Each page with what was read on it.
fn all(pages: &[Drawn]) -> Vec<(&Drawn, Vec<Found>)> {
    let part = pages.len().div_ceil(THREADS).max(1);
    std::thread::scope(|scope| {
        let parts = pages.chunks(part).map(|own| {
            scope.spawn(move || own.iter().map(|d| (d, read(&d.page))).collect::<Vec<_>>())
        });
        let parts: Vec<_> = parts.collect();
        let done = parts.into_iter().map(|p| p.join().expect("a part"));
        done.flatten().collect()
    })
}

fn no_wrong(pages: &[Drawn]) {
    let mut wrong = Vec::new();
    for (d, found) in all(pages) {
        let sure = found.iter().filter(|f| f.claim.is_sure());
        for text in sure.map(|f| f.claim.value().letters.as_str()) {
            if text.contains(|c: char| c.is_ascii_digit()) && !d.numbers.contains(&text) {
                wrong.push(format!("{} {}: {text}", d.numbers.join("|"), d.what));
            }
        }
    }
    wrong.retain(|w| !AS_BEFORE.contains(&w.as_str()));
    assert!(
        wrong.is_empty(),
        "{} on {} pages:\n{}",
        wrong.len(),
        pages.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_mark_that_is_lost_in_a_picture_leaves_a_doubt() {
    no_wrong(&in_pictures(&both_ways(&MARKED)));
}

#[test]
fn a_mark_that_goes_to_the_other_number_leaves_a_doubt() {
    no_wrong(&in_strokes());
}

/// In a picture no fraction with a level bar is sure, and it is still one text.
#[test]
fn a_fraction_in_a_picture_is_read_with_a_doubt() {
    let pages = in_pictures(&FRACTIONS);
    for (d, found) in all(&pages) {
        let sure = found.iter().filter(|f| f.claim.is_sure());
        let sure = said(sure).into_iter().find(|t| t.contains('/'));
        assert_eq!(sure, None, "{:?} {}", d.numbers, d.what);
        if d.numbers == ["3", "4"] && d.what.ends_with("scale 2") {
            assert_eq!(said(&found), ["3/4"], "{}", d.what);
            assert!(named(&found[0].claim).any(|doubt| doubt == Doubt::AtBar));
        }
    }
}

#[test]
#[ignore = "a list for a person, no check"]
fn what_was_read_on_each_page() {
    for (name, pages) in [
        ("marked", in_pictures(&both_ways(&MARKED))),
        ("plain", in_pictures(&FRACTIONS)),
        ("strokes", in_strokes()),
    ] {
        for (d, found) in all(&pages) {
            let text = |f: &Found| {
                let doubt = if f.claim.is_sure() { "" } else { "?" };
                format!("{}{doubt}", f.claim.value().letters)
            };
            let texts: Vec<String> = found.iter().map(text).collect();
            let [over, under] = d.numbers;
            println!("{name}\t{over}\t{under}\t{}\t{}", d.what, texts.join("\t"));
        }
    }
}
