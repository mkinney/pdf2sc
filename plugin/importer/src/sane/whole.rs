//! 3 x 33 = 100 (#301), as far as the solid: built by its total with a mark at each size of the chain, on a large sheet and a small one,
//! and a question as soon as one of them is misread or drawn longer. With decimals one size of the chain takes up the difference, and
//! it has a mark like the total (#431). Provenance: original code.

use super::sheets::{smaller, stairs_of};
use super::{Doubts, built, doubted};
use crate::ask::Question;
use crate::edges::Skin;
use crate::part::{Built, OFF_ITS_LINE};
use crate::rows::assumed;

/// Three steps, each with its height, then the depth.
const TOTAL: usize = 7;
const CHAIN: [usize; 4] = [0, 2, 4, TOTAL];
const THIRD: f64 = 100.0 / 3.0;

/// `by`: how much smaller than 3 points for a mm.
fn made(wide: [f64; 3], lines: [f64; 3], total: f64, by: f64) -> Result<Built, String> {
    let mut file = stairs_of(wide, lines, Some(total)).file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    smaller(&mut file, by);
    built(&file, None).map_err(|why| format!("{}: {}", why.rule, why.about))
}

#[test]
fn three_times_33_is_built_as_100_with_a_mark_at_each() {
    for by in [1.0, 0.25] {
        let made = made([33.0; 3], [THIRD; 3], 100.0, by).unwrap_or_else(|w| panic!("{by}: {w}"));
        let asked: Vec<usize> = made.params.asked.keys().copied().collect();
        assert_eq!(asked, CHAIN, "{by}: {:?}", made.params.asked);
        let mut rows = made.assumed.iter().filter_map(|a| assumed(a, &made.params));
        let says = "Assumed: the part goes by 100 mm, and the others share what lacks";
        assert!(rows.any(|r| r == says), "{:?}", made.assumed);
        let [low, high] = Skin::new(&made.solid).ends().expect("its ends");
        let is_so_long = (0..3).any(|k| (high[k] - low[k] - 100.0).abs() < 1e-6);
        assert!(is_so_long, "{low:?} {high:?}");
    }
}

/// The size that takes up the difference is a parameter with a mark too, though no step goes by it (#431).
#[test]
fn the_size_that_follows_has_a_mark_with_both_lengths() {
    for (wide, long) in [(33.33, "33.34"), (33.3, "33.4")] {
        for called in [None, Some("NOT TO SCALE")] {
            let mut file = stairs_of([wide; 3], [THIRD; 3], Some(100.0)).file();
            for size in file["dimensions"].as_array_mut().expect("sizes") {
                size["confirmed"] = true.into();
            }
            file["drawing"]["title_block"]["scale"] = called.into();
            let made = built(&file, None).unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
            let asked = &made.params.asked;
            let keys: Vec<usize> = asked.keys().copied().collect();
            assert_eq!(keys, [4, TOTAL], "{asked:?}");
            assert!(asked.values().all(|all| all.len() == 1), "{asked:?}");
            let says = format!("the sheet says {wide} mm, and it is {long} mm on the part");
            assert!(asked[&4][0].contains(&says), "{asked:?}");
            let checks: Vec<&str> = made.params.checks.iter().map(|c| c.size.as_str()).collect();
            assert_eq!(checks, [format!("{wide} mm").as_str(), "100 mm"]);
        }
    }
}

/// The reader sees that the last one is longer than its number. That says nothing about how long it is built (#431).
#[test]
fn a_doubt_of_the_reader_does_not_hide_how_long_it_is() {
    let mut file = stairs_of([15.1; 3], [15.1, 15.1, 15.4], Some(45.6)).file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let ask = Question::new("is it right?", format!("It {OFF_ITS_LINE}."));
    let made = doubted(&file, None, Doubts::from([(4, vec![ask])]));
    let made = made.unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
    let all = made.params.asked[&4].join(" ");
    let says = "the sheet says 15.1 mm, and it is 15.4 mm on the part";
    assert!(all.contains(OFF_ITS_LINE) && all.contains(says), "{all}");
}

#[test]
fn what_the_lines_contradict_is_a_question() {
    for by in [1.0, 0.25] {
        for (wide, lines, total) in [
            ([33.0; 3], [31.0, 31.0, 38.0], 100.0),
            ([33.0; 3], [34.0; 3], 102.0),
            ([33.0, 38.0, 33.0], [THIRD; 3], 100.0),
        ] {
            let why = made(wide, lines, total, by).err();
            let why = why.unwrap_or_else(|| panic!("{by}: {wide:?} on {lines:?} is built"));
            assert!(why.contains("add up"), "{why}");
        }
    }
}

/// 38 for 33, where the others share nothing: the misread one is the one that is named.
#[test]
fn a_misread_digit_is_named() {
    let why = made([33.0, 38.0, 33.0], [33.0; 3], 99.0, 1.0).err();
    let why = why.expect("no part");
    assert!(why.contains("38 mm does not fit"), "{why}");
}
