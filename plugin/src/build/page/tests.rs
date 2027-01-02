//! The tests of page.rs: arcs that are one circle, and what is none.
//! Provenance: original code.

use super::*;
use std::f64::consts::PI;

fn arc(centre: P, radius: f64, from: f64, degrees: f64) -> Arc {
    Arc {
        centre,
        radius,
        from,
        sweep: degrees.to_radians(),
        id: 0,
        other: None,
    }
}

/// Places with two digits after the point put the ends of a small half over those of the other one, or a little apart.
#[test]
fn two_halves_whose_ends_lie_over_each_other_are_a_circle() {
    for degrees in [[182.0, 181.0], [181.0, 176.0]] {
        let first = arc([5.0, 5.0], 0.8, 0.0, degrees[0]);
        let second = arc([5.0, 5.01], 0.8, PI, degrees[1]);
        let got = joined(&[first, second]);
        assert!(got.len() == 1 && got[0].whole(), "{got:?}");
    }
}

#[test]
fn the_halves_of_an_oval_and_a_circle_with_a_gap_are_none() {
    let oval = [
        arc([5.0, 5.0], 0.8, 0.0, 182.0),
        arc([5.0, 5.2], 0.8, PI, 182.0),
    ];
    let gap = [
        arc([5.0, 5.0], 8.0, 0.0, 180.0),
        arc([5.0, 5.0], 8.0, PI, 170.0),
    ];
    for two in [oval, gap] {
        assert!(!joined(&two).iter().any(Arc::whole), "{two:?}");
    }
}
