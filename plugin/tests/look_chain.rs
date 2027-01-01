//! What is said about chain lines that no hole explains (#384): a box, both sides alike, and where a hole can be missing.
//! Provenance: original code.

mod common;

use common::block::{Hole, block, hole, looks};
use common::sheet::{L, box_of};

/// The front view of the block goes from 200, 250 to 440, 370, 3 points for a mm.
const LEFT: Hole = hole(20.0, 12.0, 6.0, 30.0);
const RIGHT: Hole = hole(50.0, 12.0, 6.0, 30.0);
const BELOW: Hole = hole(20.0, 26.0, 6.0, 30.0);

/// How many marks and how many remarks there are, when the part looks like its drawing.
fn said(holes: &[Hole], chain: &[L]) -> [usize; 2] {
    let all = looks(&block(holes, chain, 30.0).file(), holes, 30.0).unwrap();
    let marks = all.iter().filter(|s| !s.sizes.is_empty()).count();
    [marks, all.len() - marks]
}

/// Level at so many mm from the top, upright at so many from the left: from end to end, `over` points beyond them.
fn level(y: f64, over: f64) -> L {
    [200.0 - over, 250.0 + 3.0 * y, 440.0 + over, 250.0 + 3.0 * y]
}

fn upright(x: f64, over: f64) -> L {
    [200.0 + 3.0 * x, 250.0 - over, 200.0 + 3.0 * x, 370.0 + over]
}

#[test]
fn a_box_and_lines_through_the_middle_are_no_question() {
    let frame = box_of(330.0, 300.0, 400.0, 340.0);
    assert_eq!(said(&[LEFT], &frame), [0, 0]);
    // With one side missing it is none.
    assert_ne!(said(&[LEFT], &frame[..3]), [0, 0]);
    for over in [-3.0, 5.0] {
        let (one, other) = (upright(40.0, over), level(20.0, over));
        assert_eq!(said(&[LEFT], &[one]), [0, 0], "{over}");
        assert_eq!(said(&[LEFT], &[one, other]), [0, 0], "{over}");
        // Between two equal holes.
        assert_eq!(said(&[LEFT, RIGHT], &[upright(35.0, over)]), [0, 0]);
        // Through a row.
        assert_eq!(said(&[LEFT, RIGHT], &[level(12.0, over)]), [0, 0]);
    }
}

#[test]
fn where_two_lines_cross_a_hole_can_be_missing() {
    for over in [-3.0, 5.0] {
        let rows = [level(12.0, over), level(26.0, over)];
        let all = [&rows[..], &[upright(20.0, over), upright(50.0, over)]].concat();
        assert_eq!(said(&[LEFT, RIGHT, BELOW], &all), [1, 0], "{over}");
        let whole = [LEFT, RIGHT, BELOW, hole(50.0, 26.0, 6.0, 30.0)];
        assert_eq!(said(&whole, &all), [0, 0], "{over}");
        // One of the rows is the middle of the view, and the column has its hole on one side only.
        let middle = [LEFT, RIGHT, hole(20.0, 20.0, 6.0, 30.0)];
        let all = [level(12.0, over), level(20.0, over), upright(50.0, over)];
        assert_eq!(said(&middle, &all), [1, 0], "{over}");
    }
    // The cross of a hole that is not drawn.
    let cross = [[350.0, 330.0, 380.0, 330.0], [365.0, 315.0, 365.0, 345.0]];
    assert_eq!(said(&[LEFT], &cross), [1, 0]);
}

#[test]
fn a_line_alone_is_a_mark_unless_the_views_show_that_nothing_is_there() {
    // The view from the side has hidden lines and nothing at this height.
    assert_eq!(said(&[LEFT], &[level(30.0, -3.0)]), [0, 1]);
    // It has a middle line there too.
    let there = [501.0, 340.0, 589.0, 340.0];
    assert_eq!(said(&[LEFT], &[level(30.0, -3.0), there]), [2, 0]);
    // No view looks along it.
    assert_eq!(said(&[LEFT], &[upright(60.0, -3.0)]), [1, 0]);
}
