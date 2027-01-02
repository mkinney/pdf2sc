//! Edges of a part that lie in a row are no dashed line and no centre line, however even they are (#565): the two halves of a parting
//! line beside the circles of a collar, lands between slots and grooves. Their ends are not free, for something else begins there
//! (scan/free.rs). `--example edges` counts the same parts in more looks, and compares two versions. Each sheet is one of faulty.rs with
//! the edges in its free lower part. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/lower.rs"]
mod lower;
#[path = "common/parts.rs"]
mod parts;
#[path = "common/worn.rs"]
mod worn;

use lower::{LOOKS, lines};
use parts::{Case, Comb, Side};
use std::sync::atomic::{AtomicUsize, Ordering};

/// What is wrong in these pictures, by the number of the case: four at a time are looked at.
fn wrong(all: &[(usize, Case, &'static str)]) -> Vec<(usize, String)> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut out = Vec::new();
        while let Some((k, case, look)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            let faults = (case.faults)(&lines(&case.content, look));
            if !faults.is_empty() {
                out.push((*k, format!("{}, {look}: {faults:?}", case.name)));
            }
        }
        out
    };
    std::thread::scope(|s| {
        let all = [(); 4].map(|()| s.spawn(some));
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}

/// In each look nothing is wrong.
fn stay(make: impl Fn() -> Vec<Case>) {
    let all = LOOKS.iter().flat_map(|look| {
        let cases = make().into_iter().enumerate();
        cases.map(move |(k, case)| (k, case, *look))
    });
    let wrong = wrong(&all.collect::<Vec<_>>());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_parting_line_of_a_collar_stays_two_edges() {
    for radii in [
        &[10.0, 20.0][..],
        &[10.0, 16.0],
        &[10.0, 12.0, 20.0],
        &[10.0, 18.0, 20.0],
    ] {
        stay(|| parts::parting(radii, [0.0; 2]));
    }
}

#[test]
fn the_parting_line_beside_a_bore_off_the_middle_stays_two_edges() {
    stay(parts::eccentric);
}

#[test]
fn equal_lands_with_equal_slots_stay_edges() {
    stay(|| Comb::of(25.0, &[[10.0, 4.0, 8.0]; 3], Side::Upright).cases());
    stay(|| Comb::of(25.0, &[[6.0, 4.0, 5.0]; 6], Side::Upright).cases());
}

#[test]
fn lands_between_v_grooves_stay_edges() {
    stay(parts::vees);
}

#[test]
fn lands_between_shallow_grooves_stay_edges() {
    stay(parts::shallow);
}

#[test]
fn lands_with_round_corners_stay_edges() {
    stay(parts::soft);
}

/// Those of the 300 outlines by chance that were wrong before (`main` at 670d7330): rows with small gaps, which pens.rs joins whatever
/// their ends lie at. They are as they were. `--example edges -- --write FILE` writes them.
const WRONG_BEFORE: [usize; 19] = [
    22, 28, 36, 50, 73, 77, 84, 91, 100, 181, 185, 190, 192, 215, 245, 259, 262, 266, 278,
];

#[test]
fn no_outline_by_chance_that_was_right_gets_dashes() {
    let all: Vec<_> = (0..300)
        .map(|k| (k, parts::by_chance(k), LOOKS[k % LOOKS.len()]))
        .collect();
    let mut wrong = wrong(&all);
    wrong.retain(|(k, _)| !WRONG_BEFORE.contains(k));
    assert!(wrong.is_empty(), "{} of 300: {wrong:#?}", wrong.len());
}
