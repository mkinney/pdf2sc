//! Which rounds of a sheet belong to a size (size_lines.rs). Original code.

use crate::scan::Doubtful;
use crate::shapes::Arc;
use crate::sight::Text;
use crate::size_lines::{Is, Lines};
use std::f64::consts::PI;

/// How many of these rounds a text shortly behind the left end of the first one takes.
fn taken(rounds: &[(f64, f64)], unclear: Vec<Doubtful>) -> usize {
    let arc = |&(from, sweep)| Arc {
        centre: [100.0, 100.0],
        radius: 40.0,
        from,
        sweep,
        off: 0.0,
        flat: None,
    };
    let mut lines = Lines {
        all: Vec::new(),
        is: Vec::new(),
        rounds: rounds.iter().map(arc).collect(),
        round_is: vec![Is::Edge; rounds.len()],
    };
    let text = Text {
        text: "12".into(),
        at: [55.0, 95.0],
        along: [1.0, 0.0],
        width: 10.0,
        height: 10.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear,
    };
    lines.at_texts(&[text]);
    lines.round_is.iter().filter(|is| **is != Is::Edge).count()
}

#[test]
fn half_a_round_is_held_by_its_other_half() {
    assert_eq!(taken(&[(0.0, PI)], Vec::new()), 1, "a loose end at a text");
    assert_eq!(taken(&[(0.0, PI), (0.0, PI)], Vec::new()), 2, "drawn twice");
    assert_eq!(taken(&[(0.0, PI), (PI, PI)], Vec::new()), 0);
}

/// Two edges can look like an 11 to the second reader of a picture. They stay edges (#309).
#[test]
fn a_number_of_the_second_reader_alone_takes_no_line() {
    let doubt = |second| Doubtful {
        at: [60.0, 95.0],
        sign: '1',
        other: None,
        lost: false,
        second,
    };
    assert_eq!(taken(&[(0.0, PI)], vec![doubt(false)]), 1);
    assert_eq!(taken(&[(0.0, PI)], vec![doubt(true)]), 0);
}
