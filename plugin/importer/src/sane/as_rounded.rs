//! Whole numbers that count as rounded (#641), as far as the solid: no part by that rule is without its mark, and the size that lies
//! farthest off has it. The same bars go the way of the page in plugin/page/tests/rounded.rs. Provenance: original code.

use super::built;
use crate::answers_tests::common::bar::{Bar, LONG, rounded};
use crate::part::{Built, Why};

const SO: &str = "count as rounded";

fn made(bar: &Bar) -> Result<Built, Why> {
    let mut file = bar.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    built(&file, None)
}

#[test]
fn a_wrong_length_in_both_views_is_one_mistake() {
    for per in [2.0, 1.0] {
        let mut bar = Bar {
            twice: true,
            per,
            ..Bar::exact()
        };
        let right = made(&bar).unwrap_or_else(|w| panic!("{per}: {}: {}", w.rule, w.about));
        assert!(right.params.asked.is_empty(), "{:?}", right.params.asked);
        for whole in [199.0, 201.0] {
            bar.says[LONG] = whole;
            // No part, or one that the second check marks: not one whose numbers count as rounded.
            if let Ok(its) = made(&bar) {
                let all: Vec<&String> = its.params.asked.values().flatten().collect();
                let is_so = all.iter().any(|w| w.contains(SO));
                assert!(!all.is_empty() && !is_so, "{per} {whole}: {all:?}");
            }
        }
    }
}

#[test]
fn a_part_by_rounded_whole_numbers_has_its_mark() {
    for long in [200.0, 202.0] {
        let its = made(&rounded(long));
        let its = its.unwrap_or_else(|w| panic!("{long}: {}: {}", w.rule, w.about));
        let asked = &its.params.asked;
        let marked: Vec<usize> = (asked.iter())
            .filter(|(_, why)| why.iter().any(|w| w.contains(SO)))
            .map(|(i, _)| *i)
            .collect();
        assert_eq!(marked.len(), 1, "{long}: {asked:?}");
        assert!(long == 200.0 || marked == [LONG], "{asked:?}");
        let short = its.params.checks.iter().any(|c| c.ask.contains("rounded"));
        assert!(short, "{:?}", its.params.checks);
    }
}
